#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{prefix_allocate,prefix_read_sized,prefix_write_sized};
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
pub(crate) unsafe fn temari_spc_prefix_caller_264229(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v3 as u32;
    let mut v30: u32 = v5 as u32;
    let mut v31: u32 = v30.wrapping_sub(v29);
    let mut v32: u32 = v31.wrapping_add(1659048687u32);
    let mut v33: u32 = v7 as u32;
    let mut v34: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v33 as u64
    } else {
        (v33 as u64)
            << (23 as u64 & 31 as u64)
            | v33 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v35: u32 = v32 ^ 2635918608u32;
    let mut v36: u32 = v16 as u32;
    let mut v37: u32 = v34.wrapping_add(v36);
    let mut v38: u32 = v37.wrapping_add(3996178387u32);
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = v35.wrapping_add(1219003u32);
    let mut v41: u32 = v40.wrapping_add(v38);
    let mut v42: u32 = v41 << 1 as u64;
    let mut v43: u32 = v42.wrapping_add(673777600u32);
    let mut v44: u32 = v43 & 2593703338u32;
    let mut v45: u32 = v41.wrapping_add(3781224117u32);
    let mut v46: u32 = v45.wrapping_sub(v44);
    let mut v47: u32 = v26 as u32;
    let mut v48: u32 = v46 ^ v47;
    let mut v49: u32 = v48 ^ 1296851669u32;
    let mut v50: u32 = v49 << 1 as u64;
    let mut v51: u32 = v50 & 3872361724u32;
    let mut v52: u32 = v49.wrapping_add(1936180862u32);
    let mut v53: u32 = v52.wrapping_sub(v51);
    let mut v54: u32 = v0 as u32;
    let mut v55: u32 = v54.wrapping_add(3003897158u32);
    let mut v56: u32 = v37.wrapping_add(2186802541u32);
    let mut v57: u32 = v53 ^ 1936180862u32;
    let mut v58: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v59: u64 = prefix_read_sized::<4>(ctx, v58);
    let mut v60: u32 = v59 as u32;
    let mut v61: u32 = v57.wrapping_add(v60);
    let mut v62: u32 = v61 ^ 2146524379u32;
    let mut v63: u32 = v61 << 1 as u64;
    let mut v64: u32 = v63 & 4293048758u32;
    let mut v65: u32 = v36.wrapping_add(937970931u32);
    let mut v66: u32 = v65.wrapping_add(v62);
    let mut v67: u32 = v66.wrapping_add(v64);
    let mut v68: u32 = v55 ^ v56;
    let mut v69: u32 = v68 ^ 760982818u32;
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70 & 3377592540u32;
    let mut v72: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v67 as u64
    } else {
        (v67 as u64)
            << (12 as u64 & 31 as u64)
            | v67 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v73: u32 = v69.wrapping_add(1688796270u32);
    let mut v74: u32 = v73.wrapping_sub(v71);
    let mut v75: u32 = v74 ^ 2606171025u32;
    let mut v76: u32 = v24 as u32;
    let mut v77: u32 = v72.wrapping_add(v76);
    let mut v78: u32 = v77.wrapping_add(717082429u32);
    let mut v79: u64 = v78 as u64;
    let mut v80: u32 = v75.wrapping_add(2604806613u32);
    let mut v81: u32 = v80.wrapping_add(v78);
    let mut v82: u32 = v81 ^ 1287355775u32;
    let mut v83: u32 = v19 as u32;
    let mut v84: u32 = v82.wrapping_sub(v83);
    let mut v85: u32 = v81 << 1 as u64;
    let mut v86: u32 = v85 & 2574711550u32;
    let mut v87: u32 = v86.wrapping_add(v84);
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88.wrapping_add(1529394360u32);
    let mut v90: u32 = v89 & 3320855544u32;
    let mut v91: u32 = v87.wrapping_add(2425124952u32);
    let mut v92: u32 = v91.wrapping_sub(v90);
    let mut v93: u32 = v92 ^ 1660427772u32;
    let mut v94: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v95: u64 = prefix_read_sized::<8>(ctx, v94);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96.wrapping_add(1226417901u32);
    let mut v98: u32 = v93 & v97;
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99 & 1632034024u32;
    let mut v101: u32 = v98.wrapping_sub(v100);
    let mut v102: u32 = v92 ^ v97;
    let mut v103: u32 = v102 ^ 1660427772u32;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 827599570u32;
    let mut v106: u32 = v103.wrapping_add(413799785u32);
    let mut v107: u32 = v106.wrapping_sub(v105);
    let mut v108: u32 = v101 << 1 as u64;
    let mut v109: u32 = v108.wrapping_add(3779517672u32);
    let mut v110: u32 = v109 ^ 2600415255u32;
    let mut v111: u32 = v107 ^ 413799785u32;
    let mut v112: u32 = v101 << 2 as u64;
    let mut v113: u32 = v112.wrapping_add(3264068048u32);
    let mut v114: u32 = v113 & 4151564796u32;
    let mut v115: u32 = v114 ^ 3254884816u32;
    let mut v116: u32 = v111.wrapping_add(2219184897u32);
    let mut v117: u32 = v116.wrapping_add(v110);
    let mut v118: u32 = v117.wrapping_add(v115);
    let mut v119: u32 = v118 ^ 4147066879u32;
    let mut v120: u32 = v118 << 1 as u64;
    let mut v121: u32 = v120 & 3999166462u32;
    let mut v122: u32 = v76.wrapping_add(204071297u32);
    let mut v123: u32 = v122.wrapping_add(v119);
    let mut v124: u32 = v123.wrapping_add(v121);
    let mut v125: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v124 as u64
    } else {
        (v124 as u64)
            << (31 as u64 & 31 as u64)
            | v124 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v126: u32 = v83.wrapping_add(2242914341u32);
    let mut v127: u32 = v126.wrapping_add(v125);
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128 & 2999240316u32;
    let mut v130: u32 = v127.wrapping_sub(v129);
    let mut v131: u32 = v77.wrapping_add(3321889041u32);
    let mut v132: u32 = v130.wrapping_add(1499620158u32);
    let mut v133: u64 = v132 as u64;
    let mut v134: u32 = v132 ^ v131;
    let mut v135: u32 = v134 ^ 1499620158u32;
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136 & 2878290462u32;
    let mut v138: u32 = v135.wrapping_add(1439145231u32);
    let mut v139: u32 = v138.wrapping_sub(v137);
    let mut v140: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v141: u64 = prefix_read_sized::<4>(ctx, v140);
    let mut v142: u32 = v141 as u32;
    let mut v143: u32 = v142 ^ 483870786u32;
    let mut v144: u64 = v143 as u64;
    prefix_write_sized::<4>(ctx, v140, v144);
    let mut v146: u32 = v139 ^ 2855822064u32;
    let mut v147: u32 = v146.wrapping_add(v143);
    let mut v148: u32 = v147 ^ 4269799933u32;
    let mut v149: u32 = v147 << 1 as u64;
    let mut v150: u32 = v149 & 4244632570u32;
    let mut v151: u32 = v150.wrapping_add(v148);
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152.wrapping_add(3178665558u32);
    let mut v154: u32 = v153 & 2374806512u32;
    let mut v155: u32 = v151.wrapping_add(629252387u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u32 = v156 ^ 1446552595u32;
    let mut v158: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v157 as u64
    } else {
        (v157 as u64)
            << (31 as u64 & 31 as u64)
            | v157 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v159: u32 = v136 & 3401037146u32;
    let mut v160: u32 = v135.wrapping_add(1700518573u32);
    let mut v161: u32 = v160.wrapping_sub(v159);
    let mut v162: u32 = v158 ^ 2290055413u32;
    let mut v163: u32 = (if 1 as u64
        & 31 as u64 == 0 as u64
    {
        v162 as u64
    } else {
        (v162 as u64)
            << (1 as u64 & 31 as u64)
            | v162 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        1 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v164: u32 = v126.wrapping_add(v163);
    let mut v165: u32 = v132 ^ 1499620158u32;
    let mut v166: u64 = v165 as u64;
    let mut v167: u32 = v165 << 1 as u64;
    let mut v168: u32 = v167.wrapping_add(2147483646u32);
    let mut v169: u32 = v168 & 1728107040u32;
    let mut v170: u32 = v165.wrapping_add(864053519u32);
    let mut v171: u32 = v170.wrapping_sub(v169);
    let mut v172: u32 = (if 18 as u64
        & 31 as u64 == 0 as u64
    {
        v164 as u64
    } else {
        (v164 as u64)
            << (18 as u64 & 31 as u64)
            | v164 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        18 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v173: u32 = v172.wrapping_add(v38);
    let mut v174: u32 = v173.wrapping_add(2485591450u32);
    let mut v175: u32 = v173.wrapping_add(1219003u32);
    let mut v176: u64 = v175 as u64;
    let mut v177: u32 = v173.wrapping_add(3377415971u32);
    let mut v178: u64 = v177 as u64;
    let mut v179: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v180: u64 = prefix_read_sized::<8>(ctx, v179);
    let mut v181: u32 = v180 as u32;
    let mut v182: u32 = v161 ^ 2594448722u32;
    let mut v183: u32 = v182.wrapping_add(2484372447u32);
    let mut v184: u32 = v183.wrapping_add(v175);
    let mut v185: u32 = v184 ^ 4046438397u32;
    let mut v186: u32 = v184 << 1 as u64;
    let mut v187: u32 = v186 & 3797909498u32;
    let mut v188: u32 = v37.wrapping_add(33148830u32);
    let mut v189: u32 = v188.wrapping_add(v181);
    let mut v190: u32 = v189.wrapping_sub(v77);
    let mut v191: u32 = v190.wrapping_add(v185);
    let mut v192: u32 = v191.wrapping_add(v187);
    let mut v193: u32 = v171 ^ v174;
    let mut v194: u32 = v193 ^ 864053520u32;
    let mut v195: u32 = v194 << 1 as u64;
    let mut v196: u32 = v195 & 2428104940u32;
    let mut v197: u32 = 0u32.wrapping_sub(v196);
    let mut v198: u64 = v197 as u64;
    let mut v199: u32 = v194.wrapping_add(1214052470u32);
    let mut v200: u32 = v199.wrapping_sub(v196);
    let mut v201: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v192 as u64
    } else {
        (v192 as u64)
            << (23 as u64 & 31 as u64)
            | v192 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = v200 ^ 3080914825u32;
    let mut v204: u32 = v77.wrapping_add(4185093868u32);
    let mut v205: u32 = v204.wrapping_add(v201);
    let mut v206: u64 = v205 as u64;
    let mut v207: u32 = v203.wrapping_add(284482733u32);
    let mut v208: u32 = v207.wrapping_add(v205);
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209.wrapping_add(120543986u32);
    let mut v211: u32 = v210 & 241488572u32;
    let mut v212: u32 = v208.wrapping_add(3268024023u32);
    let mut v213: u32 = v212.wrapping_sub(v211);
    let mut v214: u32 = v132 ^ v213;
    let mut v215: u32 = v214 ^ 1582303840u32;
    let mut v216: u32 = v14 as u32;
    let mut v217: u32 = v215.wrapping_add(v216);
    let mut v218: u64 = v217 as u64;
    let mut v219: u32 = v217 ^ 4009098238u32;
    let mut v220: u8 = ((v217 == 4009098238 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v221: u8 = ((v217 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v222: u8 = v219 as u8;
    let mut v223: u8 = (v222 as u64 >> 4 as u64)
        as u8;
    let mut v224: u8 = v223 ^ v222;
    let mut v225: u8 = (v224 as u64 >> 2 as u64)
        as u8;
    let mut v226: u8 = v225 ^ v224;
    let mut v227: u8 = (v226 as u64 >> 1 as u64)
        as u8;
    let mut v228: u8 = v227 ^ v226;
    let mut v229: u64 = v219 as u64;
    *p0 = v166;
    *v1 = v133;
    *v2 = v218;
    *v4 = v198;
    *v6 = v229;
    *v8 = v202;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v79;
    *v17 = v178;
    *v18 = v176;
    *v20 = v39;
    *v21 = v22;
    *v23 = v24;
    *v25 = v206;
    let mut v246: u8 = v228 << 2 as u64;
    let mut v247: u8 = v246 & 4u8;
    let mut v248: u8 = v247 ^ 4u8;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = (if v220 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v251: u64 = (if v221 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v252: u64 = v251 | v250;
    let mut v253: u64 = v252 | v249;
    *v27 = v253;
    *v28 = 2245 as u64;
    return 2508107 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26454b(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v3 << 1 as u64;
    let mut v28: u64 = v27 & (3723229180 as u64);
    let mut v29: u64 = v6
        .wrapping_add(3468011439 as u64);
    let mut v30: u64 = v29.wrapping_add(v28);
    let mut v31: u64 = v30.wrapping_add(v15);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v32.wrapping_add(3936669693u32);
    let mut v34: u32 = (if 11 as u64
        & 31 as u64 == 0 as u64
    {
        v33 as u64
    } else {
        (v33 as u64)
            << (11 as u64 & 31 as u64)
            | v33 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        11 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v35: u32 = v19 as u32;
    let mut v36: u32 = v35 << 1 as u64;
    let mut v37: u32 = v36.wrapping_add(673777596u32);
    let mut v38: u32 = v37 & 1970780662u32;
    let mut v39: u32 = v0 as u32;
    let mut v40: u32 = v34.wrapping_add(v39);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551520 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v17 as u32;
    let mut v45: u64 = v15.wrapping_add(v8);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v46.wrapping_add(2604806612u32);
    let mut v48: u32 = v44.wrapping_add(93565809u32);
    let mut v49: u32 = v48.wrapping_sub(v38);
    let mut v50: u32 = v47 ^ v49;
    let mut v51: u32 = v50 ^ 985390331u32;
    let mut v52: u32 = v51 << 1 as u64;
    let mut v53: u32 = v52 & 423081038u32;
    let mut v54: u32 = v51.wrapping_add(211540519u32);
    let mut v55: u32 = v54.wrapping_sub(v53);
    let mut v56: u32 = v40 << 1 as u64;
    let mut v57: u32 = v56 & 3939587828u32;
    let mut v58: u32 = v40.wrapping_sub(v57);
    let mut v59: u32 = v24 as u32;
    let mut v60: u32 = v59 << 1 as u64;
    let mut v61: u32 = v60.wrapping_add(2568557640u32);
    let mut v62: u32 = v61 & 4073476818u32;
    let mut v63: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64.wrapping_add(v19);
    let mut v66: u32 = v65 as u32;
    let mut v67: u32 = v58.wrapping_add(1969793914u32);
    let mut v68: u32 = v46.wrapping_add(346577724u32);
    let mut v69: u32 = v68.wrapping_sub(v62);
    let mut v70: u32 = v67 ^ 1969793914u32;
    let mut v71: u32 = v55 ^ 4083426776u32;
    let mut v72: u32 = v70.wrapping_add(1u32);
    let mut v73: u32 = v72.wrapping_add(v71);
    let mut v74: u32 = v73 ^ 4023213945u32;
    let mut v75: u32 = v73 << 1 as u64;
    let mut v76: u32 = v75 & 3751460594u32;
    let mut v77: u32 = v39.wrapping_add(93852204u32);
    let mut v78: u32 = v77.wrapping_add(v44);
    let mut v79: u32 = v78.wrapping_add(v43);
    let mut v80: u32 = v79.wrapping_add(v74);
    let mut v81: u32 = v80.wrapping_add(v76);
    let mut v82: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v81 as u64
    } else {
        (v81 as u64)
            << (8 as u64 & 31 as u64)
            | v81 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v83: u32 = v82.wrapping_add(v35);
    let mut v84: u32 = v83.wrapping_add(3376196968u32);
    let mut v85: u32 = v83.wrapping_add(123732485u32);
    let mut v86: u64 = v85 as u64;
    let mut v87: u32 = v83.wrapping_add(2484372447u32);
    let mut v88: u32 = v87 ^ v70;
    let mut v89: u32 = v88 << 1 as u64;
    let mut v90: u32 = v89 & 421150118u32;
    let mut v91: u32 = v88.wrapping_add(210575059u32);
    let mut v92: u32 = v91.wrapping_sub(v90);
    let mut v93: u32 = v69 ^ v67;
    let mut v94: u32 = v93 ^ 4092689900u32;
    let mut v95: u32 = v94.wrapping_add(3403142776u32);
    let mut v96: u32 = v95.wrapping_add(v84);
    let mut v97: u32 = v96 ^ 735823373u32;
    let mut v98: u32 = v96 << 1 as u64;
    let mut v99: u32 = v98 & 1471646746u32;
    let mut v100: u32 = v46.wrapping_add(1666676523u32);
    let mut v101: u32 = v100.wrapping_add(v66);
    let mut v102: u32 = v101.wrapping_add(v97);
    let mut v103: u32 = v102.wrapping_add(v99);
    let mut v104: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v103 as u64
    } else {
        (v103 as u64)
            << (22 as u64 & 31 as u64)
            | v103 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v105: u32 = v92 ^ 210575059u32;
    let mut v106: u32 = v105.wrapping_add(1u32);
    let mut v107: u32 = v106 ^ 1605892637u32;
    let mut v108: u32 = v104.wrapping_add(v59);
    let mut v109: u32 = v108.wrapping_add(284482733u32);
    let mut v110: u32 = v106 << 1 as u64;
    let mut v111: u32 = v110 & 3211785274u32;
    let mut v112: u32 = v107.wrapping_add(1541387099u32);
    let mut v113: u32 = v112.wrapping_add(v109);
    let mut v114: u32 = v113.wrapping_add(v111);
    let mut v115: u32 = v108.wrapping_add(3431762469u32);
    let mut v116: u32 = v115 ^ v87;
    let mut v117: u32 = v116 << 1 as u64;
    let mut v118: u32 = v117 & 1998820048u32;
    let mut v119: u32 = v116.wrapping_add(999410024u32);
    let mut v120: u32 = v119.wrapping_sub(v118);
    let mut v121: u32 = v108.wrapping_add(3897246348u32);
    let mut v122: u32 = v114 ^ v70;
    let mut v123: u64 = v10
        .wrapping_add(18446744073709551544 as u64);
    let mut v124: u64 = prefix_read_sized::<8>(ctx, v123);
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = v125.wrapping_add(5543945u32);
    let mut v127: u32 = v126.wrapping_add(v122);
    let mut v128: u32 = v127 ^ 1308589660u32;
    let mut v129: u32 = v127 << 1 as u64;
    let mut v130: u32 = v129 & 2617179320u32;
    let mut v131: u32 = v59.wrapping_add(1217935701u32);
    let mut v132: u32 = v131.wrapping_add(v128);
    let mut v133: u32 = v132.wrapping_add(v130);
    let mut v134: u32 = v109 << 1 as u64;
    let mut v135: u32 = v134.wrapping_add(1999592178u32);
    let mut v136: u32 = v135 & 3827743146u32;
    let mut v137: u32 = v64 as u32;
    let mut v138: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v133 as u64
    } else {
        (v133 as u64)
            << (23 as u64 & 31 as u64)
            | v133 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v139: u32 = v138.wrapping_add(v70);
    let mut v140: u32 = v139 ^ 4294965694u32;
    let mut v141: u32 = v139 << 1 as u64;
    let mut v142: u32 = v141 & 4294964092u32;
    let mut v143: u32 = v142.wrapping_add(v140);
    let mut v144: u64 = v143 as u64;
    let mut v145: u32 = v143.wrapping_add(1602u32);
    let mut v146: u32 = v108.wrapping_add(1050666747u32);
    let mut v147: u32 = v146.wrapping_sub(v136);
    let mut v148: u32 = v143 << 1 as u64;
    let mut v149: u32 = v148.wrapping_add(3202u32);
    let mut v150: u32 = v149 & 1181528950u32;
    let mut v151: u32 = v147 ^ v145;
    let mut v152: u32 = v151 ^ 1913871573u32;
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153 & 1058479022u32;
    let mut v155: u32 = v152.wrapping_add(529239511u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u64 = v10
        .wrapping_add(18446744073709551472 as u64);
    let mut v158: u64 = prefix_read_sized::<8>(ctx, v157);
    let mut v159: u32 = v158 as u32;
    let mut v160: u32 = v120 ^ 3295557271u32;
    let mut v161: u32 = v145.wrapping_add(v160);
    let mut v162: u32 = v161 ^ 4277102587u32;
    let mut v163: u32 = v161 & 4277102587u32;
    let mut v164: u64 = v163 as u64;
    let mut v165: u32 = v163 << 1 as u64;
    let mut v166: u32 = v159.wrapping_add(3579125394u32);
    let mut v167: u32 = v166.wrapping_add(v70);
    let mut v168: u32 = v167.wrapping_add(v85);
    let mut v169: u32 = v168.wrapping_add(v162);
    let mut v170: u32 = v169.wrapping_add(v165);
    let mut v171: u32 = (if 11 as u64
        & 31 as u64 == 0 as u64
    {
        v170 as u64
    } else {
        (v170 as u64)
            << (11 as u64 & 31 as u64)
            | v170 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        11 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v172: u32 = v87.wrapping_add(v171);
    let mut v173: u32 = v172 << 1 as u64;
    let mut v174: u32 = v173 & 3872994244u32;
    let mut v175: u32 = v172.wrapping_sub(v174);
    let mut v176: u32 = v175.wrapping_add(1936497122u32);
    let mut v177: u64 = v176 as u64;
    let mut v178: u32 = v176 ^ 1936497122u32;
    let mut v179: u64 = v178 as u64;
    let mut v180: u32 = v156 ^ 529239511u32;
    let mut v181: u32 = v178.wrapping_add(v180);
    let mut v182: u32 = v181 ^ 3758096375u32;
    let mut v183: u32 = v181 << 1 as u64;
    let mut v184: u32 = v183 & 3221225454u32;
    let mut v185: u32 = v137.wrapping_add(1740751200u32);
    let mut v186: u32 = v185.wrapping_add(v84);
    let mut v187: u32 = v186.wrapping_add(v121);
    let mut v188: u32 = v187.wrapping_sub(v134);
    let mut v189: u32 = v188.wrapping_add(v182);
    let mut v190: u32 = v189.wrapping_add(v184);
    let mut v191: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v190 as u64
    } else {
        (v190 as u64)
            << (8 as u64 & 31 as u64)
            | v190 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v192: u32 = v115.wrapping_add(v191);
    let mut v193: u32 = v192 << 1 as u64;
    let mut v194: u32 = v193 & 2579462252u32;
    let mut v195: u32 = v192.wrapping_sub(v194);
    let mut v196: u32 = v143.wrapping_add(590766076u32);
    let mut v197: u32 = v196.wrapping_sub(v150);
    let mut v198: u32 = v195.wrapping_add(1289731126u32);
    let mut v199: u64 = v198 as u64;
    let mut v200: u32 = v197 ^ v176;
    let mut v201: u32 = v200 ^ v198;
    let mut v202: u32 = v201 ^ 478510191u32;
    let mut v203: u32 = v202.wrapping_sub(v143);
    let mut v204: u32 = v203.wrapping_add(4294965694u32);
    let mut v205: u32 = v204 ^ 4294421471u32;
    let mut v206: u64 = v205 as u64;
    let mut v207: u64 = v10
        .wrapping_add(18446744073709551328 as u64);
    let mut v208: u64 = prefix_read_sized::<8>(ctx, v207);
    let mut v209: u32 = v208 as u32;
    let mut v210: u32 = v121.wrapping_add(v209);
    let mut v211: u32 = v210.wrapping_add(v205);
    let mut v212: u64 = v211 as u64;
    let mut v213: u32 = v204 & 4294421471u32;
    let mut v214: u64 = v213 as u64;
    let mut v215: u32 = v213 << 1 as u64;
    let mut v216: u32 = v215.wrapping_add(v211);
    let mut v217: u32 = v216.wrapping_add(830419365u32);
    let mut v218: u8 = ((v216 > 3464547930 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v219: u32 = v216 ^ 4294967295u32;
    let mut v220: u32 = v217 & v219;
    let mut v221: u8 = ((v217 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v222: u8 = v217 as u8;
    let mut v223: u8 = (v222 as u64 >> 4 as u64)
        as u8;
    let mut v224: u8 = v223 ^ v222;
    let mut v225: u8 = (v224 as u64 >> 2 as u64)
        as u8;
    let mut v226: u8 = v225 ^ v224;
    let mut v227: u8 = (v226 as u64 >> 1 as u64)
        as u8;
    let mut v228: u8 = v227 ^ v226;
    let mut v229: u64 = v217 as u64;
    *p0 = v206;
    *v1 = v164;
    *v2 = v212;
    *v4 = v199;
    *v5 = v208;
    *v7 = v214;
    *v9 = v10;
    *v11 = v12;
    *v13 = v158;
    *v14 = v124;
    *v16 = v177;
    *v18 = v229;
    *v20 = v86;
    *v21 = v42;
    *v22 = v179;
    *v23 = v144;
    let mut v246: u8 = v228 << 2 as u64;
    let mut v247: u8 = v246 & 4u8;
    let mut v248: u8 = v218;
    let mut v249: u8 = v247 | v248;
    let mut v250: u8 = v249 ^ 4u8;
    let mut v251: u64 = v250 as u64;
    let mut v252: u64 = (if v221 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v253: u32 = (v217 as u64 >> 24 as u64)
        as u32;
    let mut v254: u32 = v253 & 128u32;
    let mut v255: u64 = v254 as u64;
    let mut v256: u32 = (v220 as u64 >> 20 as u64)
        as u32;
    let mut v257: u32 = v256 & 2048u32;
    let mut v258: u64 = v257 as u64;
    let mut v259: u64 = v252 | v255;
    let mut v260: u64 = v259 | v258;
    let mut v261: u64 = v260 | v251;
    *v25 = v261;
    *v26 = 2245 as u64;
    return 2508928 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_264880(ctx: *mut super::prefix_context, 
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
    let mut v25: u64 = *v24;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u32 = v3 as u32;
    let mut v29: u32 = v28 ^ 1289731126u32;
    let mut v30: u32 = v29 << 1 as u64;
    let mut v31: u32 = v30.wrapping_add(4294967294u32);
    let mut v32: u32 = v31 & 3565326832u32;
    let mut v33: u32 = v18 as u32;
    let mut v34: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v33 as u64
    } else {
        (v33 as u64)
            << (22 as u64 & 31 as u64)
            | v33 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v35: u32 = v29.wrapping_add(1782663415u32);
    let mut v36: u32 = v35.wrapping_sub(v32);
    let mut v37: u32 = v25 as u32;
    let mut v38: u32 = v34.wrapping_add(v37);
    let mut v39: u32 = v38.wrapping_add(1602u32);
    let mut v40: u32 = v23 as u32;
    let mut v41: u32 = v40 << 1 as u64;
    let mut v42: u32 = v41.wrapping_add(2u32);
    let mut v43: u32 = v42 & 3027550418u32;
    let mut v44: u32 = v40.wrapping_add(1513775210u32);
    let mut v45: u32 = v44.wrapping_sub(v43);
    let mut v46: u32 = v45 ^ v28;
    let mut v47: u32 = v46 ^ 384162911u32;
    let mut v48: u32 = v39.wrapping_add(v47);
    let mut v49: u32 = v48 ^ 2046155774u32;
    let mut v50: u32 = v16 as u32;
    let mut v51: u32 = v50 ^ 2358470173u32;
    let mut v52: u32 = v48 << 1 as u64;
    let mut v53: u32 = v52 & 4092311548u32;
    let mut v54: u32 = v51.wrapping_add(2248811523u32);
    let mut v55: u32 = v54.wrapping_add(v49);
    let mut v56: u32 = v55.wrapping_add(v53);
    let mut v57: u32 = v14 as u32;
    let mut v58: u32 = v56 ^ 1878687742u32;
    let mut v59: u32 = v56 << 1 as u64;
    let mut v60: u32 = v59 & 3757375484u32;
    let mut v61: u32 = v57.wrapping_add(437457541u32);
    let mut v62: u32 = v61.wrapping_add(v37);
    let mut v63: u32 = v62.wrapping_add(v58);
    let mut v64: u32 = v63.wrapping_add(v60);
    let mut v65: u32 = v36 ^ v39;
    let mut v66: u32 = v65 ^ 1782663416u32;
    let mut v67: u32 = v66 << 1 as u64;
    let mut v68: u32 = v67 & 3306976518u32;
    let mut v69: u32 = v66.wrapping_add(1653488259u32);
    let mut v70: u32 = v69.wrapping_sub(v68);
    let mut v71: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v64 as u64
    } else {
        (v64 as u64)
            << (23 as u64 & 31 as u64)
            | v64 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v72: u32 = v71.wrapping_add(v40);
    let mut v73: u32 = v72 ^ 3552886271u32;
    let mut v74: u32 = v70 ^ 2641479036u32;
    let mut v75: u32 = v72 << 1 as u64;
    let mut v76: u32 = v75 & 2810805246u32;
    let mut v77: u32 = v76.wrapping_add(v73);
    let mut v78: u64 = v77 as u64;
    let mut v79: u32 = v77.wrapping_add(v74);
    let mut v80: u32 = v79 << 1 as u64;
    let mut v81: u32 = v80.wrapping_add(1484162052u32);
    let mut v82: u32 = v81 & 2781463262u32;
    let mut v83: u32 = v79.wrapping_add(2132812657u32);
    let mut v84: u32 = v83.wrapping_sub(v82);
    let mut v85: u32 = v84 ^ v28;
    let mut v86: u32 = v85 ^ 507207001u32;
    let mut v87: u32 = v5 as u32;
    let mut v88: u32 = v87.wrapping_add(344250992u32);
    let mut v89: u32 = v88.wrapping_add(v86);
    let mut v90: u32 = v89 ^ 4155957247u32;
    let mut v91: u32 = v89 << 1 as u64;
    let mut v92: u32 = v91 & 4016947198u32;
    let mut v93: u32 = v92.wrapping_add(v90);
    let mut v94: u32 = v77 << 1 as u64;
    let mut v95: u32 = v94.wrapping_add(1484162048u32);
    let mut v96: u32 = v95 & 2851449920u32;
    let mut v97: u32 = v93 << 1 as u64;
    let mut v98: u32 = v97.wrapping_add(547010186u32);
    let mut v99: u32 = v98 & 2192922994u32;
    let mut v100: u32 = v93.wrapping_sub(v99);
    let mut v101: u32 = v100.wrapping_add(1369966590u32);
    let mut v102: u32 = v101 ^ 1096461497u32;
    let mut v103: u32 = v102 & v40;
    let mut v104: u32 = v103 << 1 as u64;
    let mut v105: u32 = v104 & 544739600u32;
    let mut v106: u32 = v103.wrapping_sub(v105);
    let mut v107: u32 = v38 << 1 as u64;
    let mut v108: u32 = v107.wrapping_add(3206u32);
    let mut v109: u32 = v108 & 1268746382u32;
    let mut v110: u32 = v77.wrapping_add(742081025u32);
    let mut v111: u32 = v38.wrapping_add(634374794u32);
    let mut v112: u32 = v111.wrapping_sub(v109);
    let mut v113: u32 = v112 ^ v110;
    let mut v114: u32 = v113 ^ 634373191u32;
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 3487062440u32;
    let mut v117: u32 = v114.wrapping_add(1743531220u32);
    let mut v118: u32 = v117.wrapping_sub(v116);
    let mut v119: u32 = v106 << 1 as u64;
    let mut v120: u32 = v119.wrapping_add(544739600u32);
    let mut v121: u32 = v120 ^ 1529247215u32;
    let mut v122: u32 = v101 ^ v50;
    let mut v123: u32 = v122 ^ 842413403u32;
    let mut v124: u32 = v106 << 2 as u64;
    let mut v125: u32 = v124.wrapping_add(1089479200u32);
    let mut v126: u32 = v125 & 4139567612u32;
    let mut v127: u32 = v126 ^ 1085276192u32;
    let mut v128: u32 = v123.wrapping_add(2225183489u32);
    let mut v129: u32 = v128.wrapping_add(v121);
    let mut v130: u32 = v129.wrapping_add(v127);
    let mut v131: u32 = (if 11 as u64
        & 31 as u64 == 0 as u64
    {
        v130 as u64
    } else {
        (v130 as u64)
            << (11 as u64 & 31 as u64)
            | v130 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        11 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v132: u32 = v131.wrapping_add(v29);
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 1759465898u32;
    let mut v135: u32 = v132.wrapping_sub(v134);
    let mut v136: u32 = v135.wrapping_add(879732949u32);
    let mut v137: u64 = v136 as u64;
    let mut v138: u32 = v136 ^ 879732949u32;
    let mut v139: u64 = v138 as u64;
    let mut v140: u32 = v118 ^ 1743531220u32;
    let mut v141: u32 = v138.wrapping_add(v140);
    let mut v142: u32 = v141 ^ 3685677051u32;
    let mut v143: u64 = v8
        .wrapping_add(18446744073709551440 as u64);
    let mut v144: u64 = prefix_read_sized::<4>(ctx, v143);
    let mut v145: u32 = v144 as u32;
    let mut v146: u32 = v141 << 1 as u64;
    let mut v147: u32 = v146 & 3076386806u32;
    let mut v148: u32 = v29.wrapping_add(3192090857u32);
    let mut v149: u32 = v148.wrapping_add(v145);
    let mut v150: u32 = v149.wrapping_add(v38);
    let mut v151: u32 = v150.wrapping_add(v142);
    let mut v152: u32 = v151.wrapping_add(v147);
    let mut v153: u32 = v77.wrapping_add(2167805984u32);
    let mut v154: u32 = v153.wrapping_sub(v96);
    let mut v155: u32 = (if 8 as u64
        & 31 as u64 == 0 as u64
    {
        v152 as u64
    } else {
        (v152 as u64)
            << (8 as u64 & 31 as u64)
            | v152 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        8 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v156: u32 = v155.wrapping_add(v38);
    let mut v157: u64 = v156 as u64;
    let mut v158: u32 = v156.wrapping_add(1602u32);
    let mut v159: u64 = v158 as u64;
    let mut v160: u32 = v154 ^ v136;
    let mut v161: u32 = v160 ^ v158;
    let mut v162: u32 = v161 ^ 1620410101u32;
    let mut v163: u32 = v162 << 1 as u64;
    let mut v164: u32 = v163 & 2224830778u32;
    let mut v165: u32 = v162.wrapping_add(1112415389u32);
    let mut v166: u32 = v165.wrapping_sub(v164);
    let mut v167: u32 = v138.wrapping_add(1u32);
    let mut v168: u32 = v167 ^ 4275002365u32;
    let mut v169: u32 = v167 << 1 as u64;
    let mut v170: u32 = v169 & 4255037434u32;
    let mut v171: u32 = v168.wrapping_add(19964931u32);
    let mut v172: u32 = v171.wrapping_add(v170);
    let mut v173: u32 = v156.wrapping_add(1623013107u32);
    let mut v174: u32 = v173 << 1 as u64;
    let mut v175: u32 = v174.wrapping_add(1048944288u32);
    let mut v176: u32 = v175 & 1715538722u32;
    let mut v177: u32 = v173.wrapping_sub(v176);
    let mut v178: u64 = v177 as u64;
    let mut v179: u32 = v166 ^ 1112415389u32;
    let mut v180: u32 = v12 as u32;
    let mut v181: u32 = v38.wrapping_add(v180);
    let mut v182: u64 = v181 as u64;
    let mut v183: u32 = v181.wrapping_add(1865579868u32);
    let mut v184: u32 = v183.wrapping_sub(v77);
    let mut v185: u32 = v184.wrapping_add(v179);
    let mut v186: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v185 as u64
    } else {
        (v185 as u64)
            << (22 as u64 & 31 as u64)
            | v185 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v187: u32 = v110.wrapping_add(v186);
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 552139574u32;
    let mut v190: u32 = v187.wrapping_sub(v189);
    let mut v191: u32 = v158 & v172;
    let mut v192: u32 = v191 ^ 1601433083u32;
    let mut v193: u32 = v191 & 3748916731u32;
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = v193 << 1 as u64;
    let mut v196: u32 = v190.wrapping_add(276069787u32);
    let mut v197: u64 = v196 as u64;
    let mut v198: u32 = v196 ^ 276069787u32;
    let mut v199: u64 = v198 as u64;
    let mut v200: u32 = v192.wrapping_add(2693534213u32);
    let mut v201: u32 = v200.wrapping_add(v195);
    let mut v202: u32 = v201.wrapping_add(v198);
    let mut v203: u32 = v202 << 1 as u64;
    let mut v204: u32 = v203 & 578779706u32;
    let mut v205: u32 = v202.wrapping_add(289389853u32);
    let mut v206: u32 = v205.wrapping_sub(v204);
    let mut v207: u32 = v136 ^ v206;
    let mut v208: u32 = v207 ^ 626005448u32;
    let mut v209: u32 = v21 as u32;
    let mut v210: u32 = v209.wrapping_add(2684373313u32);
    let mut v211: u32 = v210.wrapping_add(v208);
    let mut v212: u32 = v211 ^ 1878849983u32;
    let mut v213: u32 = v212.wrapping_add(v77);
    let mut v214: u64 = v213 as u64;
    let mut v215: u32 = v211 << 1 as u64;
    let mut v216: u32 = v215 & 3757699966u32;
    let mut v217: u32 = v216.wrapping_add(v213);
    let mut v218: u32 = v217.wrapping_add(442737413u32);
    let mut v219: u8 = ((v217 > 3852229882 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v220: u32 = v217 ^ 4294967295u32;
    let mut v221: u32 = v218 & v220;
    let mut v222: u8 = ((v218 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v223: u8 = v218 as u8;
    let mut v224: u8 = (v223 as u64 >> 4 as u64)
        as u8;
    let mut v225: u8 = v224 ^ v223;
    let mut v226: u8 = (v225 as u64 >> 2 as u64)
        as u8;
    let mut v227: u8 = v226 ^ v225;
    let mut v228: u8 = (v227 as u64 >> 1 as u64)
        as u8;
    let mut v229: u8 = v228 ^ v227;
    let mut v230: u64 = v218 as u64;
    *p0 = v230;
    *v0 = v194;
    *v1 = v197;
    *v2 = v178;
    *v4 = v214;
    *v6 = v137;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v78;
    *v15 = v199;
    *v17 = v182;
    *v19 = v157;
    *v20 = v21;
    *v22 = v139;
    *v24 = v159;
    let mut v247: u8 = v229 << 2 as u64;
    let mut v248: u8 = v247 & 4u8;
    let mut v249: u8 = v219;
    let mut v250: u8 = v248 | v249;
    let mut v251: u8 = v250 ^ 4u8;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = (if v222 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v254: u32 = (v218 as u64 >> 24 as u64)
        as u32;
    let mut v255: u32 = v254 & 128u32;
    let mut v256: u64 = v255 as u64;
    let mut v257: u32 = (v221 as u64 >> 20 as u64)
        as u32;
    let mut v258: u32 = v257 & 2048u32;
    let mut v259: u64 = v258 as u64;
    let mut v260: u64 = v253 | v256;
    let mut v261: u64 = v260 | v259;
    let mut v262: u64 = v261 | v252;
    *v26 = v262;
    *v27 = 2245 as u64;
    return 2509684 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_264b74(ctx: *mut super::prefix_context, 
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
    let mut v26: u32 = v5 as u32;
    let mut v27: u32 = v26.wrapping_add(3529725153u32);
    let mut v28: u32 = v0 as u32;
    let mut v29: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v28 as u64
    } else {
        (v28 as u64)
            << (23 as u64 & 31 as u64)
            | v28 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v30: u32 = v21 as u32;
    let mut v31: u32 = v29.wrapping_add(v30);
    let mut v32: u32 = v3 as u32;
    let mut v33: u32 = v27 ^ v32;
    let mut v34: u32 = v33 ^ 3702196213u32;
    let mut v35: u32 = v34.wrapping_add(1u32);
    let mut v36: u32 = v35.wrapping_add(v31);
    let mut v37: u32 = v36 ^ 1726821359u32;
    let mut v38: u32 = v36 << 1 as u64;
    let mut v39: u32 = v38 & 3453642718u32;
    let mut v40: u32 = v39.wrapping_add(v37);
    let mut v41: u32 = v40.wrapping_add(2568145937u32);
    let mut v42: u32 = v23 as u32;
    let mut v43: u32 = v41 & v42;
    let mut v44: u32 = v43 << 1 as u64;
    let mut v45: u32 = v44 & 1727406344u32;
    let mut v46: u32 = v43.wrapping_sub(v45);
    let mut v47: u64 = v9
        .wrapping_add(18446744073709551496 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v48.wrapping_add(v18);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = v46 << 1 as u64;
    let mut v52: u32 = v51.wrapping_add(3874889992u32);
    let mut v53: u32 = v52 ^ 420077302u32;
    let mut v54: u32 = v53.wrapping_add(2u32);
    let mut v55: u32 = v54 ^ 2079766911u32;
    let mut v56: u32 = v54 << 1 as u64;
    let mut v57: u32 = v56 & 4159533820u32;
    let mut v58: u32 = v50.wrapping_add(488380628u32);
    let mut v59: u32 = v58.wrapping_add(v40);
    let mut v60: u32 = v59.wrapping_add(v55);
    let mut v61: u32 = v60.wrapping_add(v57);
    let mut v62: u32 = v61 ^ 4294703101u32;
    let mut v63: u32 = v61 << 1 as u64;
    let mut v64: u32 = v63 & 4294438906u32;
    let mut v65: u32 = v30.wrapping_add(897956964u32);
    let mut v66: u32 = v65.wrapping_add(v62);
    let mut v67: u32 = v66.wrapping_add(v64);
    let mut v68: u32 = v15 as u32;
    let mut v69: u32 = v31 ^ v68;
    let mut v70: u32 = v69.wrapping_add(1u32);
    let mut v71: u32 = v70 ^ 4258004942u32;
    let mut v72: u32 = v70 << 1 as u64;
    let mut v73: u32 = v72 & 4221042588u32;
    let mut v74: u32 = v73.wrapping_add(v71);
    let mut v75: u32 = (if 11 as u64
        & 31 as u64 == 0 as u64
    {
        v67 as u64
    } else {
        (v67 as u64)
            << (11 as u64 & 31 as u64)
            | v67 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        11 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v76: u64 = v75 as u64;
    let mut v77: u32 = v18 as u32;
    let mut v78: u32 = v75.wrapping_add(v77);
    let mut v79: u32 = v78.wrapping_add(39573413u32);
    let mut v80: u64 = v79 as u64;
    let mut v81: u32 = v74.wrapping_add(v79);
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82.wrapping_add(1068522910u32);
    let mut v84: u32 = v83 & 674046512u32;
    let mut v85: u32 = v81.wrapping_add(334413799u32);
    let mut v86: u32 = v85.wrapping_sub(v84);
    let mut v87: u32 = v31 << 1 as u64;
    let mut v88: u32 = v87.wrapping_add(4294967294u32);
    let mut v89: u32 = v88 & 2880848718u32;
    let mut v90: u32 = v86 ^ v32;
    let mut v91: u32 = v90 ^ 73591939u32;
    let mut v92: u32 = v77.wrapping_add(1602u32);
    let mut v93: u32 = v92.wrapping_add(v91);
    let mut v94: u32 = v93 ^ 3958373701u32;
    let mut v95: u64 = v9
        .wrapping_add(18446744073709550624 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u32 = v96 as u32;
    let mut v98: u64 = v96 & (4294967295 as u64);
    let mut v99: u32 = v94.wrapping_add(v97);
    let mut v100: u32 = v93 << 1 as u64;
    let mut v101: u32 = v100 & 3621780106u32;
    let mut v102: u32 = v99.wrapping_add(v101);
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103.wrapping_add(727382374u32);
    let mut v105: u32 = v104 & 996680956u32;
    let mut v106: u32 = v102.wrapping_sub(v105);
    let mut v107: u32 = v106.wrapping_add(1935773489u32);
    let mut v108: u32 = v107 << 8 as u64;
    let mut v109: u32 = v108 ^ 3021110784u32;
    let mut v110: u32 = v109 << 1 as u64;
    let mut v111: u32 = v110 & 5120u32;
    let mut v112: u32 = v109.wrapping_add(2657u32);
    let mut v113: u32 = v112.wrapping_sub(v111);
    let mut v114: u32 = v113 & 7936u32;
    let mut v115: u32 = v114 ^ 3328u32;
    let mut v116: u32 = v115 << 1 as u64;
    let mut v117: u32 = v116 & 3584u32;
    let mut v118: u32 = v115.wrapping_add(1552091025u32);
    let mut v119: u32 = v118.wrapping_sub(v117);
    let mut v120: u32 = v119 ^ 479330594u32;
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 2147714658u32;
    let mut v123: u32 = v120.wrapping_add(1307296629u32);
    let mut v124: u32 = v123.wrapping_sub(v122);
    let mut v125: u32 = v109 & 872326656u32;
    let mut v126: u32 = v108 & 50888704u32;
    let mut v127: u32 = v125 ^ v126;
    let mut v128: u32 = v109.wrapping_add(821437959u32);
    let mut v129: u32 = v127 << 1 as u64;
    let mut v130: u32 = v128.wrapping_sub(v129);
    let mut v131: u32 = v130 & 4294959104u32;
    let mut v132: u32 = v131 ^ 518414336u32;
    let mut v133: u32 = v132 << 1 as u64;
    let mut v134: u32 = v133 & 491356160u32;
    let mut v135: u32 = v132.wrapping_add(245678918u32);
    let mut v136: u32 = v135.wrapping_sub(v134);
    let mut v137: u32 = v136 ^ 111465302u32;
    let mut v138: u32 = v137 << 1 as u64;
    let mut v139: u32 = v138 & 104325152u32;
    let mut v140: u32 = v137.wrapping_add(52165814u32);
    let mut v141: u32 = v140.wrapping_sub(v139);
    let mut v142: u32 = v124 ^ 234537670u32;
    let mut v143: u32 = v141 ^ 621522086u32;
    let mut v144: u32 = v143 | v142;
    let mut v145: u32 = v144 << 1 as u64;
    let mut v146: u32 = v145 & 933245608u32;
    let mut v147: u32 = v144.wrapping_add(466622804u32);
    let mut v148: u32 = v147.wrapping_sub(v146);
    let mut v149: u32 = v78.wrapping_add(1623013107u32);
    let mut v150: u64 = v149 as u64;
    let mut v151: u32 = v78.wrapping_add(1602u32);
    let mut v152: u32 = v31.wrapping_add(1440424358u32);
    let mut v153: u32 = v152.wrapping_sub(v89);
    let mut v154: u32 = v153 ^ v151;
    let mut v155: u32 = v154 ^ 1440424359u32;
    let mut v156: u32 = v155 << 1 as u64;
    let mut v157: u32 = v156 & 106479818u32;
    let mut v158: u32 = v155.wrapping_add(53239909u32);
    let mut v159: u32 = v158.wrapping_sub(v157);
    let mut v160: u32 = (v107 as u64 >> 24 as u64)
        as u32;
    let mut v161: u32 = v148 ^ 466622804u32;
    let mut v162: u32 = v160 ^ 29u32;
    let mut v163: u32 = v161 | v162;
    let mut v164: u64 = v9
        .wrapping_add(18446744073709551504 as u64);
    let mut v165: u64 = prefix_read_sized::<8>(ctx, v164);
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 ^ 1131480216u32;
    let mut v168: u32 = v166 << 1 as u64;
    let mut v169: u32 = v168 & 4007066090u32;
    let mut v170: u32 = v169 ^ 1746202826u32;
    let mut v171: u32 = v170.wrapping_add(v167);
    let mut v172: u32 = v171.wrapping_add(4221566828u32);
    let mut v173: u64 = v172 as u64;
    let mut v174: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<8>(ctx, v174, v173);
    let mut v176: u32 = v163 ^ 4286543597u32;
    let mut v177: u32 = v163 << 1 as u64;
    let mut v178: u32 = v177 & 4278119898u32;
    let mut v179: u32 = v68.wrapping_add(8423699u32);
    let mut v180: u32 = v179.wrapping_add(v176);
    let mut v181: u32 = v180.wrapping_add(v178);
    let mut v182: u32 = v181 ^ 2128198751u32;
    let mut v183: u32 = v159 ^ 4241727386u32;
    let mut v184: u32 = v181 << 1 as u64;
    let mut v185: u32 = v184 & 4256397502u32;
    let mut v186: u32 = v185.wrapping_add(v182);
    let mut v187: u64 = v186 as u64;
    let mut v188: u32 = v183.wrapping_add(2166768546u32);
    let mut v189: u32 = v188.wrapping_add(v186);
    let mut v190: u32 = v189 ^ 1992123258u32;
    let mut v191: u32 = v189 << 1 as u64;
    let mut v192: u32 = v191 & 3984246516u32;
    let mut v193: u32 = v68.wrapping_add(4010960057u32);
    let mut v194: u32 = v193.wrapping_sub(v31);
    let mut v195: u32 = v194.wrapping_add(v171);
    let mut v196: u32 = v195.wrapping_add(v190);
    let mut v197: u32 = v196.wrapping_add(v192);
    let mut v198: u32 = v79 << 1 as u64;
    let mut v199: u32 = v198.wrapping_add(4215823676u32);
    let mut v200: u32 = v199 & 3596398018u32;
    let mut v201: u64 = v200 as u64;
    let mut v202: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v197 as u64
    } else {
        (v197 as u64)
            << (22 as u64 & 31 as u64)
            | v197 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v203: u32 = v202.wrapping_add(v31);
    let mut v204: u64 = v203 as u64;
    let mut v205: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v206: u64 = prefix_read_sized::<4>(ctx, v205);
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = v31.wrapping_add(v207);
    let mut v209: u32 = v208.wrapping_sub(v78);
    let mut v210: u32 = v209.wrapping_add(4255393883u32);
    let mut v211: u64 = v210 as u64;
    let mut v212: u32 = v79.wrapping_sub(v200);
    let mut v213: u32 = v186.wrapping_add(2166768545u32);
    let mut v214: u32 = v212.wrapping_add(1758627199u32);
    let mut v215: u64 = v214 as u64;
    let mut v216: u32 = v214 ^ v213;
    let mut v217: u32 = v216 ^ 1798199009u32;
    let mut v218: u64 = v217 as u64;
    let mut v219: u32 = v217 << 1 as u64;
    let mut v220: u32 = v219 & 2646101386u32;
    let mut v221: u8 = ((v220 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v222: u8 = v220 as u8;
    let mut v223: u8 = (v222 as u64 >> 4 as u64)
        as u8;
    let mut v224: u8 = v223 ^ v222;
    let mut v225: u8 = (v224 as u64 >> 2 as u64)
        as u8;
    let mut v226: u8 = v225 ^ v224;
    let mut v227: u8 = (v226 as u64 >> 1 as u64)
        as u8;
    let mut v228: u8 = v227 ^ v226;
    let mut v229: u64 = v220 as u64;
    *p0 = v211;
    *v1 = v215;
    *v2 = v204;
    *v4 = v218;
    *v6 = v229;
    *v7 = v201;
    *v8 = v9;
    *v10 = v11;
    *v12 = v98;
    *v13 = v76;
    *v14 = v15;
    *v16 = v187;
    *v17 = v18;
    *v19 = v48;
    *v20 = v150;
    *v22 = v80;
    let mut v246: u8 = v228 << 2 as u64;
    let mut v247: u8 = v246 & 4u8;
    let mut v248: u8 = v247 ^ 4u8;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = (if v221 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v251: u32 = (v219 as u64 >> 24 as u64)
        as u32;
    let mut v252: u32 = v251 & 128u32;
    let mut v253: u64 = v252 as u64;
    let mut v254: u64 = v250 | v253;
    let mut v255: u64 = v254 | v249;
    *v24 = v255;
    *v25 = 2245 as u64;
    return 2510468 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_264e84(ctx: *mut super::prefix_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u32 = v7 as u32;
    let mut v29: u32 = v5 as u32;
    let mut v30: u32 = v29.wrapping_add(1323050693u32);
    let mut v31: u32 = v30.wrapping_sub(v28);
    let mut v32: u32 = v31 ^ 1323050693u32;
    let mut v33: u32 = v3 as u32;
    let mut v34: u32 = v32.wrapping_add(v33);
    let mut v35: u32 = v34 ^ 2143276991u32;
    let mut v36: u32 = v0 as u32;
    let mut v37: u32 = v34 << 1 as u64;
    let mut v38: u32 = v37 & 4286553982u32;
    let mut v39: u32 = v36.wrapping_add(3110968547u32);
    let mut v40: u32 = v39.wrapping_add(v35);
    let mut v41: u32 = v40.wrapping_add(v38);
    let mut v42: u32 = (if 23 as u64
        & 31 as u64 == 0 as u64
    {
        v41 as u64
    } else {
        (v41 as u64)
            << (23 as u64 & 31 as u64)
            | v41 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        23 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v43: u32 = v24 as u32;
    let mut v44: u32 = v43.wrapping_add(2671955791u32);
    let mut v45: u32 = v44.wrapping_add(v42);
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 689464238u32;
    let mut v48: u32 = v45.wrapping_sub(v47);
    let mut v49: u32 = v48.wrapping_add(344732119u32);
    let mut v50: u32 = v49 ^ 344732119u32;
    let mut v51: u64 = v50 as u64;
    let mut v52: u32 = v50 & v33;
    let mut v53: u32 = v52 << 1 as u64;
    let mut v54: u32 = v53 & 1360881396u32;
    let mut v55: u32 = v52.wrapping_sub(v54);
    let mut v56: u32 = v50.wrapping_add(v33);
    let mut v57: u32 = v56 ^ 2046722015u32;
    let mut v58: u32 = v56 << 1 as u64;
    let mut v59: u32 = v58 & 4093444030u32;
    let mut v60: u32 = v59.wrapping_add(v57);
    let mut v61: u32 = v55 << 1 as u64;
    let mut v62: u32 = v61.wrapping_add(1360881396u32);
    let mut v63: u32 = v62 ^ 2934085898u32;
    let mut v64: u32 = v63.wrapping_add(2u32);
    let mut v65: u32 = v64 ^ 4285856505u32;
    let mut v66: u32 = v60.wrapping_add(v65);
    let mut v67: u32 = v64 << 1 as u64;
    let mut v68: u32 = v67 & 4276745712u32;
    let mut v69: u32 = v66.wrapping_add(v68);
    let mut v70: u32 = v69 << 1 as u64;
    let mut v71: u32 = v70.wrapping_add(219744848u32);
    let mut v72: u32 = v71 & 3938433676u32;
    let mut v73: u32 = v69.wrapping_sub(v72);
    let mut v74: u32 = v73.wrapping_add(4226572910u32);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709551256 as u64);
    let mut v76: u64 = prefix_read_sized::<4>(ctx, v75);
    let mut v77: u32 = v76 as u32;
    let mut v78: u32 = v77 ^ 784539316u32;
    let mut v79: u64 = v78 as u64;
    let mut v80: u32 = v74 ^ 2325750457u32;
    let mut v81: u32 = v80 & v78;
    let mut v82: u32 = v81 << 1 as u64;
    let mut v83: u32 = v82 & 893629242u32;
    let mut v84: u32 = v81.wrapping_sub(v83);
    let mut v85: u32 = v84 << 1 as u64;
    let mut v86: u32 = v85.wrapping_add(3041112890u32);
    let mut v87: u32 = v86 ^ 3041112890u32;
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 1013633152u32;
    let mut v90: u32 = v87.wrapping_sub(v89);
    let mut v91: u32 = v90.wrapping_add(506816577u32);
    let mut v92: u32 = v74 ^ v77;
    let mut v93: u32 = v92 ^ 2757966861u32;
    let mut v94: u32 = v91 ^ 506816577u32;
    let mut v95: u32 = v94 & v93;
    let mut v96: u32 = v95 << 1 as u64;
    let mut v97: u32 = v96 & 153206122u32;
    let mut v98: u32 = v95.wrapping_sub(v97);
    let mut v99: u32 = v98 << 1 as u64;
    let mut v100: u32 = v99.wrapping_add(153206122u32);
    let mut v101: u32 = v100 ^ 1456349717u32;
    let mut v102: u32 = v92 ^ v91;
    let mut v103: u32 = v102 ^ 3126219852u32;
    let mut v104: u32 = v98 << 2 as u64;
    let mut v105: u32 = v104.wrapping_add(306412244u32);
    let mut v106: u32 = v105 & 3219078908u32;
    let mut v107: u32 = v106 ^ 306395860u32;
    let mut v108: u32 = v103.wrapping_add(2685427841u32);
    let mut v109: u32 = v108.wrapping_add(v101);
    let mut v110: u32 = v109.wrapping_add(v107);
    let mut v111: u32 = v110 ^ 2013261183u32;
    let mut v112: u32 = v110 << 1 as u64;
    let mut v113: u32 = v112 & 4026522366u32;
    let mut v114: u32 = v43.wrapping_add(877732774u32);
    let mut v115: u32 = v114.wrapping_add(v111);
    let mut v116: u32 = v115.wrapping_add(v113);
    let mut v117: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v116 as u64
    } else {
        (v116 as u64)
            << (16 as u64 & 31 as u64)
            | v116 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v118: u32 = v18 as u32;
    let mut v119: u32 = v118.wrapping_add(2166768545u32);
    let mut v120: u32 = v119.wrapping_add(v117);
    let mut v121: u32 = v120 << 1 as u64;
    let mut v122: u32 = v121 & 2662669112u32;
    let mut v123: u32 = v120.wrapping_sub(v122);
    let mut v124: u32 = v123.wrapping_add(1331334556u32);
    let mut v125: u32 = v124 ^ v33;
    let mut v126: u32 = v125 ^ 1331334556u32;
    let mut v127: u32 = v126 << 1 as u64;
    let mut v128: u32 = v127 & 2662368536u32;
    let mut v129: u32 = v126.wrapping_add(1331184268u32);
    let mut v130: u32 = v129.wrapping_sub(v128);
    let mut v131: u32 = v49 ^ v130;
    let mut v132: u32 = v131 ^ 2754317476u32;
    let mut v133: u32 = v132.wrapping_sub(v33);
    let mut v134: u32 = v133 ^ 788526527u32;
    let mut v135: u32 = v22 as u32;
    let mut v136: u32 = v133 << 1 as u64;
    let mut v137: u32 = v136 & 1577053054u32;
    let mut v138: u32 = v135.wrapping_add(1535990830u32);
    let mut v139: u32 = v138.wrapping_add(v134);
    let mut v140: u32 = v139.wrapping_add(v137);
    let mut v141: u32 = v140 ^ 3214929661u32;
    let mut v142: u32 = v140 << 1 as u64;
    let mut v143: u32 = v142 & 2134892026u32;
    let mut v144: u32 = v118.wrapping_add(3246806180u32);
    let mut v145: u32 = v144.wrapping_add(v141);
    let mut v146: u32 = v145.wrapping_add(v143);
    let mut v147: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v146 as u64
    } else {
        (v146 as u64)
            << (13 as u64 & 31 as u64)
            | v146 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v148: u32 = v147.wrapping_add(v33);
    let mut v149: u32 = v148 << 1 as u64;
    let mut v150: u32 = v149 & 3231360464u32;
    let mut v151: u32 = v148.wrapping_sub(v150);
    let mut v152: u32 = v50 << 1 as u64;
    let mut v153: u32 = v152.wrapping_add(4294967294u32);
    let mut v154: u32 = v153 & 2914265964u32;
    let mut v155: u32 = v50.wrapping_add(1457132981u32);
    let mut v156: u32 = v155.wrapping_sub(v154);
    let mut v157: u32 = v151.wrapping_add(1615680232u32);
    let mut v158: u32 = v157 ^ v124;
    let mut v159: u32 = v49 ^ v156;
    let mut v160: u32 = v159 ^ v158;
    let mut v161: u32 = v160 ^ 1833040661u32;
    let mut v162: u64 = v10
        .wrapping_add(18446744073709551536 as u64);
    let mut v163: u64 = prefix_read_sized::<8>(ctx, v162);
    let mut v164: u32 = v163 as u32;
    let mut v165: u32 = v164.wrapping_add(2777375677u32);
    let mut v166: u32 = v165.wrapping_add(v161);
    let mut v167: u32 = v166 ^ 1859610475u32;
    let mut v168: u32 = v166 << 1 as u64;
    let mut v169: u32 = v168 & 3719220950u32;
    let mut v170: u32 = v33.wrapping_add(1266269277u32);
    let mut v171: u32 = v170.wrapping_add(v167);
    let mut v172: u32 = v171.wrapping_add(v169);
    let mut v173: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v172 as u64
    } else {
        (v172 as u64)
            << (25 as u64 & 31 as u64)
            | v172 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v174: u32 = v173.wrapping_add(v50);
    let mut v175: u32 = v174 ^ 4026260735u32;
    let mut v176: u32 = v174 << 1 as u64;
    let mut v177: u32 = v176 & 3757554174u32;
    let mut v178: u32 = v177.wrapping_add(v175);
    let mut v179: u64 = v178 as u64;
    let mut v180: u32 = v178.wrapping_add(268706561u32);
    let mut v181: u32 = v158 ^ 3504873611u32;
    let mut v182: u32 = v180.wrapping_add(v181);
    let mut v183: u32 = v182 ^ 3094996871u32;
    let mut v184: u32 = v124 ^ 1331334556u32;
    let mut v185: u64 = v184 as u64;
    let mut v186: u32 = v182 << 1 as u64;
    let mut v187: u32 = v186 & 1895026446u32;
    let mut v188: u32 = v184.wrapping_add(1199970425u32);
    let mut v189: u32 = v188.wrapping_add(v183);
    let mut v190: u32 = v189.wrapping_add(v187);
    let mut v191: u32 = v157 ^ 1615680232u32;
    let mut v192: u64 = v191 as u64;
    let mut v193: u32 = v180 ^ v191;
    let mut v194: u32 = v193 << 1 as u64;
    let mut v195: u32 = v194 & 1050974736u32;
    let mut v196: u32 = v193.wrapping_add(525487368u32);
    let mut v197: u32 = v196.wrapping_sub(v195);
    let mut v198: u64 = v197 as u64;
    let mut v199: u32 = v190 ^ 3214567247u32;
    let mut v200: u32 = v190 << 1 as u64;
    let mut v201: u32 = v200 & 2134167198u32;
    let mut v202: u32 = v78.wrapping_add(1080400049u32);
    let mut v203: u32 = v202.wrapping_add(v199);
    let mut v204: u32 = v203.wrapping_add(v201);
    let mut v205: u32 = v178 << 1 as u64;
    let mut v206: u32 = v205.wrapping_add(542208u32);
    let mut v207: u32 = v206 & 242226338u32;
    let mut v208: u32 = v178.wrapping_sub(v207);
    let mut v209: u64 = v208 as u64;
    let mut v210: u32 = v204 ^ 937148415u32;
    let mut v211: u32 = v210.wrapping_add(v50);
    let mut v212: u64 = v211 as u64;
    let mut v213: u32 = v204 << 1 as u64;
    let mut v214: u32 = v213 & 1874296830u32;
    let mut v215: u32 = v214.wrapping_add(2452581773u32);
    let mut v216: u32 = v215.wrapping_add(v211);
    let mut v217: u8 = ((v216 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v218: u8 = v216 as u8;
    let mut v219: u8 = (v218 as u64 >> 4 as u64)
        as u8;
    let mut v220: u8 = v219 ^ v218;
    let mut v221: u8 = (v220 as u64 >> 2 as u64)
        as u8;
    let mut v222: u8 = v221 ^ v220;
    let mut v223: u8 = (v222 as u64 >> 1 as u64)
        as u8;
    let mut v224: u8 = v223 ^ v222;
    let mut v225: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v216 as u64
    } else {
        (v216 as u64)
            << (12 as u64 & 31 as u64)
            | v216 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v226: u32 = v225 & 1u32;
    let mut v227: u8 = ((v226 != 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v228: u8 = (((v225 as i32)
        < 0 as u64 as i32) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v229: u8 = ((v228 ^ v227)
        as u64 & 1 as u64) as u8;
    let mut v230: u64 = v225 as u64;
    *p0 = v198;
    *v1 = v192;
    *v2 = v212;
    *v4 = v209;
    *v6 = v185;
    *v8 = v230;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v163;
    *v16 = v79;
    *v17 = v179;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v51;
    let mut v247: u8 = v224 << 2 as u64;
    let mut v248: u8 = v247 & 4u8;
    let mut v249: u8 = v248 ^ 4u8;
    let mut v250: u32 = v249 as u32;
    let mut v251: u32 = v226 | v250;
    let mut v252: u64 = v251 as u64;
    let mut v253: u64 = (if v217 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v254: u32 = (v216 as u64 >> 24 as u64)
        as u32;
    let mut v255: u32 = v254 & 128u32;
    let mut v256: u64 = v255 as u64;
    let mut v257: u64 = (if v229 as i32 != 0 {
        2048 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v258: u64 = v253 | v256;
    let mut v259: u64 = v258 | v257;
    let mut v260: u64 = v259 | v252;
    *v26 = v260;
    *v27 = 197 as u64;
    return 2511203 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_265163(ctx: *mut super::prefix_context, 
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
    let mut v21: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v22: u64 = prefix_read_sized::<4>(ctx, v21);
    let mut v23: u64 = v10
        .wrapping_add(18446744073709551416 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v10
        .wrapping_add(18446744073709551456 as u64);
    let mut v26: u64 = prefix_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v10
        .wrapping_add(18446744073709551280 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = v10
        .wrapping_add(18446744073709551376 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v10
        .wrapping_add(18446744073709551464 as u64);
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u32 = v28 as u32;
    let mut v36: u32 = v30 as u32;
    let mut v37: u32 = v32 as u32;
    let mut v38: u32 = v34 as u32;
    let mut v39: u32 = v0 as u32;
    let mut v40: u32 = v39 ^ 525487368u32;
    let mut v41: u32 = v40.wrapping_add(1u32);
    let mut v42: u32 = v41 << 1 as u64;
    let mut v43: u32 = v42 & 4277911038u32;
    let mut v44: u32 = v41 ^ 4286439167u32;
    let mut v45: u32 = v8 as u32;
    let mut v46: u32 = v6 as u32;
    let mut v47: u32 = v45.wrapping_add(v46);
    let mut v48: u32 = v47 << 1 as u64;
    let mut v49: u32 = v48 & 1357462330u32;
    let mut v50: u32 = v47.wrapping_sub(v49);
    let mut v51: u32 = v50.wrapping_add(678731165u32);
    let mut v52: u32 = v51 ^ 678731165u32;
    let mut v53: u32 = v44.wrapping_add(8528129u32);
    let mut v54: u32 = v53.wrapping_add(v43);
    let mut v55: u32 = v54.wrapping_add(v52);
    let mut v56: u32 = v55 ^ 3084762599u32;
    let mut v57: u32 = v2 as u32;
    let mut v58: u32 = v55 << 1 as u64;
    let mut v59: u32 = v58 & 1874557902u32;
    let mut v60: u32 = v57.wrapping_add(1210204697u32);
    let mut v61: u32 = v60.wrapping_add(v56);
    let mut v62: u32 = v61.wrapping_add(v59);
    let mut v63: u32 = v62 << 1 as u64;
    let mut v64: u32 = v63 & 3044818158u32;
    let mut v65: u32 = v62 ^ 1522409079u32;
    let mut v66: u32 = v46.wrapping_add(2772558217u32);
    let mut v67: u32 = v66.wrapping_add(v65);
    let mut v68: u32 = v67.wrapping_add(v64);
    let mut v69: u32 = v68 << 1 as u64;
    let mut v70: u32 = v69 & 3883891150u32;
    let mut v71: u32 = v68 ^ 4089429223u32;
    let mut v72: u32 = v14 as u32;
    let mut v73: u32 = v72.wrapping_add(3207403492u32);
    let mut v74: u32 = v73.wrapping_add(v71);
    let mut v75: u32 = v74.wrapping_add(v70);
    let mut v76: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v75 as u64
    } else {
        (v75 as u64)
            << (16 as u64 & 31 as u64)
            | v75 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v77: u32 = v76.wrapping_add(v57);
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 3756883540u32;
    let mut v80: u32 = v77 ^ 1878441770u32;
    let mut v81: u32 = v79.wrapping_add(v80);
    let mut v82: u32 = v4 as u32;
    let mut v83: u32 = v82.wrapping_add(389819729u32);
    let mut v84: u32 = v83 ^ v51;
    let mut v85: u32 = v84 ^ 3501418547u32;
    let mut v86: u32 = v81.wrapping_add(2416525527u32);
    let mut v87: u32 = v86.wrapping_add(v85);
    let mut v88: u32 = v87 << 1 as u64;
    let mut v89: u32 = v88 & 3211511802u32;
    let mut v90: u32 = v18 as u32;
    let mut v91: u32 = v20 as u32;
    let mut v92: u32 = v87 ^ 3753239549u32;
    let mut v93: u32 = v90.wrapping_add(273021186u32);
    let mut v94: u32 = v93.wrapping_sub(v91);
    let mut v95: u32 = v94.wrapping_add(v92);
    let mut v96: u32 = v95.wrapping_add(v89);
    let mut v97: u32 = v96 ^ 196042735u32;
    let mut v98: u32 = v96 << 1 as u64;
    let mut v99: u32 = v98 & 392085470u32;
    let mut v100: u32 = v57.wrapping_add(1587362443u32);
    let mut v101: u32 = v100.wrapping_add(v97);
    let mut v102: u32 = v101.wrapping_add(v99);
    let mut v103: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v102 as u64
    } else {
        (v102 as u64)
            << (13 as u64 & 31 as u64)
            | v102 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v104: u32 = v103.wrapping_add(v91);
    let mut v105: u32 = v104.wrapping_add(1257838027u32);
    let mut v106: u32 = v104.wrapping_add(268706560u32);
    let mut v107: u32 = v81.wrapping_add(2416525526u32);
    let mut v108: u32 = v107 ^ v52;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 1819693252u32;
    let mut v111: u32 = v108.wrapping_add(909846626u32);
    let mut v112: u32 = v111.wrapping_sub(v110);
    let mut v113: u32 = v112 ^ 909846626u32;
    let mut v114: u32 = v113.wrapping_add(1u32);
    let mut v115: u32 = v114 << 1 as u64;
    let mut v116: u32 = v115 & 4284476814u32;
    let mut v117: u32 = v114 ^ 2142238407u32;
    let mut v118: u32 = v116.wrapping_add(v117);
    let mut v119: u32 = v118.wrapping_add(v105);
    let mut v120: u32 = v119 << 1 as u64;
    let mut v121: u32 = v120.wrapping_add(2327194846u32);
    let mut v122: u32 = v121 & 3638559638u32;
    let mut v123: u32 = v119.wrapping_add(2982877242u32);
    let mut v124: u32 = v123.wrapping_sub(v122);
    let mut v125: u32 = v51 ^ v124;
    let mut v126: u32 = v125 ^ 1141152854u32;
    let mut v127: u32 = v22 as u32;
    let mut v128: u32 = v126.wrapping_add(v127);
    let mut v129: u32 = v128 << 1 as u64;
    let mut v130: u32 = v129 & 2914778058u32;
    let mut v131: u32 = v128 ^ 1457389029u32;
    let mut v132: u32 = v91.wrapping_add(4057391255u32);
    let mut v133: u32 = v132.wrapping_add(v131);
    let mut v134: u32 = v133.wrapping_add(v130);
    let mut v135: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v134 as u64
    } else {
        (v134 as u64)
            << (25 as u64 & 31 as u64)
            | v134 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v136: u32 = v135.wrapping_add(v52);
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 3779058670u32;
    let mut v139: u32 = v136 ^ 4037012983u32;
    let mut v140: u32 = v138.wrapping_add(v139);
    let mut v141: u32 = v140.wrapping_add(257954313u32);
    let mut v142: u32 = v141 & v106;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 4292308468u32;
    let mut v145: u32 = v142 ^ 4293637882u32;
    let mut v146: u32 = v104.wrapping_add(268706561u32);
    let mut v147: u32 = v146 & v86;
    let mut v148: u32 = v147 ^ 371397647u32;
    let mut v149: u32 = v147 << 1 as u64;
    let mut v150: u32 = v149 & 3552172000u32;
    let mut v151: u32 = v148.wrapping_sub(v150);
    let mut v152: u32 = v140.wrapping_add(v151);
    let mut v153: u32 = v152 << 1 as u64;
    let mut v154: u32 = v153.wrapping_add(4068080628u32);
    let mut v155: u32 = v154 & 3766316280u32;
    let mut v156: u32 = v152.wrapping_add(1769714806u32);
    let mut v157: u32 = v156.wrapping_sub(v155);
    let mut v158: u32 = v107 ^ v157;
    let mut v159: u32 = v158 ^ 1883158140u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 1360339552u32;
    let mut v162: u32 = v159.wrapping_add(680169776u32);
    let mut v163: u32 = v162.wrapping_sub(v161);
    let mut v164: u32 = v163 ^ 680169776u32;
    let mut v165: u64 = v26 ^ v24;
    let mut v166: u32 = v165 as u32;
    let mut v167: u32 = v166 ^ 3542916872u32;
    let mut v168: u32 = v164.wrapping_add(v167);
    let mut v169: u32 = v168 << 1 as u64;
    let mut v170: u32 = v169 & 4259215228u32;
    let mut v171: u32 = v168 ^ 4277091262u32;
    let mut v172: u32 = v52.wrapping_add(2328475770u32);
    let mut v173: u32 = v172.wrapping_add(v171);
    let mut v174: u32 = v173.wrapping_add(v170);
    let mut v175: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v174 as u64
    } else {
        (v174 as u64)
            << (12 as u64 & 31 as u64)
            | v174 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v176: u32 = v107.wrapping_add(v175);
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 1343996576u32;
    let mut v179: u32 = v176.wrapping_sub(v178);
    let mut v180: u32 = v179.wrapping_add(671998288u32);
    let mut v181: u32 = v180 ^ 671998288u32;
    let mut v182: u32 = v145.wrapping_add(1329414u32);
    let mut v183: u32 = v182.wrapping_add(v144);
    let mut v184: u32 = v183.wrapping_add(v181);
    let mut v185: u32 = v184 ^ 3124690835u32;
    let mut v186: u32 = v184 << 1 as u64;
    let mut v187: u32 = v186 & 1954414374u32;
    let mut v188: u32 = v35.wrapping_add(1442815998u32);
    let mut v189: u32 = v188.wrapping_add(v36);
    let mut v190: u32 = v189.wrapping_add(v37);
    let mut v191: u32 = v190.wrapping_add(v38);
    let mut v192: u32 = v191.wrapping_add(v81);
    let mut v193: u32 = v192.wrapping_add(v105);
    let mut v194: u32 = v193.wrapping_add(v185);
    let mut v195: u32 = v194.wrapping_add(v187);
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196.wrapping_add(2117851160u32);
    let mut v198: u32 = v197 & 1112231274u32;
    let mut v199: u32 = v195.wrapping_sub(v198);
    let mut v200: u32 = v140 << 1 as u64;
    let mut v201: u32 = v200.wrapping_add(515908624u32);
    let mut v202: u32 = v201 & 1106968624u32;
    let mut v203: u32 = v140.wrapping_add(811438624u32);
    let mut v204: u32 = v203.wrapping_sub(v202);
    let mut v205: u32 = v180 ^ v204;
    let mut v206: u32 = v205 ^ 149971272u32;
    let mut v207: u64 = v206 as u64;
    let mut v208: u64 = v205 as u64;
    let mut v209: u64 = v181 as u64;
    let mut v210: u64 = v180 as u64;
    let mut v211: u64 = v81 as u64;
    let mut v212: u64 = v140 as u64;
    let mut v213: u64 = v139 as u64;
    let mut v214: u64 = v104 as u64;
    let mut v215: u64 = v105 as u64;
    let mut v216: u64 = v52 as u64;
    let mut v217: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v218: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v219: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v220: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v221: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v222: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v223: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v224: u64 = v208 << 32 as u64;
    let mut v225: u64 = v224 | v207;
    let mut v226: u64 = v225 >> 2 as u64;
    let mut v227: u64 = v226 & (4294967295 as u64);
    let mut v228: u32 = v199.wrapping_add(541299393u32);
    let mut v229: u64 = v228 as u64;
    let mut v230: u32 = v228 << 16 as u64;
    let mut v231: u64 = v230 as u64;
    let mut v232: u32 = v230 & 196608u32;
    let mut v233: u32 = v232 ^ 196608u32;
    let mut v234: u64 = v233 as u64;
    let mut v235: u32 = v233 << 1 as u64;
    let mut v236: u32 = v235 & 131072u32;
    let mut v237: u32 = 0u32.wrapping_sub(v236);
    let mut v238: u8 = ((v236 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v239: u64 = v237 as u64;
    *p0 = v234;
    *v1 = v214;
    *v223 = v227;
    *v3 = v239;
    *v5 = v231;
    *v7 = v229;
    *v9 = v10;
    *v11 = v12;
    *v13 = v215;
    *v15 = v16;
    *v17 = v212;
    *v19 = v210;
    *v222 = v211;
    *v221 = v209;
    *v220 = v216;
    *v219 = v213;
    let mut v256: u32 = (v236 as u64 >> 17 as u64)
        as u32;
    let mut v257: u32 = v256 | 4u32;
    let mut v258: u64 = v257 as u64;
    let mut v259: u64 = (if v238 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v260: u32 = (v236 as u64 >> 10 as u64)
        as u32;
    let mut v261: u64 = v260 as u64;
    let mut v262: u64 = v259 | v261;
    let mut v263: u64 = v262 | v258;
    *v218 = v263;
    *v217 = 2245 as u64;
    return 2511993 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_265479(ctx: *mut super::prefix_context, 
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
    let mut v29: u32 = v0 as u32;
    let mut v30: u32 = v6 as u32;
    let mut v31: u32 = v29.wrapping_add(602511391u32);
    let mut v32: u32 = v31.wrapping_add(v30);
    let mut v33: u32 = v32 ^ 61446991u32;
    let mut v34: u32 = v33 << 1 as u64;
    let mut v35: u32 = v34 & 10224288u32;
    let mut v36: u32 = v33.wrapping_add(1204727288u32);
    let mut v37: u32 = v36.wrapping_sub(v35);
    let mut v38: u32 = v8 as u32;
    let mut v39: u32 = v38 ^ 2796879872u32;
    let mut v40: u32 = v39 << 1 as u64;
    let mut v41: u32 = v40 & 1108213760u32;
    let mut v42: u32 = v39.wrapping_add(554116324u32);
    let mut v43: u32 = v42.wrapping_sub(v41);
    let mut v44: u32 = v43 & 4294705152u32;
    let mut v45: u32 = v44 ^ 2825912320u32;
    let mut v46: u32 = v45 << 1 as u64;
    let mut v47: u32 = v46 & 4282908672u32;
    let mut v48: u32 = v45.wrapping_add(4288979860u32);
    let mut v49: u32 = v48.wrapping_sub(v47);
    let mut v50: u32 = v49 ^ 2145755420u32;
    let mut v51: u32 = v50 << 1 as u64;
    let mut v52: u32 = v51 & 2523922432u32;
    let mut v53: u32 = v50.wrapping_add(1262014834u32);
    let mut v54: u32 = v53.wrapping_sub(v52);
    let mut v55: u32 = v37 ^ 1737273000u32;
    let mut v56: u32 = v54 ^ 1108202490u32;
    let mut v57: u32 = v56 | v55;
    let mut v58: u32 = v57 << 1 as u64;
    let mut v59: u32 = v58 & 3602618952u32;
    let mut v60: u32 = v57.wrapping_add(1801309476u32);
    let mut v61: u32 = v60.wrapping_sub(v59);
    let mut v62: u32 = v10 as u32;
    let mut v63: u32 = (v62 as u64 >> 16 as u64)
        as u32;
    let mut v64: u32 = v61 ^ 1801309476u32;
    let mut v65: u32 = v63 ^ 8485u32;
    let mut v66: u32 = v64 | v65;
    let mut v67: u32 = v66 ^ 4227790799u32;
    let mut v68: u32 = v4 as u32;
    let mut v69: u32 = (if 2 as u64
        & 31 as u64 == 0 as u64
    {
        v68 as u64
    } else {
        (v68 as u64)
            << (2 as u64 & 31 as u64)
            | v68 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        2 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v70: u32 = v2 as u32;
    let mut v71: u32 = v67.wrapping_add(v70);
    let mut v72: u32 = v17 as u32;
    let mut v73: u32 = v19 as u32;
    let mut v74: u32 = v66 << 1 as u64;
    let mut v75: u32 = v74 & 4160614302u32;
    let mut v76: u32 = v75.wrapping_add(v71);
    let mut v77: u64 = v76 as u64;
    let mut v78: u32 = v76.wrapping_add(2576683850u32);
    let mut v79: u64 = v78 as u64;
    let mut v80: u32 = v76.wrapping_add(335883058u32);
    let mut v81: u32 = v21 as u32;
    let mut v82: u32 = v81 ^ 3622969007u32;
    let mut v83: u32 = v80 & v82;
    let mut v84: u32 = v83 ^ 3754382333u32;
    let mut v85: u32 = v83 << 1 as u64;
    let mut v86: u32 = v85 & 3213797370u32;
    let mut v87: u32 = v86.wrapping_add(v84);
    let mut v88: u32 = v70.wrapping_add(701333422u32);
    let mut v89: u32 = v88.wrapping_sub(v69);
    let mut v90: u32 = v89.wrapping_add(v72);
    let mut v91: u32 = v90.wrapping_add(v73);
    let mut v92: u32 = v91.wrapping_add(v76);
    let mut v93: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v92 as u64
    } else {
        (v92 as u64)
            << (13 as u64 & 31 as u64)
            | v92 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v94: u32 = v93.wrapping_add(v73);
    let mut v95: u64 = v94 as u64;
    let mut v96: u32 = v94.wrapping_add(1250316303u32);
    let mut v97: u32 = v87.wrapping_add(v96);
    let mut v98: u32 = v97 << 1 as u64;
    let mut v99: u32 = v98.wrapping_add(35970042u32);
    let mut v100: u32 = v99 & 95642716u32;
    let mut v101: u32 = v97.wrapping_add(3891011627u32);
    let mut v102: u32 = v101.wrapping_sub(v100);
    let mut v103: u32 = v102 ^ v81;
    let mut v104: u32 = v103 ^ 718558078u32;
    let mut v105: u64 = v12
        .wrapping_add(18446744073709551544 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u32 = v106 as u32;
    let mut v108: u32 = v107.wrapping_add(5543945u32);
    let mut v109: u32 = v108.wrapping_add(v104);
    let mut v110: u32 = v109 ^ 133158822u32;
    let mut v111: u32 = v109 << 1 as u64;
    let mut v112: u32 = v111 & 266317644u32;
    let mut v113: u32 = v73.wrapping_add(167141901u32);
    let mut v114: u32 = v113.wrapping_add(v110);
    let mut v115: u32 = v114.wrapping_add(v112);
    let mut v116: u32 = v78 << 1 as u64;
    let mut v117: u32 = 186634286u32.wrapping_sub(v116);
    let mut v118: u32 = v117 & 2966163088u32;
    let mut v119: u32 = v76.wrapping_add(v118);
    let mut v120: u32 = 1147198485u32.wrapping_sub(v119);
    let mut v121: u32 = v120 & 4294967294u32;
    let mut v122: u32 = v121 ^ 994641070u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 99472176u32;
    let mut v125: u32 = v122.wrapping_add(49736088u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u32 = v126 ^ 31451966u32;
    let mut v128: u32 = v127 << 1 as u64;
    let mut v129: u32 = v128 & 166719744u32;
    let mut v130: u32 = v127.wrapping_add(83359872u32);
    let mut v131: u32 = v130.wrapping_sub(v129);
    let mut v132: u32 = v94.wrapping_add(257954313u32);
    let mut v133: u32 = v71 & 1u32;
    let mut v134: u32 = v133 ^ 1u32;
    let mut v135: u32 = v132.wrapping_add(v134);
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136 & 1261683322u32;
    let mut v138: u32 = v96 & v134;
    let mut v139: u32 = v132.wrapping_sub(v134);
    let mut v140: u32 = v139 << 1 as u64;
    let mut v141: u32 = v140 & 2724201674u32;
    let mut v142: u32 = v139.wrapping_sub(v141);
    let mut v143: u32 = v142.wrapping_add(1362100837u32);
    let mut v144: u32 = v135.wrapping_add(630841661u32);
    let mut v145: u32 = v144.wrapping_sub(v137);
    let mut v146: u32 = v145 ^ v143;
    let mut v147: u32 = v146 ^ 1957290840u32;
    let mut v148: u8 = ((v138 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v149: u32 = (if v148 as i32 != 0 {
        v147 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v150: u32 = v149 << 1 as u64;
    let mut v151: u32 = v150 & 1960387318u32;
    let mut v152: u32 = v149.wrapping_add(980193659u32);
    let mut v153: u32 = v152.wrapping_sub(v151);
    let mut v154: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v115 as u64
    } else {
        (v115 as u64)
            << (25 as u64 & 31 as u64)
            | v115 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v155: u32 = v24 as u32;
    let mut v156: u32 = v154.wrapping_add(v155);
    let mut v157: u32 = v156 ^ 2122314614u32;
    let mut v158: u32 = v156 << 1 as u64;
    let mut v159: u32 = v158 & 4244629228u32;
    let mut v160: u32 = v159.wrapping_add(v157);
    let mut v161: u64 = v160 as u64;
    let mut v162: u32 = v131 ^ v153;
    let mut v163: u32 = v162 ^ v143;
    let mut v164: u32 = v163 ^ 4031943969u32;
    let mut v165: u32 = v164.wrapping_add(2172652683u32);
    let mut v166: u32 = v165.wrapping_add(v160);
    let mut v167: u64 = v12
        .wrapping_add(18446744073709551520 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v169.wrapping_add(v155);
    let mut v171: u32 = v166 ^ 2103508207u32;
    let mut v172: u32 = v170.wrapping_add(v78);
    let mut v173: u32 = v172.wrapping_add(v171);
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = v173.wrapping_add(4214537981u32);
    let mut v176: u32 = v166 << 1 as u64;
    let mut v177: u32 = v176 & 4207016414u32;
    let mut v178: u32 = v175.wrapping_add(v177);
    let mut v179: u32 = v96 << 1 as u64;
    let mut v180: u32 = v179.wrapping_add(2310243314u32);
    let mut v181: u32 = v180 & 4068772874u32;
    let mut v182: u64 = v181 as u64;
    let mut v183: u32 = v94.wrapping_add(2292340749u32);
    let mut v184: u32 = v183.wrapping_sub(v181);
    let mut v185: u32 = v160.wrapping_add(2172652682u32);
    let mut v186: u32 = v184 ^ v185;
    let mut v187: u32 = v186 ^ 2034386437u32;
    let mut v188: u32 = v187 << 1 as u64;
    let mut v189: u32 = v188 & 42767708u32;
    let mut v190: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v178 as u64
    } else {
        (v178 as u64)
            << (12 as u64 & 31 as u64)
            | v178 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = v187.wrapping_add(21383854u32);
    let mut v193: u32 = v192.wrapping_sub(v189);
    let mut v194: u32 = v76.wrapping_add(666029985u32);
    let mut v195: u32 = v194.wrapping_add(v190);
    let mut v196: u64 = v195 as u64;
    let mut v197: u32 = v193 ^ 4273583441u32;
    let mut v198: u32 = v197.wrapping_add(3964820370u32);
    let mut v199: u32 = v198.wrapping_add(v195);
    let mut v200: u32 = v199 ^ 3185508351u32;
    let mut v201: u32 = v199 & 1038024703u32;
    let mut v202: u64 = v201 as u64;
    let mut v203: u32 = v201 << 1 as u64;
    let mut v204: u32 = v72.wrapping_add(1817805143u32);
    let mut v205: u32 = v204.wrapping_add(v76);
    let mut v206: u32 = v205.wrapping_sub(v94);
    let mut v207: u32 = v206.wrapping_add(3044650993u32);
    let mut v208: u32 = v207.wrapping_add(v200);
    let mut v209: u32 = v208.wrapping_add(v203);
    let mut v210: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v209 as u64
    } else {
        (v209 as u64)
            << (16 as u64 & 31 as u64)
            | v209 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v211: u64 = v210 as u64;
    let mut v212: u32 = v132.wrapping_add(v210);
    let mut v213: u64 = v212 as u64;
    let mut v214: u32 = v80.wrapping_add(v190);
    let mut v215: u32 = v212 ^ v214;
    let mut v216: u64 = v215 as u64;
    let mut v217: u32 = v215 << 1 as u64;
    let mut v218: u32 = v217 & 1260790846u32;
    let mut v219: u8 = ((v218 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v220: u8 = v218 as u8;
    let mut v221: u8 = (v220 as u64 >> 4 as u64)
        as u8;
    let mut v222: u8 = (v220 as u64 >> 2 as u64)
        as u8;
    let mut v223: u8 = v221 ^ v222;
    let mut v224: u8 = v223 ^ v220;
    let mut v225: u8 = (v224 as u64 >> 1 as u64)
        as u8;
    let mut v226: u8 = v225 ^ v223;
    let mut v227: u64 = v218 as u64;
    *p0 = v202;
    *v1 = v227;
    *v3 = v216;
    *v5 = v191;
    *v7 = v182;
    *v9 = v211;
    *v11 = v12;
    *v13 = v14;
    *v15 = v79;
    *v16 = v17;
    *v18 = v161;
    *v20 = v213;
    *v22 = v95;
    *v23 = v174;
    *v25 = v77;
    *v26 = v196;
    let mut v244: u8 = v226 << 2 as u64;
    let mut v245: u8 = v244 & 4u8;
    let mut v246: u8 = v245 ^ 4u8;
    let mut v247: u64 = v246 as u64;
    let mut v248: u64 = (if v219 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v249: u64 = v248 | v247;
    *v27 = v249;
    *v28 = 2245 as u64;
    return 2512753 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_265771(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v1 as u32;
    let mut v32: u32 = v3 as u32;
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u32 = v33.wrapping_add(630395423u32);
    let mut v35: u64 = v22.wrapping_add(v8);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = v36.wrapping_add(6296073u32);
    let mut v38: u32 = v37 & 4194304u32;
    let mut v39: u32 = v38 ^ 4194301290u32;
    let mut v40: u32 = v34 ^ 3664571872u32;
    let mut v41: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u32 = v42 as u32;
    let mut v44: u32 = v40.wrapping_add(1226417901u32);
    let mut v45: u32 = v44.wrapping_add(v43);
    let mut v46: u32 = v38 << 1 as u64;
    let mut v47: u32 = v39.wrapping_add(v46);
    let mut v48: u64 = v47 as u64;
    let mut v49: u32 = v47.wrapping_add(100666006u32);
    let mut v50: u32 = v5 as u32;
    let mut v51: u32 = v26 as u32;
    let mut v52: u32 = v50.wrapping_add(335883057u32);
    let mut v53: u32 = v52.wrapping_add(v51);
    let mut v54: u64 = v35
        .wrapping_add(322715664 as u64);
    let mut v55: u64 = v54 & (4294967295 as u64);
    let mut v56: u32 = v49 & v53;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57 & 1929379840u32;
    let mut v59: u32 = v45 ^ 4236238655u32;
    let mut v60: u32 = v22 as u32;
    let mut v61: u32 = v45 << 1 as u64;
    let mut v62: u32 = v61 & 4177510014u32;
    let mut v63: u32 = v60.wrapping_add(1345932089u32);
    let mut v64: u32 = v63.wrapping_add(v59);
    let mut v65: u32 = v64.wrapping_add(v62);
    let mut v66: u64 = v65 as u64;
    let mut v67: u8 = ((v56 == v58) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v68: u8 = ((v67 ^ 1u8) as u64 & 1 as u64)
        as u8;
    let mut v69: u64 = v67 as u64;
    let mut v70: u64 = (if v67 as i32 != 0 {
        82 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v71: u64 = v10
        .wrapping_add(18446744073709551312 as u64);
    let mut v72: u64 = prefix_read_sized::<4>(ctx, v71);
    let mut v73: u64 = v72.wrapping_add(v69);
    let mut v74: u64 = -(v68 as i32) as u64;
    let mut v75: u64 = v72.wrapping_add(v74);
    let mut v76: u64 = v75.wrapping_add(v70);
    let mut v77: u64 = v76 & (4294967295 as u64);
    let mut v78: u64 = v10
        .wrapping_add(18446744073709551368 as u64);
    let mut v79: u64 = prefix_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v79 << 1 as u64;
    let mut v81: u64 = v80 & (4294967294 as u64);
    let mut v82: u64 = v73 << 32 as u64;
    let mut v83: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v84: u64 = (v82 as i64 >> 30 as u64)
        as u64;
    let mut v85: u64 = v84.wrapping_add(v83);
    let mut v86: u64 = prefix_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v86 << 32 as u64;
    let mut v88: u64 = (v87 as i64 >> 32 as u64)
        as u64;
    let mut v89: u64 = p1
        .wrapping_add(2504936 as u64);
    let mut v90: u64 = v88.wrapping_add(v89);
    let mut v91: u8 = ((v90 < v88) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v92: u64 = (18446744073707046679 as u64)
        .wrapping_sub(p1);
    let mut v93: u64 = v92 ^ v88;
    let mut v94: u64 = v90 ^ v88;
    let mut v95: u64 = v94 & v93;
    let mut v96: u8 = ((v90 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u8 = v90 as u8;
    let mut v98: u8 = (v97 as u64 >> 4 as u64) as u8;
    let mut v99: u8 = v98 ^ v97;
    let mut v100: u8 = (v99 as u64 >> 2 as u64)
        as u8;
    let mut v101: u8 = v100 ^ v99;
    let mut v102: u8 = (v101 as u64 >> 1 as u64)
        as u8;
    let mut v103: u8 = v102 ^ v101;
    *p0 = v90;
    *v0 = v83;
    *v2 = v48;
    *v4 = v66;
    *v6 = v89;
    *v7 = v77;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v81;
    *v23 = v24;
    *v25 = v55;
    *v27 = v28;
    let mut v120: u8 = v103 << 2 as u64;
    let mut v121: u8 = v120 & 4u8;
    let mut v122: u8 = v91;
    let mut v123: u8 = v121 | v122;
    let mut v124: u8 = v123 ^ 4u8;
    let mut v125: u64 = v124 as u64;
    let mut v126: u64 = (if v96 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v127: u64 = v90 >> 56 as u64;
    let mut v128: u64 = v127 & (128 as u64);
    let mut v129: u64 = v95 >> 52 as u64;
    let mut v130: u64 = v129 & (2048 as u64);
    let mut v131: u64 = v128 | v126;
    let mut v132: u64 = v131 | v130;
    let mut v133: u64 = v132 | v125;
    *v29 = v133;
    *v30 = 2245 as u64;
    let mut v136: u64 = v90.wrapping_sub(p1);
    return v136;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26583f(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v3 as u32;
    let mut v31: u32 = v27 as u32;
    let mut v32: u32 = v31.wrapping_add(v30);
    let mut v33: u32 = v32 << 1 as u64;
    let mut v34: u32 = v33.wrapping_add(3836005452u32);
    let mut v35: u32 = v34 & 2224833494u32;
    let mut v36: u32 = v32.wrapping_add(882935825u32);
    let mut v37: u32 = v36.wrapping_sub(v35);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v8 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 30 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v1);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 32 as u64)
        as u64;
    let mut v45: u64 = p1
        .wrapping_add(2512959 as u64);
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u8 = ((v46 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073707038656 as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v44;
    let mut v50: u64 = v46 ^ v44;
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
        .wrapping_add(18446744073709551344 as u64);
    let mut v61: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v62: u64 = p1
        .wrapping_add(2489709 as u64);
    let mut v63: u64 = v46.wrapping_sub(p1);
    *p0 = v46;
    *v0 = v1;
    *v2 = v38;
    *v4 = v5;
    *v6 = v45;
    *v7 = v61;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v62;
    *v24 = v25;
    *v26 = v27;
    let mut v80: u8 = v59 << 2 as u64;
    let mut v81: u8 = v80 & 4u8;
    let mut v82: u8 = v47;
    let mut v83: u8 = v81 | v82;
    let mut v84: u8 = v83 ^ 4u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v46 >> 56 as u64;
    let mut v88: u64 = v87 & (128 as u64);
    let mut v89: u64 = v51 >> 52 as u64;
    let mut v90: u64 = v89 & (2048 as u64);
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v28 = v93;
    *v29 = 2245 as u64;
    return v63;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2658c3(ctx: *mut super::prefix_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u32 = v17 as u32;
    let mut v29: u32 = v28 & 4290772991u32;
    let mut v30: u32 = v28 << 1 as u64;
    let mut v31: u32 = v30 & 158384176u32;
    let mut v32: u32 = v29.wrapping_add(79192088u32);
    let mut v33: u32 = v32.wrapping_sub(v31);
    let mut v34: u32 = v2 as u32;
    let mut v35: u32 = v4 as u32;
    let mut v36: u32 = (if 13 as u64
        & 31 as u64 == 0 as u64
    {
        v35 as u64
    } else {
        (v35 as u64)
            << (13 as u64 & 31 as u64)
            | v35 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        13 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v37: u32 = v33 ^ v34;
    let mut v38: u32 = v37 ^ 3104423436u32;
    let mut v39: u32 = v15 as u32;
    let mut v40: u32 = v36.wrapping_add(v39);
    let mut v41: u32 = v40.wrapping_add(2172652683u32);
    let mut v42: u32 = v41.wrapping_add(v38);
    let mut v43: u32 = v42 ^ 1576647678u32;
    let mut v44: u64 = v9
        .wrapping_add(18446744073709551472 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = v25 as u32;
    let mut v48: u32 = v42 << 1 as u64;
    let mut v49: u32 = v48 & 3153295356u32;
    let mut v50: u32 = v39.wrapping_add(2247852726u32);
    let mut v51: u32 = v50.wrapping_add(v47);
    let mut v52: u32 = v51.wrapping_add(v46);
    let mut v53: u32 = v52.wrapping_add(v43);
    let mut v54: u32 = v53.wrapping_add(v49);
    let mut v55: u32 = v40.wrapping_add(2172652682u32);
    let mut v56: u32 = v23 as u32;
    let mut v57: u32 = v56 << 1 as u64;
    let mut v58: u32 = v57.wrapping_add(4165444596u32);
    let mut v59: u32 = v58 & 3457834860u32;
    let mut v60: u32 = v56.wrapping_add(1664156080u32);
    let mut v61: u32 = v60.wrapping_sub(v59);
    let mut v62: u32 = v55 ^ v61;
    let mut v63: u32 = v62 ^ 1728917430u32;
    let mut v64: u32 = v63 << 1 as u64;
    let mut v65: u32 = v64 & 677077018u32;
    let mut v66: u32 = (if 25 as u64
        & 31 as u64 == 0 as u64
    {
        v54 as u64
    } else {
        (v54 as u64)
            << (25 as u64 & 31 as u64)
            | v54 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        25 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v67: u32 = v63.wrapping_add(338538509u32);
    let mut v68: u32 = v67.wrapping_sub(v65);
    let mut v69: u32 = v66.wrapping_add(v47);
    let mut v70: u64 = v9
        .wrapping_add(18446744073709551512 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u32 = v71 as u32;
    let mut v73: u32 = v68 ^ 338538509u32;
    let mut v74: u32 = v69.wrapping_add(3964820369u32);
    let mut v75: u32 = v74.wrapping_add(v73);
    let mut v76: u32 = v75 ^ 3220168135u32;
    let mut v77: u32 = v75 << 1 as u64;
    let mut v78: u32 = v77 & 2145368974u32;
    let mut v79: u32 = v56.wrapping_add(1399119152u32);
    let mut v80: u32 = v79.wrapping_add(v47);
    let mut v81: u32 = v80.wrapping_add(v72);
    let mut v82: u32 = v81.wrapping_add(v76);
    let mut v83: u32 = v82.wrapping_add(v78);
    let mut v84: u32 = (if 12 as u64
        & 31 as u64 == 0 as u64
    {
        v83 as u64
    } else {
        (v83 as u64)
            << (12 as u64 & 31 as u64)
            | v83 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        12 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v85: u32 = v84.wrapping_add(v28);
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v86 & 1295993588u32;
    let mut v88: u32 = v85.wrapping_sub(v87);
    let mut v89: u32 = v88.wrapping_add(647996794u32);
    let mut v90: u64 = v19 & (1295993588 as u64);
    let mut v91: u64 = (0 as u64)
        .wrapping_sub(v90);
    let mut v92: u64 = v91 & (4294967292 as u64);
    let mut v93: u64 = v9
        .wrapping_add(18446744073709551368 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v94.wrapping_sub(v90);
    let mut v96: u32 = v95 as u32;
    let mut v97: u32 = v96.wrapping_add(647996794u32);
    let mut v98: u32 = v89 ^ v97;
    let mut v99: u32 = v89 ^ 647996794u32;
    let mut v100: u32 = v94 as u32;
    let mut v101: u32 = v99 & v100;
    let mut v102: u32 = v101 ^ 536879110u32;
    let mut v103: u32 = v102 << 1 as u64;
    let mut v104: u32 = v103 & 2099372252u32;
    let mut v105: u32 = v102.wrapping_sub(v104);
    let mut v106: u32 = v105 << 1 as u64;
    let mut v107: u32 = v106.wrapping_add(2099372252u32);
    let mut v108: u32 = v107 ^ 1268406308u32;
    let mut v109: u32 = v108.wrapping_add(v98);
    let mut v110: u64 = v109 as u64;
    let mut v111: u64 = v9
        .wrapping_add(18446744073709551352 as u64);
    let mut v112: u64 = prefix_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v112.wrapping_add(v17);
    let mut v114: u64 = v113 & (4294967295 as u64);
    let mut v115: u64 = v9
        .wrapping_add(18446744073709551336 as u64);
    let mut v116: u64 = prefix_read_sized::<8>(ctx, v115);
    prefix_write_sized::<4>(ctx, v116, v114);
    let mut v118: u64 = v9
        .wrapping_add(18446744073709551216 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u32 = v119 as u32;
    let mut v121: u32 = v55.wrapping_add(v120);
    let mut v122: u64 = v121 as u64;
    let mut v123: u64 = v116
        .wrapping_add(4 as u64);
    prefix_write_sized::<4>(ctx, v123, v122);
    let mut v125: u64 = v9
        .wrapping_add(18446744073709551240 as u64);
    let mut v126: u64 = prefix_read_sized::<8>(ctx, v125);
    let mut v127: u32 = v126 as u32;
    let mut v128: u32 = v74.wrapping_add(v127);
    let mut v129: u64 = v128 as u64;
    let mut v130: u64 = v116
        .wrapping_add(8 as u64);
    prefix_write_sized::<4>(ctx, v130, v129);
    let mut v132: u32 = v105 << 2 as u64;
    let mut v133: u32 = v132.wrapping_add(4198744504u32);
    let mut v134: u32 = v133 & 3984060904u32;
    let mut v135: u32 = v134 ^ 1749238176u32;
    let mut v136: u32 = v135.wrapping_add(v109);
    let mut v137: u32 = v136.wrapping_add(2302936844u32);
    let mut v138: u8 = ((v136 > 1992030451 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v139: u32 = 1992030451u32.wrapping_sub(v136);
    let mut v140: u32 = v139 & v136;
    let mut v141: u8 = ((v137 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v142: u8 = v137 as u8;
    let mut v143: u8 = (v142 as u64 >> 4 as u64)
        as u8;
    let mut v144: u8 = v143 ^ v142;
    let mut v145: u8 = (v144 as u64 >> 2 as u64)
        as u8;
    let mut v146: u8 = v145 ^ v144;
    let mut v147: u8 = (v146 as u64 >> 1 as u64)
        as u8;
    let mut v148: u8 = v147 ^ v146;
    let mut v149: u64 = v137 as u64;
    let mut v150: u64 = v116
        .wrapping_add(12 as u64);
    prefix_write_sized::<4>(ctx, v150, v149);
    let mut v152: u64 = v9
        .wrapping_add(18446744073709551432 as u64);
    let mut v153: u64 = prefix_read_sized::<8>(ctx, v152);
    let mut v154: u64 = v153 & (4294967295 as u64);
    let mut v155: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v156: u64 = v9
        .wrapping_add(18446744073709550920 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v9
        .wrapping_add(18446744073709551264 as u64);
    let mut v159: u64 = prefix_read_sized::<8>(ctx, v158);
    let mut v160: u64 = v9
        .wrapping_add(18446744073709550576 as u64);
    let mut v161: u64 = prefix_read_sized::<8>(ctx, v160);
    let mut v162: u64 = p1
        .wrapping_add(2489664 as u64);
    let mut v163: u64 = v9
        .wrapping_add(18446744073709551232 as u64);
    let mut v164: u64 = prefix_read_sized::<8>(ctx, v163);
    let mut v165: u64 = v164.wrapping_sub(p1);
    *p0 = 1710884770 as u64;
    *v0 = v162;
    *v1 = v154;
    *v3 = v110;
    *v5 = v116;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v161;
    *v13 = v159;
    *v14 = v15;
    *v16 = v155;
    *v18 = v92;
    *v20 = v21;
    *v22 = v153;
    *v24 = v157;
    let mut v182: u8 = v148 << 2 as u64;
    let mut v183: u8 = v182 & 4u8;
    let mut v184: u8 = v138;
    let mut v185: u8 = v183 | v184;
    let mut v186: u8 = v185 ^ 4u8;
    let mut v187: u64 = v186 as u64;
    let mut v188: u64 = (if v141 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v189: u32 = (v137 as u64 >> 24 as u64)
        as u32;
    let mut v190: u32 = v189 & 128u32;
    let mut v191: u64 = v190 as u64;
    let mut v192: u32 = (v140 as u64 >> 20 as u64)
        as u32;
    let mut v193: u32 = v192 & 2048u32;
    let mut v194: u64 = v193 as u64;
    let mut v195: u64 = v188 | v191;
    let mut v196: u64 = v195 | v194;
    let mut v197: u64 = v196 | v187;
    *v26 = v197;
    *v27 = 2245 as u64;
    return v165;
}
pub(crate) unsafe fn temari_spc_prefix_caller_265a79(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v27: u64 = v22
        .wrapping_add(4055 as u64);
    let mut v28: u64 = v27 & (4294967295 as u64);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709550880 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30.wrapping_add(64 as u64);
    let mut v32: u64 = v12
        .wrapping_add(4294967232 as u64);
    let mut v33: u64 = v32 & (4294967295 as u64);
    let mut v34: u64 = v22 << 32 as u64;
    let mut v35: u64 = v34
        .wrapping_add(17407502450688 as u64);
    let mut v36: u64 = (v35 as i64 >> 30 as u64)
        as u64;
    let mut v37: u64 = v36.wrapping_add(v18);
    let mut v38: u64 = prefix_read_sized::<4>(ctx, v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 32 as u64)
        as u64;
    let mut v41: u64 = p1
        .wrapping_add(2513529 as u64);
    let mut v42: u64 = v40.wrapping_add(v41);
    let mut v43: u8 = ((v42 < v40) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v44: u64 = (18446744073707038086 as u64)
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
    let mut v56: u64 = v8
        .wrapping_add(18446744073709551008 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = p1
        .wrapping_add(2490407 as u64);
    let mut v59: u64 = v42.wrapping_sub(p1);
    *p0 = v28;
    *v0 = v1;
    *v2 = v42;
    *v3 = v41;
    *v4 = v5;
    *v6 = v58;
    *v7 = v8;
    *v9 = v10;
    *v11 = v33;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v57;
    *v20 = v31;
    *v21 = v22;
    *v23 = v24;
    let mut v76: u8 = v55 << 2 as u64;
    let mut v77: u8 = v76 & 4u8;
    let mut v78: u8 = v43;
    let mut v79: u8 = v77 | v78;
    let mut v80: u8 = v79 ^ 4u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v48 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v42 >> 56 as u64;
    let mut v84: u64 = v83 & (128 as u64);
    let mut v85: u64 = v47 >> 52 as u64;
    let mut v86: u64 = v85 & (2048 as u64);
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v25 = v89;
    *v26 = 2245 as u64;
    return v59;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547990(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v13
        .wrapping_add(18446744073709551608 as u64);
    prefix_write_sized::<8>(ctx, v30, v11);
    let mut v32: u64 = v9 ^ v7;
    let mut v33: u8 = v32 as u8;
    let mut v34: u8 = (v33 as u64 >> 2 as u64) as u8;
    let mut v35: u8 = (v33 as u64 >> 1 as u64) as u8;
    let mut v36: u8 = v35 ^ v34;
    let mut v37: u8 = v36 ^ v33;
    let mut v38: u8 = v33 & 7u8;
    let mut v39: u8 = ((v38 as i32
        == 0 as u64 as u8 as i32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u64 = v32 & (4294967295 as u64);
    let mut v41: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v42: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v40;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v30;
    *v12 = v30;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v59: u8 = v37 << 2 as u64;
    let mut v60: u8 = v59 & 4u8;
    let mut v61: u8 = v60 ^ 4u8;
    let mut v62: u64 = v61 as u64;
    let mut v63: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v64: u64 = v63 | v62;
    *v42 = v64;
    *v41 = 2245 as u64;
    let mut v67: u64 = (if v39 as i32 != 0 {
        5536189 as u64
    } else {
        5536156 as u64
    }) as u64;
    return v67;
}
pub(crate) unsafe fn temari_spc_prefix_caller_5479bd(ctx: *mut super::prefix_context, 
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
    let mut v2: u32 = v1 as u32;
    let mut v3: u32 = 0u32.wrapping_sub(v2);
    let mut v4: u32 = v3 & 7u32;
    let mut v5: u32 = v4.wrapping_add(4294967289u32);
    let mut v6: u8 = v5 as u8;
    let mut v7: u8 = (v6 as u64 >> 4 as u64) as u8;
    let mut v8: u8 = v7 ^ v6;
    let mut v9: u8 = (v8 as u64 >> 2 as u64) as u8;
    let mut v10: u8 = v9 ^ v8;
    let mut v11: u8 = (v10 as u64 >> 1 as u64) as u8;
    let mut v12: u8 = v11 ^ v10;
    let mut v13: u8 = ((v4 == 7 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v14: u8 = ((v5 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v15: u32 = v4.wrapping_add(4294967295u32);
    let mut v16: u32 = 6u32.wrapping_sub(v4);
    let mut v17: u8 = ((v15 < 6 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v18: u64 = v15 as u64;
    let mut v19: u64 = v4 as u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v18;
    *v22 = v19;
    let mut v25: u8 = v12 << 2 as u64;
    let mut v26: u8 = v25 & 4u8;
    let mut v27: u8 = v17;
    let mut v28: u8 = v26 | v27;
    let mut v29: u8 = v28 ^ 4u8;
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = (if v14 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v32: u64 = (if v13 as i32 != 0 {
        0 as u64
    } else {
        128 as u64
    }) as u64;
    let mut v33: u32 = v16 & 2048u32;
    let mut v34: u32 = v33 & v15;
    let mut v35: u64 = v34 as u64;
    let mut v36: u64 = v31 | v32;
    let mut v37: u64 = v36 | v35;
    let mut v38: u64 = v37 | v30;
    *v21 = v38;
    *v20 = 2245 as u64;
    let mut v41: u8 = ((v4 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u64 = (if v41 as i32 != 0 {
        5536307 as u64
    } else {
        5536206 as u64
    }) as u64;
    return v42;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547a33(ctx: *mut super::prefix_context, 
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
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v2: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: u64 = *v1;
    let mut v5: u64 = *v0;
    let mut v6: u64 = if v4 < v5 { 0 as u64 } else { v4.wrapping_sub(v5) };
    let mut v7: u64 = v6 >> 3 as u64;
    let mut v8: u64 = v7.wrapping_add(7 as u64);
    let mut v9: u64 = v8 >> 3 as u64;
    let mut v10: u8 = ((v9 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v11: u8 = v9 as u8;
    let mut v12: u8 = (v11 as u64 >> 4 as u64) as u8;
    let mut v13: u8 = v12 ^ v11;
    let mut v14: u8 = (v13 as u64 >> 2 as u64) as u8;
    let mut v15: u8 = v14 ^ v13;
    let mut v16: u8 = (v15 as u64 >> 1 as u64) as u8;
    let mut v17: u8 = v16 ^ v15;
    *p0 = v6;
    *v0 = v9;
    *v1 = v7;
    let mut v21: u64 = v8 >> 2 as u64;
    let mut v22: u64 = v21 & (1 as u64);
    let mut v23: u8 = v17 << 2 as u64;
    let mut v24: u8 = v23 & 4u8;
    let mut v25: u8 = v24 ^ 4u8;
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = (if v10 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v28: u64 = v27 | v22;
    let mut v29: u64 = v28 | v26;
    *v2 = v29;
    *v3 = 197 as u64;
    let mut v32: u64 = (if v10 as i32 != 0 {
        5536585 as u64
    } else {
        5536337 as u64
    }) as u64;
    return v32;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547a51(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = p1
        .wrapping_add(83932 as u64);
    let mut v33: u64 = v6 << 2 as u64;
    let mut v34: u64 = v33 & (28 as u64);
    let mut v35: u64 = v34.wrapping_add(v32);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = v38.wrapping_add(v32);
    let mut v40: u8 = ((v39 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073709467683 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v38;
    let mut v43: u64 = v39 ^ v38;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v39;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v32;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v70: u8 = v52 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = v71 | v72;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & (128 as u64);
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & (2048 as u64);
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v30 = v83;
    *v31 = 2245 as u64;
    return v53;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547ad3(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = prefix_read_sized::<8>(ctx, v9);
    let mut v33: u64 = v9.wrapping_add(8 as u64);
    prefix_write_sized::<8>(ctx, v7, v32);
    let mut v35: u64 = v7.wrapping_add(8 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v37: u64 = v9.wrapping_add(16 as u64);
    prefix_write_sized::<8>(ctx, v35, v36);
    let mut v39: u64 = v7.wrapping_add(16 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v41: u64 = v9.wrapping_add(24 as u64);
    prefix_write_sized::<8>(ctx, v39, v40);
    let mut v43: u64 = v7.wrapping_add(24 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v45: u64 = v9.wrapping_add(32 as u64);
    prefix_write_sized::<8>(ctx, v43, v44);
    let mut v47: u64 = v7.wrapping_add(32 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v49: u64 = v9.wrapping_add(40 as u64);
    prefix_write_sized::<8>(ctx, v47, v48);
    let mut v51: u64 = v7.wrapping_add(40 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v53: u64 = v9.wrapping_add(48 as u64);
    prefix_write_sized::<8>(ctx, v51, v52);
    let mut v55: u64 = v7.wrapping_add(48 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v53);
    let mut v57: u64 = v9.wrapping_add(56 as u64);
    prefix_write_sized::<8>(ctx, v55, v56);
    let mut v59: u64 = v7.wrapping_add(56 as u64);
    let mut v60: u8 = ((v59 < v55) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v61: u64 = (18446744073709551567 as u64)
        .wrapping_sub(v7);
    let mut v62: u64 = v61 & v59;
    let mut v63: u8 = ((v59 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v64: u8 = v59 as u8;
    let mut v65: u8 = (v64 as u64 >> 4 as u64) as u8;
    let mut v66: u8 = v65 ^ v64;
    let mut v67: u8 = (v66 as u64 >> 2 as u64) as u8;
    let mut v68: u8 = v67 ^ v66;
    let mut v69: u8 = (v68 as u64 >> 1 as u64) as u8;
    let mut v70: u8 = v69 ^ v68;
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v56;
    *v6 = v59;
    *v8 = v57;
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
    let mut v87: u8 = v70 << 2 as u64;
    let mut v88: u8 = v87 & 4u8;
    let mut v89: u8 = v60;
    let mut v90: u8 = v88 | v89;
    let mut v91: u8 = v90 ^ 4u8;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = (if v63 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v94: u64 = v59 >> 56 as u64;
    let mut v95: u64 = v94 & (128 as u64);
    let mut v96: u64 = v62 >> 52 as u64;
    let mut v97: u64 = v96 & (2048 as u64);
    let mut v98: u64 = v95 | v93;
    let mut v99: u64 = v98 | v97;
    let mut v100: u64 = v99 | v92;
    *v30 = v100;
    *v31 = 2245 as u64;
    return 5536565 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547b35(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v8);
    prefix_write_sized::<8>(ctx, v6, v29);
    let mut v31: u64 = v4
        .wrapping_add(18446744073709551615 as u64);
    let mut v32: u8 = v31 as u8;
    let mut v33: u8 = (v32 as u64 >> 4 as u64) as u8;
    let mut v34: u8 = v33 ^ v32;
    let mut v35: u8 = (v34 as u64 >> 2 as u64) as u8;
    let mut v36: u8 = v35 ^ v34;
    let mut v37: u8 = (v36 as u64 >> 1 as u64) as u8;
    let mut v38: u8 = v37 ^ v36;
    let mut v39: u8 = ((v31 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v40: u8 = ((v4
        == (9223372036854775808 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v41: u8 = ((v4 != (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u64 = v6.wrapping_add(8 as u64);
    let mut v43: u64 = v8.wrapping_add(8 as u64);
    let mut v44: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v45: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v46: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    *p0 = v0;
    *v1 = v2;
    *v3 = v31;
    *v46 = v29;
    *v5 = v42;
    *v7 = v43;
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
    let mut v63: u8 = v38 << 2 as u64;
    let mut v64: u8 = v63 & 4u8;
    let mut v65: u8 = v41;
    let mut v66: u8 = v64 | v65;
    let mut v67: u8 = v66 ^ 4u8;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = (if v39 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v70: u64 = v31 >> 56 as u64;
    let mut v71: u64 = v70 & (128 as u64);
    let mut v72: u64 = (if v40 as i32 != 0 {
        2048 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v73: u64 = v69 | v72;
    let mut v74: u64 = v73 | v71;
    let mut v75: u64 = v74 | v68;
    *v45 = v75;
    *v44 = 2245 as u64;
    let mut v78: u64 = (if v39 as i32 != 0 {
        5536585 as u64
    } else {
        5536467 as u64
    }) as u64;
    return v78;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547b49(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = p1
        .wrapping_add(83964 as u64);
    let mut v33: u64 = v0 << 2 as u64;
    let mut v34: u64 = v33 & (28 as u64);
    let mut v35: u64 = v34.wrapping_add(v32);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = v38.wrapping_add(v32);
    let mut v40: u8 = ((v39 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u64 = (18446744073709467651 as u64)
        .wrapping_sub(p1);
    let mut v42: u64 = v41 ^ v38;
    let mut v43: u64 = v39 ^ v38;
    let mut v44: u64 = v43 & v42;
    let mut v45: u8 = ((v39 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v46: u8 = v39 as u8;
    let mut v47: u8 = (v46 as u64 >> 4 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 2 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u8 = (v50 as u64 >> 1 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u64 = v39.wrapping_sub(p1);
    *p0 = v39;
    *v1 = v2;
    *v3 = v32;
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
    let mut v70: u8 = v52 << 2 as u64;
    let mut v71: u8 = v70 & 4u8;
    let mut v72: u8 = v40;
    let mut v73: u8 = v71 | v72;
    let mut v74: u8 = v73 ^ 4u8;
    let mut v75: u64 = v74 as u64;
    let mut v76: u64 = (if v45 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v77: u64 = v39 >> 56 as u64;
    let mut v78: u64 = v77 & (128 as u64);
    let mut v79: u64 = v44 >> 52 as u64;
    let mut v80: u64 = v79 & (2048 as u64);
    let mut v81: u64 = v78 | v76;
    let mut v82: u64 = v81 | v80;
    let mut v83: u64 = v82 | v75;
    *v30 = v83;
    *v31 = 2245 as u64;
    return v53;
}
pub(crate) unsafe fn temari_spc_prefix_caller_547ba8(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = *v30;
    let mut v32: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v33: u64 = *v32;
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v13);
    let mut v35: u64 = v13.wrapping_add(8 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v13.wrapping_add(16 as u64);
    let mut v38: u64 = v36.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v34;
    *v12 = v37;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    *v28 = v29;
    let mut v55: u64 = v31 & (2245 as u64);
    let mut v56: u64 = v33 & (2245 as u64);
    *v30 = v55;
    *v32 = v56;
    return v38;
}
pub(crate) unsafe fn temari_spc_prefix_caller_dc7d0(ctx: *mut super::prefix_context, 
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
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: u64 = v10
        .wrapping_add(18446744073709551608 as u64);
    prefix_write_sized::<8>(ctx, v28, v8);
    let mut v30: u64 = v10
        .wrapping_add(18446744073709551600 as u64);
    prefix_write_sized::<8>(ctx, v30, v25);
    let mut v32: u64 = v10
        .wrapping_add(18446744073709551592 as u64);
    prefix_write_sized::<8>(ctx, v32, v23);
    let mut v34: u64 = v10
        .wrapping_add(18446744073709551584 as u64);
    prefix_write_sized::<8>(ctx, v34, v19);
    let mut v36: u64 = v10
        .wrapping_add(18446744073709551576 as u64);
    prefix_write_sized::<8>(ctx, v36, v1);
    let mut v38: u32 = v6 as u32;
    let mut v39: u32 = v38 ^ 1848994689u32;
    let mut v40: u32 = v39.wrapping_mul(1893655417u32);
    let mut v41: u64 = prefix_read_sized::<4>(ctx, v6);
    let mut v42: u32 = v41 as u32;
    let mut v43: u32 = v40.wrapping_add(v42);
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v6.wrapping_add(8 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46.wrapping_add(8 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v46.wrapping_add(16 as u64);
    let mut v50: u64 = prefix_read_sized::<8>(ctx, v49);
    let mut v51: u64 = v46.wrapping_add(24 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v43 as i32 as u64;
    let mut v54: u64 = p1
        .wrapping_add(78024 as u64);
    let mut v55: u64 = v53 << 2 as u64;
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 << 32 as u64;
    let mut v59: u64 = (v58 as i64 >> 32 as u64)
        as u64;
    let mut v60: u64 = p1
        .wrapping_add(903165 as u64);
    let mut v61: u64 = v59.wrapping_add(v60);
    let mut v62: u8 = ((v61 < v60) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v63: u64 = (18446744073708648450 as u64)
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
    let mut v75: u64 = v61.wrapping_sub(p1);
    *p0 = v44;
    *v0 = v6;
    *v2 = v46;
    *v3 = v61;
    *v4 = v59;
    *v5 = v52;
    *v7 = v28;
    *v9 = v36;
    *v11 = v48;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v50;
    *v24 = v54;
    let mut v92: u8 = v74 << 2 as u64;
    let mut v93: u8 = v92 & 4u8;
    let mut v94: u8 = v62;
    let mut v95: u8 = v93 | v94;
    let mut v96: u8 = v95 ^ 4u8;
    let mut v97: u64 = v96 as u64;
    let mut v98: u64 = (if v67 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v99: u64 = v61 >> 56 as u64;
    let mut v100: u64 = v99 & (128 as u64);
    let mut v101: u64 = v66 >> 52 as u64;
    let mut v102: u64 = v101 & (2048 as u64);
    let mut v103: u64 = v100 | v98;
    let mut v104: u64 = v103 | v102;
    let mut v105: u64 = v104 | v97;
    *v26 = v105;
    *v27 = 2245 as u64;
    return v75;
}
pub(crate) unsafe fn temari_spc_prefix_caller_dc818(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = prefix_read_sized::<4>(ctx, v4);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(18446732932564385792 as u64);
    let mut v35: u64 = (v34 as i64 >> 32 as u64)
        as u64;
    let mut v36: u64 = p1
        .wrapping_add(903192 as u64);
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u8 = ((v37 < v36) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = (18446744073708648423 as u64)
        .wrapping_sub(p1);
    let mut v40: u64 = v39 ^ v35;
    let mut v41: u64 = v37 ^ v36;
    let mut v42: u64 = v41 & v40;
    let mut v43: u8 = ((v37 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u8 = v37 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = v45 ^ v44;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = v47 ^ v46;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = v49 ^ v48;
    let mut v51: u64 = v37.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v35;
    *v5 = v37;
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
    let mut v68: u8 = v50 << 2 as u64;
    let mut v69: u8 = v68 & 4u8;
    let mut v70: u8 = v38;
    let mut v71: u8 = v69 | v70;
    let mut v72: u8 = v71 ^ 4u8;
    let mut v73: u64 = v72 as u64;
    let mut v74: u64 = (if v43 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v75: u64 = v37 >> 56 as u64;
    let mut v76: u64 = v75 & (128 as u64);
    let mut v77: u64 = v42 >> 52 as u64;
    let mut v78: u64 = v77 & (2048 as u64);
    let mut v79: u64 = v76 | v74;
    let mut v80: u64 = v79 | v78;
    let mut v81: u64 = v80 | v73;
    *v30 = v81;
    *v31 = 2245 as u64;
    return v51;
}
pub(crate) unsafe fn temari_spc_prefix_caller_dc831(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut current_block: u64;
    let mut v30: u64 = 0;
    let mut v0: u64 = *p0;
    let mut v1: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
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
    let mut v23: u64 = v0 << 32 as u64;
    let mut v24: u64 = v23
        .wrapping_add(1799591297024 as u64);
    let mut v25: u64 = p1
        .wrapping_add(6880032 as u64);
    let mut v26: u64 = (v24 as i64 >> 29 as u64)
        as u64;
    let mut v27: u64 = v26.wrapping_add(v25);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    if v10 == 128 as u64 {
        current_block = 15345278821338558188;
    } else if v10 == 96 as u64 {
        current_block = 15345278821338558188;
    } else if v10 == 56 as u64 {
        current_block = 15345278821338558188;
    } else if v10 == 48 as u64 {
        current_block = 15345278821338558188;
    } else if v10 == 20 as u64 {
        current_block = 15345278821338558188;
    } else if v10 == 16 as u64 {
        current_block = 15345278821338558188;
    } else {
        v30 = 9223372036855679057 as u64;
        current_block = 4068382217303356765;
    }
    match current_block {
        15345278821338558188 => {
            let mut v32: u64 = v28
                .wrapping_add(
                    18446744072170029841 as u64,
                );
            let mut v33: u64 = v0
                .wrapping_add(1 as u64);
            let mut v34: u64 = v33
                & (4294967295 as u64);
            let mut v35: *mut u64 = (p0 as *mut u8)
                .offset(
                    (128 as u64 as isize * 1 as isize)
                        as isize,
                ) as *mut u64;
            let mut v36: *mut u64 = (p0 as *mut u8)
                .offset(
                    (96 as u64 as isize * 1 as isize)
                        as isize,
                ) as *mut u64;
            let mut v37: *mut u64 = (p0 as *mut u8)
                .offset(
                    (40 as u64 as isize * 1 as isize)
                        as isize,
                ) as *mut u64;
            let mut v38: *mut u64 = (p0 as *mut u8)
                .offset(
                    (24 as u64 as isize * 1 as isize)
                        as isize,
                ) as *mut u64;
            let mut v39: *mut u64 = (p0 as *mut u8)
                .offset(
                    (16 as u64 as isize * 1 as isize)
                        as isize,
                ) as *mut u64;
            let mut v40: u64 = prefix_allocate(ctx, v10);
            *p0 = v40;
            *v1 = v2;
            *v39 = v25;
            *v38 = v32;
            *v3 = v4;
            *v37 = v10;
            *v5 = v6;
            *v7 = v8;
            *v9 = v10;
            *v11 = v12;
            *v13 = v14;
            *v15 = v16;
            *v36 = v34;
            *v17 = v18;
            *v19 = v20;
            *v21 = v22;
            memset(
                v35 as *mut ::core::ffi::c_void,
                0 as u64 as i32,
                16 as u64 as usize,
            );
            v30 = 903251 as u64;
        }
        _ => {}
    }
    return v30;
}
pub(crate) unsafe fn temari_spc_prefix_caller_dc853(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v23 << 32 as u64;
    let mut v32: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v28.wrapping_add(v32);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(903217 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v37) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073708648398 as u64)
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
    let mut v52: u64 = v38.wrapping_sub(p1);
    *p0 = v36;
    *v1 = v2;
    *v3 = v38;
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
    *v26 = v0;
    *v27 = v28;
    let mut v69: u8 = v51 << 2 as u64;
    let mut v70: u8 = v69 & 4u8;
    let mut v71: u8 = v39;
    let mut v72: u8 = v70 | v71;
    let mut v73: u8 = v72 ^ 4u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v38 >> 56 as u64;
    let mut v77: u64 = v76 & (128 as u64);
    let mut v78: u64 = v43 >> 52 as u64;
    let mut v79: u64 = v78 & (2048 as u64);
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v29 = v82;
    *v30 = 2245 as u64;
    return v52;
}
pub(crate) unsafe fn temari_spc_prefix_caller_dc8a5(ctx: *mut super::prefix_context, 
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
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: u64 = v2.wrapping_add(16 as u64);
    prefix_write_sized::<8>(ctx, v32, v26);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v13);
    let mut v35: u64 = v13.wrapping_add(8 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v13.wrapping_add(16 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v13.wrapping_add(24 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v13.wrapping_add(32 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v13.wrapping_add(40 as u64);
    let mut v44: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v13.wrapping_add(48 as u64);
    let mut v46: u64 = v44.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v34;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v42;
    *v12 = v45;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v36;
    *v23 = v24;
    *v25 = v38;
    *v27 = v40;
    let mut v63: u64 = v29 & (2245 as u64);
    let mut v64: u64 = v31 & (2245 as u64);
    *v28 = v63;
    *v30 = v64;
    return v46;
}
pub(crate) unsafe fn temari_spc_prefix_material_2602d8(ctx: *mut super::prefix_context, 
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
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = prefix_read_sized::<4>(ctx, v18);
    let mut v22: u32 = v21 as u32;
    let mut v23: u64 = v21 & (4294967295 as u64);
    let mut v24: u64 = v18.wrapping_add(4 as u64);
    let mut v25: u64 = prefix_read_sized::<4>(ctx, v24);
    let mut v26: u32 = v25 as u32;
    let mut v27: u64 = v25 & (4294967295 as u64);
    let mut v28: u64 = v18.wrapping_add(8 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u32 = v29 as u32;
    let mut v31: u64 = v29 & (4294967295 as u64);
    let mut v32: u64 = v6
        .wrapping_add(18446744073709551336 as u64);
    prefix_write_sized::<8>(ctx, v32, v18);
    let mut v34: u64 = v18.wrapping_add(12 as u64);
    let mut v35: u64 = prefix_read_sized::<4>(ctx, v34);
    let mut v36: u32 = v35 as u32;
    let mut v37: u64 = v35 & (4294967295 as u64);
    let mut v38: u64 = v11.wrapping_add(32 as u64);
    let mut v39: u64 = prefix_read_sized::<4>(ctx, v38);
    let mut v40: u32 = v39 as u32;
    let mut v41: u64 = v39 & (4294967295 as u64);
    let mut v42: u64 = v11.wrapping_add(48 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u32 = v36 << 1 as u64;
    let mut v46: u32 = v45.wrapping_add(4294967294u32);
    let mut v47: u32 = v46 & 2937916318u32;
    let mut v48: u32 = v36.wrapping_add(1468958158u32);
    let mut v49: u32 = v48.wrapping_sub(v47);
    let mut v50: u32 = v26 ^ v30;
    let mut v51: u32 = v50 ^ 4294967295u32;
    let mut v52: u32 = v36.wrapping_add(v51);
    let mut v53: u32 = v52 << 1 as u64;
    let mut v54: u32 = v53 & 1215403940u32;
    let mut v55: u32 = v52.wrapping_add(607701970u32);
    let mut v56: u32 = v55.wrapping_sub(v54);
    let mut v57: u32 = v56 ^ v26;
    let mut v58: u32 = v57 ^ 607701970u32;
    let mut v59: u32 = v58.wrapping_add(v40);
    let mut v60: u64 = v6
        .wrapping_add(18446744073709551472 as u64);
    prefix_write_sized::<8>(ctx, v60, v41);
    let mut v62: u32 = v59 ^ 2144118842u32;
    let mut v63: u32 = v36 ^ v30;
    let mut v64: u64 = v6
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<4>(ctx, v64, v23);
    let mut v66: u32 = v59 << 1 as u64;
    let mut v67: u32 = v66 & 4288237684u32;
    let mut v68: u32 = v22.wrapping_add(2369886620u32);
    let mut v69: u32 = v68.wrapping_add(v62);
    let mut v70: u32 = v69.wrapping_add(v67);
    let mut v71: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v70 as u64
    } else {
        (v70 as u64)
            << (30 as u64 & 31 as u64)
            | v70 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v72: u32 = v63.wrapping_add(1u32);
    let mut v73: u32 = v72 ^ 1207811935u32;
    let mut v74: u32 = v71.wrapping_add(v26);
    let mut v75: u32 = v72 << 1 as u64;
    let mut v76: u32 = v75 & 2415623870u32;
    let mut v77: u32 = v49 ^ v74;
    let mut v78: u32 = v77 ^ 1468958159u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 2824325126u32;
    let mut v81: u32 = v78.wrapping_add(1412162563u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u64 = v6
        .wrapping_add(18446744073709551216 as u64);
    prefix_write_sized::<8>(ctx, v83, v27);
    let mut v85: u64 = v29.wrapping_add(v25);
    let mut v86: u64 = v6
        .wrapping_add(18446744073709551512 as u64);
    prefix_write_sized::<4>(ctx, v86, v44);
    let mut v88: u64 = v85.wrapping_add(v43);
    let mut v89: u32 = v88 as u32;
    let mut v90: u32 = v73.wrapping_add(1116705422u32);
    let mut v91: u32 = v90.wrapping_add(v89);
    let mut v92: u32 = v91.wrapping_add(v76);
    let mut v93: u32 = v92.wrapping_add(v74);
    let mut v94: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v93 as u64
    } else {
        (v93 as u64)
            << (14 as u64 & 31 as u64)
            | v93 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v95: u32 = v94.wrapping_add(v30);
    let mut v96: u32 = v82 ^ 2882804732u32;
    let mut v97: u32 = v95.wrapping_add(1u32);
    let mut v98: u32 = v97.wrapping_add(v96);
    let mut v99: u32 = v74 << 1 as u64;
    let mut v100: u32 = v99.wrapping_add(2u32);
    let mut v101: u32 = v100 & 2568503024u32;
    let mut v102: u32 = v98 ^ 3149921279u32;
    let mut v103: u64 = v6
        .wrapping_add(18446744073709551240 as u64);
    prefix_write_sized::<8>(ctx, v103, v31);
    let mut v105: u64 = v11
        .wrapping_add(56 as u64);
    let mut v106: u64 = prefix_read_sized::<4>(ctx, v105);
    let mut v107: u32 = v106 as u32;
    let mut v108: u64 = v106 & (4294967295 as u64);
    let mut v109: u32 = v98 << 1 as u64;
    let mut v110: u32 = v109 & 2004875262u32;
    let mut v111: u32 = v30.wrapping_add(4270925769u32);
    let mut v112: u32 = v111.wrapping_sub(v36);
    let mut v113: u32 = v112.wrapping_add(v107);
    let mut v114: u32 = v113.wrapping_add(v102);
    let mut v115: u32 = v114.wrapping_add(v110);
    let mut v116: u32 = v95 << 1 as u64;
    let mut v117: u32 = v116.wrapping_add(2u32);
    let mut v118: u32 = v117 & 4697560u32;
    let mut v119: u32 = v74.wrapping_add(1284251513u32);
    let mut v120: u32 = v119.wrapping_sub(v101);
    let mut v121: u32 = v120 ^ v95;
    let mut v122: u32 = v121 ^ 1284251512u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 831741162u32;
    let mut v125: u32 = v122.wrapping_add(415870581u32);
    let mut v126: u32 = v125.wrapping_sub(v124);
    let mut v127: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v115 as u64
    } else {
        (v115 as u64)
            << (31 as u64 & 31 as u64)
            | v115 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v128: u32 = v127.wrapping_add(v36);
    let mut v129: u32 = v126 ^ 3879096714u32;
    let mut v130: u32 = v129.wrapping_add(1u32);
    let mut v131: u32 = v130.wrapping_add(v128);
    let mut v132: u32 = v131 ^ 670402334u32;
    let mut v133: u64 = v11
        .wrapping_add(40 as u64);
    let mut v134: u64 = prefix_read_sized::<4>(ctx, v133);
    let mut v135: u32 = v134 as u32;
    let mut v136: u64 = v134 & (4294967295 as u64);
    let mut v137: u64 = v6
        .wrapping_add(18446744073709551368 as u64);
    prefix_write_sized::<8>(ctx, v137, v37);
    let mut v139: u64 = v6
        .wrapping_add(18446744073709551416 as u64);
    prefix_write_sized::<8>(ctx, v139, v136);
    let mut v141: u32 = v131 << 1 as u64;
    let mut v142: u32 = v141 & 1340804668u32;
    let mut v143: u32 = v36.wrapping_add(2719327854u32);
    let mut v144: u32 = v143.wrapping_add(v135);
    let mut v145: u32 = v144.wrapping_sub(v74);
    let mut v146: u32 = v145.wrapping_add(v132);
    let mut v147: u32 = v146.wrapping_add(v142);
    let mut v148: u32 = v95.wrapping_add(2348781u32);
    let mut v149: u32 = v148.wrapping_sub(v118);
    let mut v150: u32 = v149 ^ v128;
    let mut v151: u32 = v150 ^ 2348780u32;
    let mut v152: u32 = v151 << 1 as u64;
    let mut v153: u32 = v152 & 2440421998u32;
    let mut v154: u32 = v151.wrapping_add(1220210999u32);
    let mut v155: u32 = v154.wrapping_sub(v153);
    let mut v156: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v147 as u64
    } else {
        (v147 as u64)
            << (16 as u64 & 31 as u64)
            | v147 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v157: u32 = v156.wrapping_add(v74);
    let mut v158: u32 = v155 ^ v157;
    let mut v159: u32 = v158 ^ 1220210999u32;
    let mut v160: u32 = v159 << 1 as u64;
    let mut v161: u32 = v160 & 957643576u32;
    let mut v162: u32 = v159.wrapping_add(478821788u32);
    let mut v163: u32 = v162.wrapping_sub(v161);
    let mut v164: u32 = v163 ^ 478821788u32;
    let mut v165: u32 = v164.wrapping_add(v95);
    let mut v166: u32 = v165 ^ 3484628991u32;
    let mut v167: u64 = v11.wrapping_add(4 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = v165 << 1 as u64;
    let mut v171: u32 = v170 & 2674290686u32;
    let mut v172: u32 = v169.wrapping_add(3740613443u32);
    let mut v173: u32 = v172.wrapping_add(v74);
    let mut v174: u32 = v173.wrapping_add(v166);
    let mut v175: u32 = v174.wrapping_add(v171);
    let mut v176: u32 = v157 ^ v128;
    let mut v177: u32 = v176 << 1 as u64;
    let mut v178: u32 = v177 & 3039451340u32;
    let mut v179: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v175 as u64
    } else {
        (v175 as u64)
            << (30 as u64 & 31 as u64)
            | v175 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v180: u32 = v176.wrapping_add(1519725670u32);
    let mut v181: u32 = v180.wrapping_sub(v178);
    let mut v182: u32 = v179.wrapping_add(v95);
    let mut v183: u32 = v182 << 1 as u64;
    let mut v184: u32 = v183 & 1684780966u32;
    let mut v185: u32 = v182.wrapping_sub(v184);
    let mut v186: u32 = v157 << 1 as u64;
    let mut v187: u32 = v186.wrapping_add(4294967294u32);
    let mut v188: u32 = v187 & 2640093684u32;
    let mut v189: u32 = v185.wrapping_add(842390483u32);
    let mut v190: u32 = v181 ^ v189;
    let mut v191: u32 = v190 ^ 2539587658u32;
    let mut v192: u64 = v6
        .wrapping_add(18446744073709551528 as u64);
    prefix_write_sized::<4>(ctx, v192, v108);
    let mut v194: u32 = v107.wrapping_add(1783405178u32);
    let mut v195: u32 = v194.wrapping_add(v95);
    let mut v196: u32 = v195.wrapping_sub(v128);
    let mut v197: u32 = v196.wrapping_add(v191);
    let mut v198: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v197 as u64
    } else {
        (v197 as u64)
            << (14 as u64 & 31 as u64)
            | v197 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v199: u32 = v198.wrapping_add(v128);
    let mut v200: u32 = v199 << 2 as u64;
    let mut v201: u32 = v200 & 2028564220u32;
    let mut v202: u32 = v199 << 1 as u64;
    let mut v203: u32 = v202.wrapping_add(506132664u32);
    let mut v204: u32 = v203.wrapping_sub(v201);
    let mut v205: u32 = v157.wrapping_add(1320046841u32);
    let mut v206: u32 = v205.wrapping_sub(v188);
    let mut v207: u32 = v206 ^ v189;
    let mut v208: u32 = v207 ^ 2204398806u32;
    let mut v209: u32 = v208.wrapping_add(1u32);
    let mut v210: u32 = v209.wrapping_add(v199);
    let mut v211: u32 = v204.wrapping_add(508149447u32);
    let mut v212: u32 = v211 & 3020858704u32;
    let mut v213: u32 = v212 ^ 3703266991u32;
    let mut v214: u32 = v204 << 1 as u64;
    let mut v215: u32 = v214.wrapping_add(1016298894u32);
    let mut v216: u32 = v215 & 1075659424u32;
    let mut v217: u32 = v216 ^ 1074348704u32;
    let mut v218: u32 = v199.wrapping_add(253066332u32);
    let mut v219: u32 = v218.wrapping_add(v213);
    let mut v220: u32 = v219.wrapping_add(v217);
    let mut v221: u32 = v220.wrapping_add(1840497999u32);
    let mut v222: u32 = v189 ^ 842390483u32;
    let mut v223: u32 = v222.wrapping_add(4294967295u32);
    let mut v224: u32 = v223 ^ 3221208958u32;
    let mut v225: u32 = v223 << 1 as u64;
    let mut v226: u32 = v225 & 2147450620u32;
    let mut v227: u32 = v224.wrapping_add(1073758338u32);
    let mut v228: u32 = v227.wrapping_add(v226);
    let mut v229: u32 = v210 ^ 3749636071u32;
    let mut v230: u32 = v210 << 1 as u64;
    let mut v231: u32 = v230 & 3204304846u32;
    let mut v232: u32 = v107.wrapping_add(1496437652u32);
    let mut v233: u32 = v232.wrapping_add(v128);
    let mut v234: u32 = v233.wrapping_add(v157);
    let mut v235: u32 = v234.wrapping_add(v229);
    let mut v236: u32 = v235.wrapping_add(v231);
    let mut v237: u32 = v221 & v228;
    let mut v238: u32 = v221 | v228;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 4062314502u32;
    let mut v241: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v236 as u64
    } else {
        (v236 as u64)
            << (31 as u64 & 31 as u64)
            | v236 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v242: u32 = v238.wrapping_add(2031157251u32);
    let mut v243: u32 = v242.wrapping_sub(v240);
    let mut v244: u32 = v241.wrapping_add(v157);
    let mut v245: u32 = v244 << 1 as u64;
    let mut v246: u32 = v245 & 1898685912u32;
    let mut v247: u32 = v244.wrapping_sub(v246);
    let mut v248: u32 = v247.wrapping_add(949342956u32);
    let mut v249: u32 = v237 ^ v243;
    let mut v250: u32 = v249 ^ v189;
    let mut v251: u32 = v250 ^ v248;
    let mut v252: u32 = v251 ^ 1940982076u32;
    let mut v253: u64 = v11
        .wrapping_add(16 as u64);
    let mut v254: u64 = prefix_read_sized::<4>(ctx, v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u64 = v254 & (4294967295 as u64);
    let mut v257: u64 = v6
        .wrapping_add(18446744073709551440 as u64);
    prefix_write_sized::<4>(ctx, v257, v256);
    let mut v259: u32 = v252.wrapping_add(v255);
    let mut v260: u32 = v259 << 1 as u64;
    let mut v261: u32 = v260 & 365998250u32;
    let mut v262: u32 = v259.wrapping_sub(v261);
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263.wrapping_add(365998250u32);
    let mut v265: u32 = v264 ^ 365998250u32;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 66172272u32;
    let mut v268: u32 = v265.wrapping_sub(v267);
    let mut v269: u32 = v268.wrapping_add(301521593u32);
    let mut v270: u32 = v262.wrapping_add(182999125u32);
    let mut v271: u32 = v269 & 326232176u32;
    let mut v272: u32 = v271 ^ 1305427544u32;
    let mut v273: u32 = v270 ^ 2203102317u32;
    let mut v274: u32 = v268 << 1 as u64;
    let mut v275: u32 = v274.wrapping_add(603043186u32);
    let mut v276: u32 = v275 & 543408320u32;
    let mut v277: u32 = v276 ^ 543260736u32;
    let mut v278: u32 = v273.wrapping_add(2738882968u32);
    let mut v279: u32 = v278.wrapping_add(v272);
    let mut v280: u32 = v279.wrapping_add(v277);
    let mut v281: u32 = v220 << 1 as u64;
    let mut v282: u32 = v281.wrapping_add(3680996000u32);
    let mut v283: u32 = v282 & 2976999464u32;
    let mut v284: u32 = v280 ^ 4208970606u32;
    let mut v285: u32 = v280 << 1 as u64;
    let mut v286: u32 = v285 & 4122973916u32;
    let mut v287: u32 = v157.wrapping_add(85996690u32);
    let mut v288: u32 = v287.wrapping_add(v284);
    let mut v289: u32 = v288.wrapping_add(v286);
    let mut v290: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v289 as u64
    } else {
        (v289 as u64)
            << (16 as u64 & 31 as u64)
            | v289 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v291: u32 = v290.wrapping_add(v222);
    let mut v292: u32 = v291 << 1 as u64;
    let mut v293: u32 = v292 & 1743871276u32;
    let mut v294: u32 = v291.wrapping_sub(v293);
    let mut v295: u32 = v220.wrapping_add(3328997732u32);
    let mut v296: u32 = v295.wrapping_sub(v283);
    let mut v297: u32 = v294.wrapping_add(871935638u32);
    let mut v298: u32 = v248 ^ v296;
    let mut v299: u32 = v298 ^ 1613588216u32;
    let mut v300: u32 = v297 ^ 871935638u32;
    let mut v301: u32 = v300.wrapping_add(v299);
    let mut v302: u32 = v301 ^ 3185573884u32;
    let mut v303: u32 = v301 << 1 as u64;
    let mut v304: u32 = v303 & 2076180472u32;
    let mut v305: u32 = v169.wrapping_add(3698357753u32);
    let mut v306: u32 = v305.wrapping_add(v222);
    let mut v307: u32 = v306.wrapping_sub(v220);
    let mut v308: u32 = v307.wrapping_add(v302);
    let mut v309: u32 = v308.wrapping_add(v304);
    let mut v310: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v309 as u64
    } else {
        (v309 as u64)
            << (30 as u64 & 31 as u64)
            | v309 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v311: u32 = v221.wrapping_add(v310);
    let mut v312: u32 = v311 << 1 as u64;
    let mut v313: u32 = v312 & 2651321594u32;
    let mut v314: u32 = v311.wrapping_sub(v313);
    let mut v315: u32 = v248 ^ 949342956u32;
    let mut v316: u32 = v315 << 1 as u64;
    let mut v317: u32 = v316.wrapping_add(134217726u32);
    let mut v318: u32 = v317 & 91824486u32;
    let mut v319: u32 = v315.wrapping_add(45912242u32);
    let mut v320: u32 = v319.wrapping_sub(v318);
    let mut v321: u32 = v314.wrapping_add(1325660797u32);
    let mut v322: u32 = v320 ^ v297;
    let mut v323: u32 = v322 ^ 826555941u32;
    let mut v324: u32 = v321 ^ 1325660797u32;
    let mut v325: u32 = v324.wrapping_add(v323);
    let mut v326: u32 = v325 ^ 3220998525u32;
    let mut v327: u32 = v248 ^ 3345624339u32;
    let mut v328: u32 = v325 << 1 as u64;
    let mut v329: u32 = v328 & 2147029754u32;
    let mut v330: u32 = v327.wrapping_add(1073968772u32);
    let mut v331: u32 = v330.wrapping_add(v326);
    let mut v332: u32 = v331.wrapping_add(v329);
    let mut v333: u32 = v332 ^ 3488525553u32;
    let mut v334: u32 = v332 << 1 as u64;
    let mut v335: u32 = v334 & 2682083810u32;
    let mut v336: u32 = v40.wrapping_add(4003320851u32);
    let mut v337: u32 = v336.wrapping_add(v220);
    let mut v338: u32 = v337.wrapping_add(v333);
    let mut v339: u32 = v338.wrapping_add(v335);
    let mut v340: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v339 as u64
    } else {
        (v339 as u64)
            << (14 as u64 & 31 as u64)
            | v339 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v341: u32 = v340.wrapping_add(v315);
    let mut v342: u32 = v341 ^ 1720825727u32;
    let mut v343: u32 = v341 << 1 as u64;
    let mut v344: u32 = v343 & 3441651454u32;
    let mut v345: u32 = v344.wrapping_add(v342);
    let mut v346: u32 = v345 << 1 as u64;
    let mut v347: u32 = v346.wrapping_add(853315840u32);
    let mut v348: u32 = v347 & 2338505372u32;
    let mut v349: u32 = v297 ^ v321;
    let mut v350: u32 = v349 ^ 2096846059u32;
    let mut v351: u32 = v350.wrapping_add(1u32);
    let mut v352: u32 = v351 ^ 2413804959u32;
    let mut v353: u32 = v351 << 1 as u64;
    let mut v354: u32 = v353 & 532642622u32;
    let mut v355: u32 = v354.wrapping_add(v352);
    let mut v356: u32 = v355.wrapping_add(v345);
    let mut v357: u32 = v356 << 1 as u64;
    let mut v358: u32 = v357.wrapping_add(320673220u32);
    let mut v359: u32 = v358 & 3083419174u32;
    let mut v360: u32 = v356.wrapping_add(1702046197u32);
    let mut v361: u32 = v360.wrapping_sub(v359);
    let mut v362: u32 = v297 ^ v361;
    let mut v363: u32 = v362 ^ 1746678149u32;
    let mut v364: u64 = v11
        .wrapping_add(44 as u64);
    let mut v365: u64 = prefix_read_sized::<4>(ctx, v364);
    let mut v366: u32 = v365 as u32;
    let mut v367: u64 = v365 & (4294967295 as u64);
    let mut v368: u64 = v6
        .wrapping_add(18446744073709550624 as u64);
    prefix_write_sized::<8>(ctx, v368, v367);
    let mut v370: u32 = v363.wrapping_add(v366);
    let mut v371: u32 = v370 ^ 4160618490u32;
    let mut v372: u32 = v370 << 1 as u64;
    let mut v373: u32 = v372 & 4026269684u32;
    let mut v374: u32 = v315.wrapping_add(176695216u32);
    let mut v375: u32 = v374.wrapping_add(v371);
    let mut v376: u32 = v375.wrapping_add(v373);
    let mut v377: u32 = v345.wrapping_add(2574141569u32);
    let mut v378: u32 = v377 ^ v324;
    let mut v379: u32 = v378 << 1 as u64;
    let mut v380: u32 = v379 & 3006731458u32;
    let mut v381: u32 = v378.wrapping_add(1503365729u32);
    let mut v382: u32 = v381.wrapping_sub(v380);
    let mut v383: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v376 as u64
    } else {
        (v376 as u64)
            << (31 as u64 & 31 as u64)
            | v376 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v384: u32 = v383.wrapping_add(v300);
    let mut v385: u32 = v384 << 1 as u64;
    let mut v386: u32 = v385 & 1032412632u32;
    let mut v387: u32 = v384.wrapping_sub(v386);
    let mut v388: u32 = v382 ^ 1503365729u32;
    let mut v389: u32 = v388.wrapping_add(1u32);
    let mut v390: u32 = v389 ^ 935051743u32;
    let mut v391: u32 = v389 << 1 as u64;
    let mut v392: u32 = v391 & 1870103486u32;
    let mut v393: u32 = v387.wrapping_add(516206316u32);
    let mut v394: u32 = v393 ^ 516206316u32;
    let mut v395: u32 = v390.wrapping_add(3359915553u32);
    let mut v396: u32 = v395.wrapping_add(v392);
    let mut v397: u32 = v396.wrapping_add(v394);
    let mut v398: u32 = v397 ^ 4251975651u32;
    let mut v399: u32 = v397 << 1 as u64;
    let mut v400: u32 = v399 & 4208984006u32;
    let mut v401: u32 = v324.wrapping_add(42991645u32);
    let mut v402: u32 = v401.wrapping_add(v398);
    let mut v403: u32 = v402.wrapping_add(v400);
    let mut v404: u32 = v403 ^ 1031781863u32;
    let mut v405: u64 = v11
        .wrapping_add(28 as u64);
    let mut v406: u64 = prefix_read_sized::<4>(ctx, v405);
    let mut v407: u32 = v406 as u32;
    let mut v408: u32 = v403 << 1 as u64;
    let mut v409: u32 = v408 & 2063563726u32;
    let mut v410: u32 = v407.wrapping_add(547724508u32);
    let mut v411: u32 = v410.wrapping_add(v300);
    let mut v412: u32 = v411.wrapping_add(v404);
    let mut v413: u32 = v412.wrapping_add(v409);
    let mut v414: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v413 as u64
    } else {
        (v413 as u64)
            << (16 as u64 & 31 as u64)
            | v413 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v415: u32 = v414.wrapping_add(v324);
    let mut v416: u32 = v415 << 1 as u64;
    let mut v417: u32 = v416 & 1484297632u32;
    let mut v418: u32 = v415.wrapping_sub(v417);
    let mut v419: u32 = v345.wrapping_add(3743394254u32);
    let mut v420: u32 = v419.wrapping_sub(v348);
    let mut v421: u32 = v418.wrapping_add(742148816u32);
    let mut v422: u32 = v420 ^ v393;
    let mut v423: u32 = v422 ^ 1534447522u32;
    let mut v424: u32 = v394 << 1 as u64;
    let mut v425: u32 = v424.wrapping_add(4294967294u32);
    let mut v426: u32 = v425 & 3385107868u32;
    let mut v427: u32 = v394.wrapping_add(1692553933u32);
    let mut v428: u32 = v427.wrapping_sub(v426);
    let mut v429: u32 = v421 ^ 742148816u32;
    let mut v430: u32 = v429.wrapping_add(v423);
    let mut v431: u32 = v430 ^ 3153952767u32;
    let mut v432: u32 = v430 << 1 as u64;
    let mut v433: u32 = v432 & 2012938238u32;
    let mut v434: u32 = v345.wrapping_add(1266587156u32);
    let mut v435: u32 = v434.wrapping_add(v431);
    let mut v436: u32 = v435.wrapping_add(v433);
    let mut v437: u64 = v11.wrapping_add(8 as u64);
    let mut v438: u64 = prefix_read_sized::<4>(ctx, v437);
    let mut v439: u32 = v438 as u32;
    let mut v440: u32 = v436 << 1 as u64;
    let mut v441: u32 = v440.wrapping_add(602170588u32);
    let mut v442: u32 = v441 ^ 1039138803u32;
    let mut v443: u32 = v441 << 1 as u64;
    let mut v444: u32 = v443 & 2078277604u32;
    let mut v445: u32 = v439.wrapping_add(1704952320u32);
    let mut v446: u32 = v445.wrapping_add(v324);
    let mut v447: u32 = v446.wrapping_sub(v436);
    let mut v448: u32 = v447.wrapping_add(v442);
    let mut v449: u32 = v448.wrapping_add(v444);
    let mut v450: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v449 as u64
    } else {
        (v449 as u64)
            << (30 as u64 & 31 as u64)
            | v449 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v451: u32 = v450.wrapping_add(v345);
    let mut v452: u32 = v451.wrapping_add(3108100026u32);
    let mut v453: u64 = v452 as u64;
    let mut v454: u64 = v451 as u64;
    let mut v455: u32 = v428 ^ v421;
    let mut v456: u32 = v455 ^ 1222514718u32;
    let mut v457: u64 = v6
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v457, v454);
    let mut v459: u32 = v451.wrapping_add(2574141569u32);
    let mut v460: u32 = v459.wrapping_add(v456);
    let mut v461: u32 = v460 << 1 as u64;
    let mut v462: u32 = v461 & 61529726u32;
    let mut v463: u32 = v460.wrapping_add(30764863u32);
    let mut v464: u32 = v463.wrapping_sub(v462);
    let mut v465: u32 = v393 ^ v464;
    let mut v466: u32 = v465 ^ 521257427u32;
    let mut v467: u64 = prefix_read_sized::<4>(ctx, v11);
    let mut v468: u32 = v467 as u32;
    let mut v469: u64 = v467 & (4294967295 as u64);
    let mut v470: u32 = v466.wrapping_add(v468);
    let mut v471: u32 = v470 ^ 4252925932u32;
    let mut v472: u32 = v470 << 1 as u64;
    let mut v473: u32 = v472 & 4210884568u32;
    let mut v474: u32 = v345.wrapping_add(3645432068u32);
    let mut v475: u32 = v474.wrapping_add(v471);
    let mut v476: u32 = v475.wrapping_add(v473);
    let mut v477: u64 = v6
        .wrapping_add(18446744073709551312 as u64);
    prefix_write_sized::<8>(ctx, v477, v453);
    let mut v479: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v476 as u64
    } else {
        (v476 as u64)
            << (14 as u64 & 31 as u64)
            | v476 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v480: u32 = v479.wrapping_add(v394);
    let mut v481: u32 = v480 ^ 1463152639u32;
    let mut v482: u32 = v480 << 1 as u64;
    let mut v483: u32 = v482 & 2926305278u32;
    let mut v484: u32 = v483.wrapping_add(v481);
    let mut v485: u64 = v484 as u64;
    let mut v486: u64 = v6
        .wrapping_add(18446744073709551424 as u64);
    prefix_write_sized::<8>(ctx, v486, v485);
    let mut v488: u64 = prefix_read_sized::<4>(ctx, v192);
    let mut v489: u32 = v429 << 1 as u64;
    let mut v490: u32 = v489.wrapping_add(2147483646u32);
    let mut v491: u32 = v490 & 1140348644u32;
    let mut v492: u32 = v429.wrapping_add(570174321u32);
    let mut v493: u32 = v492.wrapping_sub(v491);
    let mut v494: u32 = v493 ^ v459;
    let mut v495: u32 = v494 ^ 570174322u32;
    let mut v496: u32 = v495 << 1 as u64;
    let mut v497: u32 = v496 & 2874900040u32;
    let mut v498: u32 = v495.wrapping_add(1437450020u32);
    let mut v499: u32 = v498.wrapping_sub(v497);
    let mut v500: u32 = v499 ^ 2857517275u32;
    let mut v501: u32 = v500.wrapping_add(2831814658u32);
    let mut v502: u32 = v501.wrapping_add(v484);
    let mut v503: u32 = v502 ^ v429;
    let mut v504: u32 = v488 as u32;
    let mut v505: u32 = v503.wrapping_add(v504);
    let mut v506: u32 = v505 << 1 as u64;
    let mut v507: u32 = v506 & 4126112630u32;
    let mut v508: u32 = v505 ^ 2063056315u32;
    let mut v509: u32 = v394.wrapping_add(1648592749u32);
    let mut v510: u32 = v509.wrapping_add(v508);
    let mut v511: u32 = v510.wrapping_add(v507);
    let mut v512: u32 = v511 << 1 as u64;
    let mut v513: u32 = v512 & 3712083998u32;
    let mut v514: u32 = v511.wrapping_sub(v513);
    let mut v515: u32 = v514.wrapping_add(1856041999u32);
    let mut v516: u32 = (v515 as u64 >> 22 as u64)
        as u32;
    let mut v517: u32 = v516 ^ 442u32;
    let mut v518: u64 = v517 as u64;
    let mut v519: u32 = v515 << 10 as u64;
    let mut v520: u32 = v519 ^ 2211462144u32;
    let mut v521: u32 = v520 << 1 as u64;
    let mut v522: u32 = v521 & 1140404224u32;
    let mut v523: u32 = v520.wrapping_add(570202201u32);
    let mut v524: u32 = v523.wrapping_sub(v522);
    let mut v525: u32 = v524 & 4294965248u32;
    let mut v526: u32 = v525 ^ 2572308480u32;
    let mut v527: u32 = v526 << 1 as u64;
    let mut v528: u32 = v527 & 2044313600u32;
    let mut v529: u32 = v526.wrapping_add(1022157303u32);
    let mut v530: u32 = v529.wrapping_sub(v528);
    let mut v531: u32 = v530 ^ 80097271u32;
    let mut v532: u32 = v531 << 1 as u64;
    let mut v533: u32 = v532 & 1780170752u32;
    let mut v534: u32 = v531.wrapping_add(890085499u32);
    let mut v535: u32 = v534.wrapping_sub(v533);
    let mut v536: u32 = v535 ^ 3045697024u32;
    let mut v537: u32 = v536 | v516;
    let mut v538: u64 = v537 as u64;
    let mut v539: u32 = v484.wrapping_add(2831814657u32);
    let mut v540: u32 = v452 << 1 as u64;
    let mut v541: u32 = v540.wrapping_add(1079566732u32);
    let mut v542: u32 = v541 & 1431643392u32;
    let mut v543: u32 = v451.wrapping_add(3289963264u32);
    let mut v544: u32 = v543.wrapping_sub(v542);
    let mut v545: u32 = v544 ^ v539;
    let mut v546: u32 = v545 ^ 715821696u32;
    let mut v547: u32 = v546 << 1 as u64;
    let mut v548: u32 = v547 & 3266451098u32;
    let mut v549: u32 = v546.wrapping_add(1633225549u32);
    let mut v550: u32 = v549.wrapping_sub(v548);
    let mut v551: u64 = v518 << 55 as u64;
    let mut v552: u64 = v538 << 23 as u64;
    let mut v553: u64 = v552 | v551;
    let mut v554: u64 = v553 >> 32 as u64;
    let mut v555: u32 = v554 as u32;
    let mut v556: u32 = v510 << 31 as u64;
    let mut v557: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v555 as u64
    } else {
        (v555 as u64)
            << (30 as u64 & 31 as u64)
            | v555 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v558: u32 = v557 | v556;
    let mut v559: u32 = v558 ^ 3731746815u32;
    let mut v560: u32 = v557 << 1 as u64;
    let mut v561: u32 = v560 & 3168526334u32;
    let mut v562: u32 = v561.wrapping_add(v429);
    let mut v563: u32 = v562.wrapping_add(v559);
    let mut v564: u32 = v563 << 1 as u64;
    let mut v565: u32 = v564.wrapping_add(1126440962u32);
    let mut v566: u32 = v565 & 2575285854u32;
    let mut v567: u32 = v563.wrapping_add(1850863408u32);
    let mut v568: u32 = v567.wrapping_sub(v566);
    let mut v569: u64 = v568 as u64;
    let mut v570: u64 = v6
        .wrapping_add(18446744073709551360 as u64);
    prefix_write_sized::<8>(ctx, v570, v569);
    let mut v572: u32 = v568 ^ 1287642927u32;
    let mut v573: u64 = v572 as u64;
    let mut v574: u32 = v550 ^ 1633225549u32;
    let mut v575: u64 = v6
        .wrapping_add(18446744073709551408 as u64);
    prefix_write_sized::<8>(ctx, v575, v573);
    let mut v577: u32 = v572.wrapping_add(v574);
    let mut v578: u32 = v577 << 1 as u64;
    let mut v579: u32 = v578 & 707661388u32;
    let mut v580: u32 = v577.wrapping_add(353830694u32);
    let mut v581: u32 = v580.wrapping_sub(v579);
    let mut v582: u32 = v459 ^ v581;
    let mut v583: u32 = v582 ^ 353830694u32;
    let mut v584: u32 = v583 << 1 as u64;
    let mut v585: u32 = v584 & 3374756654u32;
    let mut v586: u32 = v583.wrapping_add(1687378327u32);
    let mut v587: u32 = v586.wrapping_sub(v585);
    let mut v588: u32 = v468 << 1 as u64;
    let mut v589: u64 = v588 as u64;
    let mut v590: u32 = v588 & 1358956502u32;
    let mut v591: u32 = v468 & 4240966635u32;
    let mut v592: u32 = v591 ^ 2862861295u32;
    let mut v593: u32 = v169.wrapping_add(1432106001u32);
    let mut v594: u32 = v593.wrapping_add(v590);
    let mut v595: u32 = v594.wrapping_add(v592);
    let mut v596: u32 = v595 << 1 as u64;
    let mut v597: u32 = v596 & 4168819188u32;
    let mut v598: u32 = v595.wrapping_sub(v597);
    let mut v599: u32 = v587 ^ 1687378327u32;
    let mut v600: u64 = v11
        .wrapping_add(36 as u64);
    let mut v601: u64 = prefix_read_sized::<4>(ctx, v600);
    let mut v602: u32 = v601 as u32;
    let mut v603: u64 = v601 & (4294967295 as u64);
    let mut v604: u64 = v6
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v604, v603);
    let mut v606: u32 = v599.wrapping_add(v602);
    let mut v607: u32 = v606 ^ 3749608815u32;
    let mut v608: u32 = v606 << 1 as u64;
    let mut v609: u32 = v608 & 3204250334u32;
    let mut v610: u32 = v429.wrapping_add(3194719327u32);
    let mut v611: u32 = v610.wrapping_add(v607);
    let mut v612: u32 = v611.wrapping_add(v609);
    let mut v613: u64 = v612 as u64;
    let mut v614: u64 = v6
        .wrapping_add(18446744073709551376 as u64);
    prefix_write_sized::<8>(ctx, v614, v613);
    let mut v616: u32 = v468 ^ 4228715066u32;
    let mut v617: u32 = v616.wrapping_add(1u32);
    let mut v618: u32 = v617 ^ 4151786999u32;
    let mut v619: u64 = v11
        .wrapping_add(12 as u64);
    let mut v620: u64 = prefix_read_sized::<4>(ctx, v619);
    let mut v621: u32 = v620 as u32;
    let mut v622: u32 = v617 << 1 as u64;
    let mut v623: u32 = v622 & 4008606702u32;
    let mut v624: u32 = v623.wrapping_add(v618);
    let mut v625: u32 = v624.wrapping_add(v621);
    let mut v626: u32 = v625 << 1 as u64;
    let mut v627: u32 = v626.wrapping_add(17925138u32);
    let mut v628: u32 = v627 & 73838762u32;
    let mut v629: u32 = v468 & 1844566509u32;
    let mut v630: u32 = v629 ^ 3372685697u32;
    let mut v631: u64 = v6
        .wrapping_add(18446744073709551256 as u64);
    prefix_write_sized::<8>(ctx, v631, v589);
    let mut v633: u32 = v588 & 1239515352u32;
    let mut v634: u32 = v630.wrapping_sub(v633);
    let mut v635: u32 = v598.wrapping_add(3122938755u32);
    let mut v636: u64 = v635 as u64;
    let mut v637: u64 = v6
        .wrapping_add(18446744073709551384 as u64);
    prefix_write_sized::<4>(ctx, v637, v636);
    let mut v639: u32 = v598.wrapping_add(2084409594u32);
    let mut v640: u64 = v639 as u64;
    let mut v641: u32 = v639 ^ 309122240u32;
    let mut v642: u32 = v641.wrapping_add(1u32);
    let mut v643: u32 = v642 ^ 2011134942u32;
    let mut v644: u32 = v439 ^ v468;
    let mut v645: u32 = v644 ^ 3398388863u32;
    let mut v646: u32 = v642 << 1 as u64;
    let mut v647: u32 = v646 & 4022269884u32;
    let mut v648: u32 = v645.wrapping_add(2283832354u32);
    let mut v649: u32 = v648.wrapping_add(v643);
    let mut v650: u32 = v649.wrapping_add(v647);
    let mut v651: u32 = v650 << 1 as u64;
    let mut v652: u32 = v651 & 3631850344u32;
    let mut v653: u32 = v650.wrapping_sub(v652);
    let mut v654: u64 = v11
        .wrapping_add(20 as u64);
    let mut v655: u64 = prefix_read_sized::<4>(ctx, v654);
    let mut v656: u32 = v655 as u32;
    let mut v657: u64 = v6
        .wrapping_add(18446744073709551544 as u64);
    prefix_write_sized::<8>(ctx, v657, v11);
    let mut v659: u32 = v634.wrapping_add(v656);
    let mut v660: u32 = v659 << 1 as u64;
    let mut v661: u32 = v660.wrapping_add(233950462u32);
    let mut v662: u32 = v661 & 160517038u32;
    let mut v663: u32 = v468 ^ 3266696430u32;
    let mut v664: u32 = v663.wrapping_add(1u32);
    let mut v665: u32 = v664 ^ 1870617588u32;
    let mut v666: u32 = v664 << 1 as u64;
    let mut v667: u32 = v666 & 3741235176u32;
    let mut v668: u64 = v11
        .wrapping_add(24 as u64);
    let mut v669: u64 = prefix_read_sized::<4>(ctx, v668);
    let mut v670: u32 = v669 as u32;
    let mut v671: u32 = v665.wrapping_add(2424349708u32);
    let mut v672: u32 = v671.wrapping_add(v667);
    let mut v673: u32 = v672.wrapping_add(v670);
    let mut v674: u32 = v673 << 1 as u64;
    let mut v675: u32 = v674 & 1103615116u32;
    let mut v676: u32 = v625.wrapping_add(180099678u32);
    let mut v677: u32 = v676.wrapping_sub(v628);
    let mut v678: u32 = v653.wrapping_add(1815925172u32);
    let mut v679: u64 = v678 as u64;
    let mut v680: u32 = v678 ^ 1823110598u32;
    let mut v681: u32 = v639 ^ v677;
    let mut v682: u32 = v681 ^ 2986934124u32;
    let mut v683: u32 = v680.wrapping_add(v682);
    let mut v684: u32 = v683 ^ 4114522103u32;
    let mut v685: u32 = v683 << 1 as u64;
    let mut v686: u32 = v685 & 3934076910u32;
    let mut v687: u32 = v686.wrapping_add(v684);
    let mut v688: u64 = v687 as u64;
    let mut v689: u32 = v687 << 1 as u64;
    let mut v690: u32 = v689.wrapping_add(360890388u32);
    let mut v691: u32 = v690 & 2286455216u32;
    let mut v692: u64 = v6
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v692, v688);
    let mut v694: u32 = v687.wrapping_sub(v691);
    let mut v695: u32 = v659.wrapping_add(1002540118u32);
    let mut v696: u32 = v695.wrapping_sub(v662);
    let mut v697: u32 = v678 ^ 3142184173u32;
    let mut v698: u32 = v697.wrapping_add(1u32);
    let mut v699: u32 = v698 ^ 3598512639u32;
    let mut v700: u32 = v639 ^ v696;
    let mut v701: u32 = v700 ^ 1480908454u32;
    let mut v702: u32 = v698 << 1 as u64;
    let mut v703: u32 = v702 & 2902057982u32;
    let mut v704: u32 = v701.wrapping_add(696454657u32);
    let mut v705: u32 = v704.wrapping_add(v699);
    let mut v706: u32 = v705.wrapping_add(v703);
    let mut v707: u32 = v694.wrapping_add(1323672802u32);
    let mut v708: u64 = v707 as u64;
    let mut v709: u32 = v707 & 1718191666u32;
    let mut v710: u32 = v709 ^ 74024450u32;
    let mut v711: u32 = v710 << 1 as u64;
    let mut v712: u32 = v711 & 3355576320u32;
    let mut v713: u32 = v710.wrapping_add(1971664001u32);
    let mut v714: u32 = v713.wrapping_sub(v712);
    let mut v715: u32 = v714 ^ 890090899u32;
    let mut v716: u32 = v715 << 1 as u64;
    let mut v717: u32 = v716 & 344132644u32;
    let mut v718: u32 = v715.wrapping_add(189892250u32);
    let mut v719: u32 = v718.wrapping_sub(v717);
    let mut v720: u64 = v719 as u64;
    let mut v721: u64 = v6
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<4>(ctx, v721, v720);
    let mut v723: u32 = v468 ^ 2804277386u32;
    let mut v724: u32 = v723.wrapping_add(1u32);
    let mut v725: u32 = v724 ^ 4020207614u32;
    let mut v726: u32 = v724 << 1 as u64;
    let mut v727: u32 = v726 & 3745447932u32;
    let mut v728: u64 = prefix_read_sized::<4>(ctx, v257);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = v639 ^ 331576551u32;
    let mut v731: u32 = v730.wrapping_add(1u32);
    let mut v732: u32 = v678 & 12454358u32;
    let mut v733: u32 = v732 ^ 1669458993u32;
    let mut v734: u32 = v678 << 1 as u64;
    let mut v735: u64 = v734 as u64;
    let mut v736: u32 = v734 & 24646408u32;
    let mut v737: u32 = v736 ^ 7865096u32;
    let mut v738: u32 = v707 ^ 1875168010u32;
    let mut v739: u32 = v725.wrapping_add(2896335453u32);
    let mut v740: u32 = v739.wrapping_add(v727);
    let mut v741: u32 = v740.wrapping_add(v731);
    let mut v742: u32 = v741.wrapping_add(v729);
    let mut v743: u32 = v742.wrapping_add(v733);
    let mut v744: u32 = v743.wrapping_add(v737);
    let mut v745: u32 = v744.wrapping_add(v738);
    let mut v746: u32 = v745 << 1 as u64;
    let mut v747: u32 = v746 & 1747778042u32;
    let mut v748: u32 = v745.wrapping_sub(v747);
    let mut v749: u32 = v748.wrapping_add(873889021u32);
    let mut v750: u64 = v749 as u64;
    let mut v751: u32 = v749 & 2047318654u32;
    let mut v752: u32 = v751 ^ 839258738u32;
    let mut v753: u32 = v752 << 1 as u64;
    let mut v754: u32 = v753 & 335945944u32;
    let mut v755: u32 = v752.wrapping_add(2342736365u32);
    let mut v756: u32 = v755.wrapping_sub(v754);
    let mut v757: u32 = v756 ^ 138106855u32;
    let mut v758: u32 = v757 << 1 as u64;
    let mut v759: u32 = v758 & 372965708u32;
    let mut v760: u32 = v757.wrapping_add(186482855u32);
    let mut v761: u32 = v760.wrapping_sub(v759);
    let mut v762: u32 = v706 ^ 992128723u32;
    let mut v763: u32 = v706 << 1 as u64;
    let mut v764: u32 = v763 & 1984257446u32;
    let mut v765: u32 = v764.wrapping_add(v762);
    let mut v766: u32 = v707 ^ 2751075506u32;
    let mut v767: u32 = v765.wrapping_add(v766);
    let mut v768: u32 = v767 << 1 as u64;
    let mut v769: u32 = v768.wrapping_add(2310709850u32);
    let mut v770: u32 = v769 & 4027657424u32;
    let mut v771: u32 = v767.wrapping_add(1021699989u32);
    let mut v772: u32 = v771.wrapping_sub(v770);
    let mut v773: u32 = v761 ^ v772;
    let mut v774: u64 = v773 as u64;
    let mut v775: u32 = v707 ^ 1143227608u32;
    let mut v776: u64 = v775 as u64;
    let mut v777: u64 = v6
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v777, v776);
    let mut v779: u64 = v6
        .wrapping_add(18446744073709551400 as u64);
    prefix_write_sized::<8>(ctx, v779, v708);
    let mut v781: u32 = v673.wrapping_add(551807558u32);
    let mut v782: u32 = v781.wrapping_sub(v675);
    let mut v783: u32 = v678 & 2073703348u32;
    let mut v784: u32 = v783 ^ 837205099u32;
    let mut v785: u32 = v639 ^ v782;
    let mut v786: u32 = v785 ^ 3800041631u32;
    let mut v787: u64 = v6
        .wrapping_add(18446744073709551392 as u64);
    prefix_write_sized::<8>(ctx, v787, v735);
    let mut v789: u32 = v734 & 3006546728u32;
    let mut v790: u32 = v789 ^ 2419065640u32;
    let mut v791: u32 = v786.wrapping_add(2785104417u32);
    let mut v792: u32 = v791.wrapping_add(v784);
    let mut v793: u32 = v792.wrapping_add(v790);
    let mut v794: u32 = v793 << 1 as u64;
    let mut v795: u32 = v794 & 432351048u32;
    let mut v796: u32 = v793.wrapping_add(216175524u32);
    let mut v797: u32 = v796.wrapping_sub(v795);
    let mut v798: u32 = v707 ^ v797;
    let mut v799: u32 = v407 ^ v468;
    let mut v800: u32 = v799 ^ 865748677u32;
    let mut v801: u64 = v6
        .wrapping_add(18446744073709551464 as u64);
    prefix_write_sized::<8>(ctx, v801, v640);
    let mut v803: u32 = v639 ^ 3818472656u32;
    let mut v804: u32 = v803.wrapping_add(v800);
    let mut v805: u32 = v749 & 4294966271u32;
    let mut v806: u32 = v805 ^ 2589006057u32;
    let mut v807: u32 = v806 << 1 as u64;
    let mut v808: u32 = v807 & 795767382u32;
    let mut v809: u32 = v806.wrapping_add(397883691u32);
    let mut v810: u32 = v809.wrapping_sub(v808);
    let mut v811: u32 = v810 ^ 129476397u32;
    let mut v812: u32 = v811 << 1 as u64;
    let mut v813: u32 = v812 & 1278996098u32;
    let mut v814: u32 = v811.wrapping_add(2786981697u32);
    let mut v815: u32 = v814.wrapping_sub(v813);
    let mut v816: u64 = v815 as u64;
    let mut v817: u32 = v804 ^ 4294835407u32;
    let mut v818: u32 = v804 << 1 as u64;
    let mut v819: u32 = v818 & 4294703518u32;
    let mut v820: u32 = v819.wrapping_add(v817);
    let mut v821: u64 = v6
        .wrapping_add(18446744073709551496 as u64);
    prefix_write_sized::<8>(ctx, v821, v679);
    let mut v823: u32 = v678 ^ 3288884942u32;
    let mut v824: u32 = v820.wrapping_add(v823);
    let mut v825: u32 = v824 << 1 as u64;
    let mut v826: u32 = v825.wrapping_add(263778u32);
    let mut v827: u32 = v826 & 2210677160u32;
    let mut v828: u64 = v6
        .wrapping_add(18446744073709551456 as u64);
    prefix_write_sized::<8>(ctx, v828, v469);
    let mut v830: u32 = v468 ^ 4056129691u32;
    let mut v831: u64 = prefix_read_sized::<8>(ctx, v60);
    let mut v832: u32 = v831 as u32;
    let mut v833: u32 = v830.wrapping_add(v832);
    let mut v834: u32 = v830 & v832;
    let mut v835: u32 = v834 ^ 21054090u32;
    let mut v836: u32 = v835 << 1 as u64;
    let mut v837: u32 = v836 & 533786426u32;
    let mut v838: u32 = v835.wrapping_sub(v837);
    let mut v839: u32 = v798 ^ 1193737113u32;
    let mut v840: u32 = v798 << 1 as u64;
    let mut v841: u32 = v840 & 4018068914u32;
    let mut v842: u32 = v841 ^ 1630668928u32;
    let mut v843: u32 = v842.wrapping_add(v839);
    let mut v844: u64 = v843 as u64;
    let mut v845: u32 = v843.wrapping_add(295u32);
    let mut v846: u32 = v773 ^ 3284803266u32;
    let mut v847: u64 = v846 as u64;
    let mut v848: u64 = v6
        .wrapping_add(18446744073709551328 as u64);
    prefix_write_sized::<4>(ctx, v848, v847);
    let mut v850: u64 = v6
        .wrapping_add(18446744073709551280 as u64);
    prefix_write_sized::<8>(ctx, v850, v774);
    let mut v852: u32 = v773 ^ 2002648169u32;
    let mut v853: u64 = v6
        .wrapping_add(18446744073709551504 as u64);
    prefix_write_sized::<8>(ctx, v853, v750);
    let mut v855: u32 = v749 & 1024u32;
    let mut v856: u64 = v855 as u64;
    let mut v857: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v852 as u64
    } else {
        (v852 as u64)
            << (24 as u64 & 31 as u64)
            | v852 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v858: u64 = v857 as u64;
    let mut v859: u32 = v824.wrapping_add(1105470469u32);
    let mut v860: u32 = v859.wrapping_sub(v827);
    let mut v861: u64 = v860 as u64;
    let mut v862: u64 = v6
        .wrapping_add(18446744073709551520 as u64);
    prefix_write_sized::<8>(ctx, v862, v861);
    let mut v864: u32 = v833 ^ 4294319909u32;
    let mut v865: u64 = v864 as u64;
    let mut v866: u32 = v833 << 1 as u64;
    let mut v867: u32 = v866 & 4293672522u32;
    let mut v868: u64 = v867 as u64;
    let mut v869: u32 = v838 << 1 as u64;
    let mut v870: u32 = v869.wrapping_add(533786426u32);
    let mut v871: u32 = v870 ^ 3803026896u32;
    let mut v872: u32 = v871.wrapping_add(2u32);
    let mut v873: u32 = v872 ^ 2079839989u32;
    let mut v874: u64 = v873 as u64;
    let mut v875: u32 = v871 << 1 as u64;
    let mut v876: u32 = v875.wrapping_add(4u32);
    let mut v877: u32 = v876 & 4159679976u32;
    let mut v878: u64 = v877 as u64;
    let mut v879: u32 = v855 & v845;
    let mut v880: u8 = ((v879 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v881: u32 = (v879 as u64 >> 10 as u64)
        as u32;
    let mut v882: u32 = (if v880 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u32;
    let mut v883: u64 = v6
        .wrapping_add(18446744073709551536 as u64);
    let mut v884: u64 = prefix_read_sized::<4>(ctx, v883);
    let mut v885: u32 = v884 as u32;
    let mut v886: u32 = v881 ^ 1u32;
    let mut v887: u32 = v886.wrapping_mul(102u32);
    let mut v888: u32 = v881.wrapping_add(v885);
    let mut v889: u32 = v888.wrapping_add(v882);
    let mut v890: u32 = v889.wrapping_add(v887);
    let mut v891: u64 = v890 as u64;
    let mut v892: u32 = v886.wrapping_add(v885);
    let mut v893: u64 = v892 as u64;
    let mut v894: u64 = prefix_read_sized::<8>(ctx, v657);
    let mut v895: u64 = v894
        .wrapping_add(52 as u64);
    let mut v896: u64 = prefix_read_sized::<4>(ctx, v895);
    let mut v897: u64 = v896 & (4294967295 as u64);
    let mut v898: u64 = v6
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v898, v897);
    let mut v900: u64 = v894
        .wrapping_add(60 as u64);
    let mut v901: u64 = prefix_read_sized::<4>(ctx, v900);
    let mut v902: u64 = v901 & (4294967295 as u64);
    let mut v903: u64 = v892 as i32 as u64;
    let mut v904: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v905: u64 = v903 << 2 as u64;
    let mut v906: u64 = v905.wrapping_add(v904);
    let mut v907: u64 = prefix_read_sized::<4>(ctx, v906);
    let mut v908: u64 = v907 << 32 as u64;
    let mut v909: u64 = (v908 as i64 >> 32 as u64)
        as u64;
    let mut v910: u64 = p1
        .wrapping_add(2491096 as u64);
    let mut v911: u64 = v909.wrapping_add(v910);
    let mut v912: u8 = ((v911 < v909) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v913: u64 = (18446744073707060519 as u64)
        .wrapping_sub(p1);
    let mut v914: u64 = v913 ^ v909;
    let mut v915: u64 = v911 ^ v909;
    let mut v916: u64 = v915 & v914;
    let mut v917: u8 = ((v911 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v918: u8 = v911 as u8;
    let mut v919: u8 = (v918 as u64 >> 4 as u64)
        as u8;
    let mut v920: u8 = v919 ^ v918;
    let mut v921: u8 = (v920 as u64 >> 2 as u64)
        as u8;
    let mut v922: u8 = v921 ^ v920;
    let mut v923: u8 = (v922 as u64 >> 1 as u64)
        as u8;
    let mut v924: u8 = v923 ^ v922;
    *p0 = v904;
    *v0 = v904;
    *v1 = v856;
    *v2 = v902;
    *v3 = v911;
    *v4 = v844;
    *v5 = v6;
    *v7 = v8;
    *v9 = v865;
    *v10 = v874;
    *v12 = v816;
    *v13 = v868;
    *v14 = v878;
    *v15 = v891;
    *v16 = v858;
    *v17 = v893;
    let mut v941: u8 = v924 << 2 as u64;
    let mut v942: u8 = v941 & 4u8;
    let mut v943: u8 = v912;
    let mut v944: u8 = v942 | v943;
    let mut v945: u8 = v944 ^ 4u8;
    let mut v946: u64 = v945 as u64;
    let mut v947: u64 = (if v917 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v948: u64 = v911 >> 56 as u64;
    let mut v949: u64 = v948 & (128 as u64);
    let mut v950: u64 = v916 >> 52 as u64;
    let mut v951: u64 = v950 & (2048 as u64);
    let mut v952: u64 = v949 | v947;
    let mut v953: u64 = v952 | v951;
    let mut v954: u64 = v953 | v946;
    *v19 = v954;
    *v20 = 2245 as u64;
    let mut v957: u64 = v911.wrapping_sub(p1);
    return v957;
}
pub(crate) unsafe fn temari_spc_prefix_material_2610d6(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551040 as u64);
    let mut v33: u64 = v6 & (4294967295 as u64);
    prefix_write_sized::<4>(ctx, v32, v33);
    let mut v35: u32 = v9 as u32;
    let mut v36: u32 = v4 as u32;
    let mut v37: u32 = v36.wrapping_add(2285932839u32);
    let mut v38: u32 = v37.wrapping_add(v35);
    let mut v39: u32 = v38 << 1 as u64;
    let mut v40: u32 = v39 & 2198679888u32;
    let mut v41: u32 = v38.wrapping_add(1099339944u32);
    let mut v42: u32 = v41.wrapping_sub(v40);
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v25 << 32 as u64;
    let mut v45: u64 = v25
        .wrapping_add(4294967200 as u64);
    let mut v46: u64 = v45 & (4294967295 as u64);
    let mut v47: u64 = v11
        .wrapping_add(18446744073709551032 as u64);
    prefix_write_sized::<4>(ctx, v47, v46);
    let mut v49: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v2);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(2494678 as u64);
    let mut v55: u64 = v53.wrapping_add(v54);
    let mut v56: u8 = ((v55 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u64 = (18446744073707056937 as u64)
        .wrapping_sub(p1);
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u64 = v55 ^ v53;
    let mut v60: u64 = v59 & v58;
    let mut v61: u8 = ((v55 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = v55 as u8;
    let mut v63: u8 = (v62 as u64 >> 4 as u64) as u8;
    let mut v64: u8 = v63 ^ v62;
    let mut v65: u8 = (v64 as u64 >> 2 as u64) as u8;
    let mut v66: u8 = v65 ^ v64;
    let mut v67: u8 = (v66 as u64 >> 1 as u64) as u8;
    let mut v68: u8 = v67 ^ v66;
    let mut v69: u64 = v55.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v2;
    *v3 = v55;
    *v5 = v6;
    *v7 = v54;
    *v8 = v43;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v46;
    *v26 = v27;
    *v28 = v29;
    let mut v86: u8 = v68 << 2 as u64;
    let mut v87: u8 = v86 & 4u8;
    let mut v88: u8 = v56;
    let mut v89: u8 = v87 | v88;
    let mut v90: u8 = v89 ^ 4u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v61 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v55 >> 56 as u64;
    let mut v94: u64 = v93 & (128 as u64);
    let mut v95: u64 = v60 >> 52 as u64;
    let mut v96: u64 = v95 & (2048 as u64);
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v30 = v99;
    *v31 = 2245 as u64;
    return v69;
}
