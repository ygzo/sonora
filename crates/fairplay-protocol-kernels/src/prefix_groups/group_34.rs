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
pub(crate) unsafe fn temari_spc_key_setup_2dc28e(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v3.wrapping_add(1 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v28
        .wrapping_add(1650198811 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v11
        .wrapping_add(18446744073709546960 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v11
        .wrapping_add(18446744073709550088 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        .wrapping_add(395017728 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v42);
    let mut v44: u64 = v11
        .wrapping_add(18446744073709546272 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45
        .wrapping_add(1305351669 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v47);
    let mut v49: u64 = v26
        .wrapping_add(1061205042 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v11
        .wrapping_add(18446744073709549656 as u64);
    prefix_write_sized::<8>(ctx, v51, v50);
    let mut v53: u64 = v22
        .wrapping_add(1133464399 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    let mut v55: u64 = v11
        .wrapping_add(18446744073709540928 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u64 = v20
        .wrapping_add(1102223189 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709540968 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v18
        .wrapping_add(127081858 as u64);
    let mut v62: u64 = v61 & (4294967295 as u64);
    let mut v63: u64 = v11
        .wrapping_add(18446744073709540872 as u64);
    prefix_write_sized::<8>(ctx, v63, v62);
    let mut v65: u64 = v11
        .wrapping_add(18446744073709549992 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v66
        .wrapping_add(1978899580 as u64);
    let mut v68: u64 = v67 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v65, v68);
    let mut v70: u64 = v24
        .wrapping_add(1297230952 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = v11
        .wrapping_add(18446744073709541072 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v11
        .wrapping_add(18446744073709551088 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 & (3300397622 as u64);
    prefix_write_sized::<4>(ctx, v74, v76);
    let mut v78: u64 = v11
        .wrapping_add(18446744073709551208 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 & (790035456 as u64);
    prefix_write_sized::<4>(ctx, v78, v80);
    let mut v82: u64 = v11
        .wrapping_add(18446744073709551184 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v83 & (2610703338 as u64);
    prefix_write_sized::<4>(ctx, v82, v84);
    let mut v86: u64 = v11
        .wrapping_add(18446744073709551064 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 & (2122410084 as u64);
    prefix_write_sized::<4>(ctx, v86, v88);
    let mut v90: u64 = v11
        .wrapping_add(18446744073709551104 as u64);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & (2266928798 as u64);
    prefix_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v11
        .wrapping_add(18446744073709551048 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (2204446378 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v11
        .wrapping_add(18446744073709550944 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (254163716 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v11
        .wrapping_add(18446744073709550920 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (3957799160 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v11
        .wrapping_add(18446744073709551040 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u64 = v107 & (2594461904 as u64);
    prefix_write_sized::<4>(ctx, v106, v108);
    let mut v110: u64 = v3 << 32 as u64;
    let mut v111: u64 = (v110 as i64 >> 30 as u64)
        as u64;
    let mut v112: u64 = v16.wrapping_add(v111);
    let mut v113: u64 = prefix_read_sized::<4>(ctx, v112);
    let mut v114: u64 = v113 << 32 as u64;
    let mut v115: u64 = (v114 as i64 >> 32 as u64)
        as u64;
    let mut v116: u64 = p1
        .wrapping_add(2998926 as u64);
    let mut v117: u64 = v115.wrapping_add(v116);
    let mut v118: u8 = ((v117 < v116) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v119: u64 = (18446744073706552689 as u64)
        .wrapping_sub(p1);
    let mut v120: u64 = v119 ^ v115;
    let mut v121: u64 = v117 ^ v116;
    let mut v122: u64 = v121 & v120;
    let mut v123: u8 = ((v117 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v124: u8 = v117 as u8;
    let mut v125: u8 = (v124 as u64 >> 4 as u64)
        as u8;
    let mut v126: u8 = v125 ^ v124;
    let mut v127: u8 = (v126 as u64 >> 2 as u64)
        as u8;
    let mut v128: u8 = v127 ^ v126;
    let mut v129: u8 = (v128 as u64 >> 1 as u64)
        as u8;
    let mut v130: u8 = v129 ^ v128;
    let mut v131: u64 = v11
        .wrapping_add(18446744073709551552 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v117.wrapping_sub(p1);
    *p0 = v115;
    *v0 = v1;
    *v2 = v117;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = 212944730 as u64;
    *v15 = v16;
    *v17 = v62;
    *v19 = v58;
    *v21 = v54;
    *v23 = v132;
    *v25 = v50;
    *v27 = v36;
    let mut v150: u8 = v130 << 2 as u64;
    let mut v151: u8 = v150 & 4u8;
    let mut v152: u8 = v118;
    let mut v153: u8 = v151 | v152;
    let mut v154: u8 = v153 ^ 4u8;
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = (if v123 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v157: u64 = v117 >> 56 as u64;
    let mut v158: u64 = v157 & (128 as u64);
    let mut v159: u64 = v122 >> 52 as u64;
    let mut v160: u64 = v159 & (2048 as u64);
    let mut v161: u64 = v158 | v156;
    let mut v162: u64 = v161 | v160;
    let mut v163: u64 = v162 | v155;
    *v29 = v163;
    *v30 = 2245 as u64;
    return v133;
}
pub(crate) unsafe fn temari_spc_key_setup_2dc3a0(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: u32 = v5 as u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9.wrapping_add(1359742114u32);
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
    let mut v24: u32 = v23 ^ 2816067277u32;
    let mut v25: u32 = v23 << 1 as u64;
    let mut v26: u32 = v25 ^ 100u32;
    let mut v27: u32 = v26.wrapping_add(v24);
    let mut v28: u32 = v27.wrapping_mul(6419u32);
    let mut v29: u32 = v28.wrapping_add(1194335801u32);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(125400505 as u64);
    let mut v32: u64 = v31 >> 40 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294958528u32);
    let mut v35: u32 = v34.wrapping_add(v29);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v36 << 2 as u64;
    let mut v40: u64 = v39.wrapping_add(v38);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v40);
    let mut v42: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = v43
        .wrapping_add(4954 as u64);
    let mut v45: u64 = prefix_read_sized::<1>(ctx, v44);
    let mut v46: u64 = v45 & (255 as u64);
    let mut v47: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v47, v46);
    let mut v49: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v50
        .wrapping_add(2830 as u64);
    let mut v52: u64 = prefix_read_sized::<1>(ctx, v51);
    let mut v53: u64 = v52 & (255 as u64);
    let mut v54: u64 = v1
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v7
        .wrapping_add(1692 as u64);
    let mut v57: u64 = prefix_read_sized::<1>(ctx, v56);
    let mut v58: u64 = v57 & (255 as u64);
    let mut v59: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v7
        .wrapping_add(2792 as u64);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v62 & (255 as u64);
    let mut v64: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u32 = v41 as u32;
    let mut v67: u32 = (v66 as u64 >> 8 as u64)
        as u32;
    let mut v68: u32 = v67 & 255u32;
    let mut v69: u32 = v68 ^ 91u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 74u32;
    let mut v72: u32 = v69.wrapping_add(4254463269u32);
    let mut v73: u32 = v72.wrapping_sub(v71);
    let mut v74: u32 = v73 ^ 2109105569u32;
    let mut v75: u32 = v66 & 255u32;
    let mut v76: u32 = v74 << 1 as u64;
    let mut v77: u32 = v75 ^ 213u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 92u32;
    let mut v80: u32 = v76 & 338866u32;
    let mut v81: u32 = v77.wrapping_add(20612654u32);
    let mut v82: u32 = v81.wrapping_sub(v79);
    let mut v83: u32 = v82 ^ 7523023u32;
    let mut v84: u32 = v83 << 1 as u64;
    let mut v85: u32 = v84 & 9441030u32;
    let mut v86: u32 = v74.wrapping_add(2152633817u32);
    let mut v87: u32 = v86.wrapping_sub(v80);
    let mut v88: u32 = v83.wrapping_add(174888835u32);
    let mut v89: u32 = v88.wrapping_sub(v85);
    let mut v90: u32 = v89 ^ 186964867u32;
    let mut v91: u32 = v87 ^ 7144921u32;
    let mut v92: u32 = (v66 as u64 >> 24 as u64)
        as u32;
    let mut v93: u32 = v92 ^ 77u32;
    let mut v94: u32 = v93.wrapping_mul(5621u32);
    let mut v95: u32 = v94 ^ 2548301723u32;
    let mut v96: u32 = v93.wrapping_mul(11242u32);
    let mut v97: u32 = v90.wrapping_mul(5621u32);
    let mut v98: u32 = v96 & 524086u32;
    let mut v99: u32 = v98.wrapping_add(1778694031u32);
    let mut v100: u32 = v99.wrapping_add(v95);
    let mut v101: u32 = v90.wrapping_mul(11242u32);
    let mut v102: u64 = v100 as u64;
    let mut v103: u64 = v102
        .wrapping_mul(2859588109 as u64);
    let mut v104: u64 = v103 >> 44 as u64;
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105.wrapping_mul(4294961144u32);
    let mut v107: u32 = v97 ^ 4293541839u32;
    let mut v108: u32 = v106.wrapping_add(v100);
    let mut v109: u64 = v108 as u64;
    let mut v110: u32 = (v66 as u64 >> 16 as u64)
        as u32;
    let mut v111: u32 = v110 & 255u32;
    let mut v112: u32 = v111 ^ 70u32;
    let mut v113: u32 = v101 & 2144632734u32;
    let mut v114: u32 = v112 << 1 as u64;
    let mut v115: u32 = v114 & 190u32;
    let mut v116: u32 = v107.wrapping_add(33453915u32);
    let mut v117: u32 = v116.wrapping_add(v113);
    let mut v118: u32 = v112.wrapping_add(15896671u32);
    let mut v119: u32 = v118.wrapping_sub(v115);
    let mut v120: u32 = v119 ^ 106995583u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u64 = v117 as u64;
    let mut v123: u64 = v122
        .wrapping_mul(2859588109 as u64);
    let mut v124: u32 = v121 & 67112896u32;
    let mut v125: u32 = v120.wrapping_add(1918969824u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u64 = v123 >> 44 as u64;
    let mut v128: u32 = v91.wrapping_mul(5621u32);
    let mut v129: u32 = v128 ^ 1560145893u32;
    let mut v130: u32 = v91.wrapping_mul(11242u32);
    let mut v131: u32 = v127 as u32;
    let mut v132: u32 = v131.wrapping_mul(4294961144u32);
    let mut v133: u32 = v130 & 972808138u32;
    let mut v134: u32 = v129.wrapping_add(2766849861u32);
    let mut v135: u32 = v134.wrapping_add(v133);
    let mut v136: u64 = v19.wrapping_add(v109);
    let mut v137: u64 = prefix_read_sized::<1>(ctx, v136);
    let mut v138: u32 = v137 as u32;
    let mut v139: u32 = v138 & 255u32;
    let mut v140: u32 = v132.wrapping_add(v117);
    let mut v141: u64 = v140 as u64;
    let mut v142: u32 = v126 ^ 1962092649u32;
    let mut v143: u32 = v142.wrapping_mul(5621u32);
    let mut v144: u32 = v143 ^ 4155635689u32;
    let mut v145: u64 = v135 as u64;
    let mut v146: u64 = v145
        .wrapping_mul(2859588109 as u64);
    let mut v147: u32 = v142.wrapping_mul(11242u32);
    let mut v148: u32 = v147 & 1868820434u32;
    let mut v149: u32 = v144.wrapping_add(171360065u32);
    let mut v150: u32 = v149.wrapping_add(v148);
    let mut v151: u64 = v146 >> 44 as u64;
    let mut v152: u64 = v150 as u64;
    let mut v153: u64 = v152
        .wrapping_mul(2859588109 as u64);
    let mut v154: u64 = v153 >> 44 as u64;
    let mut v155: u32 = v154 as u32;
    let mut v156: u32 = v155.wrapping_mul(4294961144u32);
    let mut v157: u32 = v151 as u32;
    let mut v158: u32 = v157.wrapping_mul(4294961144u32);
    let mut v159: u32 = v156.wrapping_add(v150);
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = v139 ^ 50u32;
    let mut v162: u32 = v161 << 1 as u64;
    let mut v163: u32 = v158.wrapping_add(v135);
    let mut v164: u64 = v163 as u64;
    let mut v165: u32 = v162 & 368u32;
    let mut v166: u32 = v161.wrapping_sub(v165);
    let mut v167: u64 = v19.wrapping_add(v160);
    let mut v168: u64 = prefix_read_sized::<1>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169 & 255u32;
    let mut v171: u32 = v166 << 16 as u64;
    let mut v172: u32 = v170 ^ 50u32;
    let mut v173: u32 = v170 << 1 as u64;
    let mut v174: u32 = v173 & 392u32;
    let mut v175: u64 = v19.wrapping_add(v141);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 & 255u32;
    let mut v179: u32 = v172.wrapping_sub(v174);
    let mut v180: u32 = v179 << 8 as u64;
    let mut v181: u64 = v19.wrapping_add(v164);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u32 = v182 as u32;
    let mut v184: u32 = v183 & 255u32;
    let mut v185: u32 = v171.wrapping_add(968359936u32);
    let mut v186: u32 = v185 ^ 968359936u32;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 31981568u32;
    let mut v189: u32 = v180.wrapping_add(1195557888u32);
    let mut v190: u32 = v189 ^ 1195557888u32;
    let mut v191: u32 = v190 << 1 as u64;
    let mut v192: u32 = v186.wrapping_add(16006304u32);
    let mut v193: u32 = v192.wrapping_sub(v188);
    let mut v194: u32 = v191 & 1326069760u32;
    let mut v195: u32 = v190.wrapping_add(1736776753u32);
    let mut v196: u32 = v195.wrapping_sub(v194);
    let mut v197: u32 = v193 ^ 16006304u32;
    let mut v198: u32 = v196 ^ 1736776753u32;
    let mut v199: u32 = v198 | v197;
    let mut v200: u32 = v199 << 1 as u64;
    let mut v201: u32 = v200 & 428072854u32;
    let mut v202: u32 = v184 ^ 50u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v199.wrapping_add(214036427u32);
    let mut v205: u32 = v204.wrapping_sub(v201);
    let mut v206: u32 = v203 & 308u32;
    let mut v207: u32 = v202.wrapping_add(1617150106u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u32 = v205 ^ 214036427u32;
    let mut v210: u32 = v208 ^ 1617150106u32;
    let mut v211: u32 = v209 | v210;
    let mut v212: u32 = v211 << 1 as u64;
    let mut v213: u32 = v8.wrapping_mul(6419u32);
    let mut v214: u32 = v212 & 5209682u32;
    let mut v215: u32 = v211.wrapping_sub(v214);
    let mut v216: u32 = v215 << 8 as u64;
    let mut v217: u64 = v7
        .wrapping_add(2572 as u64);
    let mut v218: u64 = prefix_read_sized::<1>(ctx, v217);
    let mut v219: u32 = v213.wrapping_add(3238561552u32);
    let mut v220: u64 = v219 as u64;
    let mut v221: u64 = v220
        .wrapping_mul(125400505 as u64);
    let mut v222: u64 = v221 >> 40 as u64;
    let mut v223: u32 = v222 as u32;
    let mut v224: u32 = v223.wrapping_mul(4294958528u32);
    let mut v225: u32 = v224.wrapping_add(v219);
    let mut v226: u64 = v225 as u64;
    let mut v227: u32 = v216.wrapping_add(2814322944u32);
    let mut v228: u32 = v227 ^ 2814322944u32;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 405281792u32;
    let mut v231: u32 = v178 ^ 50u32;
    let mut v232: u32 = v228.wrapping_add(202641083u32);
    let mut v233: u32 = v232.wrapping_sub(v230);
    let mut v234: u32 = v231 << 1 as u64;
    let mut v235: u32 = v234 & 20u32;
    let mut v236: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v237: u64 = prefix_read_sized::<8>(ctx, v236);
    let mut v238: u64 = v237
        .wrapping_add(1161 as u64);
    let mut v239: u64 = prefix_read_sized::<1>(ctx, v238);
    let mut v240: u32 = v231.wrapping_add(1487850762u32);
    let mut v241: u32 = v240.wrapping_sub(v235);
    let mut v242: u32 = v233 ^ 202641083u32;
    let mut v243: u32 = v241 ^ 1487850762u32;
    let mut v244: u64 = v1
        .wrapping_add(18446744073709551312 as u64);
    let mut v245: u64 = prefix_read_sized::<8>(ctx, v244);
    let mut v246: u64 = v245
        .wrapping_add(5940 as u64);
    let mut v247: u64 = prefix_read_sized::<1>(ctx, v246);
    let mut v248: u32 = v242 | v243;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 2615131752u32;
    let mut v251: u32 = v248.wrapping_add(1307565876u32);
    let mut v252: u32 = v251.wrapping_sub(v250);
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v255: u64 = prefix_read_sized::<8>(ctx, v254);
    let mut v256: u64 = v255
        .wrapping_add(2663 as u64);
    let mut v257: u64 = prefix_read_sized::<1>(ctx, v256);
    let mut v258: u64 = v257 & (255 as u64);
    let mut v259: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v259, v258);
    let mut v261: u64 = v7
        .wrapping_add(4605 as u64);
    let mut v262: u64 = prefix_read_sized::<1>(ctx, v261);
    let mut v263: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v264: u64 = prefix_read_sized::<8>(ctx, v263);
    let mut v265: u64 = v264
        .wrapping_add(152 as u64);
    let mut v266: u64 = prefix_read_sized::<1>(ctx, v265);
    let mut v267: u64 = v266 & (255 as u64);
    let mut v268: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v268, v267);
    let mut v270: u64 = v7.wrapping_add(8 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u64 = v271 & (255 as u64);
    let mut v273: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v273, v272);
    let mut v275: u64 = v1
        .wrapping_add(18446744073709551032 as u64);
    let mut v276: u64 = prefix_read_sized::<8>(ctx, v275);
    let mut v277: u64 = v276
        .wrapping_add(3285 as u64);
    let mut v278: u64 = prefix_read_sized::<1>(ctx, v277);
    let mut v279: u64 = v278 & (255 as u64);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v280, v279);
    let mut v282: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v283: u64 = prefix_read_sized::<8>(ctx, v282);
    let mut v284: u64 = v283
        .wrapping_add(5280 as u64);
    let mut v285: u64 = prefix_read_sized::<1>(ctx, v284);
    let mut v286: u64 = v285 & (255 as u64);
    let mut v287: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v287, v286);
    let mut v289: u64 = v19
        .wrapping_add(3050 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    let mut v292: u64 = prefix_read_sized::<8>(ctx, v291);
    let mut v293: u64 = v292
        .wrapping_add(6107 as u64);
    let mut v294: u64 = prefix_read_sized::<1>(ctx, v293);
    let mut v295: u64 = v294 & (255 as u64);
    let mut v296: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v296, v295);
    let mut v298: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v299: u64 = prefix_read_sized::<8>(ctx, v298);
    let mut v300: u64 = v299
        .wrapping_add(5060 as u64);
    let mut v301: u64 = prefix_read_sized::<1>(ctx, v300);
    let mut v302: u64 = v301 & (255 as u64);
    let mut v303: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v303, v302);
    let mut v305: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v306: u64 = prefix_read_sized::<8>(ctx, v305);
    let mut v307: u64 = v306
        .wrapping_add(2132 as u64);
    let mut v308: u64 = prefix_read_sized::<1>(ctx, v307);
    let mut v309: u64 = v308 & (255 as u64);
    let mut v310: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v310, v309);
    let mut v312: u64 = v19
        .wrapping_add(137 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u64 = v7
        .wrapping_add(3763 as u64);
    let mut v315: u64 = prefix_read_sized::<1>(ctx, v314);
    let mut v316: u64 = v226 << 2 as u64;
    let mut v317: u64 = v316.wrapping_add(v38);
    prefix_write_sized::<4>(ctx, v317, v253);
    let mut v319: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v320: u64 = prefix_read_sized::<8>(ctx, v319);
    let mut v321: u64 = v5 & (4294967295 as u64);
    let mut v322: u8 = ((v321 == (212944985 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v323: u64 = v5.wrapping_add(1 as u64);
    let mut v324: u64 = v323 & (4294967295 as u64);
    let mut v325: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v326: u64 = v315 & (255 as u64);
    let mut v327: u64 = v313 & (255 as u64);
    let mut v328: u64 = v290 & (255 as u64);
    let mut v329: u64 = v262 & (255 as u64);
    let mut v330: u64 = v247 & (255 as u64);
    let mut v331: u64 = v239 & (255 as u64);
    let mut v332: u64 = v218 & (255 as u64);
    let mut v333: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v334: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v335: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v336: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v337: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v338: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v339: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v340: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v341: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v342: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v343: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v344: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v345: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v346: u32 = v322 as u32;
    let mut v347: u32 = v320 as u32;
    let mut v348: u32 = v347.wrapping_add(v346);
    let mut v349: u64 = v348 as u64;
    let mut v350: u64 = (if v322 as i32 != 0 {
        6 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v351: u64 = v320.wrapping_add(v350);
    let mut v352: u64 = v351 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v319, v352);
    let mut v354: u64 = v348 as i32 as u64;
    let mut v355: u64 = v354 << 2 as u64;
    let mut v356: u64 = v355.wrapping_add(v325);
    let mut v357: u64 = prefix_read_sized::<4>(ctx, v356);
    let mut v358: u64 = v357 << 32 as u64;
    let mut v359: u64 = (v358 as i64 >> 32 as u64)
        as u64;
    let mut v360: u64 = p1
        .wrapping_add(2999200 as u64);
    let mut v361: u64 = v359.wrapping_add(v360);
    let mut v362: u8 = ((v361 < v359) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v363: u64 = (18446744073706552415 as u64)
        .wrapping_sub(p1);
    let mut v364: u64 = v363 ^ v359;
    let mut v365: u64 = v361 ^ v359;
    let mut v366: u64 = v365 & v364;
    let mut v367: u8 = ((v361 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v368: u8 = v361 as u8;
    let mut v369: u8 = (v368 as u64 >> 4 as u64)
        as u8;
    let mut v370: u8 = v369 ^ v368;
    let mut v371: u8 = (v370 as u64 >> 2 as u64)
        as u8;
    let mut v372: u8 = v371 ^ v370;
    let mut v373: u8 = (v372 as u64 >> 1 as u64)
        as u8;
    let mut v374: u8 = v373 ^ v372;
    *p0 = v332;
    *v345 = v326;
    *v344 = v361;
    *v343 = v360;
    *v342 = v349;
    *v341 = v328;
    *v0 = v1;
    *v2 = v3;
    *v4 = v324;
    *v340 = v330;
    *v339 = v331;
    *v338 = v325;
    *v337 = v327;
    *v6 = v7;
    *v336 = v329;
    *v335 = v19;
    let mut v391: u8 = v374 << 2 as u64;
    let mut v392: u8 = v391 & 4u8;
    let mut v393: u8 = v362;
    let mut v394: u8 = v392 | v393;
    let mut v395: u8 = v394 ^ 4u8;
    let mut v396: u64 = v395 as u64;
    let mut v397: u64 = (if v367 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v398: u64 = v361 >> 56 as u64;
    let mut v399: u64 = v398 & (128 as u64);
    let mut v400: u64 = v366 >> 52 as u64;
    let mut v401: u64 = v400 & (2048 as u64);
    let mut v402: u64 = v399 | v397;
    let mut v403: u64 = v402 | v401;
    let mut v404: u64 = v403 | v396;
    *v334 = v404;
    *v333 = 2245 as u64;
    let mut v407: u64 = v361.wrapping_sub(p1);
    return v407;
}
pub(crate) unsafe fn temari_spc_key_setup_2dc82f(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v9
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v28, v25);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709546960 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709551088 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709550088 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551208 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v42);
    let mut v44: u64 = v9
        .wrapping_add(18446744073709546272 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709551184 as u64);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v45.wrapping_sub(v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v49);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709549656 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v9
        .wrapping_add(18446744073709551064 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v52.wrapping_sub(v54);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v56);
    let mut v58: u64 = v9
        .wrapping_add(18446744073709540928 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v9
        .wrapping_add(18446744073709551104 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v59.wrapping_sub(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v63);
    let mut v65: u64 = v9
        .wrapping_add(18446744073709540968 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v9
        .wrapping_add(18446744073709551048 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v66.wrapping_sub(v68);
    let mut v70: u64 = v69 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v65, v70);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709540872 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v9
        .wrapping_add(18446744073709550944 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v73.wrapping_sub(v75);
    let mut v77: u64 = v76 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v72, v77);
    let mut v79: u64 = v9
        .wrapping_add(18446744073709549992 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v9
        .wrapping_add(18446744073709550920 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v80.wrapping_sub(v82);
    let mut v84: u64 = v83 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v84);
    let mut v86: u64 = v9
        .wrapping_add(18446744073709541072 as u64);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v86);
    let mut v88: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v87.wrapping_sub(v89);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v86, v91);
    let mut v93: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v94 ^ (50 as u64);
    let mut v96: u64 = v94 << 1 as u64;
    let mut v97: u64 = v96 & (4294967192 as u64);
    let mut v98: u64 = v95.wrapping_sub(v97);
    let mut v99: u32 = v98 as u32;
    let mut v100: u32 = v99.wrapping_add(334690252u32);
    let mut v101: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 ^ 50u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 208u32;
    let mut v109: u32 = v106.wrapping_sub(v108);
    let mut v110: u32 = v102 as u32;
    let mut v111: u32 = v110 << 16 as u64;
    let mut v112: u32 = v111 ^ 4291624960u32;
    let mut v113: u32 = v112.wrapping_add(1040187392u32);
    let mut v114: u32 = v113 ^ 1040121856u32;
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 44826624u32;
    let mut v117: u32 = v114.wrapping_add(22465285u32);
    let mut v118: u32 = v117.wrapping_sub(v116);
    let mut v119: u32 = v109 << 8 as u64;
    let mut v120: u32 = v119.wrapping_add(1104570368u32);
    let mut v121: u32 = v120 ^ 1104570368u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 2305720832u32;
    let mut v124: u32 = v121.wrapping_add(1152860467u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v118 ^ 22465285u32;
    let mut v127: u32 = v125 ^ 1152860467u32;
    let mut v128: u32 = v127 | v126;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 1586489534u32;
    let mut v131: u32 = v128.wrapping_add(793244767u32);
    let mut v132: u32 = v131.wrapping_sub(v130);
    let mut v133: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v134: u64 = prefix_read_sized::<8>(ctx, v133);
    let mut v135: u64 = v134 & (4294967295 as u64);
    let mut v136: u64 = v135 ^ (50 as u64);
    let mut v137: u64 = v136 << 1 as u64;
    let mut v138: u64 = v137 & (66 as u64);
    let mut v139: u64 = v136.wrapping_sub(v138);
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v140.wrapping_add(752145441u32);
    let mut v142: u32 = v132 ^ 793244767u32;
    let mut v143: u32 = v141 ^ 752145441u32;
    let mut v144: u32 = v142 | v143;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 13208624u32;
    let mut v147: u32 = v144.wrapping_sub(v146);
    let mut v148: u32 = v147 << 8 as u64;
    let mut v149: u32 = v148.wrapping_add(1690703872u32);
    let mut v150: u32 = v149 ^ 1690703872u32;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 2329067520u32;
    let mut v153: u32 = v150.wrapping_add(1164533978u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u32 = v154 ^ 1164533978u32;
    let mut v156: u32 = v100 ^ 334690252u32;
    let mut v157: u32 = v155 | v156;
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = v9
        .wrapping_add(18446744073709549648 as u64);
    prefix_write_sized::<8>(ctx, v159, v158);
    let mut v161: u32 = v16 as u32;
    let mut v162: u32 = v161 ^ 50u32;
    let mut v163: u32 = v162 << 1 as u64;
    let mut v164: u32 = v163 & 150u32;
    let mut v165: u32 = v162.wrapping_add(1245444939u32);
    let mut v166: u32 = v165.wrapping_sub(v164);
    let mut v167: u32 = v0 as u32;
    let mut v168: u32 = v167 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 168u32;
    let mut v171: u32 = v168.wrapping_sub(v170);
    let mut v172: u32 = v14 as u32;
    let mut v173: u32 = v172 ^ 50u32;
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174 & 242u32;
    let mut v176: u32 = v173.wrapping_sub(v175);
    let mut v177: u32 = v171 << 16 as u64;
    let mut v178: u32 = v177.wrapping_add(1028915200u32);
    let mut v179: u32 = v178 ^ 1028915200u32;
    let mut v180: u32 = v179 << 1 as u64;
    let mut v181: u32 = v180 & 2680815616u32;
    let mut v182: u32 = v179.wrapping_add(1340415001u32);
    let mut v183: u32 = v182.wrapping_sub(v181);
    let mut v184: u32 = v176 << 8 as u64;
    let mut v185: u32 = v184.wrapping_add(3248584960u32);
    let mut v186: u32 = v185 ^ 3248584960u32;
    let mut v187: u32 = v186 << 1 as u64;
    let mut v188: u32 = v187 & 2710864896u32;
    let mut v189: u32 = v186.wrapping_add(1355432644u32);
    let mut v190: u32 = v189.wrapping_sub(v188);
    let mut v191: u32 = v183 ^ 1340415001u32;
    let mut v192: u32 = v190 ^ 1355432644u32;
    let mut v193: u32 = v192 | v191;
    let mut v194: u32 = v193 << 1 as u64;
    let mut v195: u32 = v194 & 1630079864u32;
    let mut v196: u32 = v193.wrapping_add(815039932u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u32 = v197 ^ 815039932u32;
    let mut v199: u32 = v166 ^ 1245444939u32;
    let mut v200: u32 = v198 | v199;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 2777982u32;
    let mut v203: u32 = v200.wrapping_sub(v202);
    let mut v204: u32 = v203 << 8 as u64;
    let mut v205: u32 = v204.wrapping_add(355581696u32);
    let mut v206: u32 = v205 ^ 355581696u32;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 1116149760u32;
    let mut v209: u32 = v206.wrapping_add(558074897u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u32 = v210 ^ 558074897u32;
    let mut v212: u32 = v143 | v211;
    let mut v213: u32 = v7 as u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 348u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u32 = v23 as u32;
    let mut v219: u32 = v218 ^ 50u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 202u32;
    let mut v222: u32 = v219.wrapping_sub(v221);
    let mut v223: u32 = v217 << 16 as u64;
    let mut v224: u32 = v223.wrapping_add(1487798272u32);
    let mut v225: u32 = v224 ^ 1487798272u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 1139015680u32;
    let mut v228: u32 = v225.wrapping_add(569560823u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u32 = v222 << 8 as u64;
    let mut v231: u32 = v230.wrapping_add(2072208640u32);
    let mut v232: u32 = v231 ^ 2072208640u32;
    let mut v233: u32 = v232 << 1 as u64;
    let mut v234: u32 = v233 & 47764480u32;
    let mut v235: u32 = v232.wrapping_add(23882439u32);
    let mut v236: u32 = v235.wrapping_sub(v234);
    let mut v237: u32 = v229 ^ 569560823u32;
    let mut v238: u32 = v236 ^ 23882439u32;
    let mut v239: u32 = v238 | v237;
    let mut v240: u32 = v239 << 1 as u64;
    let mut v241: u32 = v240 & 89337984u32;
    let mut v242: u32 = v239.wrapping_add(44668992u32);
    let mut v243: u32 = v242.wrapping_sub(v241);
    let mut v244: u32 = v20 as u32;
    let mut v245: u32 = v244 ^ 50u32;
    let mut v246: u32 = v245 << 1 as u64;
    let mut v247: u32 = v246 & 4294967260u32;
    let mut v248: u32 = v245.wrapping_add(1631688174u32);
    let mut v249: u32 = v248.wrapping_sub(v247);
    let mut v250: u32 = v243 ^ 44668992u32;
    let mut v251: u32 = v249 ^ 1631688174u32;
    let mut v252: u32 = v250 | v251;
    let mut v253: u32 = v252 << 1 as u64;
    let mut v254: u32 = v253 & 15087696u32;
    let mut v255: u32 = v252.wrapping_sub(v254);
    let mut v256: u32 = v255 << 8 as u64;
    let mut v257: u32 = v256.wrapping_add(1931225088u32);
    let mut v258: u32 = v257 ^ 1931225088u32;
    let mut v259: u32 = v258 << 1 as u64;
    let mut v260: u32 = v259 & 547654144u32;
    let mut v261: u32 = v258.wrapping_add(273827183u32);
    let mut v262: u32 = v261.wrapping_sub(v260);
    let mut v263: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v264: u64 = prefix_read_sized::<8>(ctx, v263);
    let mut v265: u64 = v264 ^ (50 as u64);
    let mut v266: u64 = v264 << 1 as u64;
    let mut v267: u64 = v266 & (18 as u64);
    let mut v268: u64 = v265.wrapping_sub(v267);
    let mut v269: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v270: u64 = prefix_read_sized::<8>(ctx, v269);
    let mut v271: u32 = v270 as u32;
    let mut v272: u32 = v271 ^ 50u32;
    let mut v273: u32 = v272 << 1 as u64;
    let mut v274: u32 = v273 & 66u32;
    let mut v275: u32 = v272.wrapping_add(412893473u32);
    let mut v276: u32 = v275.wrapping_sub(v274);
    let mut v277: u32 = v268 as u32;
    let mut v278: u32 = v277 << 16 as u64;
    let mut v279: u32 = v262 ^ 273827183u32;
    let mut v280: u32 = v276 ^ 412893473u32;
    let mut v281: u32 = v280 | v279;
    let mut v282: u64 = v281 as u64;
    let mut v283: u64 = v9
        .wrapping_add(18446744073709547024 as u64);
    prefix_write_sized::<8>(ctx, v283, v282);
    let mut v285: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v286: u64 = prefix_read_sized::<8>(ctx, v285);
    let mut v287: u32 = v286 as u32;
    let mut v288: u32 = v287 ^ 50u32;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 40u32;
    let mut v291: u32 = v288.wrapping_sub(v290);
    let mut v292: u32 = v291 << 8 as u64;
    let mut v293: u32 = v278.wrapping_add(4077453312u32);
    let mut v294: u32 = v293 ^ 4077453312u32;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 3150708736u32;
    let mut v297: u32 = v294.wrapping_add(1575394097u32);
    let mut v298: u32 = v297.wrapping_sub(v296);
    let mut v299: u32 = v292.wrapping_add(2798195712u32);
    let mut v300: u32 = v299 ^ 2798195712u32;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 3094347776u32;
    let mut v303: u32 = v300.wrapping_add(1547173985u32);
    let mut v304: u32 = v303.wrapping_sub(v302);
    let mut v305: u32 = v298 ^ 1575394097u32;
    let mut v306: u32 = v304 ^ 1547173985u32;
    let mut v307: u32 = v306 | v305;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 2409582768u32;
    let mut v310: u32 = v307.wrapping_add(1204791384u32);
    let mut v311: u32 = v310.wrapping_sub(v309);
    let mut v312: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v313: u64 = prefix_read_sized::<8>(ctx, v312);
    let mut v314: u32 = v313 as u32;
    let mut v315: u32 = v314 ^ 50u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316 & 62u32;
    let mut v318: u32 = v315.wrapping_add(1304753183u32);
    let mut v319: u32 = v318.wrapping_sub(v317);
    let mut v320: u32 = v311 ^ 1204791384u32;
    let mut v321: u32 = v319 ^ 1304753183u32;
    let mut v322: u32 = v320 | v321;
    let mut v323: u32 = v322 << 1 as u64;
    let mut v324: u32 = v323 & 10814306u32;
    let mut v325: u32 = v322.wrapping_sub(v324);
    let mut v326: u32 = v325 << 8 as u64;
    let mut v327: u32 = v326.wrapping_add(1384231168u32);
    let mut v328: u32 = v327 ^ 1384231168u32;
    let mut v329: u32 = v328 << 1 as u64;
    let mut v330: u32 = v329 & 1230115840u32;
    let mut v331: u32 = v328.wrapping_add(615057939u32);
    let mut v332: u32 = v331.wrapping_sub(v330);
    let mut v333: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v334: u64 = prefix_read_sized::<8>(ctx, v333);
    let mut v335: u32 = v334 as u32;
    let mut v336: u32 = v335 ^ 50u32;
    let mut v337: u32 = v336 << 1 as u64;
    let mut v338: u32 = v337 & 4294967272u32;
    let mut v339: u32 = v336.wrapping_add(599883252u32);
    let mut v340: u32 = v339.wrapping_sub(v338);
    let mut v341: u32 = v332 ^ 615057939u32;
    let mut v342: u32 = v340 ^ 599883252u32;
    let mut v343: u32 = v341 | v342;
    let mut v344: u64 = v343 as u64;
    let mut v345: u64 = v9
        .wrapping_add(18446744073709549448 as u64);
    prefix_write_sized::<8>(ctx, v345, v344);
    let mut v347: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v348: u64 = prefix_read_sized::<8>(ctx, v347);
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = v349 ^ 50u32;
    let mut v351: u32 = v350 << 1 as u64;
    let mut v352: u32 = v351 & 352u32;
    let mut v353: u32 = v350.wrapping_sub(v352);
    let mut v354: u32 = v353 << 16 as u64;
    let mut v355: u64 = v2 ^ (50 as u64);
    let mut v356: u64 = v2 << 1 as u64;
    let mut v357: u64 = v356 & (274 as u64);
    let mut v358: u64 = v355.wrapping_sub(v357);
    let mut v359: u32 = v358 as u32;
    let mut v360: u32 = v359 << 8 as u64;
    let mut v361: u32 = v354.wrapping_add(1672478720u32);
    let mut v362: u32 = v361 ^ 1672478720u32;
    let mut v363: u32 = v362 << 1 as u64;
    let mut v364: u32 = v363 & 2272657408u32;
    let mut v365: u32 = v362.wrapping_add(1136340134u32);
    let mut v366: u32 = v365.wrapping_sub(v364);
    let mut v367: u32 = v360.wrapping_add(1105496320u32);
    let mut v368: u32 = v367 ^ 1105496320u32;
    let mut v369: u32 = v368 << 1 as u64;
    let mut v370: u32 = v369 & 2202085888u32;
    let mut v371: u32 = v368.wrapping_add(1101042952u32);
    let mut v372: u32 = v371.wrapping_sub(v370);
    let mut v373: u32 = v366 ^ 1136340134u32;
    let mut v374: u32 = v372 ^ 1101042952u32;
    let mut v375: u32 = v373 | v374;
    let mut v376: u32 = v375 << 1 as u64;
    let mut v377: u32 = v376 & 3229184848u32;
    let mut v378: u32 = v375.wrapping_add(1614592424u32);
    let mut v379: u32 = v378.wrapping_sub(v377);
    let mut v380: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v381: u64 = prefix_read_sized::<8>(ctx, v380);
    let mut v382: u32 = v381 as u32;
    let mut v383: u32 = v382 ^ 50u32;
    let mut v384: u32 = v383 << 1 as u64;
    let mut v385: u32 = v384 & 4294967260u32;
    let mut v386: u32 = v383.wrapping_add(1874389742u32);
    let mut v387: u32 = v386.wrapping_sub(v385);
    let mut v388: u32 = v379 ^ 1614592424u32;
    let mut v389: u32 = v387 ^ 1874389742u32;
    let mut v390: u32 = v388 | v389;
    let mut v391: u32 = v390 << 1 as u64;
    let mut v392: u32 = v391 & 11084230u32;
    let mut v393: u32 = v390.wrapping_sub(v392);
    let mut v394: u32 = v393 << 8 as u64;
    let mut v395: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v396: u64 = prefix_read_sized::<8>(ctx, v395);
    let mut v397: u64 = v396 & (4294967295 as u64);
    let mut v398: u64 = v397 ^ (50 as u64);
    let mut v399: u64 = v398 << 1 as u64;
    let mut v400: u64 = v399 & (4294967230 as u64);
    let mut v401: u64 = v398.wrapping_sub(v400);
    let mut v402: u32 = v401 as u32;
    let mut v403: u32 = v402.wrapping_add(468265951u32);
    let mut v404: u32 = v394.wrapping_add(1418781440u32);
    let mut v405: u32 = v404 ^ 1418781440u32;
    let mut v406: u32 = v405 << 1 as u64;
    let mut v407: u32 = v406 & 2602409984u32;
    let mut v408: u32 = v405.wrapping_add(1301205058u32);
    let mut v409: u32 = v408.wrapping_sub(v407);
    let mut v410: u32 = v409 ^ 1301205058u32;
    let mut v411: u32 = v403 ^ 468265951u32;
    let mut v412: u32 = v410 | v411;
    let mut v413: u64 = v412 as u64;
    let mut v414: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v415: u64 = prefix_read_sized::<8>(ctx, v414);
    let mut v416: u64 = v415
        .wrapping_add(228 as u64);
    let mut v417: u64 = prefix_read_sized::<1>(ctx, v416);
    let mut v418: u32 = v417 as u32;
    let mut v419: u32 = v418 & 255u32;
    let mut v420: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v421: u64 = prefix_read_sized::<8>(ctx, v420);
    let mut v422: u64 = v421
        .wrapping_add(2663 as u64);
    let mut v423: u64 = prefix_read_sized::<1>(ctx, v422);
    let mut v424: u32 = v423 as u32;
    let mut v425: u32 = v424 & 255u32;
    let mut v426: u32 = v419 ^ 50u32;
    let mut v427: u32 = v426 << 1 as u64;
    let mut v428: u32 = v427 & 464u32;
    let mut v429: u32 = v426.wrapping_sub(v428);
    let mut v430: u32 = v429 << 16 as u64;
    let mut v431: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v432: u64 = prefix_read_sized::<8>(ctx, v431);
    let mut v433: u64 = v432
        .wrapping_add(1237 as u64);
    let mut v434: u64 = prefix_read_sized::<1>(ctx, v433);
    let mut v435: u64 = v434 & (255 as u64);
    let mut v436: u64 = v435 ^ (50 as u64);
    let mut v437: u64 = v434 << 1 as u64;
    let mut v438: u64 = v437 & (146 as u64);
    let mut v439: u64 = v436.wrapping_sub(v438);
    let mut v440: u32 = v439 as u32;
    let mut v441: u32 = v440 << 8 as u64;
    let mut v442: u32 = v430.wrapping_add(1776812032u32);
    let mut v443: u32 = v442 ^ 1776812032u32;
    let mut v444: u32 = v443 << 1 as u64;
    let mut v445: u32 = v444 & 1631191040u32;
    let mut v446: u32 = v443.wrapping_add(815629152u32);
    let mut v447: u32 = v446.wrapping_sub(v445);
    let mut v448: u32 = v441.wrapping_add(2254522624u32);
    let mut v449: u32 = v448 ^ 2254522624u32;
    let mut v450: u32 = v449 << 1 as u64;
    let mut v451: u32 = v450 & 1138176u32;
    let mut v452: u32 = v449.wrapping_add(569121u32);
    let mut v453: u32 = v452.wrapping_sub(v451);
    let mut v454: u32 = v447 ^ 815629152u32;
    let mut v455: u32 = v453 ^ 569121u32;
    let mut v456: u32 = v455 | v454;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 1403884302u32;
    let mut v459: u32 = v456.wrapping_add(701942151u32);
    let mut v460: u32 = v459.wrapping_sub(v458);
    let mut v461: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v462: u64 = prefix_read_sized::<8>(ctx, v461);
    let mut v463: u64 = v462
        .wrapping_add(3672 as u64);
    let mut v464: u64 = prefix_read_sized::<1>(ctx, v463);
    let mut v465: u32 = v464 as u32;
    let mut v466: u32 = v465 & 255u32;
    let mut v467: u32 = v466 ^ 50u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 372u32;
    let mut v470: u32 = v467.wrapping_add(1516874938u32);
    let mut v471: u32 = v470.wrapping_sub(v469);
    let mut v472: u32 = v460 ^ 701942151u32;
    let mut v473: u32 = v471 ^ 1516874938u32;
    let mut v474: u32 = v472 | v473;
    let mut v475: u32 = v474 << 1 as u64;
    let mut v476: u32 = v475 & 240030u32;
    let mut v477: u32 = v474.wrapping_sub(v476);
    let mut v478: u32 = v477 << 8 as u64;
    let mut v479: u32 = v478.wrapping_add(2178207488u32);
    let mut v480: u32 = v479 ^ 2178207488u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 3186354176u32;
    let mut v483: u32 = v480.wrapping_add(1593177138u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u32 = v425 ^ 50u32;
    let mut v486: u32 = v485 << 1 as u64;
    let mut v487: u32 = v486 & 182u32;
    let mut v488: u32 = v485.wrapping_add(772055131u32);
    let mut v489: u32 = v488.wrapping_sub(v487);
    let mut v490: u32 = v484 ^ 1593177138u32;
    let mut v491: u32 = v489 ^ 772055131u32;
    let mut v492: u32 = v490 | v491;
    let mut v493: u64 = v492 as u64;
    let mut v494: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v495: u64 = prefix_read_sized::<8>(ctx, v494);
    let mut v496: u64 = v495
        .wrapping_add(5629 as u64);
    let mut v497: u64 = prefix_read_sized::<1>(ctx, v496);
    let mut v498: u32 = v497 as u32;
    let mut v499: u32 = v498 & 255u32;
    let mut v500: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v501: u64 = prefix_read_sized::<8>(ctx, v500);
    let mut v502: u64 = v501
        .wrapping_add(5007 as u64);
    let mut v503: u64 = prefix_read_sized::<1>(ctx, v502);
    let mut v504: u64 = v503 & (255 as u64);
    let mut v505: u64 = v421
        .wrapping_add(668 as u64);
    let mut v506: u64 = prefix_read_sized::<1>(ctx, v505);
    let mut v507: u32 = v506 as u32;
    let mut v508: u32 = v507 & 255u32;
    let mut v509: u32 = v508 ^ 50u32;
    let mut v510: u32 = v509 << 1 as u64;
    let mut v511: u32 = v510 & 218u32;
    let mut v512: u32 = v509.wrapping_sub(v511);
    let mut v513: u32 = v512 << 16 as u64;
    let mut v514: u64 = v504 ^ (50 as u64);
    let mut v515: u64 = v503 << 1 as u64;
    let mut v516: u64 = v515 & (146 as u64);
    let mut v517: u64 = v514.wrapping_sub(v516);
    let mut v518: u32 = v517 as u32;
    let mut v519: u32 = v518 << 8 as u64;
    let mut v520: u32 = v513.wrapping_add(4016898048u32);
    let mut v521: u32 = v520 ^ 4016898048u32;
    let mut v522: u32 = v521 << 1 as u64;
    let mut v523: u32 = v522 & 402259968u32;
    let mut v524: u32 = v521.wrapping_add(201148226u32);
    let mut v525: u32 = v524.wrapping_sub(v523);
    let mut v526: u32 = v519.wrapping_add(3491514624u32);
    let mut v527: u32 = v526 ^ 3491514624u32;
    let mut v528: u32 = v527 << 1 as u64;
    let mut v529: u32 = v528 & 832510464u32;
    let mut v530: u32 = v527.wrapping_add(1489997084u32);
    let mut v531: u32 = v530.wrapping_sub(v529);
    let mut v532: u32 = v525 ^ 201148226u32;
    let mut v533: u32 = v531 ^ 1489997084u32;
    let mut v534: u32 = v532 | v533;
    let mut v535: u32 = v534 << 1 as u64;
    let mut v536: u32 = v535 & 4239632246u32;
    let mut v537: u32 = v534.wrapping_add(2119816123u32);
    let mut v538: u32 = v537.wrapping_sub(v536);
    let mut v539: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v540: u64 = prefix_read_sized::<8>(ctx, v539);
    let mut v541: u64 = v540
        .wrapping_add(1146 as u64);
    let mut v542: u64 = prefix_read_sized::<1>(ctx, v541);
    let mut v543: u64 = v542 & (255 as u64);
    let mut v544: u32 = v499 ^ 50u32;
    let mut v545: u32 = v544 << 1 as u64;
    let mut v546: u32 = v545 & 360u32;
    let mut v547: u32 = v544.wrapping_add(1689066932u32);
    let mut v548: u32 = v547.wrapping_sub(v546);
    let mut v549: u32 = v538 ^ 2119816123u32;
    let mut v550: u32 = v548 ^ 1689066932u32;
    let mut v551: u32 = v549 | v550;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 16525440u32;
    let mut v554: u32 = v551.wrapping_sub(v553);
    let mut v555: u32 = v554 << 8 as u64;
    let mut v556: u32 = v555.wrapping_add(4262739968u32);
    let mut v557: u32 = v556 ^ 4262739968u32;
    let mut v558: u32 = v557 << 1 as u64;
    let mut v559: u32 = v558 & 46178304u32;
    let mut v560: u32 = v557.wrapping_add(23089178u32);
    let mut v561: u32 = v560.wrapping_sub(v559);
    let mut v562: u64 = v543 ^ (50 as u64);
    let mut v563: u64 = v562 << 1 as u64;
    let mut v564: u64 = v563 & (328 as u64);
    let mut v565: u64 = v562.wrapping_sub(v564);
    let mut v566: u32 = v565 as u32;
    let mut v567: u32 = v566.wrapping_add(263549860u32);
    let mut v568: u32 = v561 ^ 23089178u32;
    let mut v569: u32 = v567 ^ 263549860u32;
    let mut v570: u32 = v568 | v569;
    let mut v571: u64 = v570 as u64;
    let mut v572: u64 = v462
        .wrapping_add(2572 as u64);
    let mut v573: u64 = prefix_read_sized::<1>(ctx, v572);
    let mut v574: u32 = v573 as u32;
    let mut v575: u32 = v574 & 255u32;
    let mut v576: u64 = v9
        .wrapping_add(18446744073709551328 as u64);
    let mut v577: u64 = prefix_read_sized::<8>(ctx, v576);
    let mut v578: u64 = v577
        .wrapping_add(2678 as u64);
    let mut v579: u64 = prefix_read_sized::<1>(ctx, v578);
    let mut v580: u64 = v579 & (255 as u64);
    let mut v581: u64 = v580 ^ (50 as u64);
    let mut v582: u64 = v581 << 1 as u64;
    let mut v583: u64 = v582 & (478 as u64);
    let mut v584: u64 = v581.wrapping_sub(v583);
    let mut v585: u32 = v584 as u32;
    let mut v586: u32 = v585.wrapping_add(1044542191u32);
    let mut v587: u64 = v9
        .wrapping_add(18446744073709551400 as u64);
    let mut v588: u64 = prefix_read_sized::<8>(ctx, v587);
    let mut v589: u64 = v588
        .wrapping_add(3467 as u64);
    let mut v590: u64 = prefix_read_sized::<1>(ctx, v589);
    let mut v591: u32 = v590 as u32;
    let mut v592: u32 = v591 & 255u32;
    let mut v593: u32 = v575 ^ 50u32;
    let mut v594: u32 = v593 << 1 as u64;
    let mut v595: u32 = v594 & 148u32;
    let mut v596: u32 = v593.wrapping_sub(v595);
    let mut v597: u32 = v596 << 16 as u64;
    let mut v598: u32 = v592 ^ 50u32;
    let mut v599: u32 = v598 << 1 as u64;
    let mut v600: u32 = v599 & 206u32;
    let mut v601: u32 = v598.wrapping_sub(v600);
    let mut v602: u32 = v597.wrapping_add(1732902912u32);
    let mut v603: u32 = v602 ^ 1732902912u32;
    let mut v604: u32 = v602 & 8454144u32;
    let mut v605: u32 = v603 & 989790208u32;
    let mut v606: u32 = v605 ^ v604;
    let mut v607: u64 = v501
        .wrapping_add(2147 as u64);
    let mut v608: u64 = prefix_read_sized::<1>(ctx, v607);
    let mut v609: u32 = v608 as u32;
    let mut v610: u32 = v609 & 255u32;
    let mut v611: u32 = v601 << 8 as u64;
    let mut v612: u32 = v603.wrapping_add(981338302u32);
    let mut v613: u32 = v606 << 1 as u64;
    let mut v614: u32 = v612.wrapping_sub(v613);
    let mut v615: u32 = v611.wrapping_add(2753914624u32);
    let mut v616: u32 = v615 ^ 2753914624u32;
    let mut v617: u32 = v616 << 1 as u64;
    let mut v618: u32 = v617 & 1241942016u32;
    let mut v619: u32 = v616.wrapping_add(620971146u32);
    let mut v620: u32 = v619.wrapping_sub(v618);
    let mut v621: u32 = v614 ^ 981338302u32;
    let mut v622: u32 = v620 ^ 620971146u32;
    let mut v623: u32 = v622 | v621;
    let mut v624: u32 = v623 << 1 as u64;
    let mut v625: u32 = v624 & 1644237620u32;
    let mut v626: u32 = v623.wrapping_add(822118810u32);
    let mut v627: u32 = v626.wrapping_sub(v625);
    let mut v628: u32 = v610 ^ 50u32;
    let mut v629: u32 = v628 << 1 as u64;
    let mut v630: u32 = v629 & 4u32;
    let mut v631: u32 = v628.wrapping_add(576744962u32);
    let mut v632: u32 = v631.wrapping_sub(v630);
    let mut v633: u32 = v627 ^ 822118810u32;
    let mut v634: u32 = v632 ^ 576744962u32;
    let mut v635: u32 = v633 | v634;
    let mut v636: u32 = v635 << 1 as u64;
    let mut v637: u32 = v636 & 14191540u32;
    let mut v638: u32 = v635.wrapping_sub(v637);
    let mut v639: u32 = v638 << 8 as u64;
    let mut v640: u32 = v639.wrapping_add(3964000768u32);
    let mut v641: u32 = v640 ^ 3964000768u32;
    let mut v642: u32 = v641 << 1 as u64;
    let mut v643: u32 = v642 & 3420856832u32;
    let mut v644: u32 = v641.wrapping_add(1710428525u32);
    let mut v645: u32 = v644.wrapping_sub(v643);
    let mut v646: u32 = v645 ^ 1710428525u32;
    let mut v647: u32 = v586 ^ 1044542191u32;
    let mut v648: u32 = v646 | v647;
    let mut v649: u64 = v648 as u64;
    let mut v650: u64 = v495
        .wrapping_add(706 as u64);
    let mut v651: u64 = prefix_read_sized::<1>(ctx, v650);
    let mut v652: u32 = v651 as u32;
    let mut v653: u32 = v652 & 255u32;
    let mut v654: u64 = v462
        .wrapping_add(4605 as u64);
    let mut v655: u64 = prefix_read_sized::<1>(ctx, v654);
    let mut v656: u32 = v655 as u32;
    let mut v657: u32 = v656 & 255u32;
    let mut v658: u32 = v657 ^ 50u32;
    let mut v659: u32 = v658 << 1 as u64;
    let mut v660: u32 = v659 & 196u32;
    let mut v661: u32 = v658.wrapping_sub(v660);
    let mut v662: u32 = v661 << 16 as u64;
    let mut v663: u32 = v653 ^ 50u32;
    let mut v664: u32 = v663 << 1 as u64;
    let mut v665: u32 = v664 & 64u32;
    let mut v666: u32 = v663.wrapping_sub(v665);
    let mut v667: u32 = v666 << 8 as u64;
    let mut v668: u32 = v662.wrapping_add(2170683392u32);
    let mut v669: u32 = v668 ^ 2170683392u32;
    let mut v670: u32 = v669 & 1609891840u32;
    let mut v671: u32 = v668 & 1343553536u32;
    let mut v672: u32 = v670 ^ v671;
    let mut v673: u32 = v669.wrapping_add(266364741u32);
    let mut v674: u32 = v672 << 1 as u64;
    let mut v675: u32 = v673.wrapping_sub(v674);
    let mut v676: u32 = v667.wrapping_add(1133453312u32);
    let mut v677: u32 = v676 ^ 1133453312u32;
    let mut v678: u32 = v667 & 256u32;
    let mut v679: u32 = v677 & 2120847104u32;
    let mut v680: u32 = v679 ^ v678;
    let mut v681: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v682: u64 = prefix_read_sized::<8>(ctx, v681);
    let mut v683: u64 = v682
        .wrapping_add(6 as u64);
    let mut v684: u64 = v683 & (4294967295 as u64);
    let mut v685: u32 = v677.wrapping_add(2120847058u32);
    let mut v686: u32 = v680 << 1 as u64;
    let mut v687: u32 = v685.wrapping_sub(v686);
    let mut v688: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v689: u64 = prefix_read_sized::<8>(ctx, v688);
    let mut v690: u64 = v689
        .wrapping_add(4256 as u64);
    let mut v691: u64 = prefix_read_sized::<1>(ctx, v690);
    let mut v692: u32 = v691 as u32;
    let mut v693: u32 = v692 & 255u32;
    let mut v694: u32 = v675 ^ 266364741u32;
    let mut v695: u32 = v687 ^ 2120847058u32;
    let mut v696: u32 = v694 | v695;
    let mut v697: u32 = v696 << 1 as u64;
    let mut v698: u32 = v697 & 213838442u32;
    let mut v699: u32 = v696.wrapping_add(1180661045u32);
    let mut v700: u32 = v699.wrapping_sub(v698);
    let mut v701: u32 = v693 ^ 50u32;
    let mut v702: u32 = v701 << 1 as u64;
    let mut v703: u32 = v702 & 360u32;
    let mut v704: u32 = v701.wrapping_add(696577972u32);
    let mut v705: u32 = v704.wrapping_sub(v703);
    let mut v706: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v707: u64 = prefix_read_sized::<8>(ctx, v706);
    let mut v708: u64 = v707
        .wrapping_add(2094 as u64);
    let mut v709: u64 = prefix_read_sized::<1>(ctx, v708);
    let mut v710: u32 = v709 as u32;
    let mut v711: u32 = v710 & 255u32;
    let mut v712: u32 = v700 ^ 1180661045u32;
    let mut v713: u32 = v705 ^ 696577972u32;
    let mut v714: u32 = v712 | v713;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 14189696u32;
    let mut v717: u32 = v714.wrapping_sub(v716);
    let mut v718: u32 = v717 << 8 as u64;
    let mut v719: u32 = v718.wrapping_add(1816281088u32);
    let mut v720: u32 = v719 ^ 1816281088u32;
    let mut v721: u32 = v720 << 1 as u64;
    let mut v722: u32 = v721 & 271856640u32;
    let mut v723: u32 = v720.wrapping_add(135928504u32);
    let mut v724: u32 = v723.wrapping_sub(v722);
    let mut v725: u32 = v711 ^ 50u32;
    let mut v726: u32 = v725 << 1 as u64;
    let mut v727: u32 = v726 & 12u32;
    let mut v728: u32 = v724 ^ 135928504u32;
    let mut v729: u64 = prefix_read_sized::<8>(ctx, v159);
    let mut v730: u64 = v729 << 1 as u64;
    let mut v731: u64 = v730 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v395, v731);
    let mut v733: u32 = v725.wrapping_add(86055686u32);
    let mut v734: u32 = v733.wrapping_sub(v727);
    let mut v735: u32 = v734 ^ 86055686u32;
    let mut v736: u32 = v728 | v735;
    let mut v737: u64 = v736 as u64;
    let mut v738: u64 = v682 << 32 as u64;
    let mut v739: u64 = (v738 as i64 >> 30 as u64)
        as u64;
    let mut v740: u64 = v739.wrapping_add(v18);
    let mut v741: u64 = prefix_read_sized::<4>(ctx, v740);
    let mut v742: u64 = v741 << 32 as u64;
    let mut v743: u64 = (v742 as i64 >> 32 as u64)
        as u64;
    let mut v744: u64 = p1
        .wrapping_add(3000367 as u64);
    let mut v745: u64 = v744.wrapping_add(v743);
    let mut v746: u32 = v212 << 1 as u64;
    let mut v747: u64 = v746 as u64;
    let mut v748: u32 = v212.wrapping_add(1000609338u32);
    let mut v749: u64 = v748 as u64;
    let mut v750: u64 = prefix_read_sized::<8>(ctx, v283);
    let mut v751: u32 = v750 as u32;
    let mut v752: u32 = v751 << 1 as u64;
    let mut v753: u32 = v752 ^ v751;
    let mut v754: u8 = ((v752 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v755: u8 = v752 as u8;
    let mut v756: u8 = (v755 as u64 >> 4 as u64)
        as u8;
    let mut v757: u8 = v756 ^ v755;
    let mut v758: u8 = (v757 as u64 >> 2 as u64)
        as u8;
    let mut v759: u8 = v758 ^ v757;
    let mut v760: u8 = (v759 as u64 >> 1 as u64)
        as u8;
    let mut v761: u8 = v760 ^ v759;
    let mut v762: u64 = v752 as u64;
    prefix_write_sized::<4>(ctx, v285, v762);
    let mut v764: u64 = prefix_read_sized::<8>(ctx, v345);
    let mut v765: u64 = v764 << 1 as u64;
    let mut v766: u64 = v765 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v133, v766);
    let mut v768: u64 = v9
        .wrapping_add(18446744073709546224 as u64);
    prefix_write_sized::<8>(ctx, v768, v413);
    let mut v770: u32 = v412 << 1 as u64;
    let mut v771: u64 = v770 as u64;
    prefix_write_sized::<4>(ctx, v312, v771);
    let mut v773: u32 = v492 << 1 as u64;
    let mut v774: u64 = v773 as u64;
    prefix_write_sized::<4>(ctx, v333, v774);
    let mut v776: u64 = v9
        .wrapping_add(18446744073709547080 as u64);
    prefix_write_sized::<8>(ctx, v776, v571);
    let mut v778: u32 = v570 << 1 as u64;
    let mut v779: u64 = v778 as u64;
    prefix_write_sized::<4>(ctx, v347, v779);
    let mut v781: u32 = v648 << 1 as u64;
    let mut v782: u64 = v781 as u64;
    prefix_write_sized::<4>(ctx, v380, v782);
    let mut v784: u32 = v736 << 1 as u64;
    let mut v785: u64 = v784 as u64;
    prefix_write_sized::<4>(ctx, v681, v785);
    let mut v787: u64 = p1
        .wrapping_add(3003168 as u64);
    let mut v788: u64 = v745.wrapping_sub(p1);
    *p0 = v785;
    *v1 = v731;
    *v3 = v684;
    *v4 = 1181406981 as u64;
    *v5 = v787;
    *v6 = v745;
    *v8 = v9;
    *v10 = v11;
    *v12 = v747;
    *v13 = v493;
    *v15 = v493;
    *v17 = v18;
    *v19 = v749;
    *v21 = v750;
    *v22 = v649;
    *v24 = v737;
    let mut v805: u64 = v750 >> 31 as u64;
    let mut v806: u64 = v805 & (1 as u64);
    let mut v807: u8 = v761 << 2 as u64;
    let mut v808: u8 = v807 & 4u8;
    let mut v809: u8 = v808 ^ 4u8;
    let mut v810: u64 = v809 as u64;
    let mut v811: u64 = (if v754 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v812: u32 = (v752 as u64 >> 24 as u64)
        as u32;
    let mut v813: u32 = v812 & 128u32;
    let mut v814: u64 = v813 as u64;
    let mut v815: u32 = (v753 as u64 >> 20 as u64)
        as u32;
    let mut v816: u32 = v815 & 2048u32;
    let mut v817: u64 = v816 as u64;
    let mut v818: u64 = v811 | v806;
    let mut v819: u64 = v818 | v814;
    let mut v820: u64 = v819 | v817;
    let mut v821: u64 = v820 | v810;
    *v26 = v821;
    *v27 = 2245 as u64;
    return v788;
}
pub(crate) unsafe fn temari_spc_key_setup_2dd320(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v3 as u32;
    let mut v27: u32 = v26.wrapping_mul(6419u32);
    let mut v28: u32 = v27.wrapping_add(1497049695u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_mul(125400505 as u64);
    let mut v31: u64 = v30 >> 40 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294958528u32);
    let mut v34: u32 = v28.wrapping_add(v33);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v27.wrapping_add(1473992647u32);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v37
        .wrapping_mul(125400505 as u64);
    let mut v39: u64 = v38 >> 40 as u64;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v40.wrapping_mul(4294958528u32);
    let mut v42: u32 = v36.wrapping_add(v41);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v35 << 2 as u64;
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    let mut v50: u64 = v43 << 2 as u64;
    let mut v51: u64 = v45.wrapping_add(v50);
    prefix_write_sized::<4>(ctx, v51, v49);
    let mut v53: u64 = v3 & (4294967295 as u64);
    let mut v54: u8 = ((v53 == (1181407236 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u64 = v3.wrapping_add(1 as u64);
    let mut v56: u64 = v55 & (4294967295 as u64);
    let mut v57: u64 = v1 & (4294967295 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v62: u64 = (if v54 as i32 != 0 {
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v1);
    let mut v64: u64 = v63 & (4294967295 as u64);
    let mut v65: u64 = v54 as u64;
    let mut v66: u64 = v1.wrapping_add(v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v17.wrapping_add(v68);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = v72.wrapping_add(v5);
    let mut v74: u8 = ((v73 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = v5 ^ v72;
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
    *v61 = v49;
    *v0 = v64;
    *v2 = v56;
    *v4 = v5;
    *v60 = v57;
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
    *v59 = v116;
    *v58 = 2245 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2dd396(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v3
        .wrapping_add(4294967292 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709549648 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34
        .wrapping_add(1574219284 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v36);
    let mut v38: u64 = v15 & (2001218676 as u64);
    let mut v39: u64 = v22.wrapping_sub(v38);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v11
        .wrapping_add(18446744073709541008 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v24
        .wrapping_add(245016247 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v11
        .wrapping_add(18446744073709547024 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v11
        .wrapping_add(18446744073709549448 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48
        .wrapping_add(1107516897 as u64);
    let mut v50: u64 = v49 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v50);
    let mut v52: u64 = v11
        .wrapping_add(18446744073709546224 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53
        .wrapping_add(498052416 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v52, v55);
    let mut v57: u64 = v17
        .wrapping_add(273303013 as u64);
    let mut v58: u64 = v57 & (4294967295 as u64);
    let mut v59: u64 = v11
        .wrapping_add(18446744073709540904 as u64);
    prefix_write_sized::<8>(ctx, v59, v58);
    let mut v61: u64 = v11
        .wrapping_add(18446744073709547080 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(1483280210 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v64);
    let mut v66: u64 = v26
        .wrapping_add(1812657631 as u64);
    let mut v67: u64 = v66 & (4294967295 as u64);
    let mut v68: u64 = v11
        .wrapping_add(18446744073709540912 as u64);
    prefix_write_sized::<8>(ctx, v68, v67);
    let mut v70: u64 = v28
        .wrapping_add(1125921963 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    let mut v72: u64 = v11
        .wrapping_add(18446744073709540960 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u64 = v11
        .wrapping_add(18446744073709551256 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v75 & (3148438568 as u64);
    prefix_write_sized::<4>(ctx, v74, v76);
    let mut v78: u64 = v11
        .wrapping_add(18446744073709551200 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 & (490032494 as u64);
    prefix_write_sized::<4>(ctx, v78, v80);
    let mut v82: u64 = v11
        .wrapping_add(18446744073709551224 as u64);
    let mut v83: u64 = prefix_read_sized::<4>(ctx, v82);
    let mut v84: u64 = v83 & (2215033794 as u64);
    prefix_write_sized::<4>(ctx, v82, v84);
    let mut v86: u64 = v11
        .wrapping_add(18446744073709551192 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 & (996104832 as u64);
    prefix_write_sized::<4>(ctx, v86, v88);
    let mut v90: u64 = v11
        .wrapping_add(18446744073709551072 as u64);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & (546606026 as u64);
    prefix_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v11
        .wrapping_add(18446744073709551272 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (2966560420 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v11
        .wrapping_add(18446744073709551248 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (3625315262 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v11
        .wrapping_add(18446744073709551352 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (2251843926 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v3 << 32 as u64;
    let mut v107: u64 = (v106 as i64 >> 30 as u64)
        as u64;
    let mut v108: u64 = v20.wrapping_add(v107);
    let mut v109: u64 = prefix_read_sized::<4>(ctx, v108);
    let mut v110: u64 = v109 << 32 as u64;
    let mut v111: u64 = (v110 as i64 >> 32 as u64)
        as u64;
    let mut v112: u64 = p1
        .wrapping_add(3003286 as u64);
    let mut v113: u64 = v111.wrapping_add(v112);
    let mut v114: u8 = ((v113 < v112) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v115: u64 = (18446744073706548329 as u64)
        .wrapping_sub(p1);
    let mut v116: u64 = v115 ^ v111;
    let mut v117: u64 = v113 ^ v112;
    let mut v118: u64 = v117 & v116;
    let mut v119: u8 = ((v113 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v120: u8 = v113 as u8;
    let mut v121: u8 = (v120 as u64 >> 4 as u64)
        as u8;
    let mut v122: u8 = v121 ^ v120;
    let mut v123: u8 = (v122 as u64 >> 2 as u64)
        as u8;
    let mut v124: u8 = v123 ^ v122;
    let mut v125: u8 = (v124 as u64 >> 1 as u64)
        as u8;
    let mut v126: u8 = v125 ^ v124;
    let mut v127: u64 = v11
        .wrapping_add(18446744073709551528 as u64);
    let mut v128: u64 = prefix_read_sized::<8>(ctx, v127);
    let mut v129: u64 = v11
        .wrapping_add(18446744073709551416 as u64);
    let mut v130: u64 = prefix_read_sized::<8>(ctx, v129);
    let mut v131: u64 = v11
        .wrapping_add(18446744073709551392 as u64);
    let mut v132: u64 = prefix_read_sized::<8>(ctx, v131);
    let mut v133: u64 = v113.wrapping_sub(p1);
    *p0 = v111;
    *v0 = v1;
    *v2 = v113;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v130;
    *v16 = v58;
    *v18 = v32;
    *v19 = 2859588109 as u64;
    *v21 = v132;
    *v23 = v128;
    *v25 = 1287739540 as u64;
    *v27 = v71;
    let mut v150: u8 = v126 << 2 as u64;
    let mut v151: u8 = v150 & 4u8;
    let mut v152: u8 = v114;
    let mut v153: u8 = v151 | v152;
    let mut v154: u8 = v153 ^ 4u8;
    let mut v155: u64 = v154 as u64;
    let mut v156: u64 = (if v119 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v157: u64 = v113 >> 56 as u64;
    let mut v158: u64 = v157 & (128 as u64);
    let mut v159: u64 = v118 >> 52 as u64;
    let mut v160: u64 = v159 & (2048 as u64);
    let mut v161: u64 = v158 | v156;
    let mut v162: u64 = v161 | v160;
    let mut v163: u64 = v162 | v155;
    *v29 = v163;
    *v30 = 2245 as u64;
    return v133;
}
pub(crate) unsafe fn temari_spc_key_setup_2dd4c0(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(5621u32);
    let mut v18: u32 = v17.wrapping_add(2957100576u32);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v9.wrapping_mul(v19);
    let mut v21: u64 = v20 >> 44 as u64;
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22.wrapping_mul(4294961144u32);
    let mut v24: u32 = v23.wrapping_add(v18);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27.wrapping_add(v25);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v29 & (255 as u64);
    let mut v31: u64 = v30 ^ (2060982155 as u64);
    let mut v32: u64 = v29 << 1 as u64;
    let mut v33: u64 = v32 & (370 as u64);
    let mut v34: u64 = v33 ^ (96 as u64);
    let mut v35: u64 = v34.wrapping_add(v31);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(6419u32);
    let mut v38: u32 = v37.wrapping_add(3398929895u32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v39
        .wrapping_mul(125400505 as u64);
    let mut v41: u64 = v40 >> 40 as u64;
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42.wrapping_mul(4294958528u32);
    let mut v44: u32 = v43.wrapping_add(v38);
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v45 << 2 as u64;
    let mut v49: u64 = v48.wrapping_add(v47);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51 & 255u32;
    let mut v53: u32 = (v51 as u64 >> 8 as u64)
        as u32;
    let mut v54: u32 = v53 & 255u32;
    let mut v55: u32 = v52 ^ 52u32;
    let mut v56: u32 = v55 << 1 as u64;
    let mut v57: u32 = v56 & 264u32;
    let mut v58: u32 = v55.wrapping_add(8542340u32);
    let mut v59: u32 = v58.wrapping_sub(v57);
    let mut v60: u32 = (v51 as u64 >> 16 as u64)
        as u32;
    let mut v61: u32 = v60 & 255u32;
    let mut v62: u32 = v61 ^ 146u32;
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v59 ^ 5405828u32;
    let mut v65: u32 = v63 & 316u32;
    let mut v66: u32 = v62.wrapping_add(564538270u32);
    let mut v67: u32 = v66.wrapping_sub(v65);
    let mut v68: u32 = v64 << 1 as u64;
    let mut v69: u32 = v68 & 8411698u32;
    let mut v70: u32 = v67 ^ 48498931u32;
    let mut v71: u32 = v64.wrapping_add(827075865u32);
    let mut v72: u32 = v71.wrapping_sub(v69);
    let mut v73: u32 = v70 << 1 as u64;
    let mut v74: u32 = v73 & 1074005510u32;
    let mut v75: u32 = v70.wrapping_add(1018348291u32);
    let mut v76: u32 = v75.wrapping_sub(v74);
    let mut v77: u32 = v76 ^ 535879699u32;
    let mut v78: u32 = v72 ^ 832309529u32;
    let mut v79: u32 = v78.wrapping_mul(5621u32);
    let mut v80: u32 = v79 ^ 4294967247u32;
    let mut v81: u32 = v78.wrapping_mul(11242u32);
    let mut v82: u32 = v81 & 4294967198u32;
    let mut v83: u32 = v80.wrapping_add(32028507u32);
    let mut v84: u32 = v83.wrapping_add(v82);
    let mut v85: u32 = v54 ^ 147u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 108u32;
    let mut v88: u32 = v85.wrapping_add(329507126u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v89 ^ 2276819322u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 137121584u32;
    let mut v93: u32 = v90.wrapping_add(1740613528u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v77.wrapping_mul(5621u32);
    let mut v96: u32 = v95 ^ 1727986647u32;
    let mut v97: u32 = v77.wrapping_mul(11242u32);
    let mut v98: u32 = v97 & 1308489646u32;
    let mut v99: u32 = v98.wrapping_add(2599009107u32);
    let mut v100: u32 = v99.wrapping_add(v96);
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = v9.wrapping_mul(v101);
    let mut v103: u64 = v102 >> 44 as u64;
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104.wrapping_mul(4294961144u32);
    let mut v106: u32 = v105.wrapping_add(v100);
    let mut v107: u64 = v106 as u64;
    let mut v108: u32 = (v51 as u64 >> 24 as u64)
        as u32;
    let mut v109: u32 = v108 ^ 77u32;
    let mut v110: u32 = v109.wrapping_mul(5621u32);
    let mut v111: u32 = v110 ^ 2013101055u32;
    let mut v112: u32 = v109.wrapping_mul(11242u32);
    let mut v113: u32 = v112 & 3864574u32;
    let mut v114: u32 = v111.wrapping_add(2313894699u32);
    let mut v115: u32 = v114.wrapping_add(v113);
    let mut v116: u64 = v115 as u64;
    let mut v117: u64 = v9.wrapping_mul(v116);
    let mut v118: u64 = v117 >> 44 as u64;
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119.wrapping_mul(4294961144u32);
    let mut v121: u32 = v120.wrapping_add(v115);
    let mut v122: u64 = v121 as u64;
    let mut v123: u64 = v84 as u64;
    let mut v124: u64 = v9.wrapping_mul(v123);
    let mut v125: u64 = v124 >> 44 as u64;
    let mut v126: u32 = v125 as u32;
    let mut v127: u32 = v126.wrapping_mul(4294961144u32);
    let mut v128: u64 = v27.wrapping_add(v107);
    let mut v129: u64 = prefix_read_sized::<1>(ctx, v128);
    let mut v130: u32 = v129 as u32;
    let mut v131: u32 = v130 & 255u32;
    let mut v132: u64 = v27.wrapping_add(v122);
    let mut v133: u64 = prefix_read_sized::<1>(ctx, v132);
    let mut v134: u32 = v133 as u32;
    let mut v135: u32 = v134 & 255u32;
    let mut v136: u32 = v135 ^ 50u32;
    let mut v137: u32 = v127.wrapping_add(v84);
    let mut v138: u64 = v137 as u64;
    let mut v139: u32 = v136 << 1 as u64;
    let mut v140: u32 = v139 & 54u32;
    let mut v141: u32 = v136.wrapping_sub(v140);
    let mut v142: u32 = v131 ^ 50u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 58u32;
    let mut v145: u32 = v142.wrapping_sub(v144);
    let mut v146: u32 = v145.wrapping_add(1705061149u32);
    let mut v147: u32 = v141 << 8 as u64;
    let mut v148: u32 = v147.wrapping_add(1288903424u32);
    let mut v149: u32 = v148 ^ 1288903424u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 174252032u32;
    let mut v152: u32 = v149.wrapping_add(87126255u32);
    let mut v153: u32 = v152.wrapping_sub(v151);
    let mut v154: u32 = v146 & 16u32;
    let mut v155: u32 = v153 ^ 87126255u32;
    let mut v156: u32 = v154 ^ 1780036287u32;
    let mut v157: u32 = v155.wrapping_add(v156);
    let mut v158: u32 = v155 << 1 as u64;
    let mut v159: u32 = v158 & 1412588894u32;
    let mut v160: u32 = v146 & 239u32;
    let mut v161: u32 = v160 ^ 42u32;
    let mut v162: u32 = v157.wrapping_sub(v159);
    let mut v163: u32 = v161 << 1 as u64;
    let mut v164: u32 = v163 & 284u32;
    let mut v165: u32 = v161.wrapping_add(3698624926u32);
    let mut v166: u32 = v165.wrapping_sub(v164);
    let mut v167: u32 = v166 ^ 1428128184u32;
    let mut v168: u32 = v167 << 1 as u64;
    let mut v169: u32 = v168 & 12982752u32;
    let mut v170: u32 = v167.wrapping_add(3001531632u32);
    let mut v171: u32 = v170.wrapping_sub(v169);
    let mut v172: u32 = v94 ^ 4087990168u32;
    let mut v173: u32 = v162 ^ 1780036271u32;
    let mut v174: u32 = v171 ^ 999077105u32;
    let mut v175: u32 = v173 | v174;
    let mut v176: u32 = v172.wrapping_mul(5621u32);
    let mut v177: u32 = v172.wrapping_mul(11242u32);
    let mut v178: u32 = v176 ^ 469368663u32;
    let mut v179: u32 = v177 & 938737326u32;
    let mut v180: u32 = v179.wrapping_add(3857627091u32);
    let mut v181: u32 = v180.wrapping_add(v178);
    let mut v182: u64 = v181 as u64;
    let mut v183: u64 = v9.wrapping_mul(v182);
    let mut v184: u64 = v183 >> 44 as u64;
    let mut v185: u32 = v184 as u32;
    let mut v186: u32 = v185.wrapping_mul(4294961144u32);
    let mut v187: u32 = v186.wrapping_add(v181);
    let mut v188: u64 = v187 as u64;
    let mut v189: u32 = v175 << 1 as u64;
    let mut v190: u32 = v189 & 1534u32;
    let mut v191: u64 = v27.wrapping_add(v188);
    let mut v192: u64 = prefix_read_sized::<1>(ctx, v191);
    let mut v193: u32 = v192 as u32;
    let mut v194: u32 = v193 & 255u32;
    let mut v195: u64 = v27.wrapping_add(v138);
    let mut v196: u64 = prefix_read_sized::<1>(ctx, v195);
    let mut v197: u32 = v196 as u32;
    let mut v198: u32 = v197 & 255u32;
    let mut v199: u32 = v194 ^ 50u32;
    let mut v200: u32 = v175.wrapping_sub(v190);
    let mut v201: u32 = v199 << 1 as u64;
    let mut v202: u32 = v201 & 330u32;
    let mut v203: u32 = v199.wrapping_sub(v202);
    let mut v204: u32 = v200 << 16 as u64;
    let mut v205: u32 = v203 << 8 as u64;
    let mut v206: u32 = v204.wrapping_add(2197749760u32);
    let mut v207: u32 = v206 ^ 2197749760u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 1635778560u32;
    let mut v210: u32 = v205.wrapping_add(3396117760u32);
    let mut v211: u32 = v207.wrapping_add(817917850u32);
    let mut v212: u32 = v211.wrapping_sub(v209);
    let mut v213: u32 = v210 ^ 3396117760u32;
    let mut v214: u32 = v213 << 1 as u64;
    let mut v215: u32 = v214 & 1390745600u32;
    let mut v216: u64 = v5
        .wrapping_add(4567 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u32 = v213.wrapping_add(1769114770u32);
    let mut v219: u32 = v218.wrapping_sub(v215);
    let mut v220: u32 = v16.wrapping_mul(6419u32);
    let mut v221: u32 = v212 ^ 817917850u32;
    let mut v222: u32 = v219 ^ 1769114770u32;
    let mut v223: u32 = v221 | v222;
    let mut v224: u32 = v223 << 1 as u64;
    let mut v225: u32 = v224 & 1605048848u32;
    let mut v226: u32 = v223.wrapping_add(802524424u32);
    let mut v227: u32 = v226.wrapping_sub(v225);
    let mut v228: u32 = v198 ^ 50u32;
    let mut v229: u32 = v228 << 1 as u64;
    let mut v230: u32 = v229 & 184u32;
    let mut v231: u32 = v228.wrapping_add(1049464412u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u64 = v13
        .wrapping_add(4491 as u64);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u32 = v227 ^ 802524424u32;
    let mut v236: u32 = v232 ^ 1049464412u32;
    let mut v237: u32 = v235 | v236;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 2615131752u32;
    let mut v240: u32 = v220.wrapping_add(1848153538u32);
    let mut v241: u32 = v237.wrapping_add(1307565876u32);
    let mut v242: u32 = v241.wrapping_sub(v239);
    let mut v243: u64 = v242 as u64;
    let mut v244: u64 = v240 as u64;
    let mut v245: u64 = v244
        .wrapping_mul(125400505 as u64);
    let mut v246: u64 = v245 >> 40 as u64;
    let mut v247: u32 = v246 as u32;
    let mut v248: u32 = v247.wrapping_mul(4294958528u32);
    let mut v249: u64 = v11
        .wrapping_add(137 as u64);
    let mut v250: u64 = prefix_read_sized::<1>(ctx, v249);
    let mut v251: u32 = v248.wrapping_add(v240);
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v254: u64 = prefix_read_sized::<8>(ctx, v253);
    let mut v255: u64 = v254
        .wrapping_add(4347 as u64);
    let mut v256: u64 = prefix_read_sized::<1>(ctx, v255);
    let mut v257: u64 = v252 << 2 as u64;
    let mut v258: u64 = v257.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v258, v243);
    let mut v260: u64 = v15 & (4294967295 as u64);
    let mut v261: u8 = ((v260 == (1287739795 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v262: u64 = v15.wrapping_add(1 as u64);
    let mut v263: u32 = v7 as u32;
    let mut v264: u64 = v262 & (4294967295 as u64);
    let mut v265: u64 = v256 & (255 as u64);
    let mut v266: u64 = v250 & (255 as u64);
    let mut v267: u64 = v234 & (255 as u64);
    let mut v268: u64 = v217 & (255 as u64);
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v273: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v274: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v275: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v276: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v277: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v278: u32 = v261 as u32;
    let mut v279: u32 = v263.wrapping_sub(v278);
    let mut v280: u64 = v279 as u64;
    let mut v281: u32 = v278.wrapping_add(v263);
    let mut v282: u64 = v281 as i32 as u64;
    let mut v283: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v284: u64 = v282 << 2 as u64;
    let mut v285: u64 = v283.wrapping_add(v284);
    let mut v286: u64 = prefix_read_sized::<4>(ctx, v285);
    let mut v287: u64 = v286 << 32 as u64;
    let mut v288: u64 = (v287 as i64 >> 32 as u64)
        as u64;
    let mut v289: u64 = p1
        .wrapping_add(3003584 as u64);
    let mut v290: u64 = v288.wrapping_add(v289);
    let mut v291: u8 = ((v290 < v288) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v292: u64 = (18446744073706548031 as u64)
        .wrapping_sub(p1);
    let mut v293: u64 = v292 ^ v288;
    let mut v294: u64 = v290 ^ v288;
    let mut v295: u64 = v294 & v293;
    let mut v296: u8 = ((v290 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v297: u8 = v290 as u8;
    let mut v298: u8 = (v297 as u64 >> 4 as u64)
        as u8;
    let mut v299: u8 = v298 ^ v297;
    let mut v300: u8 = (v299 as u64 >> 2 as u64)
        as u8;
    let mut v301: u8 = v300 ^ v299;
    let mut v302: u8 = (v301 as u64 >> 1 as u64)
        as u8;
    let mut v303: u8 = v302 ^ v301;
    *p0 = v268;
    *v277 = v267;
    *v276 = v264;
    *v275 = v266;
    *v274 = v290;
    *v273 = v289;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v272 = v265;
    *v6 = v280;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v264;
    *v271 = v47;
    let mut v320: u8 = v303 << 2 as u64;
    let mut v321: u8 = v320 & 4u8;
    let mut v322: u8 = v291;
    let mut v323: u8 = v321 | v322;
    let mut v324: u8 = v323 ^ 4u8;
    let mut v325: u64 = v324 as u64;
    let mut v326: u64 = (if v296 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v327: u64 = v290 >> 56 as u64;
    let mut v328: u64 = v327 & (128 as u64);
    let mut v329: u64 = v295 >> 52 as u64;
    let mut v330: u64 = v329 & (2048 as u64);
    let mut v331: u64 = v328 | v326;
    let mut v332: u64 = v331 | v330;
    let mut v333: u64 = v332 | v325;
    *v270 = v333;
    *v269 = 2245 as u64;
    let mut v336: u64 = v290.wrapping_sub(p1);
    return v336;
}
pub(crate) unsafe fn temari_spc_key_setup_2dd87f(ctx: *mut super::prefix_context, 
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v9
        .wrapping_add(18446744073709549648 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v26.wrapping_sub(v28);
    let mut v30: u64 = v29 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v25, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709547024 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u64 = v33.wrapping_sub(v35);
    let mut v37: u64 = v36 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v32, v37);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709549448 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v40.wrapping_sub(v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v39, v44);
    let mut v46: u64 = v16
        .wrapping_add(4294967294 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709546224 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709540904 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v56.wrapping_sub(v58);
    let mut v60: u64 = v59 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v55, v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709547080 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v63.wrapping_sub(v65);
    let mut v67: u64 = v66 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v62, v67);
    let mut v69: u64 = v9
        .wrapping_add(18446744073709540912 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v70.wrapping_sub(v72);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v69, v74);
    let mut v76: u64 = v9
        .wrapping_add(18446744073709540960 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v77.wrapping_sub(v79);
    let mut v81: u64 = v80 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v81);
    let mut v83: u8 = v0 as u8;
    let mut v84: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v83 as u64
    } else {
        (v83 as u64)
            << (6 as u64 & 7 as u64)
            | v83 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v85: u8 = v84 ^ 140u8;
    let mut v86: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v85 as u64
    } else {
        (v85 as u64)
            << (2 as u64 & 7 as u64)
            | v85 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v87: u32 = v86 as u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 344u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u32 = v90 << 16 as u64;
    let mut v92: u8 = v5 as u8;
    let mut v93: u8 = (if 2 as u64
        & 7 as u64 == 0 as u64
    {
        v92 as u64
    } else {
        (v92 as u64)
            << (2 as u64 & 7 as u64)
            | v92 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        2 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v94: u8 = v93 ^ 200u8;
    let mut v95: u32 = v2 as u32;
    let mut v96: u32 = v95 ^ 50u32;
    let mut v97: u32 = v96 << 1 as u64;
    let mut v98: u32 = v97 & 216u32;
    let mut v99: u32 = v96.wrapping_sub(v98);
    let mut v100: u32 = v99 << 8 as u64;
    let mut v101: u32 = v91.wrapping_add(4172021760u32);
    let mut v102: u32 = v101 ^ 4172021760u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 1267597312u32;
    let mut v105: u32 = v102.wrapping_add(633861555u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u32 = v100.wrapping_add(2861132800u32);
    let mut v108: u32 = v107 ^ 2861132800u32;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 3960467456u32;
    let mut v111: u32 = v108.wrapping_add(1980233767u32);
    let mut v112: u32 = v111.wrapping_sub(v110);
    let mut v113: u32 = v106 ^ 633861555u32;
    let mut v114: u32 = v112 ^ 1980233767u32;
    let mut v115: u32 = v113 | v114;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 3265235050u32;
    let mut v118: u32 = v115.wrapping_add(1632617525u32);
    let mut v119: u32 = v118.wrapping_sub(v117);
    let mut v120: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v94 as u64
    } else {
        (v94 as u64)
            << (6 as u64 & 7 as u64)
            | v94 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121 << 1 as u64;
    let mut v123: u32 = v122 & 228u32;
    let mut v124: u32 = v121.wrapping_add(2058682226u32);
    let mut v125: u32 = v124.wrapping_sub(v123);
    let mut v126: u32 = v119 ^ 1632617525u32;
    let mut v127: u32 = v125 ^ 2058682226u32;
    let mut v128: u32 = v126 | v127;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 11315690u32;
    let mut v131: u32 = v128.wrapping_sub(v130);
    let mut v132: u32 = v131 << 8 as u64;
    let mut v133: u32 = v132.wrapping_add(1448408320u32);
    let mut v134: u32 = v133 ^ 1448408320u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 4124926464u32;
    let mut v137: u32 = v134.wrapping_add(2062463466u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u32 = v14 as u32;
    let mut v140: u32 = v139 ^ 50u32;
    let mut v141: u32 = v140 << 1 as u64;
    let mut v142: u32 = v141 & 132u32;
    let mut v143: u32 = v140.wrapping_add(939705154u32);
    let mut v144: u32 = v143.wrapping_sub(v142);
    let mut v145: u32 = v138 ^ 2062463466u32;
    let mut v146: u32 = v144 ^ 939705154u32;
    let mut v147: u32 = v145 | v146;
    let mut v148: u64 = v147 as u64;
    let mut v149: u32 = v147 << 1 as u64;
    let mut v150: u64 = v149 as u64;
    let mut v151: u64 = v9
        .wrapping_add(18446744073709550624 as u64);
    let mut v152: u64 = prefix_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v152
        .wrapping_add(6031 as u64);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u64 = v154 & (255 as u64);
    let mut v156: u64 = v155 ^ (50 as u64);
    let mut v157: u64 = v156 << 1 as u64;
    let mut v158: u64 = v157 & (328 as u64);
    let mut v159: u64 = v156.wrapping_sub(v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160.wrapping_add(1734611108u32);
    let mut v162: u64 = v20
        .wrapping_add(266 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164 & 255u32;
    let mut v166: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v167: u64 = prefix_read_sized::<8>(ctx, v166);
    let mut v168: u64 = v167
        .wrapping_add(5189 as u64);
    let mut v169: u64 = prefix_read_sized::<1>(ctx, v168);
    let mut v170: u32 = v169 as u32;
    let mut v171: u32 = v170 & 255u32;
    let mut v172: u32 = v171 ^ 50u32;
    let mut v173: u32 = v171 << 1 as u64;
    let mut v174: u32 = v173 & 386u32;
    let mut v175: u32 = v172.wrapping_sub(v174);
    let mut v176: u32 = v175 << 8 as u64;
    let mut v177: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v178: u64 = prefix_read_sized::<8>(ctx, v177);
    let mut v179: u64 = v178
        .wrapping_add(5682 as u64);
    let mut v180: u64 = prefix_read_sized::<1>(ctx, v179);
    let mut v181: u32 = v180 as u32;
    let mut v182: u32 = v181 & 255u32;
    let mut v183: u32 = v165 ^ 50u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 164u32;
    let mut v186: u32 = v183.wrapping_sub(v185);
    let mut v187: u32 = v186 << 16 as u64;
    let mut v188: u32 = v187.wrapping_add(2891055104u32);
    let mut v189: u32 = v188 ^ 2891055104u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 1039138816u32;
    let mut v192: u32 = v189.wrapping_add(1593367245u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v176.wrapping_add(982696192u32);
    let mut v195: u32 = v194 ^ 982696192u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 448748544u32;
    let mut v198: u32 = v195.wrapping_add(224374483u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v193 ^ 1593367245u32;
    let mut v201: u32 = v199 ^ 224374483u32;
    let mut v202: u32 = v201 | v200;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 1526925930u32;
    let mut v205: u32 = v202.wrapping_add(1837204789u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v182 ^ 50u32;
    let mut v208: u32 = v207 << 1 as u64;
    let mut v209: u32 = v208 & 298u32;
    let mut v210: u32 = v207.wrapping_add(1903774357u32);
    let mut v211: u32 = v210.wrapping_sub(v209);
    let mut v212: u32 = v206 ^ 1837204789u32;
    let mut v213: u32 = v211 ^ 1903774357u32;
    let mut v214: u32 = v212 | v213;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 656020u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u32 = v217 << 8 as u64;
    let mut v219: u32 = v218.wrapping_add(2231454208u32);
    let mut v220: u32 = v219 ^ 2231454208u32;
    let mut v221: u32 = v220 << 1 as u64;
    let mut v222: u32 = v221 & 3856232960u32;
    let mut v223: u32 = v220.wrapping_add(1928116682u32);
    let mut v224: u32 = v223.wrapping_sub(v222);
    let mut v225: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v226: u64 = prefix_read_sized::<8>(ctx, v225);
    let mut v227: u64 = v226
        .wrapping_add(2921 as u64);
    let mut v228: u64 = prefix_read_sized::<1>(ctx, v227);
    let mut v229: u32 = v228 as u32;
    let mut v230: u32 = v229 & 255u32;
    let mut v231: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v232: u64 = prefix_read_sized::<8>(ctx, v231);
    let mut v233: u64 = v232
        .wrapping_add(4825 as u64);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u64 = v234 & (255 as u64);
    let mut v236: u64 = v9
        .wrapping_add(18446744073709551536 as u64);
    let mut v237: u64 = prefix_read_sized::<8>(ctx, v236);
    let mut v238: u64 = v237
        .wrapping_add(3634 as u64);
    let mut v239: u64 = prefix_read_sized::<1>(ctx, v238);
    let mut v240: u32 = v239 as u32;
    let mut v241: u32 = v240 & 255u32;
    let mut v242: u32 = v241 ^ 50u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 188u32;
    let mut v245: u32 = v242.wrapping_sub(v244);
    let mut v246: u32 = v245 << 16 as u64;
    let mut v247: u32 = v230 ^ 50u32;
    let mut v248: u32 = v247 << 1 as u64;
    let mut v249: u32 = v248 & 326u32;
    let mut v250: u32 = v247.wrapping_sub(v249);
    let mut v251: u32 = v250 << 8 as u64;
    let mut v252: u32 = v246.wrapping_add(593362944u32);
    let mut v253: u32 = v252 ^ 593362944u32;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 902955008u32;
    let mut v256: u32 = v253.wrapping_add(451531350u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u32 = v251.wrapping_add(2869142272u32);
    let mut v259: u32 = v258 ^ 2869142272u32;
    let mut v260: u32 = v259 << 1 as u64;
    let mut v261: u32 = v260 & 1803080704u32;
    let mut v262: u32 = v259.wrapping_add(901540432u32);
    let mut v263: u32 = v262.wrapping_sub(v261);
    let mut v264: u64 = v232
        .wrapping_add(5485 as u64);
    let mut v265: u64 = prefix_read_sized::<1>(ctx, v264);
    let mut v266: u32 = v265 as u32;
    let mut v267: u32 = v266 & 255u32;
    let mut v268: u32 = v257 ^ 451531350u32;
    let mut v269: u32 = v263 ^ 901540432u32;
    let mut v270: u32 = v268 | v269;
    let mut v271: u64 = v270 as u64;
    let mut v272: u32 = v270 << 1 as u64;
    let mut v273: u32 = v272 & 2055085500u32;
    let mut v274: u32 = v270.wrapping_add(2101284574u32);
    let mut v275: u32 = v274.wrapping_sub(v273);
    let mut v276: u32 = v224 ^ 1928116682u32;
    let mut v277: u32 = v161 ^ 1734611108u32;
    let mut v278: u32 = v276 | v277;
    let mut v279: u64 = v278 as u64;
    let mut v280: u32 = v278 << 1 as u64;
    let mut v281: u64 = v280 as u64;
    let mut v282: u32 = v267 ^ 50u32;
    let mut v283: u32 = v266 << 1 as u64;
    let mut v284: u32 = v283 & 138u32;
    let mut v285: u32 = v282.wrapping_sub(v284);
    let mut v286: u32 = v285.wrapping_add(1796488005u32);
    let mut v287: u32 = v275 ^ 2101284574u32;
    let mut v288: u64 = v287 as u64;
    let mut v289: u32 = v286 ^ 1796488005u32;
    let mut v290: u32 = v287 | v289;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 983924u32;
    let mut v293: u32 = v290.wrapping_sub(v292);
    let mut v294: u32 = v293 << 8 as u64;
    let mut v295: u32 = v294.wrapping_add(2273425920u32);
    let mut v296: u32 = v295 ^ 2273425920u32;
    let mut v297: u32 = v296 << 1 as u64;
    let mut v298: u32 = v297 & 2657645568u32;
    let mut v299: u32 = v296.wrapping_add(1328822810u32);
    let mut v300: u32 = v299.wrapping_sub(v298);
    let mut v301: u64 = v235 ^ (50 as u64);
    let mut v302: u64 = v301 << 1 as u64;
    let mut v303: u64 = v302 & (448 as u64);
    let mut v304: u64 = v301.wrapping_sub(v303);
    let mut v305: u32 = v304 as u32;
    let mut v306: u32 = v305.wrapping_add(1543190240u32);
    let mut v307: u32 = v300 ^ 1328822810u32;
    let mut v308: u32 = v306 ^ 1543190240u32;
    let mut v309: u32 = v307 | v308;
    let mut v310: u64 = v309 as u64;
    let mut v311: u32 = v309 << 1 as u64;
    let mut v312: u64 = v311 as u64;
    let mut v313: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    prefix_write_sized::<4>(ctx, v313, v312);
    let mut v315: u64 = v16 << 32 as u64;
    let mut v316: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v317: u64 = (v315 as i64 >> 30 as u64)
        as u64;
    let mut v318: u64 = v317.wrapping_add(v316);
    let mut v319: u64 = prefix_read_sized::<4>(ctx, v318);
    let mut v320: u64 = v319 << 32 as u64;
    let mut v321: u64 = (v320 as i64 >> 32 as u64)
        as u64;
    let mut v322: u64 = p1
        .wrapping_add(3004543 as u64);
    let mut v323: u64 = v321.wrapping_add(v322);
    let mut v324: u8 = ((v323 < v322) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v325: u64 = (18446744073706547072 as u64)
        .wrapping_sub(p1);
    let mut v326: u64 = v325 ^ v321;
    let mut v327: u64 = v323 ^ v322;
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
    let mut v337: u64 = p1
        .wrapping_add(3005632 as u64);
    let mut v338: u64 = v323.wrapping_sub(p1);
    *p0 = 1736872645 as u64;
    *v1 = v271;
    *v3 = v316;
    *v4 = v232;
    *v6 = v323;
    *v7 = v288;
    *v8 = v9;
    *v10 = v11;
    *v12 = v337;
    *v13 = v310;
    *v15 = v16;
    *v17 = v47;
    *v18 = v150;
    *v19 = v281;
    *v21 = v279;
    *v22 = v148;
    let mut v355: u8 = v336 << 2 as u64;
    let mut v356: u8 = v355 & 4u8;
    let mut v357: u8 = v324;
    let mut v358: u8 = v356 | v357;
    let mut v359: u8 = v358 ^ 4u8;
    let mut v360: u64 = v359 as u64;
    let mut v361: u64 = (if v329 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v362: u64 = v323 >> 56 as u64;
    let mut v363: u64 = v362 & (128 as u64);
    let mut v364: u64 = v328 >> 52 as u64;
    let mut v365: u64 = v364 & (2048 as u64);
    let mut v366: u64 = v363 | v361;
    let mut v367: u64 = v366 | v365;
    let mut v368: u64 = v367 | v360;
    *v23 = v368;
    *v24 = 2245 as u64;
    return v338;
}
pub(crate) unsafe fn temari_spc_key_setup_2ddcc0(ctx: *mut super::prefix_context, 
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
    let mut v23: u32 = v22.wrapping_add(785808159u32);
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
    let mut v37: u32 = v22.wrapping_add(799031299u32);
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
    let mut v49: u8 = ((v48 == (1736872900 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u64 = v0.wrapping_add(1 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v12 & (4294967295 as u64);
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
    let mut v60: u64 = v49 as u64;
    let mut v61: u64 = (if v49 as i32 != 0 {
        14 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v12.wrapping_add(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v12.wrapping_add(v60);
    let mut v65: u64 = v64 << 32 as u64;
    let mut v66: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v67: u64 = (v65 as i64 >> 30 as u64)
        as u64;
    let mut v68: u64 = v67.wrapping_add(v66);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = v71.wrapping_add(v6);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = v6 ^ v71;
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
    *p0 = v51;
    *v59 = v32;
    *v58 = v66;
    *v57 = v72;
    *v56 = v52;
    *v55 = v36;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v63;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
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
    *v54 = v115;
    *v53 = 2245 as u64;
    let mut v118: u64 = v72.wrapping_sub(p1);
    return v118;
}
pub(crate) unsafe fn temari_spc_key_setup_2ddd4d(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = v26
        .wrapping_add(1638226384 as u64);
    let mut v30: u64 = v29 & (4294967295 as u64);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709541160 as u64);
    prefix_write_sized::<8>(ctx, v31, v30);
    let mut v33: u64 = v24
        .wrapping_add(1088033870 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709550600 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v15
        .wrapping_add(1467340671 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = v9
        .wrapping_add(18446744073709541000 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = v20 & (3276452768 as u64);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<4>(ctx, v42, v41);
    let mut v44: u64 = v22 & (2176067740 as u64);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<4>(ctx, v45, v44);
    let mut v47: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 & (2934681342 as u64);
    prefix_write_sized::<4>(ctx, v47, v49);
    let mut v51: u64 = v18 << 32 as u64;
    let mut v52: u64 = v18
        .wrapping_add(4294967290 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v55: u64 = (v51 as i64 >> 30 as u64)
        as u64;
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = p1
        .wrapping_add(3005773 as u64);
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u8 = ((v61 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = (18446744073706545842 as u64)
        .wrapping_sub(p1);
    let mut v64: u64 = v63 ^ v59;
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
    let mut v75: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v78: u64 = prefix_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v61.wrapping_sub(p1);
    *p0 = v59;
    *v0 = v1;
    *v2 = v54;
    *v3 = v61;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v38;
    *v16 = 545554477 as u64;
    *v17 = v53;
    *v19 = v78;
    *v21 = v44;
    *v23 = v34;
    *v25 = v76;
    let mut v96: u8 = v74 << 2 as u64;
    let mut v97: u8 = v96 & 4u8;
    let mut v98: u8 = v62;
    let mut v99: u8 = v97 | v98;
    let mut v100: u8 = v99 ^ 4u8;
    let mut v101: u64 = v100 as u64;
    let mut v102: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v103: u64 = v61 >> 56 as u64;
    let mut v104: u64 = v103 & (128 as u64);
    let mut v105: u64 = v66 >> 52 as u64;
    let mut v106: u64 = v105 & (2048 as u64);
    let mut v107: u64 = v104 | v102;
    let mut v108: u64 = v107 | v106;
    let mut v109: u64 = v108 | v101;
    *v27 = v109;
    *v28 = 2245 as u64;
    return v79;
}
pub(crate) unsafe fn temari_spc_key_setup_2dddd0(ctx: *mut super::prefix_context, 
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
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u32 = v5 as u32;
    let mut v13: u32 = v12.wrapping_mul(5621u32);
    let mut v14: u32 = v13.wrapping_add(71127987u32);
    let mut v15: u64 = v14 as u64;
    let mut v16: u64 = v15
        .wrapping_mul(2859588109 as u64);
    let mut v17: u64 = v16 >> 44 as u64;
    let mut v18: u32 = v17 as u32;
    let mut v19: u32 = v18.wrapping_mul(4294961144u32);
    let mut v20: u32 = v19.wrapping_add(v14);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v23: u64 = prefix_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v23.wrapping_add(v21);
    let mut v25: u64 = prefix_read_sized::<1>(ctx, v24);
    let mut v26: u64 = v25 & (255 as u64);
    let mut v27: u64 = v26 ^ (1570175453 as u64);
    let mut v28: u64 = v25 << 1 as u64;
    let mut v29: u64 = v28 & (478 as u64);
    let mut v30: u64 = v29 ^ (68 as u64);
    let mut v31: u64 = v30.wrapping_add(v27);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(6419u32);
    let mut v34: u32 = v33.wrapping_add(1346697577u32);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v35
        .wrapping_mul(125400505 as u64);
    let mut v37: u64 = v36 >> 40 as u64;
    let mut v38: u32 = v37 as u32;
    let mut v39: u32 = v38.wrapping_mul(4294958528u32);
    let mut v40: u32 = v39.wrapping_add(v34);
    let mut v41: u64 = v40 as u64;
    let mut v42: u64 = v9
        .wrapping_add(5022 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    let mut v45: u64 = v43 & (255 as u64);
    prefix_write_sized::<1>(ctx, v44, v45);
    let mut v47: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v49, v48);
    let mut v51: u64 = v41 << 2 as u64;
    let mut v52: u64 = v51.wrapping_add(v48);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v11
        .wrapping_add(3414 as u64);
    let mut v55: u64 = prefix_read_sized::<1>(ctx, v54);
    let mut v56: u64 = v55 & (255 as u64);
    let mut v57: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v57, v56);
    let mut v59: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v60: u64 = prefix_read_sized::<8>(ctx, v59);
    let mut v61: u64 = v60
        .wrapping_add(2094 as u64);
    let mut v62: u64 = prefix_read_sized::<1>(ctx, v61);
    let mut v63: u64 = v62 & (255 as u64);
    let mut v64: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u64 = v9
        .wrapping_add(1821 as u64);
    let mut v67: u64 = prefix_read_sized::<1>(ctx, v66);
    let mut v68: u64 = v67 & (255 as u64);
    let mut v69: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v69, v68);
    let mut v71: u32 = v53 as u32;
    let mut v72: u32 = v71 & 255u32;
    let mut v73: u32 = (v71 as u64 >> 8 as u64)
        as u32;
    let mut v74: u32 = v73 & 255u32;
    let mut v75: u32 = v72 ^ 240u32;
    let mut v76: u32 = v75 << 1 as u64;
    let mut v77: u32 = v76 & 440u32;
    let mut v78: u32 = v75.wrapping_add(289383388u32);
    let mut v79: u32 = v78.wrapping_sub(v77);
    let mut v80: u32 = v79 ^ 2167886488u32;
    let mut v81: u64 = v53 >> 24 as u64;
    let mut v82: u64 = v81 & (255 as u64);
    let mut v83: u32 = v80 << 1 as u64;
    let mut v84: u32 = v74 ^ 7u32;
    let mut v85: u32 = v83 & 1172484u32;
    let mut v86: u32 = v84 << 1 as u64;
    let mut v87: u32 = v86 & 180u32;
    let mut v88: u32 = v84.wrapping_add(691960410u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v89 ^ 1261861634u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 1048662u32;
    let mut v93: u32 = v80.wrapping_add(3303862786u32);
    let mut v94: u32 = v93.wrapping_sub(v85);
    let mut v95: u64 = v82 ^ (77 as u64);
    let mut v96: u64 = v95
        .wrapping_mul(5621 as u64);
    let mut v97: u32 = v90.wrapping_add(157204523u32);
    let mut v98: u32 = v97.wrapping_sub(v92);
    let mut v99: u64 = v96 ^ (2321285118 as u64);
    let mut v100: u64 = v95
        .wrapping_mul(11242 as u64);
    let mut v101: u64 = v100 & (3670012 as u64);
    let mut v102: u32 = v94 ^ 1424229250u32;
    let mut v103: u64 = v101.wrapping_add(v99);
    let mut v104: u32 = v103 as u32;
    let mut v105: u32 = v104.wrapping_add(2005710636u32);
    let mut v106: u64 = v105 as u64;
    let mut v107: u64 = v106
        .wrapping_mul(2859588109 as u64);
    let mut v108: u64 = v107 >> 44 as u64;
    let mut v109: u32 = v102.wrapping_mul(5621u32);
    let mut v110: u32 = v108 as u32;
    let mut v111: u32 = v110.wrapping_mul(4294961144u32);
    let mut v112: u32 = (v71 as u64 >> 16 as u64)
        as u32;
    let mut v113: u32 = v112 & 255u32;
    let mut v114: u32 = v113 ^ 68u32;
    let mut v115: u32 = v111.wrapping_add(v105);
    let mut v116: u64 = v115 as u64;
    let mut v117: u32 = v114 << 1 as u64;
    let mut v118: u32 = v117 & 334u32;
    let mut v119: u32 = v102.wrapping_mul(11242u32);
    let mut v120: u32 = v114.wrapping_add(188694183u32);
    let mut v121: u32 = v120.wrapping_sub(v118);
    let mut v122: u32 = v121 ^ 41320364u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v109 ^ 2096611325u32;
    let mut v125: u32 = v123 & 9437964u32;
    let mut v126: u32 = v122.wrapping_add(810297734u32);
    let mut v127: u32 = v126.wrapping_sub(v125);
    let mut v128: u32 = v119 & 4193222650u32;
    let mut v129: u32 = v127 ^ 956655654u32;
    let mut v130: u32 = v129.wrapping_mul(5621u32);
    let mut v131: u32 = v129.wrapping_mul(11242u32);
    let mut v132: u32 = v130 ^ 257949551u32;
    let mut v133: u32 = v131 & 515899102u32;
    let mut v134: u32 = v132.wrapping_add(4069046203u32);
    let mut v135: u32 = v134.wrapping_add(v133);
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = v136
        .wrapping_mul(2859588109 as u64);
    let mut v138: u64 = v23.wrapping_add(v116);
    let mut v139: u64 = prefix_read_sized::<1>(ctx, v138);
    let mut v140: u32 = v139 as u32;
    let mut v141: u32 = v140 & 255u32;
    let mut v142: u64 = v137 >> 44 as u64;
    let mut v143: u32 = v142 as u32;
    let mut v144: u32 = v143.wrapping_mul(4294961144u32);
    let mut v145: u32 = v98 ^ 1800847787u32;
    let mut v146: u32 = v144.wrapping_add(v135);
    let mut v147: u64 = v146 as u64;
    let mut v148: u32 = v145.wrapping_mul(5621u32);
    let mut v149: u32 = v148 ^ 4286565278u32;
    let mut v150: u32 = v145.wrapping_mul(11242u32);
    let mut v151: u32 = v128.wrapping_add(2230384429u32);
    let mut v152: u32 = v151.wrapping_add(v124);
    let mut v153: u32 = v150 & 2130679612u32;
    let mut v154: u32 = v141 ^ 50u32;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 360u32;
    let mut v157: u32 = v154.wrapping_sub(v156);
    let mut v158: u64 = v23.wrapping_add(v147);
    let mut v159: u64 = prefix_read_sized::<1>(ctx, v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160 & 255u32;
    let mut v162: u32 = v149.wrapping_add(40430476u32);
    let mut v163: u32 = v162.wrapping_add(v153);
    let mut v164: u32 = v157 << 16 as u64;
    let mut v165: u64 = v163 as u64;
    let mut v166: u64 = v165
        .wrapping_mul(2859588109 as u64);
    let mut v167: u64 = v166 >> 44 as u64;
    let mut v168: u32 = v167 as u32;
    let mut v169: u32 = v168.wrapping_mul(4294961144u32);
    let mut v170: u32 = v169.wrapping_add(v163);
    let mut v171: u64 = v170 as u64;
    let mut v172: u32 = v161 ^ 50u32;
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 448u32;
    let mut v175: u64 = v23.wrapping_add(v171);
    let mut v176: u64 = prefix_read_sized::<1>(ctx, v175);
    let mut v177: u32 = v176 as u32;
    let mut v178: u32 = v177 & 255u32;
    let mut v179: u32 = v172.wrapping_sub(v174);
    let mut v180: u32 = v179 << 8 as u64;
    let mut v181: u32 = v164.wrapping_add(380895232u32);
    let mut v182: u32 = v181 ^ 380895232u32;
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 1320157184u32;
    let mut v185: u32 = v182.wrapping_add(1733879318u32);
    let mut v186: u32 = v185.wrapping_sub(v184);
    let mut v187: u32 = v180.wrapping_add(358604800u32);
    let mut v188: u32 = v187 ^ 358604800u32;
    let mut v189: u32 = v188 << 1 as u64;
    let mut v190: u64 = v60
        .wrapping_add(2519 as u64);
    let mut v191: u64 = prefix_read_sized::<1>(ctx, v190);
    let mut v192: u32 = v189 & 1248514560u32;
    let mut v193: u32 = v188.wrapping_add(624257397u32);
    let mut v194: u32 = v193.wrapping_sub(v192);
    let mut v195: u32 = v178 ^ 50u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 60u32;
    let mut v198: u32 = v195.wrapping_add(1187594782u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v201: u64 = prefix_read_sized::<8>(ctx, v200);
    let mut v202: u64 = v201
        .wrapping_add(2079 as u64);
    let mut v203: u64 = prefix_read_sized::<1>(ctx, v202);
    let mut v204: u32 = v186 ^ 1733879318u32;
    let mut v205: u32 = v194 ^ 624257397u32;
    let mut v206: u32 = v205 | v204;
    let mut v207: u32 = v206 << 1 as u64;
    let mut v208: u32 = v207 & 477896620u32;
    let mut v209: u32 = v206.wrapping_add(238948310u32);
    let mut v210: u32 = v209.wrapping_sub(v208);
    let mut v211: u64 = v152 as u64;
    let mut v212: u64 = v211
        .wrapping_mul(2859588109 as u64);
    let mut v213: u64 = v212 >> 44 as u64;
    let mut v214: u32 = v213 as u32;
    let mut v215: u32 = v214.wrapping_mul(4294961144u32);
    let mut v216: u32 = v215.wrapping_add(v152);
    let mut v217: u64 = v216 as u64;
    let mut v218: u32 = v210 ^ 238948310u32;
    let mut v219: u32 = v199 ^ 1187594782u32;
    let mut v220: u32 = v218 | v219;
    let mut v221: u64 = v23.wrapping_add(v217);
    let mut v222: u64 = prefix_read_sized::<1>(ctx, v221);
    let mut v223: u32 = v222 as u32;
    let mut v224: u32 = v223 & 255u32;
    let mut v225: u32 = v220 << 1 as u64;
    let mut v226: u32 = v225 & 3344352u32;
    let mut v227: u32 = v220.wrapping_sub(v226);
    let mut v228: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v229: u64 = prefix_read_sized::<8>(ctx, v228);
    let mut v230: u64 = v229
        .wrapping_add(3634 as u64);
    let mut v231: u64 = prefix_read_sized::<1>(ctx, v230);
    let mut v232: u32 = v227 << 8 as u64;
    let mut v233: u32 = v12.wrapping_mul(6419u32);
    let mut v234: u32 = v232.wrapping_add(428077056u32);
    let mut v235: u64 = v11
        .wrapping_add(4696 as u64);
    let mut v236: u64 = prefix_read_sized::<1>(ctx, v235);
    let mut v237: u32 = v234 ^ 428077056u32;
    let mut v238: u32 = v237 << 1 as u64;
    let mut v239: u32 = v238 & 307483136u32;
    let mut v240: u32 = v237.wrapping_add(153741624u32);
    let mut v241: u32 = v240.wrapping_sub(v239);
    let mut v242: u32 = v224 ^ 50u32;
    let mut v243: u32 = v242 << 1 as u64;
    let mut v244: u32 = v243 & 106u32;
    let mut v245: u32 = v242.wrapping_add(1340778037u32);
    let mut v246: u32 = v245.wrapping_sub(v244);
    let mut v247: u32 = v246 ^ 1340778037u32;
    let mut v248: u32 = v241 ^ 153741624u32;
    let mut v249: u32 = v248 | v247;
    let mut v250: u32 = v249 << 1 as u64;
    let mut v251: u32 = v250 & 2615131752u32;
    let mut v252: u32 = v249.wrapping_add(1307565876u32);
    let mut v253: u32 = v252.wrapping_sub(v251);
    let mut v254: u64 = v253 as u64;
    let mut v255: u32 = v233.wrapping_add(2815341671u32);
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = v256
        .wrapping_mul(125400505 as u64);
    let mut v258: u64 = v11
        .wrapping_add(1692 as u64);
    let mut v259: u64 = prefix_read_sized::<1>(ctx, v258);
    let mut v260: u64 = v259 & (255 as u64);
    let mut v261: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v261, v260);
    let mut v263: u64 = v257 >> 40 as u64;
    let mut v264: u32 = v263 as u32;
    let mut v265: u32 = v264.wrapping_mul(4294958528u32);
    let mut v266: u32 = v265.wrapping_add(v255);
    let mut v267: u64 = v266 as u64;
    let mut v268: u64 = v11.wrapping_add(8 as u64);
    let mut v269: u64 = prefix_read_sized::<1>(ctx, v268);
    let mut v270: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u64 = v271
        .wrapping_add(1988 as u64);
    let mut v273: u64 = prefix_read_sized::<1>(ctx, v272);
    let mut v274: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v275: u64 = prefix_read_sized::<8>(ctx, v274);
    let mut v276: u64 = v275
        .wrapping_add(5902 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u64 = v277 & (255 as u64);
    let mut v279: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v279, v278);
    let mut v281: u64 = v11
        .wrapping_add(1768 as u64);
    let mut v282: u64 = prefix_read_sized::<1>(ctx, v281);
    let mut v283: u64 = v282 & (255 as u64);
    let mut v284: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v284, v283);
    let mut v286: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v287: u64 = prefix_read_sized::<8>(ctx, v286);
    let mut v288: u64 = v287
        .wrapping_add(5887 as u64);
    let mut v289: u64 = prefix_read_sized::<1>(ctx, v288);
    let mut v290: u64 = v289 & (255 as u64);
    let mut v291: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v291, v290);
    let mut v293: u64 = v9
        .wrapping_add(668 as u64);
    let mut v294: u64 = prefix_read_sized::<1>(ctx, v293);
    let mut v295: u64 = v294 & (255 as u64);
    let mut v296: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v296, v295);
    let mut v298: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v299: u64 = prefix_read_sized::<8>(ctx, v298);
    let mut v300: u64 = v299
        .wrapping_add(3854 as u64);
    let mut v301: u64 = prefix_read_sized::<1>(ctx, v300);
    let mut v302: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v303: u64 = v267 << 2 as u64;
    let mut v304: u64 = v302.wrapping_add(v303);
    prefix_write_sized::<4>(ctx, v304, v254);
    let mut v306: u64 = v5 & (4294967295 as u64);
    let mut v307: u8 = ((v306 == (545554732 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v308: u64 = v5.wrapping_add(1 as u64);
    let mut v309: u64 = v308 & (4294967295 as u64);
    let mut v310: u64 = v301 & (255 as u64);
    let mut v311: u64 = v273 & (255 as u64);
    let mut v312: u64 = v269 & (255 as u64);
    let mut v313: u64 = v236 & (255 as u64);
    let mut v314: u64 = v231 & (255 as u64);
    let mut v315: u64 = v203 & (255 as u64);
    let mut v316: u64 = v191 & (255 as u64);
    let mut v317: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v318: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v319: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v320: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v321: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v322: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v323: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v324: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v325: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v326: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v327: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v328: u64 = (if v307 as i32 != 0 {
        4 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v329: u64 = v328.wrapping_add(v7);
    let mut v330: u64 = v329 & (4294967295 as u64);
    let mut v331: u64 = v307 as u64;
    let mut v332: u64 = v7.wrapping_add(v331);
    let mut v333: u64 = v332 << 32 as u64;
    let mut v334: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v335: u64 = (v333 as i64 >> 30 as u64)
        as u64;
    let mut v336: u64 = v334.wrapping_add(v335);
    let mut v337: u64 = prefix_read_sized::<4>(ctx, v336);
    let mut v338: u64 = v337 << 32 as u64;
    let mut v339: u64 = (v338 as i64 >> 32 as u64)
        as u64;
    let mut v340: u64 = p1
        .wrapping_add(3005904 as u64);
    let mut v341: u64 = v339.wrapping_add(v340);
    let mut v342: u8 = ((v341 < v339) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v343: u64 = (18446744073706545711 as u64)
        .wrapping_sub(p1);
    let mut v344: u64 = v343 ^ v339;
    let mut v345: u64 = v341 ^ v339;
    let mut v346: u64 = v345 & v344;
    let mut v347: u8 = ((v341 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v348: u8 = v341 as u8;
    let mut v349: u8 = (v348 as u64 >> 4 as u64)
        as u8;
    let mut v350: u8 = v349 ^ v348;
    let mut v351: u8 = (v350 as u64 >> 2 as u64)
        as u8;
    let mut v352: u8 = v351 ^ v350;
    let mut v353: u8 = (v352 as u64 >> 1 as u64)
        as u8;
    let mut v354: u8 = v353 ^ v352;
    *p0 = v341;
    *v327 = v314;
    *v326 = v340;
    *v325 = v302;
    *v324 = v310;
    *v323 = v313;
    *v0 = v1;
    *v2 = v3;
    *v322 = v316;
    *v321 = v311;
    *v4 = v309;
    *v6 = v330;
    *v8 = v9;
    *v320 = v315;
    *v319 = v312;
    *v10 = v11;
    let mut v371: u8 = v354 << 2 as u64;
    let mut v372: u8 = v371 & 4u8;
    let mut v373: u8 = v342;
    let mut v374: u8 = v372 | v373;
    let mut v375: u8 = v374 ^ 4u8;
    let mut v376: u64 = v375 as u64;
    let mut v377: u64 = (if v347 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v378: u64 = v341 >> 56 as u64;
    let mut v379: u64 = v378 & (128 as u64);
    let mut v380: u64 = v346 >> 52 as u64;
    let mut v381: u64 = v380 & (2048 as u64);
    let mut v382: u64 = v379 | v377;
    let mut v383: u64 = v382 | v381;
    let mut v384: u64 = v383 | v376;
    *v318 = v384;
    *v317 = 2245 as u64;
    let mut v387: u64 = v341.wrapping_sub(p1);
    return v387;
}
pub(crate) unsafe fn temari_spc_key_setup_2de228(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v9
        .wrapping_add(18446744073709541160 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709550600 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709541000 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = v50 ^ 50u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 330u32;
    let mut v54: u32 = v51.wrapping_sub(v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v57 ^ 50u32;
    let mut v59: u32 = v58 << 1 as u64;
    let mut v60: u32 = v59 & 65462u32;
    let mut v61: u32 = v58.wrapping_sub(v60);
    let mut v62: u32 = v61 << 16 as u64;
    let mut v63: u32 = v62.wrapping_add(266010624u32);
    let mut v64: u32 = v63 ^ 266010624u32;
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65 & 2535325696u32;
    let mut v67: u32 = v64.wrapping_add(1267687308u32);
    let mut v68: u32 = v67.wrapping_sub(v66);
    let mut v69: u32 = v54 << 8 as u64;
    let mut v70: u32 = v69.wrapping_add(1816569088u32);
    let mut v71: u32 = v70 ^ 1816569088u32;
    let mut v72: u32 = v71 << 1 as u64;
    let mut v73: u32 = v72 & 3531488768u32;
    let mut v74: u32 = v71.wrapping_add(1765744556u32);
    let mut v75: u32 = v74.wrapping_sub(v73);
    let mut v76: u32 = v68 ^ 1267687308u32;
    let mut v77: u32 = v75 ^ 1765744556u32;
    let mut v78: u32 = v76 | v77;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 711780224u32;
    let mut v81: u32 = v78.wrapping_add(355890112u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v84: u64 = prefix_read_sized::<8>(ctx, v83);
    let mut v85: u32 = v84 as u32;
    let mut v86: u32 = v85 ^ 50u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 300u32;
    let mut v89: u32 = v86.wrapping_add(1937257622u32);
    let mut v90: u32 = v89.wrapping_sub(v88);
    let mut v91: u32 = v82 ^ 355890112u32;
    let mut v92: u32 = v90 ^ 1937257622u32;
    let mut v93: u32 = v91 | v92;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 6627906u32;
    let mut v96: u32 = v93.wrapping_sub(v95);
    let mut v97: u32 = v96 << 8 as u64;
    let mut v98: u32 = v97.wrapping_add(2995855616u32);
    let mut v99: u32 = v98 ^ 2995855616u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v100 & 2374407168u32;
    let mut v102: u32 = v99.wrapping_add(1187203750u32);
    let mut v103: u32 = v102.wrapping_sub(v101);
    let mut v104: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v105: u64 = prefix_read_sized::<1>(ctx, v104);
    let mut v106: u8 = v105 as u8;
    let mut v107: u8 = (if 1 as u64
        & 7 as u64 == 0 as u64
    {
        v106 as u64
    } else {
        (v106 as u64)
            << (1 as u64 & 7 as u64)
            | v106 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        1 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v108: u8 = v107 ^ 100u8;
    let mut v109: u8 = (if 7 as u64
        & 7 as u64 == 0 as u64
    {
        v108 as u64
    } else {
        (v108 as u64)
            << (7 as u64 & 7 as u64)
            | v108 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        7 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v110: u32 = v109 as u32;
    let mut v111: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v111, v5);
    let mut v113: u32 = v110 << 1 as u64;
    let mut v114: u32 = v113 & 396u32;
    let mut v115: u32 = v110.wrapping_add(96524998u32);
    let mut v116: u32 = v115.wrapping_sub(v114);
    let mut v117: u32 = v103 ^ 1187203750u32;
    let mut v118: u32 = v116 ^ 96524998u32;
    let mut v119: u32 = v117 | v118;
    let mut v120: u64 = v119 as u64;
    let mut v121: u32 = v21 as u32;
    let mut v122: u32 = v121 ^ 50u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 140u32;
    let mut v125: u32 = v122.wrapping_sub(v124);
    let mut v126: u32 = v13 as u32;
    let mut v127: u32 = v126 ^ 50u32;
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128 & 78u32;
    let mut v130: u32 = v127.wrapping_sub(v129);
    let mut v131: u32 = v130 << 16 as u64;
    let mut v132: u32 = v131.wrapping_add(505872384u32);
    let mut v133: u32 = v132 ^ 505872384u32;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 950272000u32;
    let mut v136: u32 = v133.wrapping_add(475199289u32);
    let mut v137: u32 = v136.wrapping_sub(v135);
    let mut v138: u32 = v125 << 8 as u64;
    let mut v139: u32 = v138.wrapping_add(1952466432u32);
    let mut v140: u32 = v139 ^ 1952466432u32;
    let mut v141: u32 = v140 << 1 as u64;
    let mut v142: u32 = v141 & 718548480u32;
    let mut v143: u32 = v140.wrapping_add(359274254u32);
    let mut v144: u32 = v143.wrapping_sub(v142);
    let mut v145: u32 = v137 ^ 475199289u32;
    let mut v146: u32 = v144 ^ 359274254u32;
    let mut v147: u32 = v146 | v145;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 = v148 & 617259536u32;
    let mut v150: u32 = v147.wrapping_add(308629768u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 = v7 as u32;
    let mut v153: u32 = v152 ^ 50u32;
    let mut v154: u32 = v153 << 1 as u64;
    let mut v155: u32 = v154 & 98u32;
    let mut v156: u32 = v153.wrapping_add(1242983729u32);
    let mut v157: u32 = v156.wrapping_sub(v155);
    let mut v158: u64 = v1 >> 6 as u64;
    let mut v159: u64 = v1
        & (18446744073709551360 as u64);
    let mut v160: u64 = v158 & (3 as u64);
    let mut v161: u64 = v160 | v159;
    let mut v162: u64 = v1 << 2 as u64;
    let mut v163: u64 = v160 | v162;
    let mut v164: u8 = v163 as u8;
    let mut v165: u8 = v164 ^ 200u8;
    let mut v166: u8 = (if 6 as u64
        & 7 as u64 == 0 as u64
    {
        v165 as u64
    } else {
        (v165 as u64)
            << (6 as u64 & 7 as u64)
            | v165 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        6 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v167: u32 = v151 ^ 308629768u32;
    let mut v168: u32 = v157 ^ 1242983729u32;
    let mut v169: u32 = v167 | v168;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 9591366u32;
    let mut v172: u32 = v169.wrapping_sub(v171);
    let mut v173: u32 = v172 << 8 as u64;
    let mut v174: u32 = v173.wrapping_add(1227694848u32);
    let mut v175: u32 = v174 ^ 1227694848u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 2192933888u32;
    let mut v178: u32 = v175.wrapping_add(1096467039u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v166 as u32;
    let mut v181: u32 = v180 << 1 as u64;
    let mut v182: u32 = v181 & 262u32;
    let mut v183: u32 = v180.wrapping_add(842988675u32);
    let mut v184: u32 = v183.wrapping_sub(v182);
    let mut v185: u32 = v179 ^ 1096467039u32;
    let mut v186: u32 = v184 ^ 842988675u32;
    let mut v187: u32 = v185 | v186;
    let mut v188: u64 = v187 as u64;
    let mut v189: u32 = v23 as u32;
    let mut v190: u32 = v189 ^ 50u32;
    let mut v191: u32 = v190 << 1 as u64;
    let mut v192: u32 = v191 & 192u32;
    let mut v193: u32 = v190.wrapping_sub(v192);
    let mut v194: u32 = v193 << 16 as u64;
    let mut v195: u32 = v15 as u32;
    let mut v196: u32 = v195 ^ 50u32;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 = v197 & 38u32;
    let mut v199: u32 = v196.wrapping_sub(v198);
    let mut v200: u32 = v199 << 8 as u64;
    let mut v201: u32 = v194.wrapping_add(3646947328u32);
    let mut v202: u32 = v201 ^ 3646947328u32;
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 2375155712u32;
    let mut v205: u32 = v202.wrapping_add(1187582509u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v200.wrapping_add(3418690304u32);
    let mut v208: u32 = v207 ^ 3418690304u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 2195607552u32;
    let mut v211: u32 = v208.wrapping_add(1097804002u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u64 = v18
        .wrapping_add(4294967294 as u64);
    let mut v214: u64 = v213 & (4294967295 as u64);
    let mut v215: u32 = v206 ^ 1187582509u32;
    let mut v216: u32 = v212 ^ 1097804002u32;
    let mut v217: u32 = v215 | v216;
    let mut v218: u32 = v217 << 1 as u64;
    let mut v219: u32 = v218 & 800532860u32;
    let mut v220: u32 = v217.wrapping_add(400266430u32);
    let mut v221: u32 = v220.wrapping_sub(v219);
    let mut v222: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v223: u64 = prefix_read_sized::<8>(ctx, v222);
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224 ^ 50u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 4294967234u32;
    let mut v228: u32 = v225.wrapping_add(2077911777u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u32 = v119 << 1 as u64;
    let mut v231: u64 = v230 as u64;
    let mut v232: u32 = v221 ^ 400266430u32;
    let mut v233: u32 = v229 ^ 2077911777u32;
    let mut v234: u32 = v233 | v232;
    let mut v235: u32 = v234 << 1 as u64;
    let mut v236: u32 = v235 & 4126702u32;
    let mut v237: u32 = v234.wrapping_sub(v236);
    let mut v238: u32 = v237 << 8 as u64;
    let mut v239: u32 = v238.wrapping_add(2675701504u32);
    let mut v240: u32 = v239 ^ 2675701504u32;
    let mut v241: u32 = v240 << 1 as u64;
    let mut v242: u32 = v241 & 4141961216u32;
    let mut v243: u32 = v240.wrapping_add(2070980663u32);
    let mut v244: u32 = v243.wrapping_sub(v242);
    let mut v245: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v246: u64 = prefix_read_sized::<8>(ctx, v245);
    let mut v247: u32 = v246 as u32;
    let mut v248: u32 = v247 ^ 50u32;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 14u32;
    let mut v251: u32 = v248.wrapping_add(1970240519u32);
    let mut v252: u32 = v251.wrapping_sub(v250);
    let mut v253: u32 = v244 ^ 2070980663u32;
    let mut v254: u32 = v252 ^ 1970240519u32;
    let mut v255: u32 = v253 | v254;
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v258: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v259: u32 = v258 as u32;
    let mut v260: u32 = v259 ^ 50u32;
    let mut v261: u32 = v260 << 1 as u64;
    let mut v262: u32 = v261 & 116u32;
    let mut v263: u32 = v260.wrapping_sub(v262);
    let mut v264: u32 = v263 << 16 as u64;
    let mut v265: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v266: u64 = prefix_read_sized::<8>(ctx, v265);
    let mut v267: u32 = v266 as u32;
    let mut v268: u32 = v267 ^ 50u32;
    let mut v269: u32 = v268 << 1 as u64;
    let mut v270: u32 = v269 & 164u32;
    let mut v271: u32 = v268.wrapping_sub(v270);
    let mut v272: u32 = v264.wrapping_add(372899840u32);
    let mut v273: u32 = v272 ^ 372899840u32;
    let mut v274: u32 = v273 & 1559822336u32;
    let mut v275: u32 = v272 & 8388608u32;
    let mut v276: u32 = v274 ^ v275;
    let mut v277: u32 = v187 << 1 as u64;
    let mut v278: u64 = v277 as u64;
    let mut v279: u32 = v271 << 8 as u64;
    let mut v280: u32 = v276.wrapping_mul(4294967294u32);
    let mut v281: u64 = v280 as u64;
    let mut v282: u32 = v273.wrapping_add(1551444093u32);
    let mut v283: u32 = v282.wrapping_add(v280);
    let mut v284: u32 = v279.wrapping_add(748900864u32);
    let mut v285: u32 = v284 ^ 748900864u32;
    let mut v286: u64 = v285 as u64;
    let mut v287: u32 = v285 << 1 as u64;
    let mut v288: u32 = v287 & 2724283392u32;
    let mut v289: u32 = v285.wrapping_add(1362141950u32);
    let mut v290: u32 = v289.wrapping_sub(v288);
    let mut v291: u64 = v9
        .wrapping_add(18446744073709550176 as u64);
    prefix_write_sized::<8>(ctx, v291, v256);
    let mut v293: u32 = v255 << 1 as u64;
    let mut v294: u64 = v293 as u64;
    prefix_write_sized::<4>(ctx, v43, v294);
    let mut v296: u32 = v283 ^ 1551444093u32;
    let mut v297: u32 = v290 ^ 1362141950u32;
    let mut v298: u32 = v297 | v296;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 3321443106u32;
    let mut v301: u32 = v298.wrapping_add(1660721553u32);
    let mut v302: u32 = v301.wrapping_sub(v300);
    let mut v303: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v304: u64 = prefix_read_sized::<8>(ctx, v303);
    let mut v305: u32 = v304 as u32;
    let mut v306: u32 = v305 ^ 50u32;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 120u32;
    let mut v309: u32 = v306.wrapping_add(1256881724u32);
    let mut v310: u32 = v309.wrapping_sub(v308);
    let mut v311: u32 = v302 ^ 1660721553u32;
    let mut v312: u32 = v310 ^ 1256881724u32;
    let mut v313: u32 = v311 | v312;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 13297662u32;
    let mut v316: u32 = v313.wrapping_sub(v315);
    let mut v317: u32 = v316 << 8 as u64;
    let mut v318: u32 = v317.wrapping_add(3849584384u32);
    let mut v319: u32 = v318 ^ 3849584384u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 2774616064u32;
    let mut v322: u32 = v319.wrapping_add(1387308231u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    let mut v324: u64 = prefix_read_sized::<8>(ctx, v111);
    let mut v325: u32 = v324 as u32;
    let mut v326: u32 = v325 ^ 50u32;
    let mut v327: u32 = v326 << 1 as u64;
    let mut v328: u32 = v327 & 124u32;
    let mut v329: u32 = v326.wrapping_add(236069694u32);
    let mut v330: u32 = v329.wrapping_sub(v328);
    let mut v331: u32 = v323 ^ 1387308231u32;
    let mut v332: u32 = v330 ^ 236069694u32;
    let mut v333: u32 = v331 | v332;
    let mut v334: u64 = v333 as u64;
    let mut v335: u32 = v333 << 1 as u64;
    let mut v336: u64 = v335 as u64;
    prefix_write_sized::<4>(ctx, v29, v336);
    let mut v338: u64 = v18 << 32 as u64;
    let mut v339: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v340: u64 = (v338 as i64 >> 30 as u64)
        as u64;
    let mut v341: u64 = v340.wrapping_add(v339);
    let mut v342: u64 = prefix_read_sized::<4>(ctx, v341);
    let mut v343: u64 = v342 << 32 as u64;
    let mut v344: u64 = (v343 as i64 >> 32 as u64)
        as u64;
    let mut v345: u64 = p1
        .wrapping_add(3007016 as u64);
    let mut v346: u64 = v344.wrapping_add(v345);
    let mut v347: u8 = ((v346 < v345) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v348: u64 = (18446744073706544599 as u64)
        .wrapping_sub(p1);
    let mut v349: u64 = v348 ^ v344;
    let mut v350: u64 = v346 ^ v345;
    let mut v351: u64 = v350 & v349;
    let mut v352: u8 = ((v346 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v353: u8 = v346 as u8;
    let mut v354: u8 = (v353 as u64 >> 4 as u64)
        as u8;
    let mut v355: u8 = v354 ^ v353;
    let mut v356: u8 = (v355 as u64 >> 2 as u64)
        as u8;
    let mut v357: u8 = v356 ^ v355;
    let mut v358: u8 = (v357 as u64 >> 1 as u64)
        as u8;
    let mut v359: u8 = v358 ^ v357;
    let mut v360: u64 = p1
        .wrapping_add(3008256 as u64);
    let mut v361: u64 = v346.wrapping_sub(p1);
    *p0 = 1893960944 as u64;
    *v0 = v161;
    *v2 = v360;
    *v3 = v346;
    *v4 = v286;
    *v6 = v281;
    *v8 = v9;
    *v10 = v11;
    *v12 = v339;
    *v14 = v214;
    *v16 = v188;
    *v17 = v18;
    *v19 = v231;
    *v20 = v278;
    *v22 = v334;
    *v24 = v120;
    let mut v378: u8 = v359 << 2 as u64;
    let mut v379: u8 = v378 & 4u8;
    let mut v380: u8 = v347;
    let mut v381: u8 = v379 | v380;
    let mut v382: u8 = v381 ^ 4u8;
    let mut v383: u64 = v382 as u64;
    let mut v384: u64 = (if v352 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v385: u64 = v346 >> 56 as u64;
    let mut v386: u64 = v385 & (128 as u64);
    let mut v387: u64 = v351 >> 52 as u64;
    let mut v388: u64 = v387 & (2048 as u64);
    let mut v389: u64 = v386 | v384;
    let mut v390: u64 = v389 | v388;
    let mut v391: u64 = v390 | v383;
    *v25 = v391;
    *v26 = 2245 as u64;
    return v361;
}
pub(crate) unsafe fn temari_spc_key_setup_2de700(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(1753331438u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v24.wrapping_add(1731917654u32);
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
    let mut v43: u64 = v32 << 2 as u64;
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u64 = prefix_read_sized::<4>(ctx, v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v40 << 2 as u64;
    let mut v48: u64 = v42.wrapping_add(v47);
    prefix_write_sized::<4>(ctx, v48, v46);
    let mut v50: u64 = v0 & (4294967295 as u64);
    let mut v51: u8 = ((v50 == (1893961199 as u64))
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
        3 as u64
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
    let mut v69: u64 = v68.wrapping_add(v8);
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
    *v57 = v46;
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
pub(crate) unsafe fn temari_spc_key_setup_2de77f(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v27
        .wrapping_add(1539309500 as u64);
    let mut v31: u64 = v30 & (4294967295 as u64);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709541128 as u64);
    prefix_write_sized::<8>(ctx, v32, v31);
    let mut v34: u64 = v18
        .wrapping_add(859728905 as u64);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709540984 as u64);
    prefix_write_sized::<8>(ctx, v36, v35);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709550176 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(45901980 as u64);
    let mut v41: u64 = v40 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v38, v41);
    let mut v43: u64 = v25
        .wrapping_add(1951497374 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709550560 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v21 & (3078619000 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<4>(ctx, v48, v47);
    let mut v50: u64 = v23 & (1719457810 as u64);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<4>(ctx, v51, v50);
    let mut v53: u64 = v10
        .wrapping_add(18446744073709550528 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v54 & (91803960 as u64);
    prefix_write_sized::<4>(ctx, v53, v55);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & (3902994748 as u64);
    prefix_write_sized::<4>(ctx, v57, v59);
    let mut v61: u64 = v16 << 32 as u64;
    let mut v62: u64 = v16.wrapping_add(2 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = (v61 as i64 >> 30 as u64)
        as u64;
    let mut v65: u64 = v64.wrapping_add(v14);
    let mut v66: u64 = prefix_read_sized::<4>(ctx, v65);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 32 as u64)
        as u64;
    let mut v69: u64 = p1
        .wrapping_add(3008383 as u64);
    let mut v70: u64 = v68.wrapping_add(v69);
    let mut v71: u8 = ((v70 < v69) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v72: u64 = (18446744073706543232 as u64)
        .wrapping_sub(p1);
    let mut v73: u64 = v72 ^ v68;
    let mut v74: u64 = v70 ^ v69;
    let mut v75: u64 = v74 & v73;
    let mut v76: u8 = ((v70 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v77: u8 = v70 as u8;
    let mut v78: u8 = (v77 as u64 >> 4 as u64) as u8;
    let mut v79: u8 = v78 ^ v77;
    let mut v80: u8 = (v79 as u64 >> 2 as u64) as u8;
    let mut v81: u8 = v80 ^ v79;
    let mut v82: u8 = (v81 as u64 >> 1 as u64) as u8;
    let mut v83: u8 = v82 ^ v81;
    let mut v84: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v85: u64 = prefix_read_sized::<8>(ctx, v84);
    let mut v86: u64 = v70.wrapping_sub(p1);
    *p0 = v68;
    *v0 = v1;
    *v2 = v70;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v85;
    *v15 = v63;
    *v17 = v35;
    *v19 = 508703111 as u64;
    *v20 = v47;
    *v22 = v50;
    *v24 = v44;
    *v26 = v31;
    let mut v103: u8 = v83 << 2 as u64;
    let mut v104: u8 = v103 & 4u8;
    let mut v105: u8 = v71;
    let mut v106: u8 = v104 | v105;
    let mut v107: u8 = v106 ^ 4u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = (if v76 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v110: u64 = v70 >> 56 as u64;
    let mut v111: u64 = v110 & (128 as u64);
    let mut v112: u64 = v75 >> 52 as u64;
    let mut v113: u64 = v112 & (2048 as u64);
    let mut v114: u64 = v111 | v109;
    let mut v115: u64 = v114 | v113;
    let mut v116: u64 = v115 | v108;
    *v28 = v116;
    *v29 = 2245 as u64;
    return v86;
}
pub(crate) unsafe fn temari_spc_key_setup_2de820(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: u32 = v9 as u32;
    let mut v11: u32 = v10.wrapping_mul(5621u32);
    let mut v12: u32 = v11.wrapping_add(1054226065u32);
    let mut v13: u64 = v12 as u64;
    let mut v14: u64 = v13
        .wrapping_mul(2859588109 as u64);
    let mut v15: u64 = v14 >> 44 as u64;
    let mut v16: u32 = v15 as u32;
    let mut v17: u32 = v16.wrapping_mul(4294961144u32);
    let mut v18: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v19: u64 = prefix_read_sized::<8>(ctx, v18);
    let mut v20: u32 = v17.wrapping_add(v12);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v19.wrapping_add(v21);
    let mut v23: u64 = prefix_read_sized::<1>(ctx, v22);
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24 & 255u32;
    let mut v26: u32 = v25 ^ 4219469737u32;
    let mut v27: u32 = v24 << 1 as u64;
    let mut v28: u32 = v27 & 310u32;
    let mut v29: u32 = v28 ^ 36u32;
    let mut v30: u32 = v29.wrapping_add(v26);
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(3584233618u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u32 = v37.wrapping_add(v32);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v43 << 2 as u64;
    let mut v45: u64 = v44.wrapping_add(v39);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u32 = v46 as u32;
    let mut v48: u32 = (v47 as u64 >> 16 as u64)
        as u32;
    let mut v49: u32 = v48 & 255u32;
    let mut v50: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v51
        .wrapping_add(1768 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u64 = v53 & (255 as u64);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v55, v54);
    let mut v57: u32 = v49 ^ 105u32;
    let mut v58: u32 = v57 << 1 as u64;
    let mut v59: u32 = v58 & 158u32;
    let mut v60: u64 = v1
        .wrapping_add(18446744073709551312 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = v61
        .wrapping_add(5940 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v63 & (255 as u64);
    let mut v65: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v65, v64);
    let mut v67: u32 = v57.wrapping_add(790101327u32);
    let mut v68: u32 = v67.wrapping_sub(v59);
    let mut v69: u32 = v68 ^ 131947853u32;
    let mut v70: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v71
        .wrapping_add(888 as u64);
    let mut v73: u64 = prefix_read_sized::<1>(ctx, v72);
    let mut v74: u64 = v73 & (255 as u64);
    let mut v75: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v75, v74);
    let mut v77: u32 = v69 << 1 as u64;
    let mut v78: u32 = v77 & 1358972410u32;
    let mut v79: u64 = v5
        .wrapping_add(2701 as u64);
    let mut v80: u64 = prefix_read_sized::<1>(ctx, v79);
    let mut v81: u64 = v80 & (255 as u64);
    let mut v82: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v82, v81);
    let mut v84: u32 = v47 & 255u32;
    let mut v85: u32 = v84 ^ 87u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 322u32;
    let mut v88: u32 = v85.wrapping_add(204415137u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u32 = v89 ^ 69675490u32;
    let mut v91: u32 = v90 << 1 as u64;
    let mut v92: u32 = v91 & 18348u32;
    let mut v93: u32 = v90.wrapping_add(1394992086u32);
    let mut v94: u32 = v93.wrapping_sub(v92);
    let mut v95: u32 = v69.wrapping_add(984703741u32);
    let mut v96: u32 = v95.wrapping_sub(v78);
    let mut v97: u32 = (v47 as u64 >> 8 as u64)
        as u32;
    let mut v98: u32 = v97 & 255u32;
    let mut v99: u32 = v98 ^ 10u32;
    let mut v100: u32 = v99 << 1 as u64;
    let mut v101: u32 = v94 ^ 1529735926u32;
    let mut v102: u32 = v100 & 286u32;
    let mut v103: u32 = v99.wrapping_add(2579785615u32);
    let mut v104: u32 = v103.wrapping_sub(v102);
    let mut v105: u32 = v96 ^ 310100601u32;
    let mut v106: u32 = v104 ^ 415508378u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 33615428u32;
    let mut v109: u32 = v105.wrapping_mul(5621u32);
    let mut v110: u32 = v106.wrapping_add(634615586u32);
    let mut v111: u32 = v110.wrapping_sub(v108);
    let mut v112: u32 = v101.wrapping_mul(5621u32);
    let mut v113: u32 = v105.wrapping_mul(11242u32);
    let mut v114: u32 = v112 ^ 1862263805u32;
    let mut v115: u32 = v101.wrapping_mul(11242u32);
    let mut v116: u32 = v115 & 3724527610u32;
    let mut v117: u32 = v109 ^ 1605294057u32;
    let mut v118: u32 = v116.wrapping_add(2464731949u32);
    let mut v119: u32 = v118.wrapping_add(v114);
    let mut v120: u32 = v111 ^ 2765305826u32;
    let mut v121: u32 = v120.wrapping_mul(5621u32);
    let mut v122: u32 = v113 & 1063104466u32;
    let mut v123: u32 = v121 ^ 3948568571u32;
    let mut v124: u32 = v120.wrapping_mul(11242u32);
    let mut v125: u32 = v124 & 1454686198u32;
    let mut v126: u32 = v123.wrapping_add(378427183u32);
    let mut v127: u32 = v126.wrapping_add(v125);
    let mut v128: u32 = v122.wrapping_add(2721701697u32);
    let mut v129: u32 = v128.wrapping_add(v117);
    let mut v130: u64 = v129 as u64;
    let mut v131: u64 = v130
        .wrapping_mul(2859588109 as u64);
    let mut v132: u64 = v131 >> 44 as u64;
    let mut v133: u32 = (v47 as u64 >> 24 as u64)
        as u32;
    let mut v134: u32 = v133 ^ 77u32;
    let mut v135: u32 = v134.wrapping_mul(5621u32);
    let mut v136: u32 = v135 ^ 3875291007u32;
    let mut v137: u32 = v132 as u32;
    let mut v138: u32 = v137.wrapping_mul(4294961144u32);
    let mut v139: u32 = v134.wrapping_mul(11242u32);
    let mut v140: u32 = v139 & 3702526u32;
    let mut v141: u32 = v136.wrapping_add(451704747u32);
    let mut v142: u32 = v141.wrapping_add(v140);
    let mut v143: u32 = v138.wrapping_add(v129);
    let mut v144: u64 = v143 as u64;
    let mut v145: u64 = v142 as u64;
    let mut v146: u64 = v145
        .wrapping_mul(2859588109 as u64);
    let mut v147: u64 = v146 >> 44 as u64;
    let mut v148: u32 = v147 as u32;
    let mut v149: u32 = v148.wrapping_mul(4294961144u32);
    let mut v150: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v151: u64 = prefix_read_sized::<8>(ctx, v150);
    let mut v152: u64 = v151
        .wrapping_add(2147 as u64);
    let mut v153: u64 = prefix_read_sized::<1>(ctx, v152);
    let mut v154: u64 = v153 & (255 as u64);
    let mut v155: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v155, v154);
    let mut v157: u32 = v149.wrapping_add(v142);
    let mut v158: u64 = v157 as u64;
    let mut v159: u64 = v19.wrapping_add(v158);
    let mut v160: u64 = prefix_read_sized::<1>(ctx, v159);
    let mut v161: u32 = v160 as u32;
    let mut v162: u32 = v161 & 255u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 310u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u64 = v127 as u64;
    let mut v168: u64 = v167
        .wrapping_mul(2859588109 as u64);
    let mut v169: u64 = v168 >> 44 as u64;
    let mut v170: u32 = v169 as u32;
    let mut v171: u32 = v170.wrapping_mul(4294961144u32);
    let mut v172: u64 = v19.wrapping_add(v144);
    let mut v173: u64 = prefix_read_sized::<1>(ctx, v172);
    let mut v174: u32 = v173 as u32;
    let mut v175: u32 = v174 & 255u32;
    let mut v176: u32 = v175 ^ 50u32;
    let mut v177: u32 = v171.wrapping_add(v127);
    let mut v178: u64 = v177 as u64;
    let mut v179: u32 = v176 << 1 as u64;
    let mut v180: u32 = v179 & 162u32;
    let mut v181: u32 = v176.wrapping_sub(v180);
    let mut v182: u32 = v166 << 16 as u64;
    let mut v183: u32 = v181 << 8 as u64;
    let mut v184: u32 = v182.wrapping_add(2962948096u32);
    let mut v185: u32 = v184 ^ 2962948096u32;
    let mut v186: u32 = v185 << 1 as u64;
    let mut v187: u32 = v186 & 329121792u32;
    let mut v188: u32 = v183.wrapping_add(3327217920u32);
    let mut v189: u32 = v185.wrapping_add(1238348869u32);
    let mut v190: u32 = v189.wrapping_sub(v187);
    let mut v191: u32 = v188 ^ 3327217920u32;
    let mut v192: u32 = v191 << 1 as u64;
    let mut v193: u32 = v192 & 1332271616u32;
    let mut v194: u32 = v191.wrapping_add(666135866u32);
    let mut v195: u32 = v194.wrapping_sub(v193);
    let mut v196: u64 = v119 as u64;
    let mut v197: u64 = v196
        .wrapping_mul(2859588109 as u64);
    let mut v198: u64 = v197 >> 44 as u64;
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = v199.wrapping_mul(4294961144u32);
    let mut v201: u64 = v19.wrapping_add(v178);
    let mut v202: u64 = prefix_read_sized::<1>(ctx, v201);
    let mut v203: u64 = v202 & (255 as u64);
    let mut v204: u32 = v190 ^ 1238348869u32;
    let mut v205: u32 = v195 ^ 666135866u32;
    let mut v206: u32 = v200.wrapping_add(v119);
    let mut v207: u64 = v206 as u64;
    let mut v208: u32 = v205 | v204;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 3001712166u32;
    let mut v211: u32 = v208.wrapping_add(1500856083u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u64 = v203 ^ (50 as u64);
    let mut v214: u64 = v213 << 1 as u64;
    let mut v215: u64 = v1
        .wrapping_add(18446744073709551536 as u64);
    let mut v216: u64 = prefix_read_sized::<8>(ctx, v215);
    let mut v217: u64 = v216
        .wrapping_add(4256 as u64);
    let mut v218: u64 = prefix_read_sized::<1>(ctx, v217);
    let mut v219: u64 = v214 & (508 as u64);
    let mut v220: u64 = v213.wrapping_sub(v219);
    let mut v221: u32 = v220 as u32;
    let mut v222: u32 = v221.wrapping_add(1631062014u32);
    let mut v223: u32 = v10.wrapping_mul(6419u32);
    let mut v224: u32 = v212 ^ 1500856083u32;
    let mut v225: u32 = v222 ^ 1631062014u32;
    let mut v226: u32 = v224 | v225;
    let mut v227: u32 = v223.wrapping_add(3141058745u32);
    let mut v228: u64 = v227 as u64;
    let mut v229: u64 = v228
        .wrapping_mul(125400505 as u64);
    let mut v230: u64 = v229 >> 40 as u64;
    let mut v231: u32 = v230 as u32;
    let mut v232: u32 = v231.wrapping_mul(4294958528u32);
    let mut v233: u64 = v19.wrapping_add(v207);
    let mut v234: u64 = prefix_read_sized::<1>(ctx, v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = v235 & 255u32;
    let mut v237: u32 = v226 << 1 as u64;
    let mut v238: u32 = v237 & 5089550u32;
    let mut v239: u32 = v226.wrapping_sub(v238);
    let mut v240: u32 = v232.wrapping_add(v227);
    let mut v241: u64 = v240 as u64;
    let mut v242: u32 = v239 << 8 as u64;
    let mut v243: u32 = v242.wrapping_add(651462400u32);
    let mut v244: u32 = v243 ^ 651462400u32;
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 2267461632u32;
    let mut v247: u32 = v236 ^ 50u32;
    let mut v248: u32 = v244.wrapping_add(1133731071u32);
    let mut v249: u32 = v248.wrapping_sub(v246);
    let mut v250: u32 = v247 << 1 as u64;
    let mut v251: u32 = v250 & 182u32;
    let mut v252: u64 = v1
        .wrapping_add(18446744073709551216 as u64);
    let mut v253: u64 = prefix_read_sized::<8>(ctx, v252);
    let mut v254: u64 = v253
        .wrapping_add(410 as u64);
    let mut v255: u64 = prefix_read_sized::<1>(ctx, v254);
    let mut v256: u32 = v247.wrapping_add(1889681499u32);
    let mut v257: u32 = v256.wrapping_sub(v251);
    let mut v258: u32 = v249 ^ 1133731071u32;
    let mut v259: u32 = v257 ^ 1889681499u32;
    let mut v260: u64 = v216
        .wrapping_add(3156 as u64);
    let mut v261: u64 = prefix_read_sized::<1>(ctx, v260);
    let mut v262: u32 = v258 | v259;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 2615131752u32;
    let mut v265: u32 = v262.wrapping_add(1307565876u32);
    let mut v266: u32 = v265.wrapping_sub(v264);
    let mut v267: u64 = v266 as u64;
    let mut v268: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v269: u64 = prefix_read_sized::<8>(ctx, v268);
    let mut v270: u64 = v269
        .wrapping_add(5371 as u64);
    let mut v271: u64 = prefix_read_sized::<1>(ctx, v270);
    let mut v272: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v273: u64 = prefix_read_sized::<8>(ctx, v272);
    let mut v274: u64 = v273
        .wrapping_add(448 as u64);
    let mut v275: u64 = prefix_read_sized::<1>(ctx, v274);
    let mut v276: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v277: u64 = prefix_read_sized::<8>(ctx, v276);
    let mut v278: u64 = v277
        .wrapping_add(4567 as u64);
    let mut v279: u64 = prefix_read_sized::<1>(ctx, v278);
    let mut v280: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v281: u64 = prefix_read_sized::<8>(ctx, v280);
    let mut v282: u64 = v281
        .wrapping_add(2610 as u64);
    let mut v283: u64 = prefix_read_sized::<1>(ctx, v282);
    let mut v284: u64 = v283 & (255 as u64);
    let mut v285: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<4>(ctx, v285, v284);
    let mut v287: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v288: u64 = prefix_read_sized::<8>(ctx, v287);
    let mut v289: u64 = v288
        .wrapping_add(3141 as u64);
    let mut v290: u64 = prefix_read_sized::<1>(ctx, v289);
    let mut v291: u64 = v290 & (255 as u64);
    let mut v292: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v292, v291);
    let mut v294: u64 = v281
        .wrapping_add(3725 as u64);
    let mut v295: u64 = prefix_read_sized::<1>(ctx, v294);
    let mut v296: u64 = v295 & (255 as u64);
    let mut v297: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v297, v296);
    let mut v299: u64 = v1
        .wrapping_add(18446744073709551032 as u64);
    let mut v300: u64 = prefix_read_sized::<8>(ctx, v299);
    let mut v301: u64 = v300
        .wrapping_add(3285 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v304, v303);
    let mut v306: u64 = v5
        .wrapping_add(2807 as u64);
    let mut v307: u64 = prefix_read_sized::<1>(ctx, v306);
    let mut v308: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v309: u64 = v241 << 2 as u64;
    let mut v310: u64 = v308.wrapping_add(v309);
    prefix_write_sized::<4>(ctx, v310, v267);
    let mut v312: u64 = v9 & (4294967295 as u64);
    let mut v313: u8 = ((v312 == (508703366 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v314: u64 = v9.wrapping_add(1 as u64);
    let mut v315: u64 = v314 & (4294967295 as u64);
    let mut v316: u64 = v307 & (255 as u64);
    let mut v317: u64 = v279 & (255 as u64);
    let mut v318: u64 = v275 & (255 as u64);
    let mut v319: u64 = v271 & (255 as u64);
    let mut v320: u64 = v261 & (255 as u64);
    let mut v321: u64 = v255 & (255 as u64);
    let mut v322: u64 = v218 & (255 as u64);
    let mut v323: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v324: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v325: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v326: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v327: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v328: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v329: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v330: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v331: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v332: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v333: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v334: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v335: u64 = v313 as u64;
    let mut v336: u64 = v7.wrapping_add(v335);
    let mut v337: u64 = (if v313 as i32 != 0 {
        10 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v338: u64 = v337.wrapping_add(v7);
    let mut v339: u64 = v338 & (4294967295 as u64);
    let mut v340: u64 = v336 << 32 as u64;
    let mut v341: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v342: u64 = (v340 as i64 >> 30 as u64)
        as u64;
    let mut v343: u64 = v341.wrapping_add(v342);
    let mut v344: u64 = prefix_read_sized::<4>(ctx, v343);
    let mut v345: u64 = v344 << 32 as u64;
    let mut v346: u64 = (v345 as i64 >> 32 as u64)
        as u64;
    let mut v347: u64 = p1
        .wrapping_add(3008544 as u64);
    let mut v348: u64 = v346.wrapping_add(v347);
    let mut v349: u8 = ((v348 < v346) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v350: u64 = (18446744073706543071 as u64)
        .wrapping_sub(p1);
    let mut v351: u64 = v350 ^ v346;
    let mut v352: u64 = v348 ^ v346;
    let mut v353: u64 = v352 & v351;
    let mut v354: u8 = ((v348 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v355: u8 = v348 as u8;
    let mut v356: u8 = (v355 as u64 >> 4 as u64)
        as u8;
    let mut v357: u8 = v356 ^ v355;
    let mut v358: u8 = (v357 as u64 >> 2 as u64)
        as u8;
    let mut v359: u8 = v358 ^ v357;
    let mut v360: u8 = (v359 as u64 >> 1 as u64)
        as u8;
    let mut v361: u8 = v360 ^ v359;
    *p0 = v348;
    *v334 = v347;
    *v333 = v321;
    *v332 = v320;
    *v331 = v308;
    *v330 = v316;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v339;
    *v329 = v322;
    *v8 = v315;
    *v328 = v318;
    *v327 = v319;
    *v326 = v291;
    *v325 = v317;
    let mut v378: u8 = v361 << 2 as u64;
    let mut v379: u8 = v378 & 4u8;
    let mut v380: u8 = v349;
    let mut v381: u8 = v379 | v380;
    let mut v382: u8 = v381 ^ 4u8;
    let mut v383: u64 = v382 as u64;
    let mut v384: u64 = (if v354 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v385: u64 = v348 >> 56 as u64;
    let mut v386: u64 = v385 & (128 as u64);
    let mut v387: u64 = v353 >> 52 as u64;
    let mut v388: u64 = v387 & (2048 as u64);
    let mut v389: u64 = v386 | v384;
    let mut v390: u64 = v389 | v388;
    let mut v391: u64 = v390 | v383;
    *v324 = v391;
    *v323 = 2245 as u64;
    let mut v394: u64 = v348.wrapping_sub(p1);
    return v394;
}
pub(crate) unsafe fn temari_spc_key_setup_2dec71(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709541128 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v9
        .wrapping_add(18446744073709551176 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v28.wrapping_sub(v30);
    let mut v32: u64 = v31 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v27, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709540984 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551040 as u64);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v35.wrapping_sub(v37);
    let mut v39: u64 = v38 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v34, v39);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709550176 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709550528 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v41, v46);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709550560 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551168 as u64);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v49.wrapping_sub(v51);
    let mut v53: u64 = v52 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v48, v53);
    let mut v55: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u32 = v56 as u32;
    let mut v58: u32 = v57 ^ 50u32;
    let mut v59: u32 = v58 << 1 as u64;
    let mut v60: u32 = v59 & 65520u32;
    let mut v61: u32 = v58.wrapping_sub(v60);
    let mut v62: u64 = v9
        .wrapping_add(18446744073709551224 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u32 = v63 as u32;
    let mut v65: u32 = v64 ^ 50u32;
    let mut v66: u32 = v65 << 1 as u64;
    let mut v67: u32 = v66 & 34u32;
    let mut v68: u32 = v65.wrapping_sub(v67);
    let mut v69: u32 = v61 << 16 as u64;
    let mut v70: u32 = v69.wrapping_add(452460544u32);
    let mut v71: u32 = v70 ^ 452460544u32;
    let mut v72: u32 = v71 << 1 as u64;
    let mut v73: u32 = v72 & 1679556608u32;
    let mut v74: u32 = v71.wrapping_add(839826705u32);
    let mut v75: u32 = v74.wrapping_sub(v73);
    let mut v76: u32 = v68 << 8 as u64;
    let mut v77: u32 = v76.wrapping_add(2507608320u32);
    let mut v78: u32 = v77 ^ 2507608320u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 1334512128u32;
    let mut v81: u32 = v78.wrapping_add(667256220u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v75 ^ 839826705u32;
    let mut v84: u32 = v82 ^ 667256220u32;
    let mut v85: u32 = v84 | v83;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 2092343080u32;
    let mut v88: u32 = v85.wrapping_add(1046171540u32);
    let mut v89: u32 = v88.wrapping_sub(v87);
    let mut v90: u64 = v9
        .wrapping_add(18446744073709551072 as u64);
    let mut v91: u64 = prefix_read_sized::<8>(ctx, v90);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = v92 ^ 50u32;
    let mut v94: u32 = v93 << 1 as u64;
    let mut v95: u32 = v94 & 70u32;
    let mut v96: u32 = v93.wrapping_add(1404648227u32);
    let mut v97: u32 = v96.wrapping_sub(v95);
    let mut v98: u32 = v89 ^ 1046171540u32;
    let mut v99: u32 = v97 ^ 1404648227u32;
    let mut v100: u32 = v98 | v99;
    let mut v101: u32 = v100 << 1 as u64;
    let mut v102: u32 = v101 & 9474844u32;
    let mut v103: u32 = v100.wrapping_sub(v102);
    let mut v104: u32 = v103 << 8 as u64;
    let mut v105: u32 = v104.wrapping_add(1212780032u32);
    let mut v106: u32 = v105 ^ 1212780032u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 588528128u32;
    let mut v109: u32 = v106.wrapping_add(294264111u32);
    let mut v110: u32 = v109.wrapping_sub(v108);
    let mut v111: u32 = v2 as u32;
    let mut v112: u32 = v111 ^ 50u32;
    let mut v113: u32 = v112 << 1 as u64;
    let mut v114: u32 = v113 & 65458u32;
    let mut v115: u32 = v112.wrapping_sub(v114);
    let mut v116: u64 = v16 & (4294967295 as u64);
    let mut v117: u64 = v116 ^ (50 as u64);
    let mut v118: u64 = v117 << 1 as u64;
    let mut v119: u64 = v118 & (60 as u64);
    let mut v120: u64 = v117.wrapping_sub(v119);
    let mut v121: u32 = v120 as u32;
    let mut v122: u32 = v121.wrapping_add(379782174u32);
    let mut v123: u32 = v110 ^ 294264111u32;
    let mut v124: u32 = v122 ^ 379782174u32;
    let mut v125: u32 = v123 | v124;
    let mut v126: u64 = v125 as u64;
    let mut v127: u32 = v4 as u32;
    let mut v128: u32 = v127 ^ 50u32;
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 164u32;
    let mut v131: u32 = v128.wrapping_sub(v130);
    let mut v132: u32 = v115 << 16 as u64;
    let mut v133: u32 = v132.wrapping_add(2111373312u32);
    let mut v134: u32 = v133 ^ 2111373312u32;
    let mut v135: u32 = v134 << 1 as u64;
    let mut v136: u32 = v135 & 2784100352u32;
    let mut v137: u32 = v134.wrapping_add(1392088310u32);
    let mut v138: u32 = v137.wrapping_sub(v136);
    let mut v139: u32 = v131 << 8 as u64;
    let mut v140: u32 = v139.wrapping_add(3394720256u32);
    let mut v141: u32 = v140 ^ 3394720256u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 = v142 & 2704112640u32;
    let mut v144: u32 = v141.wrapping_add(1352056360u32);
    let mut v145: u32 = v144.wrapping_sub(v143);
    let mut v146: u32 = v138 ^ 1392088310u32;
    let mut v147: u32 = v145 ^ 1352056360u32;
    let mut v148: u32 = v147 | v146;
    let mut v149: u32 = v148 << 1 as u64;
    let mut v150: u32 = v149 & 3245219438u32;
    let mut v151: u32 = v148.wrapping_add(1622609719u32);
    let mut v152: u32 = v151.wrapping_sub(v150);
    let mut v153: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v154: u64 = prefix_read_sized::<8>(ctx, v153);
    let mut v155: u64 = v154 & (4294967295 as u64);
    let mut v156: u64 = v155 ^ (50 as u64);
    let mut v157: u64 = v156 << 1 as u64;
    let mut v158: u64 = v157 & (4294967246 as u64);
    let mut v159: u64 = v156.wrapping_sub(v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160.wrapping_add(1881530599u32);
    let mut v162: u32 = v24 as u32;
    let mut v163: u32 = v162 ^ 50u32;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 232u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v19 as u32;
    let mut v168: u32 = v167 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 16777206u32;
    let mut v171: u32 = v168.wrapping_sub(v170);
    let mut v172: u64 = v9
        .wrapping_add(18446744073709551256 as u64);
    let mut v173: u64 = prefix_read_sized::<8>(ctx, v172);
    let mut v174: u32 = v173 as u32;
    let mut v175: u32 = v174 ^ 50u32;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 4294967260u32;
    let mut v178: u32 = v175.wrapping_add(1357330158u32);
    let mut v179: u32 = v178.wrapping_sub(v177);
    let mut v180: u32 = v166 << 16 as u64;
    let mut v181: u32 = v171 << 8 as u64;
    let mut v182: u32 = v152 ^ 1622609719u32;
    let mut v183: u32 = v179 ^ 1357330158u32;
    let mut v184: u32 = v183 | v182;
    let mut v185: u32 = v184 << 1 as u64;
    let mut v186: u32 = v185 & 2734624u32;
    let mut v187: u32 = v184.wrapping_sub(v186);
    let mut v188: u32 = v180.wrapping_add(4017356800u32);
    let mut v189: u32 = v188 ^ 4017356800u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 690487296u32;
    let mut v192: u32 = v189.wrapping_add(345265643u32);
    let mut v193: u32 = v192.wrapping_sub(v191);
    let mut v194: u32 = v181.wrapping_add(3209034496u32);
    let mut v195: u32 = v194 ^ 3209034496u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 3873494016u32;
    let mut v198: u32 = v195.wrapping_add(1936747103u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u64 = v14
        .wrapping_add(4294967288 as u64);
    let mut v201: u64 = v200 & (4294967295 as u64);
    let mut v202: u32 = v193 ^ 345265643u32;
    let mut v203: u32 = v199 ^ 1936747103u32;
    let mut v204: u32 = v202 | v203;
    let mut v205: u32 = v204 << 1 as u64;
    let mut v206: u32 = v205 & 4234130180u32;
    let mut v207: u32 = v204.wrapping_add(2117065090u32);
    let mut v208: u32 = v207.wrapping_sub(v206);
    let mut v209: u32 = v21 as u32;
    let mut v210: u32 = v209 ^ 50u32;
    let mut v211: u32 = v209 << 1 as u64;
    let mut v212: u32 = v211 & 146u32;
    let mut v213: u32 = v210.wrapping_add(243357513u32);
    let mut v214: u32 = v213.wrapping_sub(v212);
    let mut v215: u32 = v125 << 1 as u64;
    let mut v216: u64 = v215 as u64;
    prefix_write_sized::<4>(ctx, v62, v216);
    let mut v218: u32 = v187 << 8 as u64;
    let mut v219: u32 = v208 ^ 2117065090u32;
    let mut v220: u32 = v214 ^ 243357513u32;
    let mut v221: u32 = v219 | v220;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 7599884u32;
    let mut v224: u32 = v221.wrapping_sub(v223);
    let mut v225: u32 = v224 << 8 as u64;
    let mut v226: u32 = v225.wrapping_add(972785152u32);
    let mut v227: u32 = v226 ^ 972785152u32;
    let mut v228: u32 = v227 << 1 as u64;
    let mut v229: u32 = v228 & 4006264832u32;
    let mut v230: u32 = v227.wrapping_add(2003132591u32);
    let mut v231: u32 = v230.wrapping_sub(v229);
    let mut v232: u32 = v218.wrapping_add(2497515520u32);
    let mut v233: u32 = v232 ^ 2497515520u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 3377562624u32;
    let mut v236: u32 = v233.wrapping_add(1688781381u32);
    let mut v237: u32 = v236.wrapping_sub(v235);
    let mut v238: u64 = v9
        .wrapping_add(18446744073709551200 as u64);
    let mut v239: u64 = prefix_read_sized::<4>(ctx, v238);
    let mut v240: u32 = v239 as u32;
    let mut v241: u32 = v240 ^ 50u32;
    let mut v242: u32 = v231 ^ 2003132591u32;
    let mut v243: u32 = v242 | v241;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v9
        .wrapping_add(18446744073709551192 as u64);
    let mut v246: u64 = prefix_read_sized::<8>(ctx, v245);
    let mut v247: u32 = v246 as u32;
    let mut v248: u32 = v247 ^ 50u32;
    let mut v249: u32 = v248 << 1 as u64;
    let mut v250: u32 = v249 & 148u32;
    let mut v251: u32 = v248.wrapping_add(478478410u32);
    let mut v252: u32 = v251.wrapping_sub(v250);
    let mut v253: u64 = v9
        .wrapping_add(18446744073709551272 as u64);
    let mut v254: u64 = prefix_read_sized::<8>(ctx, v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255 ^ 50u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 184u32;
    let mut v259: u32 = v256.wrapping_sub(v258);
    let mut v260: u32 = v259 << 16 as u64;
    let mut v261: u64 = v7 ^ (50 as u64);
    let mut v262: u64 = v7 << 1 as u64;
    let mut v263: u64 = v262 & (258 as u64);
    let mut v264: u64 = v261.wrapping_sub(v263);
    let mut v265: u32 = v264 as u32;
    let mut v266: u32 = v265 << 8 as u64;
    let mut v267: u32 = v260.wrapping_add(2707161088u32);
    let mut v268: u32 = v267 ^ 2707161088u32;
    let mut v269: u32 = v268 & 2145189888u32;
    let mut v270: u32 = v267 & 134283264u32;
    let mut v271: u32 = v269 ^ v270;
    let mut v272: u32 = v268.wrapping_add(2010939148u32);
    let mut v273: u32 = v271 << 1 as u64;
    let mut v274: u32 = v272.wrapping_sub(v273);
    let mut v275: u32 = v266.wrapping_add(4101079296u32);
    let mut v276: u32 = v275 ^ 4101079296u32;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 2974504960u32;
    let mut v279: u32 = v276.wrapping_add(1487252602u32);
    let mut v280: u32 = v279.wrapping_sub(v278);
    let mut v281: u32 = v274 ^ 2010939148u32;
    let mut v282: u32 = v280 ^ 1487252602u32;
    let mut v283: u32 = v281 | v282;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 2928093482u32;
    let mut v286: u32 = v283.wrapping_add(1464046741u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u64 = v9
        .wrapping_add(18446744073709551248 as u64);
    let mut v289: u64 = prefix_read_sized::<8>(ctx, v288);
    let mut v290: u32 = v289 as u32;
    let mut v291: u32 = v290 ^ 50u32;
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 222u32;
    let mut v294: u32 = v291.wrapping_add(948050543u32);
    let mut v295: u32 = v294.wrapping_sub(v293);
    let mut v296: u32 = v287 ^ 1464046741u32;
    let mut v297: u32 = v295 ^ 948050543u32;
    let mut v298: u32 = v296 | v297;
    let mut v299: u32 = v298 << 1 as u64;
    let mut v300: u32 = v299 & 15473500u32;
    let mut v301: u32 = v298.wrapping_sub(v300);
    let mut v302: u32 = v301 << 8 as u64;
    let mut v303: u32 = v237 ^ 1688781381u32;
    let mut v304: u32 = v161 ^ 1881530599u32;
    let mut v305: u32 = v303 | v304;
    let mut v306: u64 = v305 as u64;
    let mut v307: u32 = v302.wrapping_add(4128091648u32);
    let mut v308: u32 = v307 ^ 4128091648u32;
    let mut v309: u32 = v308 << 1 as u64;
    let mut v310: u32 = v309 & 1548941312u32;
    let mut v311: u32 = v308.wrapping_add(774470908u32);
    let mut v312: u32 = v311.wrapping_sub(v310);
    let mut v313: u32 = v312 ^ 774470908u32;
    let mut v314: u32 = v252 ^ 478478410u32;
    let mut v315: u32 = v313 | v314;
    let mut v316: u64 = v315 as u64;
    let mut v317: u64 = v9
        .wrapping_add(18446744073709551416 as u64);
    let mut v318: u64 = prefix_read_sized::<8>(ctx, v317);
    let mut v319: u64 = v318
        .wrapping_add(3065 as u64);
    let mut v320: u64 = prefix_read_sized::<1>(ctx, v319);
    let mut v321: u32 = v320 as u32;
    let mut v322: u32 = v321 & 255u32;
    let mut v323: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v324: u64 = prefix_read_sized::<8>(ctx, v323);
    let mut v325: u64 = v324
        .wrapping_add(1085 as u64);
    let mut v326: u64 = prefix_read_sized::<1>(ctx, v325);
    let mut v327: u32 = v326 as u32;
    let mut v328: u32 = v327 & 255u32;
    let mut v329: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v330: u64 = prefix_read_sized::<8>(ctx, v329);
    let mut v331: u64 = v330
        .wrapping_add(501 as u64);
    let mut v332: u64 = prefix_read_sized::<1>(ctx, v331);
    let mut v333: u32 = v332 as u32;
    let mut v334: u32 = v333 & 255u32;
    let mut v335: u32 = v328 ^ 50u32;
    let mut v336: u32 = v335 << 1 as u64;
    let mut v337: u32 = v336 & 446u32;
    let mut v338: u32 = v335.wrapping_add(313172959u32);
    let mut v339: u32 = v338.wrapping_sub(v337);
    let mut v340: u32 = v334 ^ 50u32;
    let mut v341: u32 = v340 << 1 as u64;
    let mut v342: u32 = v341 & 306u32;
    let mut v343: u32 = v340.wrapping_sub(v342);
    let mut v344: u32 = v343 << 8 as u64;
    let mut v345: u32 = v322 ^ 50u32;
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346 & 294u32;
    let mut v348: u32 = v345.wrapping_sub(v347);
    let mut v349: u32 = v348 << 16 as u64;
    let mut v350: u32 = v349.wrapping_add(2291335168u32);
    let mut v351: u32 = v350 ^ 2291335168u32;
    let mut v352: u32 = v351 << 1 as u64;
    let mut v353: u32 = v352 & 15728640u32;
    let mut v354: u32 = v351.wrapping_add(7879408u32);
    let mut v355: u32 = v354.wrapping_sub(v353);
    let mut v356: u32 = v344.wrapping_add(3553859840u32);
    let mut v357: u32 = v356 ^ 3553859840u32;
    let mut v358: u32 = v357 << 1 as u64;
    let mut v359: u32 = v358 & 114475520u32;
    let mut v360: u32 = v357.wrapping_add(1130979808u32);
    let mut v361: u32 = v360.wrapping_sub(v359);
    let mut v362: u32 = v355 ^ 7879408u32;
    let mut v363: u32 = v361 ^ 1130979808u32;
    let mut v364: u32 = v363 | v362;
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 3343448126u32;
    let mut v367: u32 = v364.wrapping_add(1671724063u32);
    let mut v368: u32 = v367.wrapping_sub(v366);
    let mut v369: u32 = v368 ^ 1671724063u32;
    let mut v370: u32 = v339 ^ 313172959u32;
    let mut v371: u32 = v369 | v370;
    let mut v372: u32 = v371 << 1 as u64;
    let mut v373: u32 = v372 & 13644568u32;
    let mut v374: u32 = v371.wrapping_sub(v373);
    let mut v375: u32 = v374 << 8 as u64;
    let mut v376: u64 = v9
        .wrapping_add(18446744073709551528 as u64);
    let mut v377: u64 = prefix_read_sized::<8>(ctx, v376);
    let mut v378: u64 = v377
        .wrapping_add(5447 as u64);
    let mut v379: u64 = prefix_read_sized::<1>(ctx, v378);
    let mut v380: u64 = v379 & (255 as u64);
    let mut v381: u32 = v375.wrapping_add(3893988352u32);
    let mut v382: u32 = v381 ^ 3893988352u32;
    let mut v383: u32 = v382 << 1 as u64;
    let mut v384: u32 = v383 & 39088128u32;
    let mut v385: u32 = v382.wrapping_add(19544171u32);
    let mut v386: u32 = v385.wrapping_sub(v384);
    let mut v387: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v388: u64 = prefix_read_sized::<8>(ctx, v387);
    let mut v389: u64 = v388
        .wrapping_add(797 as u64);
    let mut v390: u64 = prefix_read_sized::<1>(ctx, v389);
    let mut v391: u32 = v390 as u32;
    let mut v392: u32 = v391 & 255u32;
    let mut v393: u64 = v380 ^ (50 as u64);
    let mut v394: u64 = v393 << 1 as u64;
    let mut v395: u64 = v394 & (88 as u64);
    let mut v396: u64 = v393.wrapping_sub(v395);
    let mut v397: u32 = v396 as u32;
    let mut v398: u32 = v397.wrapping_add(1239170092u32);
    let mut v399: u32 = v386 ^ 19544171u32;
    let mut v400: u32 = v398 ^ 1239170092u32;
    let mut v401: u32 = v399 | v400;
    let mut v402: u64 = v401 as u64;
    let mut v403: u64 = v9
        .wrapping_add(18446744073709551440 as u64);
    let mut v404: u64 = prefix_read_sized::<8>(ctx, v403);
    let mut v405: u64 = v404
        .wrapping_add(3869 as u64);
    let mut v406: u64 = prefix_read_sized::<1>(ctx, v405);
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v407 & 255u32;
    let mut v409: u32 = v408 ^ 50u32;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 300u32;
    let mut v412: u32 = v409.wrapping_sub(v411);
    let mut v413: u32 = v412 << 8 as u64;
    let mut v414: u64 = v377
        .wrapping_add(2367 as u64);
    let mut v415: u64 = prefix_read_sized::<1>(ctx, v414);
    let mut v416: u32 = v415 as u32;
    let mut v417: u32 = v416 & 255u32;
    let mut v418: u32 = v392 ^ 50u32;
    let mut v419: u32 = v418 << 1 as u64;
    let mut v420: u32 = v419 & 226u32;
    let mut v421: u32 = v418.wrapping_sub(v420);
    let mut v422: u32 = v421 << 16 as u64;
    let mut v423: u32 = v422.wrapping_add(124846080u32);
    let mut v424: u32 = v423 ^ 124846080u32;
    let mut v425: u32 = v424 & 1610481664u32;
    let mut v426: u64 = v425 as u64;
    let mut v427: u32 = v424.wrapping_add(1199487690u32);
    let mut v428: u32 = v425 << 1 as u64;
    let mut v429: u32 = v427.wrapping_sub(v428);
    let mut v430: u32 = v413.wrapping_add(2210633216u32);
    let mut v431: u32 = v430 ^ 2210633216u32;
    let mut v432: u32 = v431 << 1 as u64;
    let mut v433: u32 = v432 & 477492224u32;
    let mut v434: u32 = v431.wrapping_add(238746121u32);
    let mut v435: u32 = v434.wrapping_sub(v433);
    let mut v436: u32 = v429 ^ 1199487690u32;
    let mut v437: u32 = v435 ^ 238746121u32;
    let mut v438: u32 = v437 | v436;
    let mut v439: u32 = v438 << 1 as u64;
    let mut v440: u32 = v439 & 2880963206u32;
    let mut v441: u32 = v438.wrapping_add(1440481603u32);
    let mut v442: u32 = v441.wrapping_sub(v440);
    let mut v443: u32 = v417 ^ 50u32;
    let mut v444: u32 = v417 << 1 as u64;
    let mut v445: u32 = v444 & 16u32;
    let mut v446: u32 = v443.wrapping_add(1672179208u32);
    let mut v447: u32 = v446.wrapping_sub(v445);
    let mut v448: u32 = v442 ^ 1440481603u32;
    let mut v449: u32 = v447 ^ 1672179208u32;
    let mut v450: u32 = v448 | v449;
    let mut v451: u32 = v450 << 1 as u64;
    let mut v452: u32 = v451 & 12239948u32;
    let mut v453: u32 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 << 8 as u64;
    let mut v455: u64 = v9
        .wrapping_add(18446744073709551280 as u64);
    let mut v456: u64 = prefix_read_sized::<8>(ctx, v455);
    let mut v457: u64 = v456
        .wrapping_add(5978 as u64);
    let mut v458: u64 = prefix_read_sized::<1>(ctx, v457);
    let mut v459: u32 = v458 as u32;
    let mut v460: u32 = v459 & 255u32;
    let mut v461: u32 = v454.wrapping_add(1566713344u32);
    let mut v462: u32 = v461 ^ 1566713344u32;
    let mut v463: u32 = v462 << 1 as u64;
    let mut v464: u32 = v463 & 996469248u32;
    let mut v465: u32 = v462.wrapping_add(498234692u32);
    let mut v466: u32 = v465.wrapping_sub(v464);
    let mut v467: u32 = v460 ^ 50u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 486u32;
    let mut v470: u32 = v467.wrapping_sub(v469);
    let mut v471: u32 = v470.wrapping_add(497585395u32);
    let mut v472: u32 = v466 ^ 498234692u32;
    let mut v473: u32 = v471 ^ 497585395u32;
    let mut v474: u32 = v472 | v473;
    let mut v475: u64 = v474 as u64;
    let mut v476: u64 = v9
        .wrapping_add(18446744073709551304 as u64);
    let mut v477: u64 = prefix_read_sized::<8>(ctx, v476);
    let mut v478: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v479: u64 = prefix_read_sized::<8>(ctx, v478);
    let mut v480: u64 = v479
        .wrapping_add(5811 as u64);
    let mut v481: u64 = prefix_read_sized::<1>(ctx, v480);
    let mut v482: u32 = v481 as u32;
    let mut v483: u32 = v482 & 255u32;
    let mut v484: u32 = v483 ^ 50u32;
    let mut v485: u32 = v484 << 1 as u64;
    let mut v486: u32 = v485 & 466u32;
    let mut v487: u32 = v484.wrapping_sub(v486);
    let mut v488: u32 = v487 << 8 as u64;
    let mut v489: u32 = v471 << 16 as u64;
    let mut v490: u32 = v489 ^ 2364735488u32;
    let mut v491: u32 = v490 << 1 as u64;
    let mut v492: u32 = v491 & 1803419648u32;
    let mut v493: u32 = v490.wrapping_add(1975503262u32);
    let mut v494: u32 = v493.wrapping_sub(v492);
    let mut v495: u32 = v488.wrapping_add(1752033536u32);
    let mut v496: u32 = v495 ^ 1752033536u32;
    let mut v497: u32 = v496 << 1 as u64;
    let mut v498: u32 = v497 & 568053760u32;
    let mut v499: u32 = v496.wrapping_add(1357768812u32);
    let mut v500: u32 = v499.wrapping_sub(v498);
    let mut v501: u64 = v9
        .wrapping_add(18446744073709551552 as u64);
    let mut v502: u64 = prefix_read_sized::<8>(ctx, v501);
    let mut v503: u64 = v502
        .wrapping_add(615 as u64);
    let mut v504: u64 = prefix_read_sized::<1>(ctx, v503);
    let mut v505: u32 = v504 as u32;
    let mut v506: u32 = v505 & 255u32;
    let mut v507: u32 = v494 ^ 1975503262u32;
    let mut v508: u32 = v500 ^ 1357768812u32;
    let mut v509: u32 = v508 | v507;
    let mut v510: u32 = v509 << 1 as u64;
    let mut v511: u32 = v510 & 890360330u32;
    let mut v512: u32 = v509.wrapping_add(445180165u32);
    let mut v513: u32 = v512.wrapping_sub(v511);
    let mut v514: u32 = v506 ^ 50u32;
    let mut v515: u32 = v514 << 1 as u64;
    let mut v516: u32 = v515 & 340u32;
    let mut v517: u32 = v514.wrapping_add(983484842u32);
    let mut v518: u32 = v517.wrapping_sub(v516);
    let mut v519: u64 = v9
        .wrapping_add(18446744073709550248 as u64);
    prefix_write_sized::<8>(ctx, v519, v477);
    let mut v521: u64 = v477
        .wrapping_add(4749 as u64);
    let mut v522: u64 = prefix_read_sized::<1>(ctx, v521);
    let mut v523: u64 = v522 & (255 as u64);
    let mut v524: u32 = v513 ^ 445180165u32;
    let mut v525: u32 = v518 ^ 983484842u32;
    let mut v526: u32 = v524 | v525;
    let mut v527: u32 = v526 << 1 as u64;
    let mut v528: u32 = v527 & 16118918u32;
    let mut v529: u32 = v526.wrapping_sub(v528);
    let mut v530: u32 = v529 << 8 as u64;
    let mut v531: u32 = v530.wrapping_add(2063221504u32);
    let mut v532: u32 = v531 ^ 2063221504u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 = v533 & 3341210624u32;
    let mut v535: u32 = v532.wrapping_add(1670605351u32);
    let mut v536: u32 = v535.wrapping_sub(v534);
    let mut v537: u64 = v523 ^ (50 as u64);
    let mut v538: u64 = v537 << 1 as u64;
    let mut v539: u64 = v538 & (278 as u64);
    let mut v540: u64 = v537.wrapping_sub(v539);
    let mut v541: u32 = v540 as u32;
    let mut v542: u32 = v541.wrapping_add(513970315u32);
    let mut v543: u32 = v243 << 1 as u64;
    let mut v544: u64 = v543 as u64;
    prefix_write_sized::<4>(ctx, v245, v544);
    let mut v546: u32 = v536 ^ 1670605351u32;
    let mut v547: u32 = v542 ^ 513970315u32;
    let mut v548: u32 = v546 | v547;
    let mut v549: u64 = v548 as u64;
    let mut v550: u64 = v14 << 32 as u64;
    let mut v551: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v552: u64 = (v550 as i64 >> 30 as u64)
        as u64;
    let mut v553: u64 = v552.wrapping_add(v551);
    let mut v554: u64 = prefix_read_sized::<4>(ctx, v553);
    let mut v555: u64 = v554 << 32 as u64;
    let mut v556: u64 = (v555 as i64 >> 32 as u64)
        as u64;
    let mut v557: u64 = p1
        .wrapping_add(3009649 as u64);
    let mut v558: u64 = v556.wrapping_add(v557);
    let mut v559: u8 = ((v558 < v557) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v560: u64 = (18446744073706541966 as u64)
        .wrapping_sub(p1);
    let mut v561: u64 = v560 ^ v556;
    let mut v562: u64 = v558 ^ v557;
    let mut v563: u64 = v562 & v561;
    let mut v564: u8 = ((v558 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v565: u8 = v558 as u8;
    let mut v566: u8 = (v565 as u64 >> 4 as u64)
        as u8;
    let mut v567: u8 = v566 ^ v565;
    let mut v568: u8 = (v567 as u64 >> 2 as u64)
        as u8;
    let mut v569: u8 = v568 ^ v567;
    let mut v570: u8 = (v569 as u64 >> 1 as u64)
        as u8;
    let mut v571: u8 = v570 ^ v569;
    let mut v572: u32 = v305 << 1 as u64;
    let mut v573: u64 = v572 as u64;
    prefix_write_sized::<4>(ctx, v50, v573);
    let mut v575: u32 = v315 << 1 as u64;
    let mut v576: u64 = v575 as u64;
    prefix_write_sized::<4>(ctx, v43, v576);
    let mut v578: u32 = v401 << 1 as u64;
    let mut v579: u64 = v578 as u64;
    prefix_write_sized::<4>(ctx, v153, v579);
    let mut v581: u32 = v474 << 1 as u64;
    let mut v582: u64 = v581 as u64;
    prefix_write_sized::<4>(ctx, v55, v582);
    let mut v584: u32 = v548 << 1 as u64;
    let mut v585: u64 = v584 as u64;
    prefix_write_sized::<4>(ctx, v238, v585);
    let mut v587: u64 = p1
        .wrapping_add(3011712 as u64);
    let mut v588: u64 = v558.wrapping_sub(p1);
    *p0 = 1686300258 as u64;
    *v0 = v426;
    *v1 = v587;
    *v3 = v201;
    *v5 = v558;
    *v6 = v551;
    *v8 = v9;
    *v10 = v11;
    *v12 = v551;
    *v13 = v306;
    *v15 = v475;
    *v17 = v549;
    *v18 = v316;
    *v20 = v402;
    *v22 = v126;
    *v23 = v244;
    let mut v605: u8 = v571 << 2 as u64;
    let mut v606: u8 = v605 & 4u8;
    let mut v607: u8 = v559;
    let mut v608: u8 = v606 | v607;
    let mut v609: u8 = v608 ^ 4u8;
    let mut v610: u64 = v609 as u64;
    let mut v611: u64 = (if v564 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v612: u64 = v558 >> 56 as u64;
    let mut v613: u64 = v612 & (128 as u64);
    let mut v614: u64 = v563 >> 52 as u64;
    let mut v615: u64 = v614 & (2048 as u64);
    let mut v616: u64 = v613 | v611;
    let mut v617: u64 = v616 | v615;
    let mut v618: u64 = v617 | v610;
    *v25 = v618;
    *v26 = 2245 as u64;
    return v588;
}
