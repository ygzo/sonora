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
pub(crate) unsafe fn temari_spc_key_setup_2c6bc1(ctx: *mut super::prefix_context, 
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
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: u32 = v0 as u32;
    let mut v8: u32 = v7 ^ 1733673287u32;
    let mut v9: u32 = v8.wrapping_mul(5621u32);
    let mut v10: u32 = v9 ^ 3084876799u32;
    let mut v11: u32 = v8.wrapping_mul(11242u32);
    let mut v12: u32 = v11 & 1874786302u32;
    let mut v13: u32 = v8.wrapping_mul(6419u32);
    let mut v14: u32 = v13 ^ 2147466043u32;
    let mut v15: u32 = v8.wrapping_mul(12838u32);
    let mut v16: u32 = v15 & 4294932086u32;
    let mut v17: u32 = v10.wrapping_add(1236284357u32);
    let mut v18: u32 = v17.wrapping_add(v12);
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = v19
        .wrapping_mul(2859588109 as u64);
    let mut v21: u64 = v20 >> 44 as u64;
    let mut v22: u32 = v21 as u32;
    let mut v23: u32 = v22.wrapping_mul(4294961144u32);
    let mut v24: u32 = v23.wrapping_add(v18);
    let mut v25: u64 = v24 as u64;
    let mut v26: u64 = v2
        .wrapping_add(18446744073709551304 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27.wrapping_add(v25);
    let mut v29: u64 = prefix_read_sized::<1>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u32 = v30 & 255u32;
    let mut v32: u32 = v31 ^ 3220115416u32;
    let mut v33: u32 = v30 << 1 as u64;
    let mut v34: u32 = v33 & 468u32;
    let mut v35: u32 = v34 ^ 68u32;
    let mut v36: u32 = v35.wrapping_add(v32);
    let mut v37: u32 = v36.wrapping_mul(5621u32);
    let mut v38: u32 = v37.wrapping_add(3032834032u32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u64 = v39
        .wrapping_mul(2859588109 as u64);
    let mut v41: u64 = v40 >> 44 as u64;
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v42.wrapping_mul(4294961144u32);
    let mut v44: u32 = v43.wrapping_add(v38);
    let mut v45: u64 = v44 as u64;
    let mut v46: u32 = v14.wrapping_add(2183717251u32);
    let mut v47: u32 = v46.wrapping_add(v16);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v48
        .wrapping_mul(125400505 as u64);
    let mut v50: u64 = v49 >> 40 as u64;
    let mut v51: u32 = v50 as u32;
    let mut v52: u32 = v51.wrapping_mul(4294958528u32);
    let mut v53: u32 = v52.wrapping_add(v47);
    let mut v54: u64 = v53 as u64;
    let mut v55: u64 = v27.wrapping_add(v45);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v2
        .wrapping_add(18446744073709551096 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v54 << 2 as u64;
    let mut v60: u64 = v59.wrapping_add(v58);
    prefix_write_sized::<4>(ctx, v60, 1307565876 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v63: u32 = v7 << 1 as u64;
    let mut v64: u32 = v63 ^ 3467346574u32;
    let mut v65: u32 = v64 << 1 as u64;
    let mut v66: u32 = v65 & 15752u32;
    let mut v67: u32 = v64.wrapping_add(7876u32);
    let mut v68: u32 = v67.wrapping_sub(v66);
    let mut v69: u32 = v68 & 11284u32;
    let mut v70: u32 = v69 ^ 1027388411u32;
    let mut v71: u32 = v69 << 1 as u64;
    let mut v72: u32 = v71 ^ 6152u32;
    let mut v73: u32 = v7 ^ 1733678925u32;
    let mut v74: u32 = v73.wrapping_add(3267575809u32);
    let mut v75: u32 = v74.wrapping_add(v70);
    let mut v76: u32 = v75.wrapping_add(v72);
    let mut v77: u32 = v76 ^ 1474296179u32;
    let mut v78: u32 = v76 << 1 as u64;
    let mut v79: u32 = v78 & 2948592358u32;
    let mut v80: u32 = v79.wrapping_add(v77);
    let mut v81: u32 = v80.wrapping_mul(6419u32);
    let mut v82: u32 = v81.wrapping_add(2600747383u32);
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = v83
        .wrapping_mul(125400505 as u64);
    let mut v85: u64 = v84 >> 40 as u64;
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = v86.wrapping_mul(4294958528u32);
    let mut v88: u32 = v87.wrapping_add(v82);
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = v62
        .wrapping_add(4036 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u64 = v91 & (255 as u64);
    let mut v93: u64 = v2
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<8>(ctx, v93, v92);
    let mut v95: u64 = v62
        .wrapping_add(4256 as u64);
    let mut v96: u64 = prefix_read_sized::<1>(ctx, v95);
    let mut v97: u64 = v96 & (255 as u64);
    let mut v98: u64 = v2
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v98, v97);
    let mut v100: u64 = v62
        .wrapping_add(3027 as u64);
    let mut v101: u64 = prefix_read_sized::<1>(ctx, v100);
    let mut v102: u64 = v101 & (255 as u64);
    let mut v103: u64 = v2
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v103, v102);
    let mut v105: u64 = v62
        .wrapping_add(1874 as u64);
    let mut v106: u64 = prefix_read_sized::<1>(ctx, v105);
    let mut v107: u64 = v106 & (255 as u64);
    let mut v108: u64 = v2
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v108, v107);
    let mut v110: u64 = v62
        .wrapping_add(3634 as u64);
    let mut v111: u64 = prefix_read_sized::<1>(ctx, v110);
    let mut v112: u64 = v111 & (255 as u64);
    let mut v113: u64 = v2
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v113, v112);
    let mut v115: u64 = v2
        .wrapping_add(18446744073709551552 as u64);
    let mut v116: u64 = prefix_read_sized::<8>(ctx, v115);
    let mut v117: u64 = v116
        .wrapping_add(5500 as u64);
    let mut v118: u64 = prefix_read_sized::<1>(ctx, v117);
    let mut v119: u64 = v118 & (255 as u64);
    let mut v120: u64 = v2
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v120, v119);
    let mut v122: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v123: u64 = v89 << 2 as u64;
    let mut v124: u64 = v123.wrapping_add(v122);
    let mut v125: u64 = prefix_read_sized::<1>(ctx, v124);
    let mut v126: u64 = v62
        .wrapping_add(3232 as u64);
    let mut v127: u64 = prefix_read_sized::<1>(ctx, v126);
    let mut v128: u64 = v127 & (255 as u64);
    let mut v129: u64 = v2
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v129, v128);
    let mut v131: u64 = v62
        .wrapping_add(5538 as u64);
    let mut v132: u64 = prefix_read_sized::<1>(ctx, v131);
    let mut v133: u64 = v132 & (255 as u64);
    let mut v134: u64 = v2
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v134, v133);
    let mut v136: u64 = v62
        .wrapping_add(3156 as u64);
    let mut v137: u64 = prefix_read_sized::<1>(ctx, v136);
    let mut v138: u64 = v137 & (255 as u64);
    let mut v139: u64 = v2
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v139, v138);
    let mut v141: u64 = v62
        .wrapping_add(1161 as u64);
    let mut v142: u64 = prefix_read_sized::<1>(ctx, v141);
    let mut v143: u64 = v142 & (255 as u64);
    let mut v144: u64 = v2
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v144, v143);
    let mut v146: u64 = v62
        .wrapping_add(4423 as u64);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u64 = v147 & (255 as u64);
    let mut v149: u64 = v2
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<8>(ctx, v149, v148);
    let mut v151: u64 = v62
        .wrapping_add(2625 as u64);
    let mut v152: u64 = prefix_read_sized::<1>(ctx, v151);
    let mut v153: u64 = v62
        .wrapping_add(3740 as u64);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u64 = v154 & (255 as u64);
    let mut v156: u64 = v2
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<8>(ctx, v156, v155);
    let mut v158: u64 = v62
        .wrapping_add(5773 as u64);
    let mut v159: u64 = prefix_read_sized::<1>(ctx, v158);
    let mut v160: u64 = v2
        .wrapping_add(18446744073709551280 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v162: u64 = v161
        .wrapping_add(774 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u64 = v2
        .wrapping_add(18446744073709551472 as u64);
    let mut v165: u64 = prefix_read_sized::<8>(ctx, v164);
    let mut v166: u64 = v165
        .wrapping_add(6084 as u64);
    let mut v167: u64 = prefix_read_sized::<1>(ctx, v166);
    let mut v168: u64 = v167 & (255 as u64);
    let mut v169: u64 = v2
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v169, v168);
    let mut v171: u64 = v2
        .wrapping_add(18446744073709551536 as u64);
    prefix_write_sized::<8>(ctx, v171, v62);
    let mut v173: u8 = v56 as u8;
    let mut v174: u8 = v173 & 1u8;
    let mut v175: u64 = v163 & (255 as u64);
    let mut v176: u64 = v159 & (255 as u64);
    let mut v177: u64 = v152 & (255 as u64);
    let mut v178: u64 = v125 & (255 as u64);
    let mut v179: u32 = v15 & 4177001958u32;
    let mut v180: u32 = v13 ^ 4235984627u32;
    let mut v181: u32 = v180.wrapping_add(95198667u32);
    let mut v182: u32 = v181.wrapping_add(v179);
    let mut v183: u64 = v182 as u64;
    let mut v184: u64 = v183
        .wrapping_mul(125400505 as u64);
    let mut v185: u64 = v184 >> 40 as u64;
    let mut v186: u32 = v185 as u32;
    let mut v187: u32 = v186.wrapping_mul(4294958528u32);
    let mut v188: u32 = v187.wrapping_add(v182);
    let mut v189: u64 = v188 as u64;
    let mut v190: u64 = v56 & (255 as u64);
    let mut v191: u64 = v190 ^ (50 as u64);
    let mut v192: u64 = v8 as u64;
    let mut v193: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v194: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v195: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v196: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v197: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v198: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v199: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v200: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v201: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v202: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v203: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v204: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v205: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v206: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v122;
    *v206 = v45;
    *v205 = v168;
    *v204 = v178;
    *v203 = v62;
    *v202 = v189;
    *v1 = v2;
    *v3 = v4;
    *v201 = v191;
    *v200 = v89;
    *v199 = v192;
    *v5 = v6;
    *v198 = v176;
    *v197 = v177;
    *v196 = v190;
    *v195 = v175;
    let mut v223: u8 = v174.wrapping_mul(68u8);
    let mut v224: u8 = v223 ^ 68u8;
    let mut v225: u64 = v224 as u64;
    *v194 = v225;
    *v193 = 2245 as u64;
    let mut v228: u8 = ((v174 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v229: u64 = (if v228 as i32 != 0 {
        2911792 as u64
    } else {
        2911778 as u64
    }) as u64;
    return v229;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e22(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = v8
        .wrapping_add(5163 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v34 ^ v6;
    let mut v36: u8 = v35 as u8;
    let mut v37: u8 = v36 ^ 10u8;
    let mut v38: u8 = ((v36 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = (v36 as u64 >> 4 as u64) as u8;
    let mut v40: u8 = v37 ^ v39;
    let mut v41: u8 = (v40 as u64 >> 2 as u64) as u8;
    let mut v42: u8 = v41 ^ v40;
    let mut v43: u8 = (v42 as u64 >> 1 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u64 = v6
        & (18446744073709551360 as u64);
    let mut v46: u64 = v37 as u64;
    let mut v47: u64 = v45 | v46;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v47;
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
    *v29 = v30;
    let mut v64: u8 = v44 << 2 as u64;
    let mut v65: u8 = v64 & 4u8;
    let mut v66: u8 = v65 ^ 4u8;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = (if v38 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v69: u64 = v35 & (128 as u64);
    let mut v70: u64 = v68 | v69;
    let mut v71: u64 = v70 | v67;
    *v31 = v71;
    *v32 = 2245 as u64;
    return 2911795 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e30(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2911795 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e33(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 12u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v6 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v14 << 2 as u64;
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v12 & (4294967042 as u64);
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
    let mut v56: u64 = v45 & (4294966788 as u64);
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v61 = v43;
    *v60 = v56;
    *v1 = v57;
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
    let mut v78: u8 = v53 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v55;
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
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v59 = v88;
    *v58 = 2245 as u64;
    let mut v91: u64 = (if v54 as i32 != 0 {
        2911872 as u64
    } else {
        2911848 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e68(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2911875 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e80(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2911875 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6e83(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 12u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v6 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v14 << 2 as u64;
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v24 & (4294967044 as u64);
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v61 = v56;
    *v60 = v43;
    *v1 = v57;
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
    let mut v78: u8 = v53 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v55;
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
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v59 = v88;
    *v58 = 2245 as u64;
    let mut v91: u64 = (if v54 as i32 != 0 {
        2911952 as u64
    } else {
        2911928 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6eb8(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2911955 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6ed0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2911955 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6ed3(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 12u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v8 << 2 as u64;
    let mut v38: u64 = v37.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v16 << 2 as u64;
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v26 & (8 as u64);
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
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v41;
    *v1 = v2;
    *v50 = v36;
    *v3 = v47;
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
    *v27 = v28;
    let mut v67: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v67;
    *v48 = 2245 as u64;
    let mut v70: u64 = (if v46 as i32 != 0 {
        2912032 as u64
    } else {
        2912005 as u64
    }) as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f05(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2912035 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f20(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2912035 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f23(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 12u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v6 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v14 << 2 as u64;
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v12 & (4294967056 as u64);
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
    let mut v55: u8 = (((v44 as i32) < v46 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u64 = v45 & (4294966816 as u64);
    let mut v57: u64 = v42 & (255 as u64);
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v61: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v61 = v56;
    *v60 = v43;
    *v1 = v57;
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
    let mut v78: u8 = v53 << 2 as u64;
    let mut v79: u8 = v78 & 4u8;
    let mut v80: u8 = v55;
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
    let mut v87: u64 = v84 | v86;
    let mut v88: u64 = v87 | v83;
    *v59 = v88;
    *v58 = 2245 as u64;
    let mut v91: u64 = (if v54 as i32 != 0 {
        2912112 as u64
    } else {
        2912088 as u64
    }) as u64;
    return v91;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f58(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2912115 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f70(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2912115 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6f73(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 12u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v8 << 2 as u64;
    let mut v38: u64 = v37.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v16 << 2 as u64;
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v14
        & (18446744073709551392 as u64);
    let mut v46: u8 = v45 as u8;
    let mut v47: u64 = v14 << 1 as u64;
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
    let mut v62: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v41;
    *v1 = v2;
    *v62 = v48;
    *v3 = v59;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v45;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v79: u8 = v56 << 2 as u64;
    let mut v80: u8 = v79 & 4u8;
    let mut v81: u8 = v58;
    let mut v82: u8 = v80 | v81;
    let mut v83: u8 = v82 ^ 4u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u8 = v50 & 128u8;
    let mut v87: u64 = v86 as u64;
    let mut v88: u64 = v85 | v87;
    let mut v89: u64 = v88 | v84;
    *v61 = v89;
    *v60 = 2245 as u64;
    let mut v92: u64 = (if v57 as i32 != 0 {
        2912192 as u64
    } else {
        2912168 as u64
    }) as u64;
    return v92;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6fa8(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2912195 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6fc0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2912195 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6fc3(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 12u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = v31.wrapping_add(1307565876u32);
    let mut v35: u32 = v34.wrapping_sub(v33);
    let mut v36: u64 = v35 as u64;
    let mut v37: u64 = v8 << 2 as u64;
    let mut v38: u64 = v37.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v38, v36);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v16 << 2 as u64;
    let mut v43: u64 = v41.wrapping_add(v42);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v26 & (64 as u64);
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
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v41;
    *v1 = v2;
    *v50 = v36;
    *v3 = v47;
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
    *v27 = v28;
    let mut v67: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v49 = v67;
    *v48 = 2245 as u64;
    let mut v70: u64 = (if v46 as i32 != 0 {
        2912272 as u64
    } else {
        2912245 as u64
    }) as u64;
    return v70;
}
pub(crate) unsafe fn temari_spc_key_setup_2c6ff5(ctx: *mut super::prefix_context, 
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
        .wrapping_add(1977 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v5;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 10u8;
    let mut v39: u8 = ((v37 as i32
        == 10 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v41: u8 = v38 ^ v40;
    let mut v42: u8 = (v41 as u64 >> 2 as u64) as u8;
    let mut v43: u8 = v42 ^ v41;
    let mut v44: u8 = (v43 as u64 >> 1 as u64) as u8;
    let mut v45: u8 = v44 ^ v43;
    let mut v46: u64 = v5
        & (18446744073709551360 as u64);
    let mut v47: u64 = v38 as u64;
    let mut v48: u64 = v46 | v47;
    *p0 = v0;
    *v1 = v2;
    *v3 = v33;
    *v4 = v48;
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
    return 2912275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7010(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 56u8;
    let mut v6: u8 = ((v4 as i32
        == 56 as u64 as u8 as i32)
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
    return 2912275 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7013(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 12u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = 0u32.wrapping_sub(v31);
    let mut v33: u32 = v29.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v6 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v14 << 2 as u64;
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u8 = v24 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = ((v44 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v43 & (255 as u64);
    let mut v53: u64 = v32 as u64;
    let mut v54: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v55: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v56: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v52;
    *v57 = v40;
    *v56 = v35;
    *v1 = v53;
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
    let mut v74: u8 = v50 << 2 as u64;
    let mut v75: u8 = v74 & 4u8;
    let mut v76: u8 = v75 ^ 4u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v51 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v24 & (128 as u64);
    let mut v80: u64 = v78 | v79;
    let mut v81: u64 = v80 | v77;
    *v55 = v81;
    *v54 = 2245 as u64;
    let mut v84: u8 = (((v44 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v85: u64 = (if v84 as i32 != 0 {
        2911040 as u64
    } else {
        2912324 as u64
    }) as u64;
    return v85;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7044(ctx: *mut super::prefix_context, 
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
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: u8 = v0 as u8;
    let mut v4: u8 = v3 ^ 56u8;
    let mut v5: u8 = ((v3 as i32
        == 56 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v6: u8 = (v4 as u64 >> 4 as u64) as u8;
    let mut v7: u8 = v6 ^ v4;
    let mut v8: u8 = (v7 as u64 >> 2 as u64) as u8;
    let mut v9: u8 = v8 ^ v7;
    let mut v10: u8 = (v9 as u64 >> 1 as u64) as u8;
    let mut v11: u8 = v10 ^ v9;
    let mut v12: u64 = v0
        & (18446744073709551360 as u64);
    let mut v13: u64 = v4 as u64;
    let mut v14: u64 = v12 | v13;
    *p0 = v14;
    let mut v16: u8 = v11 << 2 as u64;
    let mut v17: u8 = v16 & 4u8;
    let mut v18: u8 = v17 ^ 4u8;
    let mut v19: u64 = v18 as u64;
    let mut v20: u64 = (if v5 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v21: u64 = v0 & (128 as u64);
    let mut v22: u64 = v20 | v21;
    let mut v23: u64 = v22 | v19;
    *v1 = v23;
    *v2 = 2245 as u64;
    return 2911055 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c704e(ctx: *mut super::prefix_context, 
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
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v7: u64 = *v6;
    let mut v8: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v9: u64 = *v8;
    let mut v10: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v11: u64 = *v10;
    let mut v12: u64 = v1
        .wrapping_add(18446744073709540728 as u64);
    let mut v13: u64 = prefix_read_sized::<8>(ctx, v12);
    let mut v14: u64 = v1
        .wrapping_add(18446744073709551408 as u64);
    let mut v15: u64 = prefix_read_sized::<4>(ctx, v14);
    let mut v16: u64 = v13.wrapping_sub(v15);
    let mut v17: u64 = v16 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v12, v17);
    let mut v19: u64 = v1
        .wrapping_add(18446744073709540648 as u64);
    let mut v20: u64 = prefix_read_sized::<8>(ctx, v19);
    let mut v21: u64 = v1
        .wrapping_add(18446744073709551360 as u64);
    let mut v22: u64 = prefix_read_sized::<4>(ctx, v21);
    let mut v23: u64 = v20.wrapping_sub(v22);
    let mut v24: u64 = v23 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v19, v24);
    let mut v26: u64 = v1
        .wrapping_add(18446744073709550264 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v1
        .wrapping_add(18446744073709551328 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u32 = v7 as u32;
    let mut v34: u32 = v33 ^ 50u32;
    let mut v35: u32 = v34 << 1 as u64;
    let mut v36: u32 = v35 & 104u32;
    let mut v37: u32 = v34.wrapping_sub(v36);
    let mut v38: u32 = v11 as u32;
    let mut v39: u32 = v38 ^ 50u32;
    let mut v40: u32 = v39 << 1 as u64;
    let mut v41: u32 = v40 & 150u32;
    let mut v42: u32 = v39.wrapping_sub(v41);
    let mut v43: u32 = v37 << 16 as u64;
    let mut v44: u32 = v43.wrapping_add(322174976u32);
    let mut v45: u32 = v44 ^ 322174976u32;
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 159252480u32;
    let mut v48: u32 = v45.wrapping_add(79646877u32);
    let mut v49: u32 = v48.wrapping_sub(v47);
    let mut v50: u32 = v42 << 8 as u64;
    let mut v51: u32 = v50.wrapping_add(4035463936u32);
    let mut v52: u32 = v51 ^ 4035463936u32;
    let mut v53: u32 = v52 << 1 as u64;
    let mut v54: u32 = v53 & 2860098048u32;
    let mut v55: u32 = v52.wrapping_add(1430049033u32);
    let mut v56: u32 = v55.wrapping_sub(v54);
    let mut v57: u32 = v49 ^ 79646877u32;
    let mut v58: u32 = v56 ^ 1430049033u32;
    let mut v59: u32 = v58 | v57;
    let mut v60: u32 = v59 << 1 as u64;
    let mut v61: u32 = v60 & 1108910530u32;
    let mut v62: u32 = v59.wrapping_add(554455265u32);
    let mut v63: u32 = v62.wrapping_sub(v61);
    let mut v64: u64 = v1
        .wrapping_add(18446744073709551368 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u32 = v65 as u32;
    let mut v67: u32 = v66 ^ 50u32;
    let mut v68: u32 = v67 << 1 as u64;
    let mut v69: u32 = v68 & 290u32;
    let mut v70: u32 = v67.wrapping_add(1240562065u32);
    let mut v71: u32 = v70.wrapping_sub(v69);
    let mut v72: u32 = v63 ^ 554455265u32;
    let mut v73: u32 = v71 ^ 1240562065u32;
    let mut v74: u32 = v72 | v73;
    let mut v75: u32 = v74 << 1 as u64;
    let mut v76: u32 = v75 & 2216550u32;
    let mut v77: u32 = v74.wrapping_sub(v76);
    let mut v78: u32 = v77 << 8 as u64;
    let mut v79: u32 = v78.wrapping_add(283718400u32);
    let mut v80: u32 = v79 ^ 283718400u32;
    let mut v81: u32 = v80 << 1 as u64;
    let mut v82: u32 = v81 & 1764776960u32;
    let mut v83: u32 = v80.wrapping_add(882388611u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v86: u64 = prefix_read_sized::<8>(ctx, v85);
    let mut v87: u32 = v86 as u32;
    let mut v88: u32 = v87 ^ 50u32;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u32 = v89 & 4294967248u32;
    let mut v91: u32 = v88.wrapping_add(1432207848u32);
    let mut v92: u32 = v91.wrapping_sub(v90);
    let mut v93: u32 = v84 ^ 882388611u32;
    let mut v94: u32 = v92 ^ 1432207848u32;
    let mut v95: u32 = v93 | v94;
    let mut v96: u64 = v95 as u64;
    let mut v97: u64 = v1
        .wrapping_add(18446744073709547576 as u64);
    prefix_write_sized::<8>(ctx, v97, v96);
    let mut v99: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v100: u64 = prefix_read_sized::<8>(ctx, v99);
    let mut v101: u64 = v1
        .wrapping_add(18446744073709551424 as u64);
    let mut v102: u64 = prefix_read_sized::<8>(ctx, v101);
    let mut v103: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v104: u64 = prefix_read_sized::<8>(ctx, v103);
    let mut v105: u32 = v104 as u32;
    let mut v106: u32 = v105 ^ 50u32;
    let mut v107: u32 = v106 << 1 as u64;
    let mut v108: u32 = v107 & 65518u32;
    let mut v109: u32 = v106.wrapping_sub(v108);
    let mut v110: u32 = v109 << 16 as u64;
    let mut v111: u64 = v1
        .wrapping_add(18446744073709551416 as u64);
    let mut v112: u64 = prefix_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v112 & (4294967295 as u64);
    let mut v114: u64 = v113 ^ (50 as u64);
    let mut v115: u64 = v114 << 1 as u64;
    let mut v116: u64 = v115 & (64 as u64);
    let mut v117: u64 = v114.wrapping_sub(v116);
    let mut v118: u32 = v117 as u32;
    let mut v119: u32 = v118.wrapping_add(1291564576u32);
    let mut v120: u64 = v1
        .wrapping_add(18446744073709551400 as u64);
    let mut v121: u64 = prefix_read_sized::<8>(ctx, v120);
    let mut v122: u64 = v1
        .wrapping_add(18446744073709551512 as u64);
    let mut v123: u64 = prefix_read_sized::<8>(ctx, v122);
    let mut v124: u32 = v123 as u32;
    let mut v125: u32 = v124 ^ 50u32;
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126 & 170u32;
    let mut v128: u32 = v125.wrapping_sub(v127);
    let mut v129: u32 = v128 << 16 as u64;
    let mut v130: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v131: u64 = prefix_read_sized::<8>(ctx, v130);
    let mut v132: u32 = v131 as u32;
    let mut v133: u32 = v132 ^ 50u32;
    let mut v134: u32 = v133 << 1 as u64;
    let mut v135: u32 = v134 & 42u32;
    let mut v136: u32 = v133.wrapping_sub(v135);
    let mut v137: u32 = v136 << 8 as u64;
    let mut v138: u32 = v110.wrapping_add(737607680u32);
    let mut v139: u32 = v138 ^ 737607680u32;
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 4032692224u32;
    let mut v142: u32 = v139.wrapping_add(2016371006u32);
    let mut v143: u32 = v142.wrapping_sub(v141);
    let mut v144: u32 = v137.wrapping_add(2092832000u32);
    let mut v145: u32 = v144 ^ 2092832000u32;
    let mut v146: u32 = v145 << 1 as u64;
    let mut v147: u32 = v146 & 2696540160u32;
    let mut v148: u32 = v145.wrapping_add(1348270092u32);
    let mut v149: u32 = v148.wrapping_sub(v147);
    let mut v150: u32 = v143 ^ 2016371006u32;
    let mut v151: u32 = v149 ^ 1348270092u32;
    let mut v152: u32 = v151 | v150;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 2894511318u32;
    let mut v155: u32 = v152.wrapping_add(1447255659u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v157);
    let mut v159: u64 = v158 ^ (50 as u64);
    let mut v160: u64 = v158 << 1 as u64;
    let mut v161: u64 = v160 & (128 as u64);
    let mut v162: u64 = v159.wrapping_sub(v161);
    let mut v163: u32 = v162 as u32;
    let mut v164: u32 = v163 << 8 as u64;
    let mut v165: u64 = v1
        .wrapping_add(18446744073709551504 as u64);
    let mut v166: u64 = prefix_read_sized::<8>(ctx, v165);
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v167 ^ 50u32;
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 4294967214u32;
    let mut v171: u32 = v168.wrapping_add(1589095383u32);
    let mut v172: u32 = v171.wrapping_sub(v170);
    let mut v173: u32 = v156 ^ 1447255659u32;
    let mut v174: u32 = v172 ^ 1589095383u32;
    let mut v175: u32 = v173 | v174;
    let mut v176: u32 = v175 << 1 as u64;
    let mut v177: u32 = v176 & 10447340u32;
    let mut v178: u32 = v175.wrapping_sub(v177);
    let mut v179: u32 = v178 << 8 as u64;
    let mut v180: u32 = v129.wrapping_add(693436416u32);
    let mut v181: u32 = v180 ^ 693436416u32;
    let mut v182: u32 = v181 << 1 as u64;
    let mut v183: u32 = v182 & 2476867584u32;
    let mut v184: u32 = v181.wrapping_add(1238485997u32);
    let mut v185: u32 = v184.wrapping_sub(v183);
    let mut v186: u32 = v164.wrapping_add(3657908224u32);
    let mut v187: u32 = v186 ^ 3657908224u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 2327205376u32;
    let mut v190: u32 = v187.wrapping_add(1163602895u32);
    let mut v191: u32 = v190.wrapping_sub(v189);
    let mut v192: u32 = v185 ^ 1238485997u32;
    let mut v193: u32 = v191 ^ 1163602895u32;
    let mut v194: u32 = v193 | v192;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 799656038u32;
    let mut v197: u32 = v194.wrapping_add(399828019u32);
    let mut v198: u32 = v197.wrapping_sub(v196);
    let mut v199: u32 = v179.wrapping_add(3484743168u32);
    let mut v200: u32 = v199 ^ 3484743168u32;
    let mut v201: u32 = v200 << 1 as u64;
    let mut v202: u32 = v201 & 1324403712u32;
    let mut v203: u32 = v200.wrapping_add(662201905u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u64 = v1
        .wrapping_add(18446744073709551528 as u64);
    let mut v206: u64 = prefix_read_sized::<8>(ctx, v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v207 ^ 50u32;
    let mut v209: u32 = v207 << 1 as u64;
    let mut v210: u32 = v209 & 130u32;
    let mut v211: u32 = v208.wrapping_add(2129243201u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v198 ^ 399828019u32;
    let mut v214: u32 = v212 ^ 2129243201u32;
    let mut v215: u32 = v213 | v214;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 = v216 & 6547794u32;
    let mut v218: u32 = v215.wrapping_sub(v217);
    let mut v219: u32 = v218 << 8 as u64;
    let mut v220: u32 = v219.wrapping_add(838117632u32);
    let mut v221: u32 = v220 ^ 838117632u32;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 2524186624u32;
    let mut v224: u32 = v221.wrapping_add(1262093498u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u32 = v204 ^ 662201905u32;
    let mut v227: u32 = v119 ^ 1291564576u32;
    let mut v228: u32 = v226 | v227;
    let mut v229: u64 = v228 as u64;
    let mut v230: u64 = v1
        .wrapping_add(18446744073709547200 as u64);
    prefix_write_sized::<8>(ctx, v230, v229);
    let mut v232: u64 = v1
        .wrapping_add(18446744073709551544 as u64);
    let mut v233: u64 = prefix_read_sized::<8>(ctx, v232);
    let mut v234: u32 = v233 as u32;
    let mut v235: u32 = v234 ^ 50u32;
    let mut v236: u32 = v234 << 1 as u64;
    let mut v237: u32 = v236 & 4294967184u32;
    let mut v238: u32 = v235.wrapping_add(1052780232u32);
    let mut v239: u32 = v238.wrapping_sub(v237);
    let mut v240: u32 = v225 ^ 1262093498u32;
    let mut v241: u32 = v239 ^ 1052780232u32;
    let mut v242: u32 = v240 | v241;
    let mut v243: u64 = v242 as u64;
    let mut v244: u64 = v1
        .wrapping_add(18446744073709550568 as u64);
    prefix_write_sized::<8>(ctx, v244, v243);
    let mut v246: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v247: u64 = prefix_read_sized::<8>(ctx, v246);
    let mut v248: u64 = v247
        .wrapping_add(797 as u64);
    let mut v249: u64 = prefix_read_sized::<1>(ctx, v248);
    let mut v250: u64 = v249 & (255 as u64);
    let mut v251: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v252: u64 = prefix_read_sized::<8>(ctx, v251);
    let mut v253: u64 = v252
        .wrapping_add(3816 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255 & 255u32;
    let mut v257: u64 = v252
        .wrapping_add(3725 as u64);
    let mut v258: u64 = prefix_read_sized::<1>(ctx, v257);
    let mut v259: u32 = v258 as u32;
    let mut v260: u32 = v259 & 255u32;
    let mut v261: u64 = v252
        .wrapping_add(1146 as u64);
    let mut v262: u64 = prefix_read_sized::<1>(ctx, v261);
    let mut v263: u32 = v262 as u32;
    let mut v264: u32 = v263 & 255u32;
    let mut v265: u64 = v250 ^ (50 as u64);
    let mut v266: u64 = v249 << 1 as u64;
    let mut v267: u64 = v266 & (130 as u64);
    let mut v268: u64 = v265.wrapping_sub(v267);
    let mut v269: u32 = v268 as u32;
    let mut v270: u32 = v269 << 16 as u64;
    let mut v271: u32 = v260 ^ 50u32;
    let mut v272: u32 = v271 << 1 as u64;
    let mut v273: u32 = v272 & 64u32;
    let mut v274: u32 = v271.wrapping_sub(v273);
    let mut v275: u32 = v274 << 8 as u64;
    let mut v276: u32 = v270.wrapping_add(3259039744u32);
    let mut v277: u32 = v276 ^ 3259039744u32;
    let mut v278: u32 = v277 << 1 as u64;
    let mut v279: u32 = v278 & 1943404544u32;
    let mut v280: u32 = v277.wrapping_add(2045498153u32);
    let mut v281: u32 = v280.wrapping_sub(v279);
    let mut v282: u32 = v275.wrapping_add(987045888u32);
    let mut v283: u32 = v282 ^ 987045888u32;
    let mut v284: u32 = v283 << 1 as u64;
    let mut v285: u32 = v284 & 650604544u32;
    let mut v286: u32 = v283.wrapping_add(325302315u32);
    let mut v287: u32 = v286.wrapping_sub(v285);
    let mut v288: u32 = v281 ^ 2045498153u32;
    let mut v289: u32 = v287 ^ 325302315u32;
    let mut v290: u32 = v289 | v288;
    let mut v291: u32 = v290 << 1 as u64;
    let mut v292: u32 = v291 & 1850528186u32;
    let mut v293: u32 = v290.wrapping_add(1999005917u32);
    let mut v294: u32 = v293.wrapping_sub(v292);
    let mut v295: u32 = v256 ^ 50u32;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 426u32;
    let mut v298: u32 = v295.wrapping_add(1293989333u32);
    let mut v299: u32 = v298.wrapping_sub(v297);
    let mut v300: u32 = v294 ^ 1999005917u32;
    let mut v301: u32 = v299 ^ 1293989333u32;
    let mut v302: u32 = v300 | v301;
    let mut v303: u32 = v302 << 1 as u64;
    let mut v304: u32 = v303 & 10035356u32;
    let mut v305: u32 = v302.wrapping_sub(v304);
    let mut v306: u32 = v305 << 8 as u64;
    let mut v307: u64 = v247
        .wrapping_add(5265 as u64);
    let mut v308: u64 = prefix_read_sized::<1>(ctx, v307);
    let mut v309: u32 = v306.wrapping_add(1284525568u32);
    let mut v310: u32 = v309 ^ 1284525568u32;
    let mut v311: u32 = v310 << 1 as u64;
    let mut v312: u32 = v311 & 2717655040u32;
    let mut v313: u32 = v310.wrapping_add(1358827733u32);
    let mut v314: u32 = v313.wrapping_sub(v312);
    let mut v315: u64 = v1
        .wrapping_add(18446744073709551440 as u64);
    let mut v316: u64 = prefix_read_sized::<8>(ctx, v315);
    let mut v317: u64 = v316
        .wrapping_add(3892 as u64);
    let mut v318: u64 = prefix_read_sized::<1>(ctx, v317);
    let mut v319: u32 = v264 ^ 50u32;
    let mut v320: u32 = v319 << 1 as u64;
    let mut v321: u32 = v320 & 418u32;
    let mut v322: u32 = v319.wrapping_add(1727662289u32);
    let mut v323: u32 = v322.wrapping_sub(v321);
    let mut v324: u32 = v314 ^ 1358827733u32;
    let mut v325: u32 = v323 ^ 1727662289u32;
    let mut v326: u32 = v324 | v325;
    let mut v327: u64 = v326 as u64;
    let mut v328: u64 = v1
        .wrapping_add(18446744073709549848 as u64);
    prefix_write_sized::<8>(ctx, v328, v327);
    let mut v330: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v331: u64 = prefix_read_sized::<8>(ctx, v330);
    let mut v332: u64 = v331
        .wrapping_add(5485 as u64);
    let mut v333: u64 = prefix_read_sized::<1>(ctx, v332);
    let mut v334: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v335: u64 = prefix_read_sized::<8>(ctx, v334);
    let mut v336: u64 = v335
        .wrapping_add(2936 as u64);
    let mut v337: u64 = prefix_read_sized::<1>(ctx, v336);
    let mut v338: u64 = v252
        .wrapping_add(266 as u64);
    let mut v339: u64 = prefix_read_sized::<1>(ctx, v338);
    let mut v340: u64 = v252
        .wrapping_add(5720 as u64);
    let mut v341: u64 = prefix_read_sized::<1>(ctx, v340);
    let mut v342: u64 = v252
        .wrapping_add(3376 as u64);
    let mut v343: u64 = prefix_read_sized::<1>(ctx, v342);
    let mut v344: u64 = v252
        .wrapping_add(5098 as u64);
    let mut v345: u64 = prefix_read_sized::<1>(ctx, v344);
    let mut v346: u64 = v316
        .wrapping_add(5993 as u64);
    let mut v347: u64 = prefix_read_sized::<1>(ctx, v346);
    let mut v348: u64 = v335
        .wrapping_add(706 as u64);
    let mut v349: u64 = prefix_read_sized::<1>(ctx, v348);
    let mut v350: u64 = v331
        .wrapping_add(6122 as u64);
    let mut v351: u64 = prefix_read_sized::<1>(ctx, v350);
    let mut v352: u32 = v349 as u32;
    let mut v353: u32 = v352 & 255u32;
    let mut v354: u32 = v353 ^ 50u32;
    let mut v355: u32 = v354 << 1 as u64;
    let mut v356: u32 = v355 & 48u32;
    let mut v357: u32 = v354.wrapping_add(7019288u32);
    let mut v358: u32 = v357.wrapping_sub(v356);
    let mut v359: u32 = (v358 as u64 >> 1 as u64)
        as u32;
    let mut v360: u32 = v359 ^ 12u32;
    let mut v361: u64 = v360 as u64;
    let mut v362: u32 = v351 as u32;
    let mut v363: u32 = v362 & 255u32;
    let mut v364: u32 = v363 ^ 50u32;
    let mut v365: u32 = v364 << 1 as u64;
    let mut v366: u32 = v365 & 122u32;
    let mut v367: u32 = v364.wrapping_sub(v366);
    let mut v368: u32 = v367 << 23 as u64;
    let mut v369: u32 = v368.wrapping_add(511705088u32);
    let mut v370: u32 = v369 ^ 511705088u32;
    let mut v371: u32 = v369 & 553648128u32;
    let mut v372: u32 = v370 & 1828716544u32;
    let mut v373: u32 = v372 ^ v371;
    let mut v374: u32 = v370.wrapping_add(1281095779u32);
    let mut v375: u32 = v373 << 1 as u64;
    let mut v376: u32 = v374.wrapping_sub(v375);
    let mut v377: u32 = v352 << 31 as u64;
    let mut v378: u32 = v376 | v377;
    let mut v379: u32 = v378 ^ 1275068416u32;
    let mut v380: u64 = v379 as u64;
    let mut v381: u32 = v345 as u32;
    let mut v382: u32 = v381 & 255u32;
    let mut v383: u32 = v382 ^ 50u32;
    let mut v384: u32 = v383 << 1 as u64;
    let mut v385: u32 = v384 & 370u32;
    let mut v386: u32 = v383.wrapping_sub(v385);
    let mut v387: u32 = v386 << 8 as u64;
    let mut v388: u32 = v308 as u32;
    let mut v389: u32 = v388 & 255u32;
    let mut v390: u32 = v389 ^ 50u32;
    let mut v391: u32 = v390 << 1 as u64;
    let mut v392: u32 = v391 & 194u32;
    let mut v393: u32 = v390.wrapping_add(1635116129u32);
    let mut v394: u32 = v393.wrapping_sub(v392);
    let mut v395: u32 = v394 ^ 1635116129u32;
    let mut v396: u32 = v347 as u32;
    let mut v397: u32 = v396 & 255u32;
    let mut v398: u32 = v397 ^ 4294967245u32;
    let mut v399: u32 = v398.wrapping_add(70592256u32);
    let mut v400: u32 = v399 ^ 70592255u32;
    let mut v401: u32 = v343 as u32;
    let mut v402: u32 = v401 & 255u32;
    let mut v403: u32 = v402 ^ 50u32;
    let mut v404: u32 = v403 << 1 as u64;
    let mut v405: u32 = v404 & 432u32;
    let mut v406: u32 = v403.wrapping_sub(v405);
    let mut v407: u32 = v406 << 8 as u64;
    let mut v408: u32 = v407.wrapping_add(2282018816u32);
    let mut v409: u32 = v408 ^ 2282018816u32;
    let mut v410: u32 = v409 << 1 as u64;
    let mut v411: u32 = v410 & 1808460288u32;
    let mut v412: u32 = v409.wrapping_add(904230399u32);
    let mut v413: u32 = v412.wrapping_sub(v411);
    let mut v414: u32 = v413 ^ 904230399u32;
    let mut v415: u32 = v341 as u32;
    let mut v416: u32 = v415 & 255u32;
    let mut v417: u32 = v416 ^ 50u32;
    let mut v418: u32 = v416 << 1 as u64;
    let mut v419: u32 = v418 & 274u32;
    let mut v420: u32 = v417.wrapping_sub(v419);
    let mut v421: u32 = v420 << 16 as u64;
    let mut v422: u32 = v421.wrapping_add(1988689920u32);
    let mut v423: u32 = v422 ^ 1988689920u32;
    let mut v424: u32 = v423 << 1 as u64;
    let mut v425: u32 = v424 & 692846592u32;
    let mut v426: u32 = v423.wrapping_add(346424102u32);
    let mut v427: u32 = v426.wrapping_sub(v425);
    let mut v428: u32 = v427 ^ 346424102u32;
    let mut v429: u32 = v414 | v428;
    let mut v430: u32 = v429 << 1 as u64;
    let mut v431: u32 = v430 & 1918099960u32;
    let mut v432: u32 = v429.wrapping_add(959049980u32);
    let mut v433: u32 = v432.wrapping_sub(v431);
    let mut v434: u32 = v433 ^ 959049980u32;
    let mut v435: u32 = v434 | v400;
    let mut v436: u32 = v435 << 1 as u64;
    let mut v437: u32 = v436 & 14219002u32;
    let mut v438: u32 = v435.wrapping_sub(v437);
    let mut v439: u32 = v438 << 8 as u64;
    let mut v440: u32 = v439.wrapping_add(3967515904u32);
    let mut v441: u32 = v440 ^ 3967515904u32;
    let mut v442: u32 = v441 << 1 as u64;
    let mut v443: u32 = v442 & 213279744u32;
    let mut v444: u32 = v441.wrapping_add(106639873u32);
    let mut v445: u32 = v444.wrapping_sub(v443);
    let mut v446: u32 = v445 ^ 106639873u32;
    let mut v447: u32 = v446 | v395;
    let mut v448: u64 = v447 as u64;
    let mut v449: u64 = v333 & (255 as u64);
    let mut v450: u64 = v449 ^ (50 as u64);
    let mut v451: u64 = v450 << 1 as u64;
    let mut v452: u64 = v451 & (508 as u64);
    let mut v453: u64 = v450.wrapping_sub(v452);
    let mut v454: u32 = v453 as u32;
    let mut v455: u32 = v454.wrapping_add(129037822u32);
    let mut v456: u32 = v455 ^ 129037822u32;
    let mut v457: u32 = v318 as u32;
    let mut v458: u32 = v457 & 255u32;
    let mut v459: u32 = v458 ^ 50u32;
    let mut v460: u32 = v459 << 1 as u64;
    let mut v461: u32 = v460 & 126u32;
    let mut v462: u32 = v459.wrapping_add(772768575u32);
    let mut v463: u32 = v462.wrapping_sub(v461);
    let mut v464: u32 = v463 ^ 772768575u32;
    let mut v465: u32 = v337 as u32;
    let mut v466: u32 = v465 & 255u32;
    let mut v467: u32 = v466 ^ 50u32;
    let mut v468: u32 = v467 << 1 as u64;
    let mut v469: u32 = v468 & 350u32;
    let mut v470: u32 = v467.wrapping_sub(v469);
    let mut v471: u32 = v470 << 8 as u64;
    let mut v472: u32 = v471.wrapping_add(202485504u32);
    let mut v473: u32 = v472 ^ 202485504u32;
    let mut v474: u32 = v473 << 1 as u64;
    let mut v475: u32 = v474 & 1771052032u32;
    let mut v476: u32 = v473.wrapping_add(885526125u32);
    let mut v477: u32 = v476.wrapping_sub(v475);
    let mut v478: u32 = v477 ^ 885526125u32;
    let mut v479: u32 = v339 as u32;
    let mut v480: u32 = v479 & 255u32;
    let mut v481: u32 = v480 ^ 50u32;
    let mut v482: u32 = v481 << 1 as u64;
    let mut v483: u32 = v482 & 96u32;
    let mut v484: u32 = v481.wrapping_sub(v483);
    let mut v485: u32 = v484 << 16 as u64;
    let mut v486: u32 = v485.wrapping_add(590348288u32);
    let mut v487: u32 = v486 ^ 590348288u32;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 313131008u32;
    let mut v490: u32 = v487.wrapping_add(1230348689u32);
    let mut v491: u32 = v490.wrapping_sub(v489);
    let mut v492: u32 = v491 ^ 1230348689u32;
    let mut v493: u32 = v492 | v478;
    let mut v494: u32 = v493 << 1 as u64;
    let mut v495: u32 = v494 & 271615532u32;
    let mut v496: u32 = v493.wrapping_add(1209549590u32);
    let mut v497: u32 = v496.wrapping_sub(v495);
    let mut v498: u32 = v497 ^ 1209549590u32;
    let mut v499: u32 = v498 | v464;
    let mut v500: u32 = v499 << 1 as u64;
    let mut v501: u32 = v500 & 1822022u32;
    let mut v502: u32 = v499.wrapping_sub(v501);
    let mut v503: u32 = v502 << 8 as u64;
    let mut v504: u32 = v503.wrapping_add(233218816u32);
    let mut v505: u32 = v504 ^ 233218816u32;
    let mut v506: u32 = v505 << 1 as u64;
    let mut v507: u32 = v506 & 1714200064u32;
    let mut v508: u32 = v505.wrapping_add(857100181u32);
    let mut v509: u32 = v508.wrapping_sub(v507);
    let mut v510: u32 = v509 ^ 857100181u32;
    let mut v511: u32 = v510 | v456;
    let mut v512: u64 = v511 as u64;
    let mut v513: u64 = v121 & (4294967295 as u64);
    let mut v514: u64 = v513 ^ (50 as u64);
    let mut v515: u64 = v514 << 1 as u64;
    let mut v516: u64 = v515 & (354 as u64);
    let mut v517: u64 = v514.wrapping_sub(v516);
    let mut v518: u32 = v517 as u32;
    let mut v519: u32 = v518.wrapping_add(976095409u32);
    let mut v520: u32 = v519 ^ 976095409u32;
    let mut v521: u32 = v102 as u32;
    let mut v522: u32 = v521 ^ 50u32;
    let mut v523: u32 = v522 << 1 as u64;
    let mut v524: u32 = v523 & 74u32;
    let mut v525: u32 = v522.wrapping_add(603965989u32);
    let mut v526: u32 = v525.wrapping_sub(v524);
    let mut v527: u32 = v526 ^ 603965989u32;
    let mut v528: u32 = v100 as u32;
    let mut v529: u32 = v528 ^ 50u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 332u32;
    let mut v532: u32 = v529.wrapping_sub(v531);
    let mut v533: u32 = v532 << 8 as u64;
    let mut v534: u32 = v533.wrapping_add(503358976u32);
    let mut v535: u32 = v534 ^ 503358976u32;
    let mut v536: u32 = v535 << 1 as u64;
    let mut v537: u32 = v536 & 3101120000u32;
    let mut v538: u32 = v535.wrapping_add(1550560151u32);
    let mut v539: u32 = v538.wrapping_sub(v537);
    let mut v540: u32 = v539 ^ 1550560151u32;
    let mut v541: u32 = v9 as u32;
    let mut v542: u32 = v541 ^ 50u32;
    let mut v543: u32 = v542 << 1 as u64;
    let mut v544: u32 = v543 & 200u32;
    let mut v545: u32 = v542.wrapping_sub(v544);
    let mut v546: u32 = v545 << 16 as u64;
    let mut v547: u32 = v546.wrapping_add(3915644928u32);
    let mut v548: u32 = v547 ^ 3915644928u32;
    let mut v549: u32 = v548 << 1 as u64;
    let mut v550: u32 = v549 & 3704619008u32;
    let mut v551: u32 = v548.wrapping_add(1852366364u32);
    let mut v552: u32 = v551.wrapping_sub(v550);
    let mut v553: u32 = v552 ^ 1852366364u32;
    let mut v554: u32 = v540 | v553;
    let mut v555: u32 = v554 << 1 as u64;
    let mut v556: u32 = v555 & 3309073000u32;
    let mut v557: u32 = v554.wrapping_add(1654536500u32);
    let mut v558: u32 = v557.wrapping_sub(v556);
    let mut v559: u32 = v558 ^ 1654536500u32;
    let mut v560: u32 = v559 | v527;
    let mut v561: u32 = v560 << 1 as u64;
    let mut v562: u32 = v561 & 15902436u32;
    let mut v563: u32 = v560.wrapping_sub(v562);
    let mut v564: u32 = v563 << 8 as u64;
    let mut v565: u32 = v564.wrapping_add(2035511808u32);
    let mut v566: u32 = v565 ^ 2035511808u32;
    let mut v567: u32 = v566 << 1 as u64;
    let mut v568: u32 = v567 & 2145011200u32;
    let mut v569: u32 = v566.wrapping_add(1072505813u32);
    let mut v570: u32 = v569.wrapping_sub(v568);
    let mut v571: u32 = v570 ^ 1072505813u32;
    let mut v572: u32 = v571 | v520;
    let mut v573: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v574: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v575: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v576: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v577: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v578: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v579: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v580: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v581: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v582: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v583: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v584: u64 = v361 << 41 as u64;
    let mut v585: u64 = v380 << 9 as u64;
    let mut v586: u64 = v585 | v584;
    let mut v587: u64 = v586 >> 32 as u64;
    let mut v588: u64 = v335
        .wrapping_add(5796 as u64);
    let mut v589: u64 = prefix_read_sized::<1>(ctx, v588);
    let mut v590: u32 = v589 as u32;
    let mut v591: u32 = v590 & 255u32;
    let mut v592: u64 = v587 << 16 as u64;
    let mut v593: u32 = v592 as u32;
    let mut v594: u64 = v587 << 17 as u64;
    let mut v595: u32 = v594 as u32;
    let mut v596: u32 = v595 & 3767402496u32;
    let mut v597: u32 = v593.wrapping_add(1883716145u32);
    let mut v598: u32 = v597.wrapping_sub(v596);
    let mut v599: u32 = v387.wrapping_add(4168071424u32);
    let mut v600: u32 = v599 ^ 4168071424u32;
    let mut v601: u32 = v600 << 1 as u64;
    let mut v602: u32 = v601 & 1701595648u32;
    let mut v603: u32 = v600.wrapping_add(1924539675u32);
    let mut v604: u32 = v603.wrapping_sub(v602);
    let mut v605: u32 = v598 ^ 1883716145u32;
    let mut v606: u32 = v604 ^ 1924539675u32;
    let mut v607: u32 = v605 | v606;
    let mut v608: u32 = v607 << 1 as u64;
    let mut v609: u32 = v608 & 326120802u32;
    let mut v610: u32 = v607.wrapping_add(163060401u32);
    let mut v611: u32 = v610.wrapping_sub(v609);
    let mut v612: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v613: u64 = prefix_read_sized::<8>(ctx, v612);
    let mut v614: u64 = v613
        .wrapping_add(5887 as u64);
    let mut v615: u64 = prefix_read_sized::<1>(ctx, v614);
    let mut v616: u64 = v615 & (255 as u64);
    let mut v617: u32 = v591 ^ 50u32;
    let mut v618: u32 = v617 << 1 as u64;
    let mut v619: u32 = v618 & 278u32;
    let mut v620: u32 = v617.wrapping_sub(v619);
    let mut v621: u32 = v620 << 16 as u64;
    let mut v622: u64 = v616 ^ (50 as u64);
    let mut v623: u64 = v616 << 1 as u64;
    let mut v624: u64 = v623 & (280 as u64);
    let mut v625: u64 = v622.wrapping_sub(v624);
    let mut v626: u32 = v625 as u32;
    let mut v627: u32 = v626.wrapping_add(911969676u32);
    let mut v628: u32 = v611 ^ 163060401u32;
    let mut v629: u32 = v627 ^ 911969676u32;
    let mut v630: u32 = v628 | v629;
    let mut v631: u64 = v630 as u64;
    let mut v632: u64 = v252
        .wrapping_add(2610 as u64);
    let mut v633: u64 = prefix_read_sized::<1>(ctx, v632);
    let mut v634: u32 = v633 as u32;
    let mut v635: u32 = v634 & 255u32;
    let mut v636: u32 = v635 ^ 50u32;
    let mut v637: u32 = v635 << 1 as u64;
    let mut v638: u32 = v637 & 402u32;
    let mut v639: u32 = v636.wrapping_sub(v638);
    let mut v640: u32 = v639 << 8 as u64;
    let mut v641: u32 = v621.wrapping_add(747307008u32);
    let mut v642: u32 = v641 ^ 747307008u32;
    let mut v643: u32 = v642 << 1 as u64;
    let mut v644: u32 = v643 & 1131937792u32;
    let mut v645: u32 = v642.wrapping_add(1639711538u32);
    let mut v646: u32 = v645.wrapping_sub(v644);
    let mut v647: u32 = v640.wrapping_add(1973209344u32);
    let mut v648: u32 = v647 ^ 1973209344u32;
    let mut v649: u32 = v648 << 1 as u64;
    let mut v650: u32 = v649 & 1194221056u32;
    let mut v651: u32 = v648.wrapping_add(1670852480u32);
    let mut v652: u32 = v651.wrapping_sub(v650);
    let mut v653: u32 = v646 ^ 1639711538u32;
    let mut v654: u32 = v652 ^ 1670852480u32;
    let mut v655: u32 = v654 | v653;
    let mut v656: u32 = v655 << 1 as u64;
    let mut v657: u32 = v656 & 1164746182u32;
    let mut v658: u32 = v655.wrapping_add(582373091u32);
    let mut v659: u32 = v658.wrapping_sub(v657);
    let mut v660: u64 = v331
        .wrapping_add(3505 as u64);
    let mut v661: u64 = prefix_read_sized::<1>(ctx, v660);
    let mut v662: u32 = v661 as u32;
    let mut v663: u32 = v662 & 255u32;
    let mut v664: u32 = v663 ^ 50u32;
    let mut v665: u32 = v664 << 1 as u64;
    let mut v666: u32 = v665 & 250u32;
    let mut v667: u32 = v664.wrapping_sub(v666);
    let mut v668: u64 = v252
        .wrapping_add(4271 as u64);
    let mut v669: u64 = prefix_read_sized::<1>(ctx, v668);
    let mut v670: u32 = v669 as u32;
    let mut v671: u32 = v670 & 255u32;
    let mut v672: u32 = v671 ^ 50u32;
    let mut v673: u32 = v672 << 1 as u64;
    let mut v674: u32 = v673 & 406u32;
    let mut v675: u32 = v672.wrapping_add(437598155u32);
    let mut v676: u32 = v675.wrapping_sub(v674);
    let mut v677: u32 = v659 ^ 582373091u32;
    let mut v678: u32 = v676 ^ 437598155u32;
    let mut v679: u32 = v677 | v678;
    let mut v680: u32 = v679 << 1 as u64;
    let mut v681: u32 = v680 & 8597194u32;
    let mut v682: u32 = v679.wrapping_sub(v681);
    let mut v683: u64 = v252
        .wrapping_add(4491 as u64);
    let mut v684: u64 = prefix_read_sized::<1>(ctx, v683);
    let mut v685: u32 = v684 as u32;
    let mut v686: u32 = v685 & 255u32;
    let mut v687: u32 = v686 ^ 50u32;
    let mut v688: u32 = v687 << 1 as u64;
    let mut v689: u32 = v688 & 418u32;
    let mut v690: u32 = v687.wrapping_sub(v689);
    let mut v691: u32 = v682 << 8 as u64;
    let mut v692: u32 = v691.wrapping_add(3247924480u32);
    let mut v693: u32 = v692 ^ 3247924480u32;
    let mut v694: u32 = v693 << 1 as u64;
    let mut v695: u32 = v694 & 2052358144u32;
    let mut v696: u32 = v693.wrapping_add(1026179172u32);
    let mut v697: u32 = v696.wrapping_sub(v695);
    let mut v698: u32 = v667 << 16 as u64;
    let mut v699: u32 = v698.wrapping_add(1383923712u32);
    let mut v700: u32 = v699 ^ 1383923712u32;
    let mut v701: u32 = v700 << 1 as u64;
    let mut v702: u32 = v701 & 1588461568u32;
    let mut v703: u32 = v700.wrapping_add(1868009816u32);
    let mut v704: u32 = v703.wrapping_sub(v702);
    let mut v705: u32 = v690 << 8 as u64;
    let mut v706: u32 = v705.wrapping_add(2234765568u32);
    let mut v707: u32 = v706 ^ 2234765568u32;
    let mut v708: u32 = v707 << 1 as u64;
    let mut v709: u32 = v708 & 1428632064u32;
    let mut v710: u32 = v707.wrapping_add(1788058021u32);
    let mut v711: u32 = v710.wrapping_sub(v709);
    let mut v712: u32 = v704 ^ 1868009816u32;
    let mut v713: u32 = v711 ^ 1788058021u32;
    let mut v714: u32 = v713 | v712;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 1576849184u32;
    let mut v717: u32 = v714.wrapping_add(788424592u32);
    let mut v718: u32 = v717.wrapping_sub(v716);
    let mut v719: u64 = v331
        .wrapping_add(2792 as u64);
    let mut v720: u64 = prefix_read_sized::<1>(ctx, v719);
    let mut v721: u64 = v720 & (255 as u64);
    let mut v722: u64 = v721 ^ (50 as u64);
    let mut v723: u64 = v722 << 1 as u64;
    let mut v724: u64 = v723 & (82 as u64);
    let mut v725: u64 = v722.wrapping_sub(v724);
    let mut v726: u32 = v725 as u32;
    let mut v727: u32 = v726.wrapping_add(725182505u32);
    let mut v728: u32 = v697 ^ 1026179172u32;
    let mut v729: u32 = v727 ^ 725182505u32;
    let mut v730: u32 = v728 | v729;
    let mut v731: u64 = v730 as u64;
    let mut v732: u64 = v252
        .wrapping_add(1252 as u64);
    let mut v733: u64 = prefix_read_sized::<1>(ctx, v732);
    let mut v734: u32 = v733 as u32;
    let mut v735: u32 = v734 & 255u32;
    let mut v736: u32 = v735 ^ 50u32;
    let mut v737: u32 = v736 << 1 as u64;
    let mut v738: u32 = v737 & 106u32;
    let mut v739: u32 = v736.wrapping_add(942066485u32);
    let mut v740: u32 = v739.wrapping_sub(v738);
    let mut v741: u32 = v718 ^ 788424592u32;
    let mut v742: u32 = v740 ^ 942066485u32;
    let mut v743: u32 = v741 | v742;
    let mut v744: u32 = v743 << 1 as u64;
    let mut v745: u32 = v744 & 7775160u32;
    let mut v746: u32 = v743.wrapping_sub(v745);
    let mut v747: u32 = v746 << 8 as u64;
    let mut v748: u32 = v747.wrapping_add(995220480u32);
    let mut v749: u32 = v748 ^ 995220480u32;
    let mut v750: u32 = v749 << 1 as u64;
    let mut v751: u32 = v750 & 2900942336u32;
    let mut v752: u32 = v749.wrapping_add(1450471397u32);
    let mut v753: u32 = v752.wrapping_sub(v751);
    let mut v754: u64 = v247
        .wrapping_add(5242 as u64);
    let mut v755: u64 = prefix_read_sized::<1>(ctx, v754);
    let mut v756: u32 = v755 as u32;
    let mut v757: u32 = v756 & 255u32;
    let mut v758: u32 = v757 ^ 50u32;
    let mut v759: u32 = v758 << 1 as u64;
    let mut v760: u32 = v759 & 174u32;
    let mut v761: u32 = v758.wrapping_add(1780540503u32);
    let mut v762: u32 = v761.wrapping_sub(v760);
    let mut v763: u64 = v252
        .wrapping_add(592 as u64);
    let mut v764: u64 = prefix_read_sized::<1>(ctx, v763);
    let mut v765: u32 = v764 as u32;
    let mut v766: u32 = v765 & 255u32;
    let mut v767: u32 = v766 ^ 50u32;
    let mut v768: u32 = v767 << 1 as u64;
    let mut v769: u32 = v768 & 186u32;
    let mut v770: u32 = v767.wrapping_add(788748381u32);
    let mut v771: u32 = v770.wrapping_sub(v769);
    let mut v772: u32 = v753 ^ 1450471397u32;
    let mut v773: u32 = v771 ^ 788748381u32;
    let mut v774: u32 = v772 | v773;
    let mut v775: u64 = v774 as u64;
    let mut v776: u64 = v252
        .wrapping_add(486 as u64);
    let mut v777: u64 = prefix_read_sized::<1>(ctx, v776);
    let mut v778: u32 = v777 as u32;
    let mut v779: u32 = v778 & 255u32;
    let mut v780: u32 = v779 ^ 50u32;
    let mut v781: u32 = v780 << 1 as u64;
    let mut v782: u32 = v781 & 54u32;
    let mut v783: u32 = v780.wrapping_sub(v782);
    let mut v784: u64 = v252
        .wrapping_add(5447 as u64);
    let mut v785: u64 = prefix_read_sized::<1>(ctx, v784);
    let mut v786: u32 = v785 as u32;
    let mut v787: u32 = v786 & 255u32;
    let mut v788: u32 = v787 ^ 50u32;
    let mut v789: u32 = v788 << 1 as u64;
    let mut v790: u32 = v789 & 418u32;
    let mut v791: u32 = v788.wrapping_sub(v790);
    let mut v792: u32 = v783 << 16 as u64;
    let mut v793: u32 = v792.wrapping_add(3441098752u32);
    let mut v794: u32 = v793 ^ 3441098752u32;
    let mut v795: u32 = v794 << 1 as u64;
    let mut v796: u32 = v795 & 433979392u32;
    let mut v797: u32 = v794.wrapping_add(1290784556u32);
    let mut v798: u32 = v797.wrapping_sub(v796);
    let mut v799: u32 = v791 << 8 as u64;
    let mut v800: u32 = v799.wrapping_add(3625308416u32);
    let mut v801: u32 = v800 ^ 3625308416u32;
    let mut v802: u32 = v801 << 1 as u64;
    let mut v803: u32 = v802 & 2058274304u32;
    let mut v804: u32 = v801.wrapping_add(1029137178u32);
    let mut v805: u32 = v804.wrapping_sub(v803);
    let mut v806: u32 = v798 ^ 1290784556u32;
    let mut v807: u32 = v805 ^ 1029137178u32;
    let mut v808: u32 = v807 | v806;
    let mut v809: u32 = v808 << 1 as u64;
    let mut v810: u32 = v809 & 708651218u32;
    let mut v811: u32 = v808.wrapping_add(354325609u32);
    let mut v812: u32 = v811.wrapping_sub(v810);
    let mut v813: u32 = v812 ^ 354325609u32;
    let mut v814: u32 = v762 ^ 1780540503u32;
    let mut v815: u32 = v813 | v814;
    let mut v816: u32 = v815 << 1 as u64;
    let mut v817: u32 = v816 & 7075200u32;
    let mut v818: u32 = v815.wrapping_sub(v817);
    let mut v819: u32 = v818 << 8 as u64;
    let mut v820: u32 = v819.wrapping_add(3053109248u32);
    let mut v821: u32 = v820 ^ 3053109248u32;
    let mut v822: u32 = v821 << 1 as u64;
    let mut v823: u32 = v822 & 1622976000u32;
    let mut v824: u32 = v821.wrapping_add(811488221u32);
    let mut v825: u32 = v824.wrapping_sub(v823);
    let mut v826: u64 = v252
        .wrapping_add(2367 as u64);
    let mut v827: u64 = prefix_read_sized::<1>(ctx, v826);
    let mut v828: u32 = v827 as u32;
    let mut v829: u32 = v828 & 255u32;
    let mut v830: u32 = v829 ^ 50u32;
    let mut v831: u32 = v830 << 1 as u64;
    let mut v832: u32 = v831 & 378u32;
    let mut v833: u32 = v830.wrapping_add(1401355453u32);
    let mut v834: u32 = v833.wrapping_sub(v832);
    let mut v835: u32 = v825 ^ 811488221u32;
    let mut v836: u32 = v834 ^ 1401355453u32;
    let mut v837: u32 = v835 | v836;
    let mut v838: u64 = v837 as u64;
    let mut v839: u64 = v5 << 32 as u64;
    let mut v840: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v841: u64 = (v839 as i64 >> 30 as u64)
        as u64;
    let mut v842: u64 = v841.wrapping_add(v840);
    let mut v843: u64 = prefix_read_sized::<4>(ctx, v842);
    let mut v844: u64 = v843 << 32 as u64;
    let mut v845: u64 = (v844 as i64 >> 32 as u64)
        as u64;
    let mut v846: u64 = p1
        .wrapping_add(2912334 as u64);
    let mut v847: u64 = v846.wrapping_add(v845);
    let mut v848: u64 = v5
        .wrapping_add(4294967294 as u64);
    let mut v849: u64 = v848 & (4294967295 as u64);
    let mut v850: u64 = prefix_read_sized::<8>(ctx, v97);
    let mut v851: u64 = v850 << 1 as u64;
    let mut v852: u64 = v851 & (4294967294 as u64);
    let mut v853: u64 = v850
        .wrapping_add(368435397 as u64);
    let mut v854: u64 = v853 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v97, v854);
    let mut v856: u32 = v572 << 1 as u64;
    let mut v857: u64 = v856 as u64;
    let mut v858: u32 = v572.wrapping_add(1588798595u32);
    let mut v859: u64 = v858 as u64;
    let mut v860: u64 = v1
        .wrapping_add(18446744073709540680 as u64);
    prefix_write_sized::<8>(ctx, v860, v859);
    let mut v862: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v863: u64 = v862 << 1 as u64;
    let mut v864: u64 = v863 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v101, v864);
    let mut v866: u64 = prefix_read_sized::<8>(ctx, v244);
    let mut v867: u64 = v866 << 1 as u64;
    let mut v868: u64 = v867 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v111, v868);
    let mut v870: u64 = prefix_read_sized::<8>(ctx, v328);
    let mut v871: u64 = v870 << 1 as u64;
    let mut v872: u64 = v871 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v120, v872);
    let mut v874: u64 = v1
        .wrapping_add(18446744073709546808 as u64);
    prefix_write_sized::<8>(ctx, v874, v512);
    let mut v876: u32 = v511 << 1 as u64;
    let mut v877: u64 = v876 as u64;
    prefix_write_sized::<4>(ctx, v103, v877);
    let mut v879: u64 = v1
        .wrapping_add(18446744073709547584 as u64);
    prefix_write_sized::<8>(ctx, v879, v448);
    let mut v881: u32 = v447 << 1 as u64;
    let mut v882: u64 = v881 as u64;
    prefix_write_sized::<4>(ctx, v130, v882);
    let mut v884: u64 = v1
        .wrapping_add(18446744073709547560 as u64);
    prefix_write_sized::<8>(ctx, v884, v631);
    let mut v886: u32 = v630 << 1 as u64;
    let mut v887: u64 = v886 as u64;
    prefix_write_sized::<4>(ctx, v165, v887);
    let mut v889: u64 = v1
        .wrapping_add(18446744073709548096 as u64);
    prefix_write_sized::<8>(ctx, v889, v731);
    let mut v891: u32 = v730 << 1 as u64;
    let mut v892: u64 = v891 as u64;
    prefix_write_sized::<4>(ctx, v122, v892);
    let mut v894: u64 = v1
        .wrapping_add(18446744073709547592 as u64);
    prefix_write_sized::<8>(ctx, v894, v775);
    let mut v896: u32 = v774 << 1 as u64;
    let mut v897: u64 = v896 as u64;
    prefix_write_sized::<4>(ctx, v157, v897);
    let mut v899: u64 = v1
        .wrapping_add(18446744073709550472 as u64);
    prefix_write_sized::<8>(ctx, v899, v838);
    let mut v901: u32 = v837 << 1 as u64;
    let mut v902: u32 = v901 ^ v837;
    let mut v903: u8 = ((v901 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v904: u8 = v901 as u8;
    let mut v905: u8 = (v904 as u64 >> 4 as u64)
        as u8;
    let mut v906: u8 = v905 ^ v904;
    let mut v907: u8 = (v906 as u64 >> 2 as u64)
        as u8;
    let mut v908: u8 = v907 ^ v906;
    let mut v909: u8 = (v908 as u64 >> 1 as u64)
        as u8;
    let mut v910: u8 = v909 ^ v908;
    let mut v911: u64 = v901 as u64;
    prefix_write_sized::<4>(ctx, v232, v911);
    let mut v913: u64 = p1
        .wrapping_add(2915584 as u64);
    let mut v914: u64 = p1
        .wrapping_add(2915709 as u64);
    prefix_write_sized::<8>(ctx, v205, v252);
    *p0 = v847;
    *v583 = v252;
    *v582 = v849;
    *v581 = 1009436029 as u64;
    *v580 = v897;
    *v579 = v775;
    *v0 = v1;
    *v2 = v3;
    *v4 = v857;
    *v578 = v852;
    *v577 = v631;
    *v576 = v914;
    *v6 = v840;
    *v8 = v862;
    *v575 = 2859588109 as u64;
    *v10 = v913;
    let mut v932: u32 = (v837 as u64 >> 31 as u64)
        as u32;
    let mut v933: u8 = v910 << 2 as u64;
    let mut v934: u8 = v933 & 4u8;
    let mut v935: u8 = v934 ^ 4u8;
    let mut v936: u32 = v935 as u32;
    let mut v937: u32 = v932 | v936;
    let mut v938: u64 = v937 as u64;
    let mut v939: u64 = (if v903 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v940: u32 = (v901 as u64 >> 24 as u64)
        as u32;
    let mut v941: u32 = v940 & 128u32;
    let mut v942: u64 = v941 as u64;
    let mut v943: u32 = (v902 as u64 >> 20 as u64)
        as u32;
    let mut v944: u32 = v943 & 2048u32;
    let mut v945: u64 = v944 as u64;
    let mut v946: u64 = v939 | v942;
    let mut v947: u64 = v946 | v945;
    let mut v948: u64 = v947 | v938;
    *v574 = v948;
    *v573 = 2245 as u64;
    let mut v951: u64 = v847.wrapping_sub(p1);
    return v951;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7d00(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v5 as u32;
    let mut v31: u32 = v30.wrapping_mul(6419u32);
    let mut v32: u32 = v31.wrapping_add(1571995511u32);
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v33
        .wrapping_mul(125400505 as u64);
    let mut v35: u64 = v34 >> 40 as u64;
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_mul(4294958528u32);
    let mut v38: u32 = v37.wrapping_add(v32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = v30.wrapping_mul(5621u32);
    let mut v41: u64 = v5.wrapping_add(1 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709551096 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v39 << 2 as u64;
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u32 = v40.wrapping_add(3921382209u32);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v25.wrapping_mul(v49);
    let mut v51: u64 = v50 >> 44 as u64;
    let mut v52: u32 = v51 as u32;
    let mut v53: u32 = v52.wrapping_mul(4294961144u32);
    let mut v54: u32 = v53.wrapping_add(v48);
    let mut v55: u64 = v54 as u64;
    let mut v56: u64 = v1.wrapping_add(v55);
    let mut v57: u64 = v47 & (255 as u64);
    let mut v58: u64 = v57 ^ (6 as u64);
    prefix_write_sized::<1>(ctx, v56, v58);
    let mut v60: u64 = v5 & (4294967295 as u64);
    let mut v61: u8 = ((v60 == (1009436284 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = ((v61 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v63: u64 = v62 as u64;
    let mut v64: u32 = (if v61 as i32 != 0 {
        5 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = (if v61 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v67: u64 = v66 | v63;
    let mut v68: u64 = v67 << 1 as u64;
    let mut v69: u64 = v68.wrapping_add(v3);
    let mut v70: u32 = v69 as u32;
    let mut v71: u32 = v64.wrapping_add(v70);
    let mut v72: u64 = v71 as u64;
    let mut v73: u32 = v61 as u32;
    let mut v74: u32 = v3 as u32;
    let mut v75: u32 = v73.wrapping_add(v74);
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = v75 as i32 as u64;
    let mut v78: u64 = v77 << 2 as u64;
    let mut v79: u64 = v21.wrapping_add(v78);
    let mut v80: u64 = prefix_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 << 32 as u64;
    let mut v82: u64 = (v81 as i64 >> 32 as u64)
        as u64;
    let mut v83: u64 = v82.wrapping_add(v27);
    let mut v84: u8 = ((v83 < v82) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v85: u64 = v27 ^ v82;
    let mut v86: u64 = v85
        ^ (18446744073709551615 as u64);
    let mut v87: u64 = v83 ^ v82;
    let mut v88: u64 = v87 & v86;
    let mut v89: u8 = ((v83 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v90: u8 = v83 as u8;
    let mut v91: u8 = (v90 as u64 >> 4 as u64) as u8;
    let mut v92: u8 = v91 ^ v90;
    let mut v93: u8 = (v92 as u64 >> 2 as u64) as u8;
    let mut v94: u8 = v93 ^ v92;
    let mut v95: u8 = (v94 as u64 >> 1 as u64) as u8;
    let mut v96: u8 = v95 ^ v94;
    *p0 = v72;
    *v0 = v1;
    *v2 = v83;
    *v4 = v42;
    *v6 = v76;
    *v7 = v65;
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
    let mut v113: u8 = v96 << 2 as u64;
    let mut v114: u8 = v113 & 4u8;
    let mut v115: u8 = v84;
    let mut v116: u8 = v114 | v115;
    let mut v117: u8 = v116 ^ 4u8;
    let mut v118: u64 = v117 as u64;
    let mut v119: u64 = (if v89 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v120: u64 = v83 >> 56 as u64;
    let mut v121: u64 = v120 & (128 as u64);
    let mut v122: u64 = v88 >> 52 as u64;
    let mut v123: u64 = v122 & (2048 as u64);
    let mut v124: u64 = v121 | v119;
    let mut v125: u64 = v124 | v123;
    let mut v126: u64 = v125 | v118;
    *v28 = v126;
    *v29 = 2245 as u64;
    let mut v129: u64 = v83.wrapping_sub(p1);
    return v129;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7d7d(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551304 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v0 << 32 as u64;
    let mut v33: u64 = v0
        .wrapping_add(4294967290 as u64);
    let mut v34: u64 = v33 & (4294967295 as u64);
    let mut v35: u64 = (v32 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v21.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = v39.wrapping_add(v19);
    let mut v41: u8 = ((v40 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = v19 ^ v39;
    let mut v43: u64 = v42
        ^ (18446744073709551615 as u64);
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
    let mut v54: u64 = v40.wrapping_sub(p1);
    *p0 = v34;
    *v1 = v31;
    *v2 = v34;
    *v3 = v4;
    *v5 = v40;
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
    let mut v71: u8 = v53 << 2 as u64;
    let mut v72: u8 = v71 & 4u8;
    let mut v73: u8 = v41;
    let mut v74: u8 = v72 | v73;
    let mut v75: u8 = v74 ^ 4u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v40 >> 56 as u64;
    let mut v79: u64 = v78 & (128 as u64);
    let mut v80: u64 = v45 >> 52 as u64;
    let mut v81: u64 = v80 & (2048 as u64);
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v28 = v84;
    *v29 = 2245 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7d95(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v28: u64 = v0
        .wrapping_add(4294967289 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = v16 & (736870794 as u64);
    let mut v31: u64 = v10
        .wrapping_add(18446744073709547576 as u64);
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v32.wrapping_sub(v30);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v31, v34);
    let mut v36: u64 = v14 & (3177597190 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709540680 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38.wrapping_sub(v36);
    let mut v40: u64 = v39 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v40);
    let mut v42: u64 = v22
        .wrapping_add(431659137 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709547200 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709550568 as u64);
    let mut v47: u64 = prefix_read_sized::<8>(ctx, v46);
    let mut v48: u64 = v47
        .wrapping_add(1069544268 as u64);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v46, v49);
    let mut v51: u64 = v10
        .wrapping_add(18446744073709549848 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(1405539568 as u64);
    let mut v54: u64 = v53 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709546808 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v57
        .wrapping_add(988904479 as u64);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v56, v59);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709547584 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(1967729193 as u64);
    let mut v64: u64 = v63 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v64);
    let mut v66: u64 = v10
        .wrapping_add(18446744073709547560 as u64);
    let mut v67: u64 = prefix_read_sized::<8>(ctx, v66);
    let mut v68: u64 = v67
        .wrapping_add(519570834 as u64);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v66, v69);
    let mut v71: u64 = v10
        .wrapping_add(18446744073709548096 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v72
        .wrapping_add(1124791580 as u64);
    let mut v74: u64 = v73 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v74);
    let mut v76: u64 = v10
        .wrapping_add(18446744073709547592 as u64);
    let mut v77: u64 = prefix_read_sized::<8>(ctx, v76);
    let mut v78: u64 = v77
        .wrapping_add(1219586496 as u64);
    let mut v79: u64 = v78 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v76, v79);
    let mut v81: u64 = v10
        .wrapping_add(18446744073709550472 as u64);
    let mut v82: u64 = prefix_read_sized::<8>(ctx, v81);
    let mut v83: u64 = v82
        .wrapping_add(1442969080 as u64);
    let mut v84: u64 = v83 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v81, v84);
    let mut v86: u64 = v10
        .wrapping_add(18446744073709551424 as u64);
    let mut v87: u64 = prefix_read_sized::<4>(ctx, v86);
    let mut v88: u64 = v87 & (863318274 as u64);
    prefix_write_sized::<4>(ctx, v86, v88);
    let mut v90: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v91: u64 = prefix_read_sized::<4>(ctx, v90);
    let mut v92: u64 = v91 & (2139088536 as u64);
    prefix_write_sized::<4>(ctx, v90, v92);
    let mut v94: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v95: u64 = prefix_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v95 & (2811079136 as u64);
    prefix_write_sized::<4>(ctx, v94, v96);
    let mut v98: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v99: u64 = prefix_read_sized::<4>(ctx, v98);
    let mut v100: u64 = v99 & (1977808958 as u64);
    prefix_write_sized::<4>(ctx, v98, v100);
    let mut v102: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103 & (3935458386 as u64);
    prefix_write_sized::<4>(ctx, v102, v104);
    let mut v106: u64 = v10
        .wrapping_add(18446744073709551504 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u64 = v107 & (1039141668 as u64);
    prefix_write_sized::<4>(ctx, v106, v108);
    let mut v110: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v111: u64 = prefix_read_sized::<4>(ctx, v110);
    let mut v112: u64 = v111 & (2249583160 as u64);
    prefix_write_sized::<4>(ctx, v110, v112);
    let mut v114: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    let mut v115: u64 = prefix_read_sized::<4>(ctx, v114);
    let mut v116: u64 = v115 & (2439172992 as u64);
    prefix_write_sized::<4>(ctx, v114, v116);
    let mut v118: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v119: u64 = prefix_read_sized::<4>(ctx, v118);
    let mut v120: u64 = v119 & (2885938160 as u64);
    prefix_write_sized::<4>(ctx, v118, v120);
    let mut v122: u64 = v0 << 32 as u64;
    let mut v123: u64 = (v122 as i64 >> 30 as u64)
        as u64;
    let mut v124: u64 = v20.wrapping_add(v123);
    let mut v125: u64 = prefix_read_sized::<4>(ctx, v124);
    let mut v126: u64 = v125 << 32 as u64;
    let mut v127: u64 = (v126 as i64 >> 32 as u64)
        as u64;
    let mut v128: u64 = p1
        .wrapping_add(2915733 as u64);
    let mut v129: u64 = v127.wrapping_add(v128);
    let mut v130: u8 = ((v129 < v128) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v131: u64 = (18446744073706635882 as u64)
        .wrapping_sub(p1);
    let mut v132: u64 = v131 ^ v127;
    let mut v133: u64 = v129 ^ v128;
    let mut v134: u64 = v133 & v132;
    let mut v135: u8 = ((v129 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v136: u8 = v129 as u8;
    let mut v137: u8 = (v136 as u64 >> 4 as u64)
        as u8;
    let mut v138: u8 = v137 ^ v136;
    let mut v139: u8 = (v138 as u64 >> 2 as u64)
        as u8;
    let mut v140: u8 = v139 ^ v138;
    let mut v141: u8 = (v140 as u64 >> 1 as u64)
        as u8;
    let mut v142: u8 = v141 ^ v140;
    let mut v143: u64 = p1
        .wrapping_add(2916168 as u64);
    let mut v144: u64 = v129.wrapping_sub(p1);
    *p0 = v127;
    *v1 = v2;
    *v3 = v129;
    *v4 = v5;
    *v6 = v7;
    *v8 = 1324334286 as u64;
    *v9 = v10;
    *v11 = v12;
    *v13 = v36;
    *v15 = v30;
    *v17 = v29;
    *v18 = v143;
    *v19 = v20;
    *v21 = v43;
    *v23 = 2859588109 as u64;
    *v24 = v25;
    let mut v161: u8 = v142 << 2 as u64;
    let mut v162: u8 = v161 & 4u8;
    let mut v163: u8 = v130;
    let mut v164: u8 = v162 | v163;
    let mut v165: u8 = v164 ^ 4u8;
    let mut v166: u64 = v165 as u64;
    let mut v167: u64 = (if v135 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v168: u64 = v129 >> 56 as u64;
    let mut v169: u64 = v168 & (128 as u64);
    let mut v170: u64 = v134 >> 52 as u64;
    let mut v171: u64 = v170 & (2048 as u64);
    let mut v172: u64 = v169 | v167;
    let mut v173: u64 = v172 | v171;
    let mut v174: u64 = v173 | v166;
    *v26 = v174;
    *v27 = 2245 as u64;
    return v144;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7ef0(ctx: *mut super::prefix_context, 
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
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = *v25;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = *v27;
    let mut v29: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = v8
        .wrapping_add(1446 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v34 ^ v24;
    let mut v36: u8 = v35 as u8;
    let mut v37: u8 = v36 ^ 42u8;
    let mut v38: u8 = ((v36 as i32
        == 42 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v40: u8 = v39 ^ v37;
    let mut v41: u8 = (v40 as u64 >> 2 as u64) as u8;
    let mut v42: u8 = v41 ^ v40;
    let mut v43: u8 = (v42 as u64 >> 1 as u64) as u8;
    let mut v44: u8 = v43 ^ v42;
    let mut v45: u64 = v24
        & (18446744073709551360 as u64);
    let mut v46: u64 = v37 as u64;
    let mut v47: u64 = v45 | v46;
    *p0 = v0;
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
    *v21 = v22;
    *v23 = v47;
    *v25 = v26;
    *v27 = v28;
    *v29 = v30;
    let mut v64: u8 = v44 << 2 as u64;
    let mut v65: u8 = v64 & 4u8;
    let mut v66: u8 = v65 ^ 4u8;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = (if v38 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v69: u64 = v35 & (128 as u64);
    let mut v70: u64 = v68 | v69;
    let mut v71: u64 = v70 | v67;
    *v31 = v71;
    *v32 = 2245 as u64;
    return 2916091 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7efb(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v20 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 44u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = 0u32.wrapping_sub(v31);
    let mut v33: u32 = v29.wrapping_add(1307565876u32);
    let mut v34: u32 = v33.wrapping_sub(v31);
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v2 << 2 as u64;
    let mut v37: u64 = v36.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v37, v35);
    let mut v39: u64 = v6 & (4294967295 as u64);
    let mut v40: u8 = ((v39 == (1324334541 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v41: u64 = v6.wrapping_add(1 as u64);
    let mut v42: u64 = v41 & (4294967295 as u64);
    let mut v43: u64 = v32 as u64;
    let mut v44: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v47: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v48: u64 = (if v40 as i32 != 0 {
        9 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v49: u64 = v16.wrapping_add(v48);
    let mut v50: u64 = v49 & (4294967295 as u64);
    let mut v51: u64 = v40 as u64;
    let mut v52: u64 = v16.wrapping_add(v51);
    let mut v53: u64 = v52 << 32 as u64;
    let mut v54: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v55: u64 = (v53 as i64 >> 30 as u64)
        as u64;
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = v59.wrapping_add(v18);
    let mut v61: u8 = ((v60 < v59) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v62: u64 = v18 ^ v59;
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
    *p0 = v50;
    *v47 = v43;
    *v1 = v60;
    *v3 = v4;
    *v46 = v54;
    *v5 = v42;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v50;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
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
    *v45 = v103;
    *v44 = 2245 as u64;
    let mut v106: u64 = v60.wrapping_sub(p1);
    return v106;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7f48(ctx: *mut super::prefix_context, 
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: u32 = v1 as u32;
    let mut v19: u32 = v18.wrapping_mul(5621u32);
    let mut v20: u32 = v19.wrapping_add(3416463518u32);
    let mut v21: u64 = v20 as u64;
    let mut v22: u64 = v15.wrapping_mul(v21);
    let mut v23: u64 = v22 >> 44 as u64;
    let mut v24: u32 = v23 as u32;
    let mut v25: u32 = v24.wrapping_mul(4294961144u32);
    let mut v26: u32 = v25.wrapping_add(v20);
    let mut v27: u64 = v26 as u64;
    let mut v28: u64 = v3
        .wrapping_add(18446744073709551304 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v29.wrapping_add(v27);
    let mut v31: u64 = prefix_read_sized::<1>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32 & 255u32;
    let mut v34: u32 = v18.wrapping_mul(6419u32);
    let mut v35: u32 = v33 ^ 4292592524u32;
    let mut v36: u32 = v32 << 1 as u64;
    let mut v37: u32 = v36 & 380u32;
    let mut v38: u32 = v37 ^ 100u32;
    let mut v39: u32 = v38.wrapping_add(v35);
    let mut v40: u32 = v39.wrapping_mul(5621u32);
    let mut v41: u32 = v40.wrapping_add(463410474u32);
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v15.wrapping_mul(v42);
    let mut v44: u64 = v43 >> 44 as u64;
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = v45.wrapping_mul(4294961144u32);
    let mut v47: u32 = v46.wrapping_add(v41);
    let mut v48: u64 = v47 as u64;
    let mut v49: u64 = v29.wrapping_add(v48);
    let mut v50: u64 = prefix_read_sized::<1>(ctx, v49);
    let mut v51: u32 = v34.wrapping_add(3169680244u32);
    let mut v52: u64 = v51 as u64;
    let mut v53: u64 = v52
        .wrapping_mul(125400505 as u64);
    let mut v54: u64 = v53 >> 40 as u64;
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = v55.wrapping_mul(4294958528u32);
    let mut v57: u32 = v56.wrapping_add(v51);
    let mut v58: u64 = v57 as u64;
    let mut v59: u64 = v3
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
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v84: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v85: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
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
    *p0 = v64;
    *v88 = v67;
    *v87 = v58;
    *v86 = v78;
    *v85 = v69;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v84 = v80;
    *v83 = v79;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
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
        2916368 as u64
    } else {
        2916343 as u64
    }) as u64;
    return v119;
}
pub(crate) unsafe fn temari_spc_key_setup_2c7ff7(ctx: *mut super::prefix_context, 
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
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916371 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8010(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916371 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8013(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 44u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v2 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v12 & (4294967042 as u64);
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
    let mut v55: u64 = v44 & (4294966788 as u64);
    let mut v56: u64 = v41 & (255 as u64);
    let mut v57: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v58: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v59: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v59 = v42;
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
        2916448 as u64
    } else {
        2916425 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8049(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4632 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916451 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8060(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916451 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8063(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 44u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v2 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v14 & (4294967044 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v59 = v42;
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
        2916528 as u64
    } else {
        2916505 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8099(ctx: *mut super::prefix_context, 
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
        .wrapping_add(4101 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916531 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c80b0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916531 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c80b3(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 44u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v4 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v16 & (8 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v42;
    *v1 = v2;
    *v3 = v4;
    *v5 = v47;
    *v51 = v48;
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
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2916608 as u64
    } else {
        2916580 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c80e4(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3570 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916611 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8100(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916611 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8103(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v4 as u32;
    let mut v28: u32 = v27 & 255u32;
    let mut v29: u32 = v28 ^ 44u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30 & 104u32;
    let mut v32: u32 = v29.wrapping_add(1307565876u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v2 << 2 as u64;
    let mut v36: u64 = v35.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v36, v34);
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551096 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39.wrapping_add(v35);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v12 & (4294967056 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v60: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v39;
    *v60 = v55;
    *v1 = v2;
    *v3 = v56;
    *v59 = v42;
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
        2916688 as u64
    } else {
        2916665 as u64
    }) as u64;
    return v90;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8139(ctx: *mut super::prefix_context, 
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
        .wrapping_add(3039 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916691 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8150(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916691 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8153(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 44u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v4 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v14 & (32 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v42;
    *v1 = v2;
    *v3 = v4;
    *v5 = v47;
    *v51 = v48;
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
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2916768 as u64
    } else {
        2916740 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8184(ctx: *mut super::prefix_context, 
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
        .wrapping_add(2508 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916771 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c81a0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916771 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c81a3(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v30 ^ 44u32;
    let mut v32: u32 = v31 << 1 as u64;
    let mut v33: u32 = v32 & 104u32;
    let mut v34: u32 = 0u32.wrapping_sub(v33);
    let mut v35: u32 = v31.wrapping_add(1307565876u32);
    let mut v36: u32 = v35.wrapping_sub(v33);
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v4 << 2 as u64;
    let mut v39: u64 = v38.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v39, v37);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v42.wrapping_add(v38);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v16 & (64 as u64);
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
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v42;
    *v1 = v2;
    *v3 = v4;
    *v5 = v47;
    *v51 = v48;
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
    let mut v68: u64 = (if v46 as i32 != 0 {
        68 as u64
    } else {
        0 as u64
    }) as u64;
    *v50 = v68;
    *v49 = 2245 as u64;
    let mut v71: u64 = (if v46 as i32 != 0 {
        2916848 as u64
    } else {
        2916820 as u64
    }) as u64;
    return v71;
}
pub(crate) unsafe fn temari_spc_key_setup_2c81d4(ctx: *mut super::prefix_context, 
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
    let mut v36: u64 = v35 ^ v6;
    let mut v37: u8 = v36 as u8;
    let mut v38: u8 = v37 ^ 42u8;
    let mut v39: u8 = ((v37 as i32
        == 42 as u64 as u8 as i32)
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
    return 2916851 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c81f0(ctx: *mut super::prefix_context, 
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
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916851 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c81f3(ctx: *mut super::prefix_context, 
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: u32 = v6 as u32;
    let mut v22: u32 = v21 & 255u32;
    let mut v23: u32 = v22 ^ 44u32;
    let mut v24: u32 = v23 << 1 as u64;
    let mut v25: u32 = v24 & 104u32;
    let mut v26: u32 = v23.wrapping_add(1307565876u32);
    let mut v27: u32 = v26.wrapping_sub(v25);
    let mut v28: u64 = v27 as u64;
    let mut v29: u64 = v4 << 2 as u64;
    let mut v30: u64 = v29.wrapping_add(v0);
    prefix_write_sized::<4>(ctx, v30, v28);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551304 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v33
        .wrapping_add(4734 as u64);
    let mut v35: u64 = prefix_read_sized::<1>(ctx, v34);
    let mut v36: u64 = v33
        .wrapping_add(1032 as u64);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v39
        .wrapping_add(1199 as u64);
    let mut v41: u64 = prefix_read_sized::<1>(ctx, v40);
    let mut v42: u64 = v33
        .wrapping_add(1328 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551096 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v45.wrapping_add(v29);
    let mut v47: u64 = prefix_read_sized::<1>(ctx, v46);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<8>(ctx, v48, v33);
    let mut v50: u8 = v14 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    let mut v57: u8 = ((v50 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = v47 & (255 as u64);
    let mut v59: u64 = v43 & (255 as u64);
    let mut v60: u64 = v41 & (255 as u64);
    let mut v61: u64 = v37 & (255 as u64);
    let mut v62: u64 = v35 & (255 as u64);
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v65: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v66: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v67: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v68: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v69: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v45;
    *v1 = v2;
    *v3 = v4;
    *v5 = v62;
    *v69 = v33;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v68 = v59;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v67 = v58;
    *v66 = v60;
    *v19 = v20;
    *v65 = v61;
    let mut v86: u8 = v56 << 2 as u64;
    let mut v87: u8 = v86 & 4u8;
    let mut v88: u8 = v87 ^ 4u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v57 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v14 & (128 as u64);
    let mut v92: u64 = v90 | v91;
    let mut v93: u64 = v92 | v89;
    *v64 = v93;
    *v63 = 2245 as u64;
    let mut v96: u8 = (((v50 as i8 as i32)
        < 0 as u64 as i8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u64 = (if v96 as i32 != 0 {
        2916080 as u64
    } else {
        2916952 as u64
    }) as u64;
    return v97;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8258(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u8 = v1 as u8;
    let mut v5: u8 = v4 ^ 24u8;
    let mut v6: u8 = ((v4 as i32
        == 24 as u64 as u8 as i32)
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
    return 2916091 as u64;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8262(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709547200 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551424 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v30.wrapping_sub(v32);
    let mut v34: u64 = v33 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v29, v34);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709550568 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709551416 as u64);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v37.wrapping_sub(v39);
    let mut v41: u64 = v40 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v36, v41);
    let mut v43: u64 = v9
        .wrapping_add(18446744073709549848 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v9
        .wrapping_add(18446744073709551400 as u64);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709546808 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709551456 as u64);
    let mut v53: u64 = prefix_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v9
        .wrapping_add(18446744073709547584 as u64);
    let mut v58: u64 = prefix_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v9
        .wrapping_add(18446744073709551464 as u64);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v9
        .wrapping_add(18446744073709547560 as u64);
    let mut v65: u64 = prefix_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v9
        .wrapping_add(18446744073709548096 as u64);
    let mut v72: u64 = prefix_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v9
        .wrapping_add(18446744073709547592 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v9
        .wrapping_add(18446744073709551520 as u64);
    let mut v81: u64 = prefix_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v0.wrapping_add(4 as u64);
    let mut v86: u64 = v85 & (4294967295 as u64);
    let mut v87: u64 = v9
        .wrapping_add(18446744073709550472 as u64);
    let mut v88: u64 = prefix_read_sized::<8>(ctx, v87);
    let mut v89: u64 = v9
        .wrapping_add(18446744073709551544 as u64);
    let mut v90: u64 = prefix_read_sized::<4>(ctx, v89);
    let mut v91: u64 = v88.wrapping_sub(v90);
    let mut v92: u64 = v91 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v87, v92);
    let mut v94: u32 = v5 as u32;
    let mut v95: u32 = v94 ^ 50u32;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 294u32;
    let mut v98: u32 = v95.wrapping_sub(v97);
    let mut v99: u32 = v98 << 16 as u64;
    let mut v100: u32 = v26 as u32;
    let mut v101: u32 = v100 ^ 50u32;
    let mut v102: u64 = v101 as u64;
    let mut v103: u32 = 1018019583u32.wrapping_sub(v101);
    let mut v104: u32 = v23 as u32;
    let mut v105: u32 = v104 ^ 50u32;
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106 & 16777148u32;
    let mut v108: u32 = v105.wrapping_sub(v107);
    let mut v109: u32 = v108 << 8 as u64;
    let mut v110: u32 = v99.wrapping_add(814940160u32);
    let mut v111: u32 = v110 ^ 814940160u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 1453326336u32;
    let mut v114: u32 = v111.wrapping_add(726690785u32);
    let mut v115: u32 = v114.wrapping_sub(v113);
    let mut v116: u32 = v109.wrapping_add(1545526784u32);
    let mut v117: u32 = v116 ^ 1545526784u32;
    let mut v118: u64 = v117 as u64;
    let mut v119: u32 = v117 << 1 as u64;
    let mut v120: u32 = v119 & 1501908992u32;
    let mut v121: u32 = v117.wrapping_add(750954506u32);
    let mut v122: u32 = v121.wrapping_sub(v120);
    let mut v123: u32 = v115 ^ 726690785u32;
    let mut v124: u32 = v122 ^ 750954506u32;
    let mut v125: u32 = v124 | v123;
    let mut v126: u32 = v125 << 1 as u64;
    let mut v127: u32 = v126 & 4020833772u32;
    let mut v128: u32 = v125.wrapping_add(2010416886u32);
    let mut v129: u32 = v128.wrapping_sub(v127);
    let mut v130: u32 = v129 ^ 2010416886u32;
    let mut v131: u32 = v103 ^ 1018019583u32;
    let mut v132: u32 = v130 | v131;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 13900896u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u32 = v135 << 8 as u64;
    let mut v137: u32 = v136.wrapping_add(3926798336u32);
    let mut v138: u32 = v137 ^ 3926798336u32;
    let mut v139: u32 = v138 << 1 as u64;
    let mut v140: u32 = v139 & 2886214656u32;
    let mut v141: u32 = v138.wrapping_add(1443107526u32);
    let mut v142: u32 = v141.wrapping_sub(v140);
    let mut v143: u32 = v13 as u32;
    let mut v144: u32 = v143 ^ 50u32;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 250u32;
    let mut v147: u32 = v144.wrapping_add(294197629u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v142 ^ 1443107526u32;
    let mut v150: u32 = v148 ^ 294197629u32;
    let mut v151: u32 = v149 | v150;
    let mut v152: u64 = v151 as u64;
    let mut v153: u64 = v9
        .wrapping_add(18446744073709547800 as u64);
    prefix_write_sized::<8>(ctx, v153, v152);
    let mut v155: u32 = v151 << 1 as u64;
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v9
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, v157, v156);
    let mut v159: u64 = v0 << 32 as u64;
    let mut v160: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v161: u64 = (v159 as i64 >> 30 as u64)
        as u64;
    let mut v162: u64 = v161.wrapping_add(v160);
    let mut v163: u64 = prefix_read_sized::<4>(ctx, v162);
    let mut v164: u64 = v163 << 32 as u64;
    let mut v165: u64 = (v164 as i64 >> 32 as u64)
        as u64;
    let mut v166: u64 = p1
        .wrapping_add(2916962 as u64);
    let mut v167: u64 = v165.wrapping_add(v166);
    let mut v168: u8 = ((v167 < v166) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v169: u64 = (18446744073706634653 as u64)
        .wrapping_sub(p1);
    let mut v170: u64 = v169 ^ v165;
    let mut v171: u64 = v167 ^ v166;
    let mut v172: u64 = v171 & v170;
    let mut v173: u8 = ((v167 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v174: u8 = v167 as u8;
    let mut v175: u8 = (v174 as u64 >> 4 as u64)
        as u8;
    let mut v176: u8 = v175 ^ v174;
    let mut v177: u8 = (v176 as u64 >> 2 as u64)
        as u8;
    let mut v178: u8 = v177 ^ v176;
    let mut v179: u8 = (v178 as u64 >> 1 as u64)
        as u8;
    let mut v180: u8 = v179 ^ v178;
    let mut v181: u64 = p1
        .wrapping_add(2917456 as u64);
    let mut v182: u64 = v167.wrapping_sub(p1);
    *p0 = 1518669493 as u64;
    *v1 = v2;
    *v3 = v156;
    *v4 = 2859588109 as u64;
    *v6 = v181;
    *v7 = v167;
    *v8 = v9;
    *v10 = v11;
    *v12 = v160;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v118;
    *v24 = v86;
    *v25 = v102;
    let mut v199: u8 = v180 << 2 as u64;
    let mut v200: u8 = v199 & 4u8;
    let mut v201: u8 = v168;
    let mut v202: u8 = v200 | v201;
    let mut v203: u8 = v202 ^ 4u8;
    let mut v204: u64 = v203 as u64;
    let mut v205: u64 = (if v173 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v206: u64 = v167 >> 56 as u64;
    let mut v207: u64 = v206 & (128 as u64);
    let mut v208: u64 = v172 >> 52 as u64;
    let mut v209: u64 = v208 & (2048 as u64);
    let mut v210: u64 = v207 | v205;
    let mut v211: u64 = v210 | v209;
    let mut v212: u64 = v211 | v204;
    *v27 = v212;
    *v28 = 2245 as u64;
    return v182;
}
pub(crate) unsafe fn temari_spc_key_setup_2c8450(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v25.wrapping_mul(5621u32);
    let mut v27: u32 = v25.wrapping_mul(6419u32);
    let mut v28: u32 = v26.wrapping_add(1953764295u32);
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v2.wrapping_mul(v29);
    let mut v31: u64 = v30 >> 44 as u64;
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_mul(4294961144u32);
    let mut v34: u32 = v33.wrapping_add(v28);
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = v27.wrapping_add(1272502351u32);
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
    let mut v56: u8 = ((v55 == (1518669748 as u64))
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
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v63: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v64: u32 = (if v56 as i32 != 0 {
        3 as u64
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
    let mut v73: u64 = v72.wrapping_add(v10);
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
    *v62 = v77;
    *v1 = v2;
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
