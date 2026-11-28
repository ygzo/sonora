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
pub(crate) unsafe fn temari_spc_key_setup_2eacac(ctx: *mut super::prefix_context, 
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
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: u64 = v7
        .wrapping_add(18446744073709546432 as u64);
    let mut v17: u64 = prefix_read_sized::<8>(ctx, v16);
    let mut v18: u64 = v7
        .wrapping_add(18446744073709551064 as u64);
    let mut v19: u64 = prefix_read_sized::<4>(ctx, v18);
    let mut v20: u64 = v17.wrapping_sub(v19);
    let mut v21: u64 = v20 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v16, v21);
    let mut v23: u64 = v7
        .wrapping_add(18446744073709549352 as u64);
    let mut v24: u64 = prefix_read_sized::<8>(ctx, v23);
    let mut v25: u64 = v7
        .wrapping_add(18446744073709551104 as u64);
    let mut v26: u64 = prefix_read_sized::<4>(ctx, v25);
    let mut v27: u64 = v24.wrapping_sub(v26);
    let mut v28: u64 = v27 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v23, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709549456 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v7
        .wrapping_add(18446744073709551048 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v31.wrapping_sub(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v30, v35);
    let mut v37: u64 = v7
        .wrapping_add(18446744073709549368 as u64);
    let mut v38: u64 = prefix_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v7
        .wrapping_add(18446744073709551040 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u64 = v38.wrapping_sub(v40);
    let mut v42: u64 = v41 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v37, v42);
    let mut v44: u64 = v7
        .wrapping_add(18446744073709549520 as u64);
    let mut v45: u64 = prefix_read_sized::<8>(ctx, v44);
    let mut v46: u64 = v7
        .wrapping_add(18446744073709551176 as u64);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v45.wrapping_sub(v47);
    let mut v49: u64 = v48 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v44, v49);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709546336 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v7
        .wrapping_add(18446744073709551168 as u64);
    let mut v54: u64 = prefix_read_sized::<4>(ctx, v53);
    let mut v55: u64 = v52.wrapping_sub(v54);
    let mut v56: u64 = v55 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v51, v56);
    let mut v58: u64 = v7
        .wrapping_add(18446744073709550552 as u64);
    let mut v59: u64 = prefix_read_sized::<8>(ctx, v58);
    let mut v60: u64 = v7
        .wrapping_add(18446744073709550576 as u64);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v59.wrapping_sub(v61);
    let mut v63: u64 = v62 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v58, v63);
    let mut v65: u64 = v7
        .wrapping_add(18446744073709544248 as u64);
    let mut v66: u64 = prefix_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v7
        .wrapping_add(18446744073709551232 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v66.wrapping_sub(v68);
    let mut v70: u64 = v69 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v65, v70);
    let mut v72: u64 = v7
        .wrapping_add(18446744073709541344 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v7
        .wrapping_add(18446744073709551200 as u64);
    let mut v75: u64 = prefix_read_sized::<4>(ctx, v74);
    let mut v76: u64 = v73.wrapping_sub(v75);
    let mut v77: u64 = v76 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v72, v77);
    let mut v79: u64 = v7
        .wrapping_add(18446744073709541440 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u64 = v7
        .wrapping_add(18446744073709551224 as u64);
    let mut v82: u64 = prefix_read_sized::<4>(ctx, v81);
    let mut v83: u64 = v80.wrapping_sub(v82);
    let mut v84: u64 = v83 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v79, v84);
    let mut v86: u64 = v7
        .wrapping_add(18446744073709546344 as u64);
    let mut v87: u64 = prefix_read_sized::<8>(ctx, v86);
    let mut v88: u64 = v7
        .wrapping_add(18446744073709551192 as u64);
    let mut v89: u64 = prefix_read_sized::<4>(ctx, v88);
    let mut v90: u64 = v87.wrapping_sub(v89);
    let mut v91: u64 = v90 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v86, v91);
    let mut v93: u64 = v7
        .wrapping_add(18446744073709545456 as u64);
    let mut v94: u64 = prefix_read_sized::<8>(ctx, v93);
    let mut v95: u64 = v7
        .wrapping_add(18446744073709551072 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v94.wrapping_sub(v96);
    let mut v98: u64 = v97 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v93, v98);
    let mut v100: u64 = v7
        .wrapping_add(18446744073709544232 as u64);
    let mut v101: u64 = prefix_read_sized::<8>(ctx, v100);
    let mut v102: u64 = v7
        .wrapping_add(18446744073709551272 as u64);
    let mut v103: u64 = prefix_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v101.wrapping_sub(v103);
    let mut v105: u64 = v104 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v100, v105);
    let mut v107: u64 = v7
        .wrapping_add(18446744073709541296 as u64);
    let mut v108: u64 = prefix_read_sized::<8>(ctx, v107);
    let mut v109: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    let mut v110: u64 = prefix_read_sized::<4>(ctx, v109);
    let mut v111: u64 = v108.wrapping_sub(v110);
    let mut v112: u64 = v111 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v107, v112);
    let mut v114: u64 = v7
        .wrapping_add(18446744073709541272 as u64);
    let mut v115: u64 = prefix_read_sized::<8>(ctx, v114);
    let mut v116: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    let mut v117: u64 = prefix_read_sized::<4>(ctx, v116);
    let mut v118: u64 = v115.wrapping_sub(v117);
    let mut v119: u64 = v118 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v114, v119);
    let mut v121: u32 = v5 as u32;
    let mut v122: u32 = v121 ^ 50u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 4294967234u32;
    let mut v125: u32 = v122.wrapping_sub(v124);
    let mut v126: u32 = v125.wrapping_add(692883681u32);
    let mut v127: u32 = v126 ^ 692883680u32;
    let mut v128: u32 = v1 as u32;
    let mut v129: u32 = v128 ^ 50u32;
    let mut v130: u32 = v129 << 1 as u64;
    let mut v131: u32 = v130 & 118u32;
    let mut v132: u32 = v129.wrapping_sub(v131);
    let mut v133: u32 = v132 << 8 as u64;
    let mut v134: u32 = v133.wrapping_add(3553311488u32);
    let mut v135: u32 = v134 ^ 3553311488u32;
    let mut v136: u32 = v135 << 1 as u64;
    let mut v137: u32 = v136 & 103766528u32;
    let mut v138: u32 = v135.wrapping_add(51883517u32);
    let mut v139: u32 = v138.wrapping_sub(v137);
    let mut v140: u32 = v139 ^ 51883517u32;
    let mut v141: u32 = v3 as u32;
    let mut v142: u32 = v141 ^ 50u32;
    let mut v143: u32 = v142 << 1 as u64;
    let mut v144: u32 = v143 & 65506u32;
    let mut v145: u32 = v142.wrapping_sub(v144);
    let mut v146: u32 = v145 << 16 as u64;
    let mut v147: u32 = v146.wrapping_add(1609629696u32);
    let mut v148: u32 = v147 ^ 1609629696u32;
    let mut v149: u32 = v148 << 1 as u64;
    let mut v150: u32 = v149 & 1906180096u32;
    let mut v151: u32 = v148.wrapping_add(953155259u32);
    let mut v152: u32 = v151.wrapping_sub(v150);
    let mut v153: u32 = v152 ^ 953155259u32;
    let mut v154: u32 = v153 | v140;
    let mut v155: u32 = v154 << 1 as u64;
    let mut v156: u32 = v155 & 26898036u32;
    let mut v157: u32 = v154.wrapping_add(13449018u32);
    let mut v158: u32 = v157.wrapping_sub(v156);
    let mut v159: u32 = v158 ^ 13449018u32;
    let mut v160: u32 = v159 | v127;
    let mut v161: u64 = v160 as u64;
    let mut v162: u64 = v125 as u64;
    let mut v163: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v164: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v165: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v166: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v167: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v168: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v169: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v170: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v171: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v172: u64 = v162 << 32 as u64;
    let mut v173: u64 = v172 | v161;
    let mut v174: u64 = v173 >> 1 as u64;
    let mut v175: u32 = v174 as u32;
    let mut v176: u32 = (if 1 as u64
        & 31 as u64 == 0 as u64
    {
        v175 as u64
    } else {
        (v175 as u64)
            << (1 as u64 & 31 as u64)
            | v175 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        1 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v177: u32 = v176 << 8 as u64;
    let mut v178: u32 = v176 << 9 as u64;
    let mut v179: u32 = v178 & 2702623232u32;
    let mut v180: u32 = v177.wrapping_add(1351311622u32);
    let mut v181: u32 = v180.wrapping_sub(v179);
    let mut v182: u32 = v15 as u32;
    let mut v183: u32 = v182 ^ 50u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 172u32;
    let mut v186: u32 = v183.wrapping_add(1074031958u32);
    let mut v187: u32 = v186.wrapping_sub(v185);
    let mut v188: u32 = v181 ^ 1351311622u32;
    let mut v189: u32 = v187 ^ 1074031958u32;
    let mut v190: u32 = v188 | v189;
    let mut v191: u64 = v190 as u64;
    let mut v192: u64 = v7
        .wrapping_add(18446744073709549120 as u64);
    prefix_write_sized::<8>(ctx, v192, v191);
    let mut v194: u64 = v7
        .wrapping_add(18446744073709551440 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195
        .wrapping_add(1616 as u64);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = v198 & 255u32;
    let mut v200: u64 = v11
        .wrapping_add(3983 as u64);
    let mut v201: u64 = prefix_read_sized::<1>(ctx, v200);
    let mut v202: u32 = v201 as u32;
    let mut v203: u32 = v202 & 255u32;
    let mut v204: u64 = v7
        .wrapping_add(18446744073709551552 as u64);
    let mut v205: u64 = prefix_read_sized::<8>(ctx, v204);
    let mut v206: u64 = v205
        .wrapping_add(4825 as u64);
    let mut v207: u64 = prefix_read_sized::<1>(ctx, v206);
    let mut v208: u32 = v207 as u32;
    let mut v209: u32 = v208 & 255u32;
    let mut v210: u64 = v11
        .wrapping_add(5667 as u64);
    let mut v211: u64 = prefix_read_sized::<1>(ctx, v210);
    let mut v212: u32 = v211 as u32;
    let mut v213: u32 = v212 & 255u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 326u32;
    let mut v217: u32 = v214.wrapping_sub(v216);
    let mut v218: u32 = v217 << 16 as u64;
    let mut v219: u32 = v209 ^ 50u32;
    let mut v220: u32 = v219 << 1 as u64;
    let mut v221: u32 = v220 & 286u32;
    let mut v222: u32 = v219.wrapping_sub(v221);
    let mut v223: u32 = v222 << 8 as u64;
    let mut v224: u32 = v218.wrapping_add(4053991424u32);
    let mut v225: u32 = v224 ^ 4053991424u32;
    let mut v226: u32 = v225 << 1 as u64;
    let mut v227: u32 = v226 & 1407188992u32;
    let mut v228: u32 = v225.wrapping_add(703655175u32);
    let mut v229: u32 = v228.wrapping_sub(v227);
    let mut v230: u32 = v223.wrapping_add(84774656u32);
    let mut v231: u32 = v230 ^ 84774656u32;
    let mut v232: u32 = v231 << 1 as u64;
    let mut v233: u32 = v232 & 1677660160u32;
    let mut v234: u32 = v231.wrapping_add(838830328u32);
    let mut v235: u32 = v234.wrapping_sub(v233);
    let mut v236: u32 = v229 ^ 703655175u32;
    let mut v237: u32 = v235 ^ 838830328u32;
    let mut v238: u32 = v236 | v237;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v239 & 627501248u32;
    let mut v241: u32 = v238.wrapping_add(1387492448u32);
    let mut v242: u32 = v241.wrapping_sub(v240);
    let mut v243: u32 = v203 ^ 50u32;
    let mut v244: u32 = v243 << 1 as u64;
    let mut v245: u32 = v244 & 120u32;
    let mut v246: u32 = v243.wrapping_add(1162539324u32);
    let mut v247: u32 = v246.wrapping_sub(v245);
    let mut v248: u32 = v242 ^ 1387492448u32;
    let mut v249: u32 = v247 ^ 1162539324u32;
    let mut v250: u32 = v248 | v249;
    let mut v251: u32 = v250 << 1 as u64;
    let mut v252: u32 = v251 & 446310u32;
    let mut v253: u32 = v250.wrapping_sub(v252);
    let mut v254: u32 = v253 << 8 as u64;
    let mut v255: u32 = v254.wrapping_add(57127680u32);
    let mut v256: u32 = v255 ^ 57127680u32;
    let mut v257: u32 = v256 << 1 as u64;
    let mut v258: u32 = v257 & 2513413120u32;
    let mut v259: u32 = v256.wrapping_add(1256706662u32);
    let mut v260: u32 = v259.wrapping_sub(v258);
    let mut v261: u32 = v199 ^ 50u32;
    let mut v262: u32 = v261 << 1 as u64;
    let mut v263: u32 = v262 & 70u32;
    let mut v264: u32 = v261.wrapping_add(1253709859u32);
    let mut v265: u32 = v264.wrapping_sub(v263);
    let mut v266: u32 = v260 ^ 1256706662u32;
    let mut v267: u32 = v265 ^ 1253709859u32;
    let mut v268: u32 = v266 | v267;
    let mut v269: u64 = v268 as u64;
    let mut v270: u64 = v7
        .wrapping_add(18446744073709544256 as u64);
    prefix_write_sized::<8>(ctx, v270, v269);
    let mut v272: u64 = v7
        .wrapping_add(18446744073709551536 as u64);
    let mut v273: u64 = prefix_read_sized::<8>(ctx, v272);
    let mut v274: u64 = v273
        .wrapping_add(3740 as u64);
    let mut v275: u64 = prefix_read_sized::<1>(ctx, v274);
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 = v276 & 255u32;
    let mut v278: u64 = v7
        .wrapping_add(18446744073709551392 as u64);
    let mut v279: u64 = prefix_read_sized::<8>(ctx, v278);
    let mut v280: u64 = v279
        .wrapping_add(137 as u64);
    let mut v281: u64 = prefix_read_sized::<1>(ctx, v280);
    let mut v282: u32 = v281 as u32;
    let mut v283: u32 = v282 & 255u32;
    let mut v284: u64 = v7
        .wrapping_add(18446744073709551472 as u64);
    let mut v285: u64 = prefix_read_sized::<8>(ctx, v284);
    let mut v286: u64 = v285
        .wrapping_add(4878 as u64);
    let mut v287: u64 = prefix_read_sized::<1>(ctx, v286);
    let mut v288: u32 = v287 as u32;
    let mut v289: u32 = v288 & 255u32;
    let mut v290: u64 = v195
        .wrapping_add(3892 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u32 = v291 as u32;
    let mut v293: u32 = v292 & 255u32;
    let mut v294: u32 = v293 ^ 50u32;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 330u32;
    let mut v297: u32 = v294.wrapping_sub(v296);
    let mut v298: u32 = v297 << 16 as u64;
    let mut v299: u32 = v289 ^ 50u32;
    let mut v300: u32 = v299 << 1 as u64;
    let mut v301: u32 = v300 & 96u32;
    let mut v302: u32 = v299.wrapping_sub(v301);
    let mut v303: u32 = v302 << 8 as u64;
    let mut v304: u32 = v298.wrapping_add(3483697152u32);
    let mut v305: u32 = v304 ^ 3483697152u32;
    let mut v306: u32 = v305 << 1 as u64;
    let mut v307: u32 = v306 & 1152122880u32;
    let mut v308: u32 = v305.wrapping_add(576110380u32);
    let mut v309: u32 = v308.wrapping_sub(v307);
    let mut v310: u32 = v303.wrapping_add(101265408u32);
    let mut v311: u32 = v310 ^ 101265408u32;
    let mut v312: u32 = v310 & 16793600u32;
    let mut v313: u32 = v311 & 502258432u32;
    let mut v314: u32 = v313 ^ v312;
    let mut v315: u32 = v311.wrapping_add(217029587u32);
    let mut v316: u32 = v314 << 1 as u64;
    let mut v317: u32 = v315.wrapping_sub(v316);
    let mut v318: u32 = v309 ^ 576110380u32;
    let mut v319: u32 = v317 ^ 217029587u32;
    let mut v320: u32 = v319 | v318;
    let mut v321: u32 = v320 << 1 as u64;
    let mut v322: u32 = v321 & 2798595274u32;
    let mut v323: u32 = v320.wrapping_add(1399297637u32);
    let mut v324: u32 = v323.wrapping_sub(v322);
    let mut v325: u32 = v283 ^ 50u32;
    let mut v326: u32 = v325 << 1 as u64;
    let mut v327: u32 = v326 & 230u32;
    let mut v328: u32 = v325.wrapping_add(617433715u32);
    let mut v329: u32 = v328.wrapping_sub(v327);
    let mut v330: u32 = v324 ^ 1399297637u32;
    let mut v331: u32 = v329 ^ 617433715u32;
    let mut v332: u32 = v330 | v331;
    let mut v333: u32 = v332 << 1 as u64;
    let mut v334: u32 = v333 & 1644258u32;
    let mut v335: u32 = v332.wrapping_sub(v334);
    let mut v336: u32 = v335 << 8 as u64;
    let mut v337: u32 = v336.wrapping_add(2357948672u32);
    let mut v338: u32 = v337 ^ 2357948672u32;
    let mut v339: u32 = v338 << 1 as u64;
    let mut v340: u32 = v339 & 3070076928u32;
    let mut v341: u32 = v338.wrapping_add(1535038614u32);
    let mut v342: u32 = v341.wrapping_sub(v340);
    let mut v343: u32 = v277 ^ 50u32;
    let mut v344: u32 = v343 << 1 as u64;
    let mut v345: u32 = v344 & 288u32;
    let mut v346: u32 = v343.wrapping_add(1540092816u32);
    let mut v347: u32 = v346.wrapping_sub(v345);
    let mut v348: u32 = v342 ^ 1535038614u32;
    let mut v349: u32 = v347 ^ 1540092816u32;
    let mut v350: u32 = v348 | v349;
    let mut v351: u64 = v350 as u64;
    let mut v352: u64 = v7
        .wrapping_add(18446744073709550912 as u64);
    prefix_write_sized::<8>(ctx, v352, v351);
    let mut v354: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v355: u64 = prefix_read_sized::<8>(ctx, v354);
    let mut v356: u64 = v355
        .wrapping_add(5447 as u64);
    let mut v357: u64 = prefix_read_sized::<1>(ctx, v356);
    let mut v358: u32 = v357 as u32;
    let mut v359: u32 = v358 & 255u32;
    let mut v360: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v361: u64 = prefix_read_sized::<8>(ctx, v360);
    let mut v362: u64 = v361
        .wrapping_add(5902 as u64);
    let mut v363: u64 = prefix_read_sized::<1>(ctx, v362);
    let mut v364: u32 = v363 as u32;
    let mut v365: u32 = v364 & 255u32;
    let mut v366: u64 = v361
        .wrapping_add(152 as u64);
    let mut v367: u64 = prefix_read_sized::<1>(ctx, v366);
    let mut v368: u32 = v367 as u32;
    let mut v369: u32 = v368 & 255u32;
    let mut v370: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v371: u64 = prefix_read_sized::<8>(ctx, v370);
    let mut v372: u64 = v371
        .wrapping_add(357 as u64);
    let mut v373: u64 = prefix_read_sized::<1>(ctx, v372);
    let mut v374: u32 = v373 as u32;
    let mut v375: u32 = v374 & 255u32;
    let mut v376: u32 = v375 ^ 50u32;
    let mut v377: u32 = v376 << 1 as u64;
    let mut v378: u32 = v377 & 132u32;
    let mut v379: u32 = v376.wrapping_sub(v378);
    let mut v380: u32 = v379 << 16 as u64;
    let mut v381: u32 = v365 ^ 50u32;
    let mut v382: u32 = v381 << 1 as u64;
    let mut v383: u32 = v382 & 406u32;
    let mut v384: u32 = v381.wrapping_add(814397643u32);
    let mut v385: u32 = v384.wrapping_sub(v383);
    let mut v386: u32 = v369 ^ 50u32;
    let mut v387: u32 = v386 << 1 as u64;
    let mut v388: u32 = v387 & 378u32;
    let mut v389: u32 = v386.wrapping_sub(v388);
    let mut v390: u32 = v389 << 8 as u64;
    let mut v391: u32 = v380.wrapping_add(3527540736u32);
    let mut v392: u32 = v391 ^ 3527540736u32;
    let mut v393: u32 = v392 << 1 as u64;
    let mut v394: u32 = v393 & 745144320u32;
    let mut v395: u32 = v392.wrapping_add(372583675u32);
    let mut v396: u32 = v395.wrapping_sub(v394);
    let mut v397: u32 = v390.wrapping_add(2791423232u32);
    let mut v398: u32 = v397 ^ 2791423232u32;
    let mut v399: u32 = v398 << 1 as u64;
    let mut v400: u32 = v399 & 1227224064u32;
    let mut v401: u32 = v398.wrapping_add(613612280u32);
    let mut v402: u32 = v401.wrapping_sub(v400);
    let mut v403: u32 = v396 ^ 372583675u32;
    let mut v404: u32 = v402 ^ 613612280u32;
    let mut v405: u32 = v403 | v404;
    let mut v406: u32 = v405 << 1 as u64;
    let mut v407: u32 = v406 & 1845332194u32;
    let mut v408: u32 = v405.wrapping_add(1996407921u32);
    let mut v409: u32 = v408.wrapping_sub(v407);
    let mut v410: u32 = v359 ^ 50u32;
    let mut v411: u32 = v410 << 1 as u64;
    let mut v412: u32 = v411 & 422u32;
    let mut v413: u32 = v410.wrapping_add(250276307u32);
    let mut v414: u32 = v413.wrapping_sub(v412);
    let mut v415: u32 = v409 ^ 1996407921u32;
    let mut v416: u32 = v414 ^ 250276307u32;
    let mut v417: u32 = v415 | v416;
    let mut v418: u32 = v417 << 1 as u64;
    let mut v419: u32 = v418 & 4376924u32;
    let mut v420: u32 = v417.wrapping_sub(v419);
    let mut v421: u32 = v420 << 8 as u64;
    let mut v422: u32 = v421.wrapping_add(2707729920u32);
    let mut v423: u32 = v422 ^ 2707729920u32;
    let mut v424: u32 = v423 << 1 as u64;
    let mut v425: u32 = v424 & 813262336u32;
    let mut v426: u32 = v423.wrapping_add(406631254u32);
    let mut v427: u32 = v426.wrapping_sub(v425);
    let mut v428: u32 = v427 ^ 406631254u32;
    let mut v429: u32 = v385 ^ 814397643u32;
    let mut v430: u32 = v428 | v429;
    let mut v431: u64 = v430 as u64;
    let mut v432: u64 = v7
        .wrapping_add(18446744073709546424 as u64);
    prefix_write_sized::<8>(ctx, v432, v431);
    let mut v434: u64 = v195
        .wrapping_add(4514 as u64);
    let mut v435: u64 = prefix_read_sized::<1>(ctx, v434);
    let mut v436: u64 = v435 & (255 as u64);
    let mut v437: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v438: u64 = prefix_read_sized::<8>(ctx, v437);
    let mut v439: u64 = v438
        .wrapping_add(4787 as u64);
    let mut v440: u64 = prefix_read_sized::<1>(ctx, v439);
    let mut v441: u32 = v440 as u32;
    let mut v442: u32 = v441 & 255u32;
    let mut v443: u64 = v273
        .wrapping_add(4256 as u64);
    let mut v444: u64 = prefix_read_sized::<1>(ctx, v443);
    let mut v445: u32 = v444 as u32;
    let mut v446: u32 = v445 & 255u32;
    let mut v447: u32 = v446 ^ 50u32;
    let mut v448: u32 = v447 << 1 as u64;
    let mut v449: u32 = v448 & 434u32;
    let mut v450: u32 = v447.wrapping_sub(v449);
    let mut v451: u32 = v450 << 16 as u64;
    let mut v452: u64 = v285
        .wrapping_add(4112 as u64);
    let mut v453: u64 = prefix_read_sized::<1>(ctx, v452);
    let mut v454: u32 = v453 as u32;
    let mut v455: u32 = v454 & 255u32;
    let mut v456: u32 = v455 ^ 50u32;
    let mut v457: u32 = v456 << 1 as u64;
    let mut v458: u32 = v457 & 28u32;
    let mut v459: u32 = v456.wrapping_sub(v458);
    let mut v460: u32 = v459 << 8 as u64;
    let mut v461: u32 = v451.wrapping_add(3084451840u32);
    let mut v462: u32 = v461 ^ 3084451840u32;
    let mut v463: u32 = v462 << 1 as u64;
    let mut v464: u32 = v463 & 1263140864u32;
    let mut v465: u32 = v462.wrapping_add(631615743u32);
    let mut v466: u32 = v465.wrapping_sub(v464);
    let mut v467: u32 = v460.wrapping_add(3703115264u32);
    let mut v468: u32 = v467 ^ 3703115264u32;
    let mut v469: u32 = v468 << 1 as u64;
    let mut v470: u32 = v469 & 1616923136u32;
    let mut v471: u32 = v468.wrapping_add(1882203569u32);
    let mut v472: u32 = v471.wrapping_sub(v470);
    let mut v473: u32 = v466 ^ 631615743u32;
    let mut v474: u32 = v472 ^ 1882203569u32;
    let mut v475: u32 = v474 | v473;
    let mut v476: u32 = v475 << 1 as u64;
    let mut v477: u32 = v476 & 393970826u32;
    let mut v478: u32 = v475.wrapping_add(196985413u32);
    let mut v479: u32 = v478.wrapping_sub(v477);
    let mut v480: u32 = v442 ^ 50u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 = v481 & 94u32;
    let mut v483: u32 = v480.wrapping_add(188692271u32);
    let mut v484: u32 = v483.wrapping_sub(v482);
    let mut v485: u32 = v479 ^ 196985413u32;
    let mut v486: u32 = v484 ^ 188692271u32;
    let mut v487: u32 = v485 | v486;
    let mut v488: u32 = v487 << 1 as u64;
    let mut v489: u32 = v488 & 16029084u32;
    let mut v490: u32 = v487.wrapping_sub(v489);
    let mut v491: u32 = v490 << 8 as u64;
    let mut v492: u32 = v491.wrapping_add(2051722752u32);
    let mut v493: u32 = v492 ^ 2051722752u32;
    let mut v494: u32 = v493 << 1 as u64;
    let mut v495: u32 = v494 & 858206720u32;
    let mut v496: u32 = v493.wrapping_add(429103548u32);
    let mut v497: u32 = v496.wrapping_sub(v495);
    let mut v498: u64 = v436 ^ (50 as u64);
    let mut v499: u64 = v498 << 1 as u64;
    let mut v500: u64 = v499 & (62 as u64);
    let mut v501: u64 = v498.wrapping_sub(v500);
    let mut v502: u32 = v501 as u32;
    let mut v503: u32 = v502.wrapping_add(1974172191u32);
    let mut v504: u32 = v497 ^ 429103548u32;
    let mut v505: u32 = v503 ^ 1974172191u32;
    let mut v506: u32 = v504 | v505;
    let mut v507: u64 = v506 as u64;
    let mut v508: u64 = v285
        .wrapping_add(5705 as u64);
    let mut v509: u64 = prefix_read_sized::<1>(ctx, v508);
    let mut v510: u64 = v509 & (255 as u64);
    let mut v511: u64 = v7
        .wrapping_add(18446744073709551496 as u64);
    let mut v512: u64 = prefix_read_sized::<8>(ctx, v511);
    let mut v513: u64 = v512
        .wrapping_add(448 as u64);
    let mut v514: u64 = prefix_read_sized::<1>(ctx, v513);
    let mut v515: u32 = v514 as u32;
    let mut v516: u32 = v515 & 255u32;
    let mut v517: u32 = v516 ^ 50u32;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 = v518 & 348u32;
    let mut v520: u32 = v517.wrapping_sub(v519);
    let mut v521: u32 = v520 << 16 as u64;
    let mut v522: u64 = v510 ^ (50 as u64);
    let mut v523: u64 = v522 << 1 as u64;
    let mut v524: u64 = v523 & (336 as u64);
    let mut v525: u64 = v522.wrapping_sub(v524);
    let mut v526: u32 = v525 as u32;
    let mut v527: u32 = v526.wrapping_add(178653608u32);
    let mut v528: u32 = v521.wrapping_add(934150144u32);
    let mut v529: u32 = v528 ^ 934150144u32;
    let mut v530: u32 = v529 << 1 as u64;
    let mut v531: u32 = v530 & 1971585024u32;
    let mut v532: u32 = v529.wrapping_add(985834545u32);
    let mut v533: u32 = v532.wrapping_sub(v531);
    let mut v534: u32 = v527 << 8 as u64;
    let mut v535: u32 = v534 ^ 2785650688u32;
    let mut v536: u32 = v535 << 1 as u64;
    let mut v537: u32 = v536 & 1120120320u32;
    let mut v538: u32 = v535.wrapping_add(560060341u32);
    let mut v539: u32 = v538.wrapping_sub(v537);
    let mut v540: u64 = v361
        .wrapping_add(4309 as u64);
    let mut v541: u64 = prefix_read_sized::<1>(ctx, v540);
    let mut v542: u32 = v541 as u32;
    let mut v543: u32 = v542 & 255u32;
    let mut v544: u32 = v533 ^ 985834545u32;
    let mut v545: u32 = v539 ^ 560060341u32;
    let mut v546: u32 = v544 | v545;
    let mut v547: u32 = v546 << 1 as u64;
    let mut v548: u32 = v547 & 478640364u32;
    let mut v549: u32 = v546.wrapping_add(239320182u32);
    let mut v550: u32 = v549.wrapping_sub(v548);
    let mut v551: u32 = v543 ^ 50u32;
    let mut v552: u32 = v551 << 1 as u64;
    let mut v553: u32 = v552 & 34u32;
    let mut v554: u32 = v551.wrapping_add(894949649u32);
    let mut v555: u32 = v554.wrapping_sub(v553);
    let mut v556: u64 = v7
        .wrapping_add(18446744073709551520 as u64);
    let mut v557: u64 = prefix_read_sized::<8>(ctx, v556);
    let mut v558: u64 = v557
        .wrapping_add(4385 as u64);
    let mut v559: u64 = prefix_read_sized::<1>(ctx, v558);
    let mut v560: u32 = v559 as u32;
    let mut v561: u32 = v560 & 255u32;
    let mut v562: u32 = v550 ^ 239320182u32;
    let mut v563: u32 = v555 ^ 894949649u32;
    let mut v564: u32 = v562 | v563;
    let mut v565: u32 = v564 << 1 as u64;
    let mut v566: u32 = v565 & 12456462u32;
    let mut v567: u32 = v564.wrapping_sub(v566);
    let mut v568: u32 = v567 << 8 as u64;
    let mut v569: u32 = v568.wrapping_add(3741910784u32);
    let mut v570: u32 = v569 ^ 3741910784u32;
    let mut v571: u32 = v570 << 1 as u64;
    let mut v572: u32 = v571 & 1412322816u32;
    let mut v573: u32 = v570.wrapping_add(706161453u32);
    let mut v574: u32 = v573.wrapping_sub(v572);
    let mut v575: u32 = v561 ^ 50u32;
    let mut v576: u32 = v575 << 1 as u64;
    let mut v577: u32 = v576 & 464u32;
    let mut v578: u32 = v575.wrapping_add(1037146600u32);
    let mut v579: u32 = v578.wrapping_sub(v577);
    let mut v580: u64 = v205
        .wrapping_add(1768 as u64);
    let mut v581: u64 = prefix_read_sized::<1>(ctx, v580);
    let mut v582: u32 = v581 as u32;
    let mut v583: u32 = v582 & 255u32;
    let mut v584: u32 = v574 ^ 706161453u32;
    let mut v585: u32 = v579 ^ 1037146600u32;
    let mut v586: u32 = v584 | v585;
    let mut v587: u64 = v586 as u64;
    let mut v588: u64 = v7
        .wrapping_add(18446744073709550768 as u64);
    prefix_write_sized::<8>(ctx, v588, v587);
    let mut v590: u32 = v583 ^ 50u32;
    let mut v591: u32 = v590 << 1 as u64;
    let mut v592: u32 = v591 & 208u32;
    let mut v593: u32 = v590.wrapping_sub(v592);
    let mut v594: u64 = v7
        .wrapping_add(18446744073709551360 as u64);
    let mut v595: u64 = prefix_read_sized::<8>(ctx, v594);
    let mut v596: u64 = v595
        .wrapping_add(2845 as u64);
    let mut v597: u64 = prefix_read_sized::<1>(ctx, v596);
    let mut v598: u32 = v597 as u32;
    let mut v599: u32 = v598 & 255u32;
    let mut v600: u32 = v599 ^ 50u32;
    let mut v601: u32 = v600 << 1 as u64;
    let mut v602: u32 = v601 & 508u32;
    let mut v603: u32 = v600.wrapping_sub(v602);
    let mut v604: u32 = v593 << 16 as u64;
    let mut v605: u32 = v604.wrapping_add(2825388032u32);
    let mut v606: u32 = v605 ^ 2825388032u32;
    let mut v607: u32 = v606 << 1 as u64;
    let mut v608: u32 = v607 & 1555169280u32;
    let mut v609: u32 = v606.wrapping_add(1851389139u32);
    let mut v610: u32 = v609.wrapping_sub(v608);
    let mut v611: u32 = v603 << 8 as u64;
    let mut v612: u32 = v611.wrapping_add(1452998144u32);
    let mut v613: u32 = v612 ^ 1452998144u32;
    let mut v614: u32 = v613 << 1 as u64;
    let mut v615: u32 = v614 & 2111029248u32;
    let mut v616: u32 = v613.wrapping_add(2129256579u32);
    let mut v617: u32 = v616.wrapping_sub(v615);
    let mut v618: u32 = v610 ^ 1851389139u32;
    let mut v619: u32 = v617 ^ 2129256579u32;
    let mut v620: u32 = v619 | v618;
    let mut v621: u32 = v620 << 1 as u64;
    let mut v622: u32 = v621 & 100998926u32;
    let mut v623: u32 = v620.wrapping_add(1124241287u32);
    let mut v624: u32 = v623.wrapping_sub(v622);
    let mut v625: u64 = v205
        .wrapping_add(4347 as u64);
    let mut v626: u64 = prefix_read_sized::<1>(ctx, v625);
    let mut v627: u64 = v626 & (255 as u64);
    let mut v628: u32 = v624 ^ 1124241287u32;
    let mut v629: u32 = v527 ^ 178653608u32;
    let mut v630: u32 = v628 | v629;
    let mut v631: u32 = v630 << 1 as u64;
    let mut v632: u32 = v631 & 14254596u32;
    let mut v633: u32 = v630.wrapping_sub(v632);
    let mut v634: u32 = v633 << 8 as u64;
    let mut v635: u32 = v634.wrapping_add(3972071936u32);
    let mut v636: u32 = v635 ^ 3972071936u32;
    let mut v637: u32 = v636 << 1 as u64;
    let mut v638: u32 = v637 & 4084599808u32;
    let mut v639: u32 = v636.wrapping_add(2042299955u32);
    let mut v640: u32 = v639.wrapping_sub(v638);
    let mut v641: u64 = v627 ^ (50 as u64);
    let mut v642: u64 = v641 << 1 as u64;
    let mut v643: u64 = v642 & (312 as u64);
    let mut v644: u64 = v641.wrapping_sub(v643);
    let mut v645: u32 = v644 as u32;
    let mut v646: u32 = v645.wrapping_add(861871004u32);
    let mut v647: u32 = v640 ^ 2042299955u32;
    let mut v648: u32 = v646 ^ 861871004u32;
    let mut v649: u32 = v647 | v648;
    let mut v650: u64 = v649 as u64;
    let mut v651: u64 = v7
        .wrapping_add(18446744073709551408 as u64);
    let mut v652: u64 = prefix_read_sized::<8>(ctx, v651);
    let mut v653: u64 = v652
        .wrapping_add(3854 as u64);
    let mut v654: u64 = prefix_read_sized::<1>(ctx, v653);
    let mut v655: u64 = v654 & (255 as u64);
    let mut v656: u64 = v655 ^ (50 as u64);
    let mut v657: u64 = v655 << 1 as u64;
    let mut v658: u64 = v657 & (408 as u64);
    let mut v659: u64 = v656.wrapping_sub(v658);
    let mut v660: u32 = v659 as u32;
    let mut v661: u32 = v660.wrapping_add(1993383628u32);
    let mut v662: u32 = v661 << 16 as u64;
    let mut v663: u32 = v662 ^ 2664169472u32;
    let mut v664: u32 = v663 << 1 as u64;
    let mut v665: u32 = v664 & 1689124864u32;
    let mut v666: u32 = v663.wrapping_add(844590894u32);
    let mut v667: u32 = v666.wrapping_sub(v665);
    let mut v668: u32 = v469 & 847730176u32;
    let mut v669: u32 = v468.wrapping_add(423865255u32);
    let mut v670: u32 = v669.wrapping_sub(v668);
    let mut v671: u64 = v7
        .wrapping_add(18446744073709551280 as u64);
    let mut v672: u64 = prefix_read_sized::<8>(ctx, v671);
    let mut v673: u64 = v672
        .wrapping_add(1381 as u64);
    let mut v674: u64 = prefix_read_sized::<1>(ctx, v673);
    let mut v675: u32 = v674 as u32;
    let mut v676: u32 = v675 & 255u32;
    let mut v677: u32 = v667 ^ 844590894u32;
    let mut v678: u32 = v670 ^ 423865255u32;
    let mut v679: u32 = v677 | v678;
    let mut v680: u32 = v679 << 1 as u64;
    let mut v681: u32 = v680 & 734428542u32;
    let mut v682: u32 = v679.wrapping_add(1440956095u32);
    let mut v683: u32 = v682.wrapping_sub(v681);
    let mut v684: u32 = v676 ^ 50u32;
    let mut v685: u32 = v684 << 1 as u64;
    let mut v686: u32 = v685 & 484u32;
    let mut v687: u32 = v684.wrapping_add(527331570u32);
    let mut v688: u32 = v687.wrapping_sub(v686);
    let mut v689: u32 = v683 ^ 1440956095u32;
    let mut v690: u32 = v688 ^ 527331570u32;
    let mut v691: u32 = v689 | v690;
    let mut v692: u32 = v691 << 1 as u64;
    let mut v693: u32 = v692 & 8541564u32;
    let mut v694: u32 = v691.wrapping_sub(v693);
    let mut v695: u32 = v694 << 8 as u64;
    let mut v696: u32 = v695.wrapping_add(3240803840u32);
    let mut v697: u32 = v696 ^ 3240803840u32;
    let mut v698: u32 = v697 << 1 as u64;
    let mut v699: u32 = v698 & 369366528u32;
    let mut v700: u32 = v697.wrapping_add(184683301u32);
    let mut v701: u32 = v700.wrapping_sub(v699);
    let mut v702: u64 = v195
        .wrapping_add(5682 as u64);
    let mut v703: u64 = prefix_read_sized::<1>(ctx, v702);
    let mut v704: u32 = v703 as u32;
    let mut v705: u32 = v704 & 255u32;
    let mut v706: u32 = v705 ^ 50u32;
    let mut v707: u32 = v706 << 1 as u64;
    let mut v708: u32 = v707 & 370u32;
    let mut v709: u32 = v706.wrapping_sub(v708);
    let mut v710: u64 = v205
        .wrapping_add(1783 as u64);
    let mut v711: u64 = prefix_read_sized::<1>(ctx, v710);
    let mut v712: u32 = v711 as u32;
    let mut v713: u32 = v712 & 255u32;
    let mut v714: u32 = v713 ^ 50u32;
    let mut v715: u32 = v714 << 1 as u64;
    let mut v716: u32 = v715 & 260u32;
    let mut v717: u32 = v714.wrapping_sub(v716);
    let mut v718: u32 = v709 << 16 as u64;
    let mut v719: u32 = v718.wrapping_add(1337524224u32);
    let mut v720: u32 = v719 ^ 1337524224u32;
    let mut v721: u32 = v720 << 1 as u64;
    let mut v722: u32 = v721 & 421527552u32;
    let mut v723: u32 = v720.wrapping_add(1284508676u32);
    let mut v724: u32 = v723.wrapping_sub(v722);
    let mut v725: u32 = v717 << 8 as u64;
    let mut v726: u32 = v725.wrapping_add(295141888u32);
    let mut v727: u32 = v726 ^ 295141888u32;
    let mut v728: u32 = v727 << 1 as u64;
    let mut v729: u32 = v728 & 1755800576u32;
    let mut v730: u32 = v727.wrapping_add(877900528u32);
    let mut v731: u32 = v730.wrapping_sub(v729);
    let mut v732: u32 = v724 ^ 1284508676u32;
    let mut v733: u32 = v731 ^ 877900528u32;
    let mut v734: u32 = v733 | v732;
    let mut v735: u32 = v734 << 1 as u64;
    let mut v736: u32 = v735 & 2427880666u32;
    let mut v737: u32 = v734.wrapping_add(1213940333u32);
    let mut v738: u32 = v737.wrapping_sub(v736);
    let mut v739: u64 = prefix_read_sized::<8>(ctx, v354);
    let mut v740: u64 = v739
        .wrapping_add(5720 as u64);
    let mut v741: u64 = prefix_read_sized::<1>(ctx, v740);
    let mut v742: u32 = v741 as u32;
    let mut v743: u32 = v742 & 255u32;
    let mut v744: u32 = v743 ^ 50u32;
    let mut v745: u32 = v744 << 1 as u64;
    let mut v746: u32 = v745 & 378u32;
    let mut v747: u32 = v744.wrapping_add(1219733437u32);
    let mut v748: u32 = v747.wrapping_sub(v746);
    let mut v749: u32 = v738 ^ 1213940333u32;
    let mut v750: u32 = v748 ^ 1219733437u32;
    let mut v751: u32 = v749 | v750;
    let mut v752: u32 = v751 << 1 as u64;
    let mut v753: u32 = v752 & 10652504u32;
    let mut v754: u32 = v751.wrapping_sub(v753);
    let mut v755: u32 = v754 << 8 as u64;
    let mut v756: u32 = v755.wrapping_add(3511004160u32);
    let mut v757: u32 = v756 ^ 3511004160u32;
    let mut v758: u32 = v757 << 1 as u64;
    let mut v759: u32 = v758 & 3222481408u32;
    let mut v760: u32 = v757.wrapping_add(1611240884u32);
    let mut v761: u32 = v760.wrapping_sub(v759);
    let mut v762: u64 = v361
        .wrapping_add(5174 as u64);
    let mut v763: u64 = prefix_read_sized::<1>(ctx, v762);
    let mut v764: u64 = v763 & (255 as u64);
    let mut v765: u32 = v701 ^ 184683301u32;
    let mut v766: u32 = v661 ^ 1993383628u32;
    let mut v767: u32 = v765 | v766;
    let mut v768: u64 = v767 as u64;
    let mut v769: u64 = v7
        .wrapping_add(18446744073709549440 as u64);
    prefix_write_sized::<8>(ctx, v769, v768);
    let mut v771: u64 = v764 ^ (50 as u64);
    let mut v772: u64 = v764 << 1 as u64;
    let mut v773: u64 = v772 & (2 as u64);
    let mut v774: u64 = v771.wrapping_sub(v773);
    let mut v775: u32 = v774 as u32;
    let mut v776: u32 = v775.wrapping_add(1868595969u32);
    let mut v777: u32 = v761 ^ 1611240884u32;
    let mut v778: u32 = v776 ^ 1868595969u32;
    let mut v779: u32 = v777 | v778;
    let mut v780: u64 = v779 as u64;
    let mut v781: u64 = v285
        .wrapping_add(3323 as u64);
    let mut v782: u64 = prefix_read_sized::<1>(ctx, v781);
    let mut v783: u32 = v782 as u32;
    let mut v784: u32 = v783 & 255u32;
    let mut v785: u32 = v784 ^ 50u32;
    let mut v786: u32 = v785 << 1 as u64;
    let mut v787: u32 = v786 & 40u32;
    let mut v788: u32 = v785.wrapping_sub(v787);
    let mut v789: u64 = v7
        .wrapping_add(18446744073709551456 as u64);
    let mut v790: u64 = prefix_read_sized::<8>(ctx, v789);
    let mut v791: u64 = v790
        .wrapping_add(979 as u64);
    let mut v792: u64 = prefix_read_sized::<1>(ctx, v791);
    let mut v793: u32 = v792 as u32;
    let mut v794: u32 = v793 & 255u32;
    let mut v795: u32 = v794 ^ 50u32;
    let mut v796: u32 = v795 << 1 as u64;
    let mut v797: u32 = v796 & 228u32;
    let mut v798: u32 = v795.wrapping_sub(v797);
    let mut v799: u32 = v788 << 16 as u64;
    let mut v800: u32 = v799.wrapping_add(2954100736u32);
    let mut v801: u32 = v800 ^ 2954100736u32;
    let mut v802: u32 = v800 & 69271552u32;
    let mut v803: u32 = v801 & 2147155968u32;
    let mut v804: u32 = v803 ^ v802;
    let mut v805: u32 = v801.wrapping_add(1004178783u32);
    let mut v806: u32 = v804 << 1 as u64;
    let mut v807: u32 = v805.wrapping_sub(v806);
    let mut v808: u32 = v798 << 8 as u64;
    let mut v809: u32 = v808.wrapping_add(3955323392u32);
    let mut v810: u32 = v809 ^ 3955323392u32;
    let mut v811: u32 = v810 << 1 as u64;
    let mut v812: u32 = v811 & 1982526976u32;
    let mut v813: u32 = v810.wrapping_add(2065005483u32);
    let mut v814: u32 = v813.wrapping_sub(v812);
    let mut v815: u32 = v807 ^ 1004178783u32;
    let mut v816: u32 = v814 ^ 2065005483u32;
    let mut v817: u32 = v816 | v815;
    let mut v818: u32 = v817 << 1 as u64;
    let mut v819: u32 = v818 & 657648570u32;
    let mut v820: u32 = v817.wrapping_add(328824285u32);
    let mut v821: u32 = v820.wrapping_sub(v819);
    let mut v822: u64 = v7
        .wrapping_add(18446744073709551312 as u64);
    let mut v823: u64 = prefix_read_sized::<8>(ctx, v822);
    let mut v824: u64 = v823
        .wrapping_add(5940 as u64);
    let mut v825: u64 = prefix_read_sized::<1>(ctx, v824);
    let mut v826: u32 = v825 as u32;
    let mut v827: u32 = v826 & 255u32;
    let mut v828: u32 = v827 ^ 50u32;
    let mut v829: u32 = v828 << 1 as u64;
    let mut v830: u32 = v829 & 28u32;
    let mut v831: u32 = v828.wrapping_add(1384681742u32);
    let mut v832: u32 = v831.wrapping_sub(v830);
    let mut v833: u32 = v821 ^ 328824285u32;
    let mut v834: u32 = v832 ^ 1384681742u32;
    let mut v835: u32 = v833 | v834;
    let mut v836: u32 = v835 << 1 as u64;
    let mut v837: u32 = v836 & 12186150u32;
    let mut v838: u32 = v835.wrapping_sub(v837);
    let mut v839: u32 = v838 << 8 as u64;
    let mut v840: u32 = v839.wrapping_add(1559827200u32);
    let mut v841: u32 = v840 ^ 1559827200u32;
    let mut v842: u32 = v841 << 1 as u64;
    let mut v843: u32 = v842 & 72795648u32;
    let mut v844: u32 = v841.wrapping_add(36397961u32);
    let mut v845: u32 = v844.wrapping_sub(v843);
    let mut v846: u64 = prefix_read_sized::<8>(ctx, v556);
    let mut v847: u64 = v846
        .wrapping_add(5333 as u64);
    let mut v848: u64 = prefix_read_sized::<1>(ctx, v847);
    let mut v849: u64 = v848 & (255 as u64);
    let mut v850: u64 = v849 ^ (50 as u64);
    let mut v851: u64 = v850 << 1 as u64;
    let mut v852: u64 = v851 & (324 as u64);
    let mut v853: u64 = v850.wrapping_sub(v852);
    let mut v854: u32 = v853 as u32;
    let mut v855: u32 = v854.wrapping_add(1692379298u32);
    let mut v856: u32 = v845 ^ 36397961u32;
    let mut v857: u32 = v855 ^ 1692379298u32;
    let mut v858: u32 = v856 | v857;
    let mut v859: u64 = v858 as u64;
    let mut v860: u64 = v7
        .wrapping_add(18446744073709551424 as u64);
    let mut v861: u64 = prefix_read_sized::<8>(ctx, v860);
    let mut v862: u64 = v861
        .wrapping_add(372 as u64);
    let mut v863: u64 = prefix_read_sized::<1>(ctx, v862);
    let mut v864: u32 = v863 as u32;
    let mut v865: u32 = v864 & 255u32;
    let mut v866: u32 = v865 ^ 50u32;
    let mut v867: u32 = v866 << 1 as u64;
    let mut v868: u32 = v867 & 40u32;
    let mut v869: u32 = v866.wrapping_sub(v868);
    let mut v870: u32 = v869 << 16 as u64;
    let mut v871: u32 = v870.wrapping_add(336855040u32);
    let mut v872: u32 = v871 ^ 336855040u32;
    let mut v873: u32 = v871 & 134807552u32;
    let mut v874: u32 = v872 & 1794965504u32;
    let mut v875: u32 = v874 ^ v873;
    let mut v876: u32 = v872.wrapping_add(1660181089u32);
    let mut v877: u32 = v875 << 1 as u64;
    let mut v878: u32 = v876.wrapping_sub(v877);
    let mut v879: u32 = v503 << 8 as u64;
    let mut v880: u32 = v879 ^ 2876907264u32;
    let mut v881: u32 = v880 << 1 as u64;
    let mut v882: u32 = v881 & 121334784u32;
    let mut v883: u32 = v880.wrapping_add(1134409407u32);
    let mut v884: u32 = v883.wrapping_sub(v882);
    let mut v885: u32 = v878 ^ 1660181089u32;
    let mut v886: u32 = v884 ^ 1134409407u32;
    let mut v887: u32 = v885 | v886;
    let mut v888: u32 = v887 << 1 as u64;
    let mut v889: u32 = v888 & 536551868u32;
    let mut v890: u32 = v887.wrapping_add(1342017758u32);
    let mut v891: u32 = v890.wrapping_sub(v889);
    let mut v892: u64 = v195
        .wrapping_add(2170 as u64);
    let mut v893: u64 = prefix_read_sized::<1>(ctx, v892);
    let mut v894: u32 = v893 as u32;
    let mut v895: u32 = v894 & 255u32;
    let mut v896: u32 = v895 ^ 50u32;
    let mut v897: u32 = v896 << 1 as u64;
    let mut v898: u32 = v897 & 300u32;
    let mut v899: u32 = v896.wrapping_add(1201875606u32);
    let mut v900: u32 = v899.wrapping_sub(v898);
    let mut v901: u32 = v891 ^ 1342017758u32;
    let mut v902: u32 = v900 ^ 1201875606u32;
    let mut v903: u32 = v901 | v902;
    let mut v904: u32 = v903 << 1 as u64;
    let mut v905: u32 = v904 & 9913938u32;
    let mut v906: u32 = v903.wrapping_sub(v905);
    let mut v907: u32 = v906 << 8 as u64;
    let mut v908: u32 = v907.wrapping_add(1268984064u32);
    let mut v909: u32 = v908 ^ 1268984064u32;
    let mut v910: u32 = v909 << 1 as u64;
    let mut v911: u32 = v910 & 2978655744u32;
    let mut v912: u32 = v909.wrapping_add(1489327955u32);
    let mut v913: u32 = v912.wrapping_sub(v911);
    let mut v914: u64 = v361
        .wrapping_add(1745 as u64);
    let mut v915: u64 = prefix_read_sized::<1>(ctx, v914);
    let mut v916: u64 = v915 & (255 as u64);
    let mut v917: u64 = v916 ^ (50 as u64);
    let mut v918: u64 = v917 << 1 as u64;
    let mut v919: u64 = v918 & (262 as u64);
    let mut v920: u64 = v917.wrapping_sub(v919);
    let mut v921: u32 = v920 as u32;
    let mut v922: u32 = v921.wrapping_add(333949059u32);
    let mut v923: u32 = v913 ^ 1489327955u32;
    let mut v924: u32 = v922 ^ 333949059u32;
    let mut v925: u32 = v923 | v924;
    let mut v926: u64 = v925 as u64;
    let mut v927: u64 = v205
        .wrapping_add(8 as u64);
    let mut v928: u64 = prefix_read_sized::<1>(ctx, v927);
    let mut v929: u32 = v928 as u32;
    let mut v930: u32 = v929 & 255u32;
    let mut v931: u32 = v930 ^ 50u32;
    let mut v932: u32 = v931 << 1 as u64;
    let mut v933: u32 = v932 & 436u32;
    let mut v934: u32 = v931.wrapping_sub(v933);
    let mut v935: u64 = v285
        .wrapping_add(2936 as u64);
    let mut v936: u64 = prefix_read_sized::<1>(ctx, v935);
    let mut v937: u32 = v936 as u32;
    let mut v938: u32 = v937 & 255u32;
    let mut v939: u32 = v938 ^ 50u32;
    let mut v940: u32 = v939 << 1 as u64;
    let mut v941: u32 = v940 & 506u32;
    let mut v942: u32 = v939.wrapping_sub(v941);
    let mut v943: u32 = v934 << 16 as u64;
    let mut v944: u32 = v943.wrapping_add(2144993280u32);
    let mut v945: u32 = v944 ^ 2144993280u32;
    let mut v946: u32 = v945 << 1 as u64;
    let mut v947: u32 = v946 & 3848929280u32;
    let mut v948: u32 = v945.wrapping_add(1924484356u32);
    let mut v949: u32 = v948.wrapping_sub(v947);
    let mut v950: u32 = v942 << 8 as u64;
    let mut v951: u32 = v950.wrapping_add(2788621568u32);
    let mut v952: u32 = v951 ^ 2788621568u32;
    let mut v953: u32 = v952 << 1 as u64;
    let mut v954: u32 = v953 & 824185344u32;
    let mut v955: u32 = v952.wrapping_add(1485834542u32);
    let mut v956: u32 = v955.wrapping_sub(v954);
    let mut v957: u32 = v949 ^ 1924484356u32;
    let mut v958: u32 = v956 ^ 1485834542u32;
    let mut v959: u32 = v958 | v957;
    let mut v960: u32 = v959 << 1 as u64;
    let mut v961: u32 = v960 & 4170573868u32;
    let mut v962: u32 = v959.wrapping_add(2085286934u32);
    let mut v963: u32 = v962.wrapping_sub(v961);
    let mut v964: u64 = v7
        .wrapping_add(18446744073709551416 as u64);
    let mut v965: u64 = prefix_read_sized::<8>(ctx, v964);
    let mut v966: u64 = v965
        .wrapping_add(3065 as u64);
    let mut v967: u64 = prefix_read_sized::<1>(ctx, v966);
    let mut v968: u32 = v967 as u32;
    let mut v969: u32 = v968 & 255u32;
    let mut v970: u32 = v969 ^ 50u32;
    let mut v971: u32 = v970 << 1 as u64;
    let mut v972: u32 = v971 & 448u32;
    let mut v973: u32 = v970.wrapping_add(2130354400u32);
    let mut v974: u32 = v973.wrapping_sub(v972);
    let mut v975: u32 = v963 ^ 2085286934u32;
    let mut v976: u32 = v974 ^ 2130354400u32;
    let mut v977: u32 = v975 | v976;
    let mut v978: u32 = v977 << 1 as u64;
    let mut v979: u32 = v978 & 8076422u32;
    let mut v980: u32 = v977.wrapping_sub(v979);
    let mut v981: u32 = v980 << 8 as u64;
    let mut v982: u32 = v981.wrapping_add(3181265664u32);
    let mut v983: u32 = v982 ^ 3181265664u32;
    let mut v984: u32 = v983 << 1 as u64;
    let mut v985: u32 = v984 & 1044791296u32;
    let mut v986: u32 = v983.wrapping_add(522395747u32);
    let mut v987: u32 = v986.wrapping_sub(v985);
    let mut v988: u64 = prefix_read_sized::<8>(ctx, v511);
    let mut v989: u64 = v988
        .wrapping_add(228 as u64);
    let mut v990: u64 = prefix_read_sized::<1>(ctx, v989);
    let mut v991: u32 = v990 as u32;
    let mut v992: u32 = v991 & 255u32;
    let mut v993: u32 = v992 ^ 50u32;
    let mut v994: u32 = v993 << 1 as u64;
    let mut v995: u32 = v994 & 48u32;
    let mut v996: u32 = v987 ^ 522395747u32;
    let mut v997: u32 = v993.wrapping_add(620383512u32);
    let mut v998: u32 = v997.wrapping_sub(v995);
    let mut v999: u32 = v998 ^ 620383512u32;
    let mut v1000: u32 = v996 | v999;
    let mut v1001: u64 = v1000 as u64;
    let mut v1002: u64 = v13 << 32 as u64;
    let mut v1003: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v1004: u64 = (v1002 as i64 >> 30 as u64)
        as u64;
    let mut v1005: u64 = v1004.wrapping_add(v1003);
    let mut v1006: u64 = prefix_read_sized::<4>(ctx, v1005);
    let mut v1007: u64 = v1006 << 32 as u64;
    let mut v1008: u64 = (v1007 as i64 >> 32 as u64)
        as u64;
    let mut v1009: u64 = p1
        .wrapping_add(3058860 as u64);
    let mut v1010: u64 = v1009.wrapping_add(v1008);
    let mut v1011: u64 = v13
        .wrapping_add(1 as u64);
    let mut v1012: u64 = v1011 & (4294967295 as u64);
    let mut v1013: u64 = prefix_read_sized::<8>(ctx, v192);
    let mut v1014: u64 = v1013 << 1 as u64;
    let mut v1015: u64 = v1014 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v25, v1015);
    let mut v1017: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v1018: u64 = v1017 << 1 as u64;
    let mut v1019: u64 = v1018 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v32, v1019);
    let mut v1021: u64 = prefix_read_sized::<8>(ctx, v352);
    let mut v1022: u64 = v1021 << 1 as u64;
    let mut v1023: u64 = v1022 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v39, v1023);
    let mut v1025: u64 = prefix_read_sized::<8>(ctx, v432);
    let mut v1026: u64 = v1025 << 1 as u64;
    let mut v1027: u64 = v1026 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v46, v1027);
    let mut v1029: u32 = v506 << 1 as u64;
    let mut v1030: u64 = v1029 as u64;
    prefix_write_sized::<4>(ctx, v53, v1030);
    let mut v1032: u64 = prefix_read_sized::<8>(ctx, v588);
    let mut v1033: u64 = v1032 << 1 as u64;
    let mut v1034: u64 = v1033 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v60, v1034);
    let mut v1036: u32 = v649 << 1 as u64;
    let mut v1037: u64 = v1036 as u64;
    prefix_write_sized::<4>(ctx, v67, v1037);
    let mut v1039: u64 = prefix_read_sized::<8>(ctx, v769);
    let mut v1040: u64 = v1039 << 1 as u64;
    let mut v1041: u64 = v1040 & (4294967294 as u64);
    prefix_write_sized::<4>(ctx, v74, v1041);
    let mut v1043: u64 = v7
        .wrapping_add(18446744073709546360 as u64);
    prefix_write_sized::<8>(ctx, v1043, v780);
    let mut v1045: u32 = v779 << 1 as u64;
    let mut v1046: u64 = v1045 as u64;
    prefix_write_sized::<4>(ctx, v81, v1046);
    let mut v1048: u64 = v7
        .wrapping_add(18446744073709545480 as u64);
    prefix_write_sized::<8>(ctx, v1048, v859);
    let mut v1050: u32 = v858 << 1 as u64;
    let mut v1051: u64 = v1050 as u64;
    prefix_write_sized::<4>(ctx, v88, v1051);
    let mut v1053: u32 = v925 << 1 as u64;
    let mut v1054: u64 = v1053 as u64;
    prefix_write_sized::<4>(ctx, v95, v1054);
    let mut v1056: u64 = v7
        .wrapping_add(18446744073709547112 as u64);
    prefix_write_sized::<8>(ctx, v1056, v1001);
    let mut v1058: u32 = v1000 << 1 as u64;
    let mut v1059: u32 = v1058 ^ v1000;
    let mut v1060: u8 = ((v1058 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v1061: u8 = v1058 as u8;
    let mut v1062: u8 = (v1061 as u64 >> 4 as u64)
        as u8;
    let mut v1063: u8 = v1062 ^ v1061;
    let mut v1064: u8 = (v1063 as u64 >> 2 as u64)
        as u8;
    let mut v1065: u8 = v1064 ^ v1063;
    let mut v1066: u8 = (v1065 as u64 >> 1 as u64)
        as u8;
    let mut v1067: u8 = v1066 ^ v1065;
    let mut v1068: u64 = v1058 as u64;
    prefix_write_sized::<4>(ctx, v102, v1068);
    let mut v1070: u64 = p1
        .wrapping_add(3062592 as u64);
    *p0 = v1012;
    *v0 = v1046;
    *v2 = 875735393 as u64;
    *v171 = v1003;
    *v170 = v1010;
    *v4 = v1054;
    *v6 = v7;
    *v8 = v9;
    *v10 = v1070;
    *v12 = v1003;
    *v169 = v1017;
    *v168 = v1021;
    *v167 = v507;
    *v14 = v926;
    *v166 = v650;
    *v165 = v1025;
    let mut v1087: u32 = (v1000 as u64 >> 31 as u64)
        as u32;
    let mut v1088: u8 = v1067 << 2 as u64;
    let mut v1089: u8 = v1088 & 4u8;
    let mut v1090: u8 = v1089 ^ 4u8;
    let mut v1091: u32 = v1090 as u32;
    let mut v1092: u32 = v1087 | v1091;
    let mut v1093: u64 = v1092 as u64;
    let mut v1094: u64 = (if v1060 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v1095: u32 = (v1058 as u64 >> 24 as u64)
        as u32;
    let mut v1096: u32 = v1095 & 128u32;
    let mut v1097: u64 = v1096 as u64;
    let mut v1098: u32 = (v1059 as u64 >> 20 as u64)
        as u32;
    let mut v1099: u32 = v1098 & 2048u32;
    let mut v1100: u64 = v1099 as u64;
    let mut v1101: u64 = v1094 | v1097;
    let mut v1102: u64 = v1101 | v1100;
    let mut v1103: u64 = v1102 | v1093;
    *v164 = v1103;
    *v163 = 2245 as u64;
    let mut v1106: u64 = v1010.wrapping_sub(p1);
    return v1106;
}
pub(crate) unsafe fn temari_spc_key_setup_2ebb40(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(802918795u32);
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
    let mut v39: u32 = v24.wrapping_add(788084486u32);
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
    let mut v51: u8 = ((v50 == (875735648 as u64))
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
        5 as u64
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
pub(crate) unsafe fn temari_spc_key_setup_2ebbb9(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v0.wrapping_add(1 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709549120 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v34
        .wrapping_add(1696674701 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v36);
    let mut v38: u64 = v18
        .wrapping_add(1066349817 as u64);
    let mut v39: u64 = v38 & (4294967295 as u64);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709544256 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v20
        .wrapping_add(508112779 as u64);
    let mut v43: u64 = v42 & (4294967295 as u64);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709550912 as u64);
    prefix_write_sized::<8>(ctx, v44, v43);
    let mut v46: u64 = v28
        .wrapping_add(554638388 as u64);
    let mut v47: u64 = v46 & (4294967295 as u64);
    let mut v48: u64 = v10
        .wrapping_add(18446744073709546424 as u64);
    prefix_write_sized::<8>(ctx, v48, v47);
    let mut v50: u64 = v22
        .wrapping_add(59597737 as u64);
    let mut v51: u64 = v50 & (4294967295 as u64);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709541384 as u64);
    prefix_write_sized::<8>(ctx, v52, v51);
    let mut v54: u64 = v10
        .wrapping_add(18446744073709550768 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v55
        .wrapping_add(992542221 as u64);
    let mut v57: u64 = v56 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v57);
    let mut v59: u64 = v26
        .wrapping_add(1568913863 as u64);
    let mut v60: u64 = v59 & (4294967295 as u64);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709541336 as u64);
    prefix_write_sized::<8>(ctx, v61, v60);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709549440 as u64);
    let mut v64: u64 = prefix_read_sized::<8>(ctx, v63);
    let mut v65: u64 = v64
        .wrapping_add(1828637397 as u64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v63, v66);
    let mut v68: u64 = v10
        .wrapping_add(18446744073709546360 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v69
        .wrapping_add(1278748593 as u64);
    let mut v71: u64 = v70 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v71);
    let mut v73: u64 = v10
        .wrapping_add(18446744073709545480 as u64);
    let mut v74: u64 = prefix_read_sized::<8>(ctx, v73);
    let mut v75: u64 = v74
        .wrapping_add(1504330096 as u64);
    let mut v76: u64 = v75 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v73, v76);
    let mut v78: u64 = v24
        .wrapping_add(1804709275 as u64);
    let mut v79: u64 = v78 & (4294967295 as u64);
    let mut v80: u64 = v10
        .wrapping_add(18446744073709541368 as u64);
    prefix_write_sized::<8>(ctx, v80, v79);
    let mut v82: u64 = v10
        .wrapping_add(18446744073709547112 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v83
        .wrapping_add(1694774959 as u64);
    let mut v85: u64 = v84 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v85);
    let mut v87: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v88: u64 = prefix_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 & (3393349402 as u64);
    prefix_write_sized::<4>(ctx, v87, v89);
    let mut v91: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v92 & (2132699634 as u64);
    prefix_write_sized::<4>(ctx, v91, v93);
    let mut v95: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    let mut v96: u64 = prefix_read_sized::<4>(ctx, v95);
    let mut v97: u64 = v96 & (1016225558 as u64);
    prefix_write_sized::<4>(ctx, v95, v97);
    let mut v99: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    let mut v100: u64 = prefix_read_sized::<4>(ctx, v99);
    let mut v101: u64 = v100 & (1109276776 as u64);
    prefix_write_sized::<4>(ctx, v99, v101);
    let mut v103: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v104: u64 = prefix_read_sized::<4>(ctx, v103);
    let mut v105: u64 = v104 & (119195474 as u64);
    prefix_write_sized::<4>(ctx, v103, v105);
    let mut v107: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108 & (1985084442 as u64);
    prefix_write_sized::<4>(ctx, v107, v109);
    let mut v111: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v112: u64 = prefix_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v112 & (3137827726 as u64);
    prefix_write_sized::<4>(ctx, v111, v113);
    let mut v115: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v116: u64 = prefix_read_sized::<4>(ctx, v115);
    let mut v117: u64 = v116 & (3657274794 as u64);
    prefix_write_sized::<4>(ctx, v115, v117);
    let mut v119: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v120: u64 = prefix_read_sized::<4>(ctx, v119);
    let mut v121: u64 = v120 & (2557497186 as u64);
    prefix_write_sized::<4>(ctx, v119, v121);
    let mut v123: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v124: u64 = prefix_read_sized::<4>(ctx, v123);
    let mut v125: u64 = v124 & (3008660192 as u64);
    prefix_write_sized::<4>(ctx, v123, v125);
    let mut v127: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v128: u64 = prefix_read_sized::<4>(ctx, v127);
    let mut v129: u64 = v128 & (3609418550 as u64);
    prefix_write_sized::<4>(ctx, v127, v129);
    let mut v131: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v132: u64 = prefix_read_sized::<4>(ctx, v131);
    let mut v133: u64 = v132 & (3389549918 as u64);
    prefix_write_sized::<4>(ctx, v131, v133);
    let mut v135: u64 = v0 << 32 as u64;
    let mut v136: u64 = (v135 as i64 >> 30 as u64)
        as u64;
    let mut v137: u64 = v16.wrapping_add(v136);
    let mut v138: u64 = prefix_read_sized::<4>(ctx, v137);
    let mut v139: u64 = v138 << 32 as u64;
    let mut v140: u64 = (v139 as i64 >> 32 as u64)
        as u64;
    let mut v141: u64 = p1
        .wrapping_add(3062713 as u64);
    let mut v142: u64 = v140.wrapping_add(v141);
    let mut v143: u8 = ((v142 < v141) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v144: u64 = (18446744073706488902 as u64)
        .wrapping_sub(p1);
    let mut v145: u64 = v144 ^ v140;
    let mut v146: u64 = v142 ^ v141;
    let mut v147: u64 = v146 & v145;
    let mut v148: u8 = ((v142 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v149: u8 = v142 as u8;
    let mut v150: u8 = (v149 as u64 >> 4 as u64)
        as u8;
    let mut v151: u8 = v150 ^ v149;
    let mut v152: u8 = (v151 as u64 >> 2 as u64)
        as u8;
    let mut v153: u8 = v152 ^ v151;
    let mut v154: u8 = (v153 as u64 >> 1 as u64)
        as u8;
    let mut v155: u8 = v154 ^ v153;
    let mut v156: u64 = v142.wrapping_sub(p1);
    *p0 = v140;
    *v1 = v2;
    *v3 = v142;
    *v4 = v5;
    *v6 = v7;
    *v8 = v32;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v39;
    *v19 = 821348825 as u64;
    *v21 = v51;
    *v23 = v79;
    *v25 = v60;
    *v27 = v47;
    let mut v173: u8 = v155 << 2 as u64;
    let mut v174: u8 = v173 & 4u8;
    let mut v175: u8 = v143;
    let mut v176: u8 = v174 | v175;
    let mut v177: u8 = v176 ^ 4u8;
    let mut v178: u64 = v177 as u64;
    let mut v179: u64 = (if v148 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v180: u64 = v142 >> 56 as u64;
    let mut v181: u64 = v180 & (128 as u64);
    let mut v182: u64 = v147 >> 52 as u64;
    let mut v183: u64 = v182 & (2048 as u64);
    let mut v184: u64 = v181 | v179;
    let mut v185: u64 = v184 | v183;
    let mut v186: u64 = v185 | v178;
    *v29 = v186;
    *v30 = 2245 as u64;
    return v156;
}
pub(crate) unsafe fn temari_spc_key_setup_2ebd20(ctx: *mut super::prefix_context, 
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
    let mut v21: u32 = v14 as u32;
    let mut v22: u32 = v21 ^ 821348825u32;
    let mut v23: u64 = v22 as u64;
    let mut v24: u32 = v22.wrapping_mul(5621u32);
    let mut v25: u32 = v24 ^ 1609553438u32;
    let mut v26: u32 = v22.wrapping_mul(11242u32);
    let mut v27: u32 = v26 & 3219106876u32;
    let mut v28: u32 = v27.wrapping_add(2711607718u32);
    let mut v29: u32 = v28.wrapping_add(v25);
    let mut v30: u64 = v29 as u64;
    let mut v31: u64 = v30
        .wrapping_mul(2859588109 as u64);
    let mut v32: u64 = v31 >> 44 as u64;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = v33.wrapping_mul(4294961144u32);
    let mut v35: u64 = v7
        .wrapping_add(18446744073709551304 as u64);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u32 = v34.wrapping_add(v29);
    let mut v38: u64 = v37 as u64;
    let mut v39: u64 = v36.wrapping_add(v38);
    let mut v40: u64 = prefix_read_sized::<1>(ctx, v39);
    let mut v41: u32 = v40 as u32;
    let mut v42: u32 = v41 & 255u32;
    let mut v43: u32 = v42 ^ 3153460941u32;
    let mut v44: u32 = v42 << 1 as u64;
    let mut v45: u32 = v44 ^ 100u32;
    let mut v46: u32 = v45.wrapping_add(v43);
    let mut v47: u32 = v46.wrapping_mul(6419u32);
    let mut v48: u32 = v47.wrapping_add(146031768u32);
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v49
        .wrapping_mul(125400505 as u64);
    let mut v51: u64 = v7
        .wrapping_add(18446744073709551504 as u64);
    let mut v52: u64 = prefix_read_sized::<8>(ctx, v51);
    let mut v53: u64 = v52
        .wrapping_add(1472 as u64);
    let mut v54: u64 = prefix_read_sized::<1>(ctx, v53);
    let mut v55: u64 = v54 & (255 as u64);
    let mut v56: u64 = v7
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v56, v55);
    let mut v58: u64 = v50 >> 40 as u64;
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = v59.wrapping_mul(4294958528u32);
    let mut v61: u64 = v7
        .wrapping_add(18446744073709551528 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v62
        .wrapping_add(4491 as u64);
    let mut v64: u64 = prefix_read_sized::<1>(ctx, v63);
    let mut v65: u64 = v64 & (255 as u64);
    let mut v66: u64 = v7
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v66, v65);
    let mut v68: u32 = v60.wrapping_add(v48);
    let mut v69: u64 = v68 as u64;
    let mut v70: u64 = v7
        .wrapping_add(18446744073709551096 as u64);
    let mut v71: u64 = prefix_read_sized::<8>(ctx, v70);
    let mut v72: u64 = v69 << 2 as u64;
    let mut v73: u64 = v72.wrapping_add(v71);
    let mut v74: u64 = prefix_read_sized::<4>(ctx, v73);
    let mut v75: u32 = v74 as u32;
    let mut v76: u32 = (v75 as u64 >> 8 as u64)
        as u32;
    let mut v77: u32 = v76 & 255u32;
    let mut v78: u32 = v77 ^ 136u32;
    let mut v79: u32 = v78 << 1 as u64;
    let mut v80: u32 = v79 & 50u32;
    let mut v81: u32 = v78.wrapping_add(3780492313u32);
    let mut v82: u32 = v81.wrapping_sub(v80);
    let mut v83: u32 = v82 ^ 1699196492u32;
    let mut v84: u32 = v75 & 255u32;
    let mut v85: u32 = v83 << 1 as u64;
    let mut v86: u32 = v84 ^ 140u32;
    let mut v87: u32 = v86 << 1 as u64;
    let mut v88: u32 = v87 & 468u32;
    let mut v89: u32 = v85 & 2359512u32;
    let mut v90: u32 = v86.wrapping_add(339239658u32);
    let mut v91: u32 = v90.wrapping_sub(v88);
    let mut v92: u32 = v91 ^ 245671530u32;
    let mut v93: u32 = v92 << 1 as u64;
    let mut v94: u32 = v93 & 536904972u32;
    let mut v95: u32 = v83.wrapping_add(2322997356u32);
    let mut v96: u32 = v95.wrapping_sub(v89);
    let mut v97: u32 = v92.wrapping_add(268458630u32);
    let mut v98: u32 = v97.wrapping_sub(v94);
    let mut v99: u32 = v98 ^ 178036414u32;
    let mut v100: u64 = v74 >> 24 as u64;
    let mut v101: u32 = v99.wrapping_mul(5621u32);
    let mut v102: u32 = (v75 as u64 >> 16 as u64)
        as u32;
    let mut v103: u32 = v102 & 255u32;
    let mut v104: u32 = v103 ^ 161u32;
    let mut v105: u32 = v104 << 1 as u64;
    let mut v106: u32 = v99.wrapping_mul(11242u32);
    let mut v107: u32 = v105 & 6u32;
    let mut v108: u32 = v104.wrapping_add(489898755u32);
    let mut v109: u32 = v108.wrapping_sub(v107);
    let mut v110: u32 = v101 ^ 3422019052u32;
    let mut v111: u32 = v109 ^ 263688007u32;
    let mut v112: u32 = v111 << 1 as u64;
    let mut v113: u32 = v112 & 67152730u32;
    let mut v114: u32 = v106 & 401587160u32;
    let mut v115: u32 = v111.wrapping_add(237589933u32);
    let mut v116: u32 = v115.wrapping_sub(v113);
    let mut v117: u32 = v96 ^ 241447534u32;
    let mut v118: u32 = v114.wrapping_add(904970550u32);
    let mut v119: u32 = v118.wrapping_add(v110);
    let mut v120: u32 = v117.wrapping_mul(5621u32);
    let mut v121: u32 = v120 ^ 4290694622u32;
    let mut v122: u32 = v117.wrapping_mul(11242u32);
    let mut v123: u64 = v119 as u64;
    let mut v124: u64 = v123
        .wrapping_mul(2859588109 as u64);
    let mut v125: u32 = v122 & 2138938300u32;
    let mut v126: u32 = v121.wrapping_add(36301132u32);
    let mut v127: u32 = v126.wrapping_add(v125);
    let mut v128: u32 = v116 ^ 481139111u32;
    let mut v129: u64 = v124 >> 44 as u64;
    let mut v130: u32 = v128.wrapping_mul(5621u32);
    let mut v131: u32 = v130 ^ 1860664510u32;
    let mut v132: u32 = v128.wrapping_mul(11242u32);
    let mut v133: u32 = v129 as u32;
    let mut v134: u32 = v133.wrapping_mul(4294961144u32);
    let mut v135: u32 = v132 & 1573845372u32;
    let mut v136: u32 = v131.wrapping_add(2466331244u32);
    let mut v137: u32 = v136.wrapping_add(v135);
    let mut v138: u64 = v137 as u64;
    let mut v139: u64 = v138
        .wrapping_mul(2859588109 as u64);
    let mut v140: u32 = v134.wrapping_add(v119);
    let mut v141: u64 = v140 as u64;
    let mut v142: u64 = v139 >> 44 as u64;
    let mut v143: u64 = v100 & (255 as u64);
    let mut v144: u64 = v143 ^ (77 as u64);
    let mut v145: u64 = v144
        .wrapping_mul(5621 as u64);
    let mut v146: u32 = v142 as u32;
    let mut v147: u32 = v146.wrapping_mul(4294961144u32);
    let mut v148: u64 = v145 ^ (2877281779 as u64);
    let mut v149: u64 = v144
        .wrapping_mul(11242 as u64);
    let mut v150: u64 = v149 & (4172774 as u64);
    let mut v151: u32 = v147.wrapping_add(v137);
    let mut v152: u64 = v151 as u64;
    let mut v153: u64 = v150.wrapping_add(v148);
    let mut v154: u32 = v153 as u32;
    let mut v155: u32 = v154.wrapping_add(1449713975u32);
    let mut v156: u64 = v155 as u64;
    let mut v157: u64 = v156
        .wrapping_mul(2859588109 as u64);
    let mut v158: u64 = v157 >> 44 as u64;
    let mut v159: u64 = v7
        .wrapping_add(18446744073709551400 as u64);
    let mut v160: u64 = prefix_read_sized::<8>(ctx, v159);
    let mut v161: u64 = v160
        .wrapping_add(4787 as u64);
    let mut v162: u64 = prefix_read_sized::<1>(ctx, v161);
    let mut v163: u64 = v162 & (255 as u64);
    let mut v164: u32 = v158 as u32;
    let mut v165: u32 = v164.wrapping_mul(4294961144u32);
    let mut v166: u32 = v165.wrapping_add(v155);
    let mut v167: u64 = v166 as u64;
    let mut v168: u64 = v127 as u64;
    let mut v169: u64 = v168
        .wrapping_mul(2859588109 as u64);
    let mut v170: u64 = v169 >> 44 as u64;
    let mut v171: u32 = v170 as u32;
    let mut v172: u32 = v171.wrapping_mul(4294961144u32);
    let mut v173: u64 = v36.wrapping_add(v167);
    let mut v174: u64 = prefix_read_sized::<1>(ctx, v173);
    let mut v175: u32 = v172.wrapping_add(v127);
    let mut v176: u64 = v175 as u64;
    let mut v177: u64 = v36.wrapping_add(v152);
    let mut v178: u64 = prefix_read_sized::<1>(ctx, v177);
    let mut v179: u64 = v36.wrapping_add(v176);
    let mut v180: u64 = prefix_read_sized::<1>(ctx, v179);
    let mut v181: u64 = v36.wrapping_add(v141);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u64 = v7
        .wrapping_add(18446744073709551384 as u64);
    let mut v184: u64 = prefix_read_sized::<8>(ctx, v183);
    let mut v185: u64 = v184
        .wrapping_add(1328 as u64);
    let mut v186: u64 = prefix_read_sized::<1>(ctx, v185);
    let mut v187: u64 = v186 & (255 as u64);
    let mut v188: u32 = v21 << 1 as u64;
    let mut v189: u32 = v188 ^ 1642697650u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 8444u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v192.wrapping_add(4223u32);
    let mut v194: u64 = v7
        .wrapping_add(18446744073709551464 as u64);
    let mut v195: u64 = prefix_read_sized::<8>(ctx, v194);
    let mut v196: u64 = v195
        .wrapping_add(1965 as u64);
    let mut v197: u64 = prefix_read_sized::<1>(ctx, v196);
    let mut v198: u64 = v197 & (255 as u64);
    let mut v199: u32 = v193 & 11284u32;
    let mut v200: u32 = v199 ^ 4051647307u32;
    let mut v201: u32 = v192 << 1 as u64;
    let mut v202: u32 = v201.wrapping_add(8446u32);
    let mut v203: u32 = v21 ^ 821354451u32;
    let mut v204: u32 = v202 & 20520u32;
    let mut v205: u32 = v204 ^ 40u32;
    let mut v206: u32 = v203.wrapping_add(243319969u32);
    let mut v207: u32 = v206.wrapping_add(v200);
    let mut v208: u32 = v207.wrapping_add(v205);
    let mut v209: u32 = v208 ^ 1996468187u32;
    let mut v210: u32 = v208 << 1 as u64;
    let mut v211: u32 = v210 & 3992936374u32;
    let mut v212: u32 = v211.wrapping_add(v209);
    let mut v213: u32 = v212.wrapping_mul(6419u32);
    let mut v214: u32 = v22 << 1 as u64;
    let mut v215: u32 = v214.wrapping_add(2u32);
    let mut v216: u32 = v215 & 1642697650u32;
    let mut v217: u32 = v22.wrapping_sub(v216);
    let mut v218: u32 = v217.wrapping_add(821348826u32);
    let mut v219: u64 = v218 as u64;
    let mut v220: u32 = v213.wrapping_add(853118911u32);
    let mut v221: u64 = v220 as u64;
    let mut v222: u64 = v221
        .wrapping_mul(125400505 as u64);
    let mut v223: u64 = v222 >> 40 as u64;
    let mut v224: u32 = v223 as u32;
    let mut v225: u32 = v224.wrapping_mul(4294958528u32);
    let mut v226: u32 = v225.wrapping_add(v220);
    let mut v227: u64 = v226 as u64;
    let mut v228: u64 = v195
        .wrapping_add(1639 as u64);
    let mut v229: u64 = prefix_read_sized::<1>(ctx, v228);
    let mut v230: u64 = v7
        .wrapping_add(18446744073709551216 as u64);
    let mut v231: u64 = prefix_read_sized::<8>(ctx, v230);
    let mut v232: u64 = v231
        .wrapping_add(410 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u32 = v218 ^ 821348608u32;
    let mut v235: u8 = ((v234 > 254 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v236: u8 = ((v218 != 821348863 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v237: u8 = ((v236 & v235)
        as u64 & 1 as u64) as u8;
    let mut v238: u64 = (if v237 as i32 != 0 {
        6 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v239: u64 = v238.wrapping_add(v5);
    let mut v240: u64 = v239 & (4294967295 as u64);
    let mut v241: u64 = v233 & (255 as u64);
    let mut v242: u8 = ((v234 < 256 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v243: u64 = v229 & (255 as u64);
    let mut v244: u32 = v182 as u32;
    let mut v245: u32 = v244 & 255u32;
    let mut v246: u32 = v245 ^ 50u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 196u32;
    let mut v249: u32 = v246.wrapping_add(20491874u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v250 ^ 20491874u32;
    let mut v252: u32 = v180 as u32;
    let mut v253: u32 = v252 & 255u32;
    let mut v254: u32 = v253 ^ 50u32;
    let mut v255: u32 = v254 << 1 as u64;
    let mut v256: u32 = v255 & 372u32;
    let mut v257: u32 = v254.wrapping_add(208987066u32);
    let mut v258: u32 = v257.wrapping_sub(v256);
    let mut v259: u32 = v258 ^ 208987066u32;
    let mut v260: u32 = v178 as u32;
    let mut v261: u32 = v260 & 255u32;
    let mut v262: u32 = v261 ^ 50u32;
    let mut v263: u32 = v262 << 1 as u64;
    let mut v264: u32 = v263 & 448u32;
    let mut v265: u32 = v262.wrapping_sub(v264);
    let mut v266: u32 = v265 << 8 as u64;
    let mut v267: u32 = v266.wrapping_add(2410733568u32);
    let mut v268: u32 = v267 ^ 2410733568u32;
    let mut v269: u32 = v268 << 1 as u64;
    let mut v270: u32 = v269 & 1067743232u32;
    let mut v271: u32 = v268.wrapping_add(1607613559u32);
    let mut v272: u32 = v271.wrapping_sub(v270);
    let mut v273: u32 = v272 ^ 1607613559u32;
    let mut v274: u32 = v174 as u32;
    let mut v275: u32 = v274 & 255u32;
    let mut v276: u32 = v275 ^ 50u32;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 364u32;
    let mut v279: u32 = v276.wrapping_sub(v278);
    let mut v280: u32 = v279 << 16 as u64;
    let mut v281: u32 = v280.wrapping_add(3233153024u32);
    let mut v282: u32 = v281 ^ 3233153024u32;
    let mut v283: u32 = v282 << 1 as u64;
    let mut v284: u32 = v283 & 267649024u32;
    let mut v285: u32 = v282.wrapping_add(133857530u32);
    let mut v286: u32 = v285.wrapping_sub(v284);
    let mut v287: u32 = v286 ^ 133857530u32;
    let mut v288: u32 = v273 | v287;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 2386728310u32;
    let mut v291: u32 = v288.wrapping_add(1193364155u32);
    let mut v292: u32 = v291.wrapping_sub(v290);
    let mut v293: u32 = v292 ^ 1193364155u32;
    let mut v294: u32 = v293 | v259;
    let mut v295: u32 = v294 << 1 as u64;
    let mut v296: u32 = v295 & 8701796u32;
    let mut v297: u32 = v294.wrapping_sub(v296);
    let mut v298: u32 = v297 << 8 as u64;
    let mut v299: u32 = v298.wrapping_add(1113829888u32);
    let mut v300: u32 = v299 ^ 1113829888u32;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 681150464u32;
    let mut v303: u32 = v300.wrapping_add(340575359u32);
    let mut v304: u32 = v303.wrapping_sub(v302);
    let mut v305: u32 = v304 ^ 340575359u32;
    let mut v306: u32 = v305 | v251;
    let mut v307: u32 = v306 << 1 as u64;
    let mut v308: u32 = v307 & 2615131752u32;
    let mut v309: u32 = v306.wrapping_add(1307565876u32);
    let mut v310: u32 = v309.wrapping_sub(v308);
    let mut v311: u64 = v310 as u64;
    let mut v312: u32 = v5 as u32;
    let mut v313: u32 = v242 as u32;
    let mut v314: u32 = v313.wrapping_add(v312);
    let mut v315: u64 = v314 as u64;
    let mut v316: u64 = v7
        .wrapping_add(18446744073709551544 as u64);
    let mut v317: u64 = prefix_read_sized::<8>(ctx, v316);
    let mut v318: u64 = v317
        .wrapping_add(3118 as u64);
    let mut v319: u64 = prefix_read_sized::<1>(ctx, v318);
    let mut v320: u64 = v319 & (255 as u64);
    let mut v321: u64 = v227 << 2 as u64;
    let mut v322: u64 = v321.wrapping_add(v71);
    prefix_write_sized::<4>(ctx, v322, v311);
    let mut v324: u64 = v314 as i32 as u64;
    let mut v325: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v326: u64 = v324 << 2 as u64;
    let mut v327: u64 = v325.wrapping_add(v326);
    let mut v328: u64 = prefix_read_sized::<4>(ctx, v327);
    let mut v329: u64 = v328 << 32 as u64;
    let mut v330: u64 = (v329 as i64 >> 32 as u64)
        as u64;
    let mut v331: u64 = p1
        .wrapping_add(3063072 as u64);
    let mut v332: u64 = v330.wrapping_add(v331);
    let mut v333: u8 = ((v332 < v330) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v334: u64 = (18446744073706488543 as u64)
        .wrapping_sub(p1);
    let mut v335: u64 = v334 ^ v330;
    let mut v336: u64 = v332 ^ v330;
    let mut v337: u64 = v336 & v335;
    let mut v338: u8 = ((v332 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v339: u8 = v332 as u8;
    let mut v340: u8 = (v339 as u64 >> 4 as u64)
        as u8;
    let mut v341: u8 = v340 ^ v339;
    let mut v342: u8 = (v341 as u64 >> 2 as u64)
        as u8;
    let mut v343: u8 = v342 ^ v341;
    let mut v344: u8 = (v343 as u64 >> 1 as u64)
        as u8;
    let mut v345: u8 = v344 ^ v343;
    *p0 = v332;
    *v0 = v320;
    *v1 = v331;
    *v2 = v241;
    *v3 = v243;
    *v4 = v240;
    *v6 = v7;
    *v8 = v9;
    *v10 = v227;
    *v11 = v187;
    *v12 = v315;
    *v13 = v219;
    *v15 = v71;
    *v16 = v198;
    *v17 = v23;
    *v18 = v163;
    let mut v362: u8 = v345 << 2 as u64;
    let mut v363: u8 = v362 & 4u8;
    let mut v364: u8 = v333;
    let mut v365: u8 = v363 | v364;
    let mut v366: u8 = v365 ^ 4u8;
    let mut v367: u64 = v366 as u64;
    let mut v368: u64 = (if v338 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v369: u64 = v332 >> 56 as u64;
    let mut v370: u64 = v369 & (128 as u64);
    let mut v371: u64 = v337 >> 52 as u64;
    let mut v372: u64 = v371 & (2048 as u64);
    let mut v373: u64 = v370 | v368;
    let mut v374: u64 = v373 | v372;
    let mut v375: u64 = v374 | v367;
    *v19 = v375;
    *v20 = 2245 as u64;
    let mut v378: u64 = v332.wrapping_sub(p1);
    return v378;
}
pub(crate) unsafe fn temari_spc_key_setup_2ec188(ctx: *mut super::prefix_context, 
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
    let mut v23: u64 = *v22;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v10
        .wrapping_add(18446744073709549120 as u64);
    let mut v27: u64 = prefix_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v10
        .wrapping_add(18446744073709551104 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v27.wrapping_sub(v29);
    let mut v31: u64 = v30 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v26, v31);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709544256 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709551048 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v34.wrapping_sub(v36);
    let mut v38: u64 = v37 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v33, v38);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709550912 as u64);
    let mut v41: u64 = prefix_read_sized::<8>(ctx, v40);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709551040 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v41.wrapping_sub(v43);
    let mut v45: u64 = v44 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v40, v45);
    let mut v47: u64 = v10
        .wrapping_add(18446744073709546424 as u64);
    let mut v48: u64 = prefix_read_sized::<8>(ctx, v47);
    let mut v49: u64 = v10
        .wrapping_add(18446744073709551176 as u64);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v48.wrapping_sub(v50);
    let mut v52: u64 = v51 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v47, v52);
    let mut v54: u64 = v10
        .wrapping_add(18446744073709541384 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v10
        .wrapping_add(18446744073709551168 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v55.wrapping_sub(v57);
    let mut v59: u64 = v58 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v54, v59);
    let mut v61: u64 = v10
        .wrapping_add(18446744073709550768 as u64);
    let mut v62: u64 = prefix_read_sized::<8>(ctx, v61);
    let mut v63: u64 = v10
        .wrapping_add(18446744073709550576 as u64);
    let mut v64: u64 = prefix_read_sized::<4>(ctx, v63);
    let mut v65: u64 = v62.wrapping_sub(v64);
    let mut v66: u64 = v65 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v61, v66);
    let mut v68: u64 = v10
        .wrapping_add(18446744073709541336 as u64);
    let mut v69: u64 = prefix_read_sized::<8>(ctx, v68);
    let mut v70: u64 = v10
        .wrapping_add(18446744073709551232 as u64);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v69.wrapping_sub(v71);
    let mut v73: u64 = v72 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v68, v73);
    let mut v75: u64 = v10
        .wrapping_add(18446744073709549440 as u64);
    let mut v76: u64 = prefix_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v10
        .wrapping_add(18446744073709551200 as u64);
    let mut v78: u64 = prefix_read_sized::<4>(ctx, v77);
    let mut v79: u64 = v76.wrapping_sub(v78);
    let mut v80: u64 = v79 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v75, v80);
    let mut v82: u64 = v10
        .wrapping_add(18446744073709546360 as u64);
    let mut v83: u64 = prefix_read_sized::<8>(ctx, v82);
    let mut v84: u64 = v10
        .wrapping_add(18446744073709551224 as u64);
    let mut v85: u64 = prefix_read_sized::<4>(ctx, v84);
    let mut v86: u64 = v83.wrapping_sub(v85);
    let mut v87: u64 = v86 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v82, v87);
    let mut v89: u64 = v10
        .wrapping_add(18446744073709545480 as u64);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v10
        .wrapping_add(18446744073709551192 as u64);
    let mut v92: u64 = prefix_read_sized::<4>(ctx, v91);
    let mut v93: u64 = v90.wrapping_sub(v92);
    let mut v94: u64 = v93 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v89, v94);
    let mut v96: u64 = v8.wrapping_add(1 as u64);
    let mut v97: u64 = v96 & (4294967295 as u64);
    let mut v98: u64 = v10
        .wrapping_add(18446744073709541368 as u64);
    let mut v99: u64 = prefix_read_sized::<8>(ctx, v98);
    let mut v100: u64 = v10
        .wrapping_add(18446744073709551072 as u64);
    let mut v101: u64 = prefix_read_sized::<4>(ctx, v100);
    let mut v102: u64 = v99.wrapping_sub(v101);
    let mut v103: u64 = v102 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v98, v103);
    let mut v105: u64 = v10
        .wrapping_add(18446744073709547112 as u64);
    let mut v106: u64 = prefix_read_sized::<8>(ctx, v105);
    let mut v107: u64 = v10
        .wrapping_add(18446744073709551272 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v106.wrapping_sub(v108);
    let mut v110: u64 = v109 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v105, v110);
    let mut v112: u64 = v10
        .wrapping_add(18446744073709551248 as u64);
    let mut v113: u64 = prefix_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113 & (4294967295 as u64);
    let mut v115: u64 = v114 ^ (50 as u64);
    let mut v116: u64 = v115 << 1 as u64;
    let mut v117: u64 = v116 & (4294967188 as u64);
    let mut v118: u64 = v115.wrapping_sub(v117);
    let mut v119: u32 = v118 as u32;
    let mut v120: u32 = v119.wrapping_add(1197358026u32);
    let mut v121: u32 = v23 as u32;
    let mut v122: u32 = v121 ^ 50u32;
    let mut v123: u32 = v122 << 1 as u64;
    let mut v124: u32 = v123 & 65490u32;
    let mut v125: u32 = v122.wrapping_sub(v124);
    let mut v126: u32 = v125 << 16 as u64;
    let mut v127: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    let mut v128: u64 = prefix_read_sized::<8>(ctx, v127);
    let mut v129: u32 = v128 as u32;
    let mut v130: u32 = v129 ^ 50u32;
    let mut v131: u32 = v130 << 1 as u64;
    let mut v132: u32 = v131 & 244u32;
    let mut v133: u32 = v130.wrapping_sub(v132);
    let mut v134: u32 = v133 << 8 as u64;
    let mut v135: u32 = v126.wrapping_add(283705344u32);
    let mut v136: u32 = v135 ^ 283705344u32;
    let mut v137: u32 = v136 << 1 as u64;
    let mut v138: u32 = v137 & 2968387584u32;
    let mut v139: u32 = v136.wrapping_add(1484255027u32);
    let mut v140: u32 = v139.wrapping_sub(v138);
    let mut v141: u32 = v134.wrapping_add(574650880u32);
    let mut v142: u32 = v141 ^ 574650880u32;
    let mut v143: u64 = v142 as u64;
    let mut v144: u32 = v142 << 1 as u64;
    let mut v145: u32 = v144 & 3390383616u32;
    let mut v146: u32 = v142.wrapping_add(1695191926u32);
    let mut v147: u32 = v146.wrapping_sub(v145);
    let mut v148: u32 = v140 ^ 1484255027u32;
    let mut v149: u32 = v147 ^ 1695191926u32;
    let mut v150: u32 = v149 | v148;
    let mut v151: u32 = v150 << 1 as u64;
    let mut v152: u32 = v151 & 3738198376u32;
    let mut v153: u32 = v150.wrapping_add(1869099188u32);
    let mut v154: u32 = v153.wrapping_sub(v152);
    let mut v155: u32 = v15 as u32;
    let mut v156: u32 = v155 ^ 50u32;
    let mut v157: u32 = v156 << 1 as u64;
    let mut v158: u32 = v157 & 228u32;
    let mut v159: u32 = v156.wrapping_add(635578226u32);
    let mut v160: u32 = v159.wrapping_sub(v158);
    let mut v161: u32 = v154 ^ 1869099188u32;
    let mut v162: u32 = v160 ^ 635578226u32;
    let mut v163: u32 = v161 | v162;
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 = v164 & 2352038u32;
    let mut v166: u32 = v163.wrapping_sub(v165);
    let mut v167: u32 = v166 << 8 as u64;
    let mut v168: u32 = v167.wrapping_add(2448544512u32);
    let mut v169: u32 = v168 ^ 2448544512u32;
    let mut v170: u32 = v169 << 1 as u64;
    let mut v171: u32 = v170 & 4079586304u32;
    let mut v172: u32 = v169.wrapping_add(2039793213u32);
    let mut v173: u32 = v172.wrapping_sub(v171);
    let mut v174: u32 = v173 ^ 2039793213u32;
    let mut v175: u32 = v120 ^ 1197358026u32;
    let mut v176: u32 = v174 | v175;
    let mut v177: u64 = v176 as u64;
    let mut v178: u32 = v176 << 1 as u64;
    let mut v179: u64 = v178 as u64;
    let mut v180: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    prefix_write_sized::<4>(ctx, v180, v179);
    let mut v182: u32 = v6 as u32;
    let mut v183: u32 = v182 ^ 50u32;
    let mut v184: u32 = v183 << 1 as u64;
    let mut v185: u32 = v184 & 65468u32;
    let mut v186: u32 = v183.wrapping_sub(v185);
    let mut v187: u32 = v186 << 16 as u64;
    let mut v188: u32 = v4 as u32;
    let mut v189: u32 = v188 ^ 50u32;
    let mut v190: u32 = v189 << 1 as u64;
    let mut v191: u32 = v190 & 6u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v192 << 8 as u64;
    let mut v194: u32 = v187.wrapping_add(98435072u32);
    let mut v195: u32 = v194 ^ 98435072u32;
    let mut v196: u32 = v195 << 1 as u64;
    let mut v197: u32 = v196 & 313393152u32;
    let mut v198: u32 = v195.wrapping_add(156758093u32);
    let mut v199: u32 = v198.wrapping_sub(v197);
    let mut v200: u32 = v193.wrapping_add(1021444864u32);
    let mut v201: u32 = v200 ^ 1021444864u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 1049362944u32;
    let mut v204: u32 = v201.wrapping_add(524681490u32);
    let mut v205: u32 = v204.wrapping_sub(v203);
    let mut v206: u32 = v199 ^ 156758093u32;
    let mut v207: u32 = v205 ^ 524681490u32;
    let mut v208: u32 = v206 | v207;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 70574202u32;
    let mut v211: u32 = v208.wrapping_add(35287101u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v20 as u32;
    let mut v214: u32 = v213 ^ 50u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v215 & 4294967292u32;
    let mut v217: u32 = v214.wrapping_add(1168186622u32);
    let mut v218: u32 = v217.wrapping_sub(v216);
    let mut v219: u32 = v212 ^ 35287101u32;
    let mut v220: u32 = v218 ^ 1168186622u32;
    let mut v221: u32 = v219 | v220;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 = v222 & 6484550u32;
    let mut v224: u32 = v221.wrapping_sub(v223);
    let mut v225: u32 = v224 << 8 as u64;
    let mut v226: u32 = v225.wrapping_add(830022400u32);
    let mut v227: u32 = v226 ^ 830022400u32;
    let mut v228: u32 = v227 << 1 as u64;
    let mut v229: u32 = v228 & 4261899776u32;
    let mut v230: u32 = v227.wrapping_add(2130949911u32);
    let mut v231: u32 = v230.wrapping_sub(v229);
    let mut v232: u64 = v1 & (4294967295 as u64);
    let mut v233: u64 = v232 ^ (50 as u64);
    let mut v234: u64 = v233 << 1 as u64;
    let mut v235: u64 = v234 & (4294967264 as u64);
    let mut v236: u64 = v233.wrapping_sub(v235);
    let mut v237: u32 = v236 as u32;
    let mut v238: u32 = v237.wrapping_add(1350444016u32);
    let mut v239: u32 = v231 ^ 2130949911u32;
    let mut v240: u32 = v238 ^ 1350444016u32;
    let mut v241: u32 = v239 | v240;
    let mut v242: u64 = v241 as u64;
    let mut v243: u32 = v241 << 1 as u64;
    let mut v244: u64 = v243 as u64;
    let mut v245: u64 = v10
        .wrapping_add(18446744073709551496 as u64);
    let mut v246: u64 = prefix_read_sized::<8>(ctx, v245);
    let mut v247: u64 = v246
        .wrapping_add(5242 as u64);
    let mut v248: u64 = prefix_read_sized::<1>(ctx, v247);
    let mut v249: u32 = v248 as u32;
    let mut v250: u32 = v249 & 255u32;
    let mut v251: u64 = v10
        .wrapping_add(18446744073709551552 as u64);
    let mut v252: u64 = prefix_read_sized::<8>(ctx, v251);
    let mut v253: u64 = v252
        .wrapping_add(4074 as u64);
    let mut v254: u64 = prefix_read_sized::<1>(ctx, v253);
    let mut v255: u32 = v254 as u32;
    let mut v256: u32 = v255 & 255u32;
    let mut v257: u64 = v10
        .wrapping_add(18446744073709551512 as u64);
    let mut v258: u64 = prefix_read_sized::<8>(ctx, v257);
    let mut v259: u64 = v258
        .wrapping_add(5667 as u64);
    let mut v260: u64 = prefix_read_sized::<1>(ctx, v259);
    let mut v261: u8 = v260 as u8;
    let mut v262: u8 = (if 7 as u64
        & 7 as u64 == 0 as u64
    {
        v261 as u64
    } else {
        (v261 as u64)
            << (7 as u64 & 7 as u64)
            | v261 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        7 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v263: u8 = v262 ^ 25u8;
    let mut v264: u8 = (if 1 as u64
        & 7 as u64 == 0 as u64
    {
        v263 as u64
    } else {
        (v263 as u64)
            << (1 as u64 & 7 as u64)
            | v263 as u64
                >> (8 as u64)
                    .wrapping_sub(
                        1 as u64 & 7 as u64,
                    )
    }) as u8;
    let mut v265: u32 = v264 as u32;
    let mut v266: u32 = v265 << 1 as u64;
    let mut v267: u32 = v266 & 374u32;
    let mut v268: u32 = v265.wrapping_sub(v267);
    let mut v269: u32 = v268 << 16 as u64;
    let mut v270: u64 = v10
        .wrapping_add(18446744073709551408 as u64);
    let mut v271: u64 = prefix_read_sized::<8>(ctx, v270);
    let mut v272: u64 = v271
        .wrapping_add(888 as u64);
    let mut v273: u64 = prefix_read_sized::<1>(ctx, v272);
    let mut v274: u32 = v273 as u32;
    let mut v275: u32 = v274 & 255u32;
    let mut v276: u32 = v275 ^ 50u32;
    let mut v277: u32 = v276 << 1 as u64;
    let mut v278: u32 = v277 & 276u32;
    let mut v279: u32 = v276.wrapping_sub(v278);
    let mut v280: u32 = v279 << 8 as u64;
    let mut v281: u32 = v269.wrapping_add(3283812352u32);
    let mut v282: u32 = v281 ^ 3283812352u32;
    let mut v283: u32 = v282 << 1 as u64;
    let mut v284: u32 = v283 & 1054605312u32;
    let mut v285: u32 = v282.wrapping_add(1601061371u32);
    let mut v286: u32 = v285.wrapping_sub(v284);
    let mut v287: u32 = v280.wrapping_add(3539241472u32);
    let mut v288: u32 = v287 ^ 3539241472u32;
    let mut v289: u32 = v288 << 1 as u64;
    let mut v290: u32 = v289 & 1725856256u32;
    let mut v291: u32 = v288.wrapping_add(862928197u32);
    let mut v292: u32 = v291.wrapping_sub(v290);
    let mut v293: u32 = v286 ^ 1601061371u32;
    let mut v294: u32 = v292 ^ 862928197u32;
    let mut v295: u32 = v294 | v293;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 = v296 & 1710302846u32;
    let mut v298: u32 = v295.wrapping_add(855151423u32);
    let mut v299: u32 = v298.wrapping_sub(v297);
    let mut v300: u32 = v256 ^ 50u32;
    let mut v301: u32 = v300 << 1 as u64;
    let mut v302: u32 = v301 & 148u32;
    let mut v303: u32 = v300.wrapping_add(1175020106u32);
    let mut v304: u32 = v303.wrapping_sub(v302);
    let mut v305: u32 = v299 ^ 855151423u32;
    let mut v306: u32 = v304 ^ 1175020106u32;
    let mut v307: u32 = v305 | v306;
    let mut v308: u32 = v307 << 1 as u64;
    let mut v309: u32 = v308 & 9408438u32;
    let mut v310: u32 = v307.wrapping_sub(v309);
    let mut v311: u32 = v310 << 8 as u64;
    let mut v312: u32 = v311.wrapping_add(1204280064u32);
    let mut v313: u32 = v312 ^ 1204280064u32;
    let mut v314: u32 = v313 << 1 as u64;
    let mut v315: u32 = v314 & 731978752u32;
    let mut v316: u32 = v313.wrapping_add(365989561u32);
    let mut v317: u32 = v316.wrapping_sub(v315);
    let mut v318: u32 = v250 ^ 50u32;
    let mut v319: u32 = v318 << 1 as u64;
    let mut v320: u32 = v319 & 226u32;
    let mut v321: u32 = v318.wrapping_add(845028977u32);
    let mut v322: u32 = v321.wrapping_sub(v320);
    let mut v323: u32 = v317 ^ 365989561u32;
    let mut v324: u32 = v322 ^ 845028977u32;
    let mut v325: u32 = v323 | v324;
    let mut v326: u64 = v325 as u64;
    let mut v327: u32 = v325 << 1 as u64;
    let mut v328: u64 = v327 as u64;
    let mut v329: u64 = v10
        .wrapping_add(18446744073709551440 as u64);
    let mut v330: u64 = prefix_read_sized::<8>(ctx, v329);
    let mut v331: u64 = v330
        .wrapping_add(3581 as u64);
    let mut v332: u64 = prefix_read_sized::<1>(ctx, v331);
    let mut v333: u32 = v332 as u32;
    let mut v334: u32 = v333 & 255u32;
    let mut v335: u64 = v10
        .wrapping_add(18446744073709551528 as u64);
    let mut v336: u64 = prefix_read_sized::<8>(ctx, v335);
    let mut v337: u64 = v336
        .wrapping_add(266 as u64);
    let mut v338: u64 = prefix_read_sized::<1>(ctx, v337);
    let mut v339: u32 = v338 as u32;
    let mut v340: u32 = v339 & 255u32;
    let mut v341: u32 = v334 ^ 50u32;
    let mut v342: u32 = v341 << 1 as u64;
    let mut v343: u32 = v342 & 76u32;
    let mut v344: u32 = v341.wrapping_sub(v343);
    let mut v345: u32 = v344 << 16 as u64;
    let mut v346: u32 = v340 ^ 50u32;
    let mut v347: u32 = v346 << 1 as u64;
    let mut v348: u32 = v347 & 296u32;
    let mut v349: u32 = v346.wrapping_sub(v348);
    let mut v350: u32 = v349 << 8 as u64;
    let mut v351: u32 = v345.wrapping_add(4146462720u32);
    let mut v352: u32 = v351 ^ 4146462720u32;
    let mut v353: u32 = v352 << 1 as u64;
    let mut v354: u32 = v353 & 359268352u32;
    let mut v355: u32 = v352.wrapping_add(179688614u32);
    let mut v356: u32 = v355.wrapping_sub(v354);
    let mut v357: u32 = v350.wrapping_add(2340983808u32);
    let mut v358: u32 = v357 ^ 2340983808u32;
    let mut v359: u32 = v357 & 272640u32;
    let mut v360: u32 = v358 & 2147482368u32;
    let mut v361: u32 = v360 ^ v359;
    let mut v362: u64 = v10
        .wrapping_add(18446744073709551400 as u64);
    let mut v363: u64 = prefix_read_sized::<8>(ctx, v362);
    let mut v364: u64 = v363
        .wrapping_add(4787 as u64);
    let mut v365: u64 = prefix_read_sized::<1>(ctx, v364);
    let mut v366: u32 = v365 as u32;
    let mut v367: u32 = v366 & 255u32;
    let mut v368: u32 = v358.wrapping_add(1340854865u32);
    let mut v369: u32 = v361 << 1 as u64;
    let mut v370: u32 = v368.wrapping_sub(v369);
    let mut v371: u64 = v330
        .wrapping_add(1616 as u64);
    let mut v372: u64 = prefix_read_sized::<1>(ctx, v371);
    let mut v373: u32 = v372 as u32;
    let mut v374: u32 = v373 & 255u32;
    let mut v375: u32 = v356 ^ 179688614u32;
    let mut v376: u32 = v370 ^ 1340854865u32;
    let mut v377: u32 = v376 | v375;
    let mut v378: u32 = v377 << 1 as u64;
    let mut v379: u32 = v378 & 2202400360u32;
    let mut v380: u32 = v377.wrapping_add(1101200180u32);
    let mut v381: u32 = v380.wrapping_sub(v379);
    let mut v382: u32 = v374 ^ 50u32;
    let mut v383: u64 = v382 as u64;
    let mut v384: u32 = v382 << 1 as u64;
    let mut v385: u32 = v384 & 104u32;
    let mut v386: u32 = v382.wrapping_add(1630938164u32);
    let mut v387: u32 = v386.wrapping_sub(v385);
    let mut v388: u32 = v381 ^ 1101200180u32;
    let mut v389: u32 = v387 ^ 1630938164u32;
    let mut v390: u32 = v388 | v389;
    let mut v391: u32 = v390 << 1 as u64;
    let mut v392: u32 = v391 & 2615528u32;
    let mut v393: u32 = v390.wrapping_sub(v392);
    let mut v394: u32 = v393 << 8 as u64;
    let mut v395: u32 = v394.wrapping_add(2482271232u32);
    let mut v396: u32 = v395 ^ 2482271232u32;
    let mut v397: u32 = v396 << 1 as u64;
    let mut v398: u32 = v397 & 137447424u32;
    let mut v399: u32 = v396.wrapping_add(68723939u32);
    let mut v400: u32 = v399.wrapping_sub(v398);
    let mut v401: u32 = v367 ^ 50u32;
    let mut v402: u32 = v401 << 1 as u64;
    let mut v403: u32 = v402 & 142u32;
    let mut v404: u32 = v401.wrapping_add(1591874375u32);
    let mut v405: u32 = v404.wrapping_sub(v403);
    let mut v406: u32 = v400 ^ 68723939u32;
    let mut v407: u32 = v405 ^ 1591874375u32;
    let mut v408: u32 = v406 | v407;
    let mut v409: u64 = v408 as u64;
    let mut v410: u32 = v408 << 1 as u64;
    let mut v411: u64 = v410 as u64;
    let mut v412: u64 = v10
        .wrapping_add(18446744073709551208 as u64);
    prefix_write_sized::<4>(ctx, v412, v411);
    let mut v414: u64 = v8 << 32 as u64;
    let mut v415: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v416: u64 = (v414 as i64 >> 30 as u64)
        as u64;
    let mut v417: u64 = v416.wrapping_add(v415);
    let mut v418: u64 = prefix_read_sized::<4>(ctx, v417);
    let mut v419: u64 = v418 << 32 as u64;
    let mut v420: u64 = (v419 as i64 >> 32 as u64)
        as u64;
    let mut v421: u64 = p1
        .wrapping_add(3064200 as u64);
    let mut v422: u64 = v420.wrapping_add(v421);
    let mut v423: u8 = ((v422 < v421) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v424: u64 = (18446744073706487415 as u64)
        .wrapping_sub(p1);
    let mut v425: u64 = v424 ^ v420;
    let mut v426: u64 = v422 ^ v421;
    let mut v427: u64 = v426 & v425;
    let mut v428: u8 = ((v422 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v429: u8 = v422 as u8;
    let mut v430: u8 = (v429 as u64 >> 4 as u64)
        as u8;
    let mut v431: u8 = v430 ^ v429;
    let mut v432: u8 = (v431 as u64 >> 2 as u64)
        as u8;
    let mut v433: u8 = v432 ^ v431;
    let mut v434: u8 = (v433 as u64 >> 1 as u64)
        as u8;
    let mut v435: u8 = v434 ^ v433;
    let mut v436: u64 = p1
        .wrapping_add(3065616 as u64);
    let mut v437: u64 = v422.wrapping_sub(p1);
    *p0 = 354850781 as u64;
    *v0 = v330;
    *v2 = v436;
    *v3 = v422;
    *v5 = v383;
    *v7 = v143;
    *v9 = v10;
    *v11 = v12;
    *v13 = v415;
    *v14 = v326;
    *v16 = v409;
    *v17 = v177;
    *v18 = v97;
    *v19 = v328;
    *v21 = v242;
    *v22 = v244;
    let mut v454: u8 = v435 << 2 as u64;
    let mut v455: u8 = v454 & 4u8;
    let mut v456: u8 = v423;
    let mut v457: u8 = v455 | v456;
    let mut v458: u8 = v457 ^ 4u8;
    let mut v459: u64 = v458 as u64;
    let mut v460: u64 = (if v428 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v461: u64 = v422 >> 56 as u64;
    let mut v462: u64 = v461 & (128 as u64);
    let mut v463: u64 = v427 >> 52 as u64;
    let mut v464: u64 = v463 & (2048 as u64);
    let mut v465: u64 = v462 | v460;
    let mut v466: u64 = v465 | v464;
    let mut v467: u64 = v466 | v459;
    *v24 = v467;
    *v25 = 2245 as u64;
    return v437;
}
pub(crate) unsafe fn temari_spc_key_setup_2ec710(ctx: *mut super::prefix_context, 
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
    let mut v25: u32 = v24.wrapping_add(2871737886u32);
    let mut v26: u64 = v25 as u64;
    let mut v27: u64 = v26
        .wrapping_mul(125400505 as u64);
    let mut v28: u64 = v27 >> 40 as u64;
    let mut v29: u32 = v28 as u32;
    let mut v30: u32 = v29.wrapping_mul(4294958528u32);
    let mut v31: u32 = v25.wrapping_add(v30);
    let mut v32: u64 = v31 as u64;
    let mut v33: u32 = v24.wrapping_add(2876686935u32);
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
    let mut v51: u8 = ((v50 == (354851036 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u64 = v0.wrapping_add(1 as u64);
    let mut v53: u64 = v52 & (4294967295 as u64);
    let mut v54: u32 = v16 as u32;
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
        2 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v62: u64 = v16.wrapping_add(v61);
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
    *v57 = v32;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v63;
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
pub(crate) unsafe fn temari_spc_key_setup_2ec78c(ctx: *mut super::prefix_context, 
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
    let mut v31: u64 = v20
        .wrapping_add(580211389 as u64);
    let mut v32: u64 = v31 & (4294967295 as u64);
    let mut v33: u64 = v10
        .wrapping_add(18446744073709541480 as u64);
    prefix_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v26
        .wrapping_add(2004526656 as u64);
    let mut v36: u64 = v35 & (4294967295 as u64);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709541488 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v16
        .wrapping_add(271153742 as u64);
    let mut v40: u64 = v39 & (4294967295 as u64);
    let mut v41: u64 = v10
        .wrapping_add(18446744073709541392 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v18
        .wrapping_add(323697855 as u64);
    let mut v44: u64 = v43 & (4294967295 as u64);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709541400 as u64);
    prefix_write_sized::<8>(ctx, v45, v44);
    let mut v47: u64 = v10
        .wrapping_add(18446744073709551184 as u64);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 & (1160422778 as u64);
    prefix_write_sized::<4>(ctx, v47, v49);
    let mut v51: u64 = v28 & (4009053312 as u64);
    let mut v52: u64 = v10
        .wrapping_add(18446744073709551088 as u64);
    prefix_write_sized::<4>(ctx, v52, v51);
    let mut v54: u64 = v24 & (542307484 as u64);
    let mut v55: u64 = v10
        .wrapping_add(18446744073709551056 as u64);
    prefix_write_sized::<4>(ctx, v55, v54);
    let mut v57: u64 = v10
        .wrapping_add(18446744073709551208 as u64);
    let mut v58: u64 = prefix_read_sized::<4>(ctx, v57);
    let mut v59: u64 = v58 & (647395710 as u64);
    prefix_write_sized::<4>(ctx, v57, v59);
    let mut v61: u64 = v22 << 32 as u64;
    let mut v62: u64 = v22
        .wrapping_add(4294967289 as u64);
    let mut v63: u64 = v62 & (4294967295 as u64);
    let mut v64: u64 = v10
        .wrapping_add(18446744073709551352 as u64);
    prefix_write_sized::<8>(ctx, v64, v63);
    let mut v66: u64 = (v61 as i64 >> 30 as u64)
        as u64;
    let mut v67: u64 = v66.wrapping_add(v14);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 << 32 as u64;
    let mut v70: u64 = (v69 as i64 >> 32 as u64)
        as u64;
    let mut v71: u64 = p1
        .wrapping_add(3065740 as u64);
    let mut v72: u64 = v70.wrapping_add(v71);
    let mut v73: u8 = ((v72 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v74: u64 = (18446744073706485875 as u64)
        .wrapping_sub(p1);
    let mut v75: u64 = v74 ^ v70;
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
    let mut v86: u64 = v72.wrapping_sub(p1);
    *p0 = v70;
    *v0 = v1;
    *v2 = v72;
    *v3 = v4;
    *v5 = v6;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v40;
    *v17 = v44;
    *v19 = v32;
    *v21 = 1905956988 as u64;
    *v23 = v54;
    *v25 = v36;
    *v27 = v51;
    let mut v103: u8 = v85 << 2 as u64;
    let mut v104: u8 = v103 & 4u8;
    let mut v105: u8 = v73;
    let mut v106: u8 = v104 | v105;
    let mut v107: u8 = v106 ^ 4u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = (if v78 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v110: u64 = v72 >> 56 as u64;
    let mut v111: u64 = v110 & (128 as u64);
    let mut v112: u64 = v77 >> 52 as u64;
    let mut v113: u64 = v112 & (2048 as u64);
    let mut v114: u64 = v111 | v109;
    let mut v115: u64 = v114 | v113;
    let mut v116: u64 = v115 | v108;
    *v29 = v116;
    *v30 = 2245 as u64;
    return v86;
}
pub(crate) unsafe fn temari_spc_key_setup_2ec820(ctx: *mut super::prefix_context, 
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
    let mut v6: u32 = v5 as u32;
    let mut v7: u32 = v6.wrapping_mul(5621u32);
    let mut v8: u32 = v7.wrapping_add(2585361680u32);
    let mut v9: u64 = v8 as u64;
    let mut v10: u64 = v9
        .wrapping_mul(2859588109 as u64);
    let mut v11: u64 = v10 >> 44 as u64;
    let mut v12: u32 = v11 as u32;
    let mut v13: u32 = v12.wrapping_mul(4294961144u32);
    let mut v14: u32 = v13.wrapping_add(v8);
    let mut v15: u32 = v14 ^ 1744825791u32;
    let mut v16: u32 = v14 << 1 as u64;
    let mut v17: u32 = v16 & 7038u32;
    let mut v18: u32 = v15.wrapping_add(2550141505u32);
    let mut v19: u32 = v18.wrapping_add(v17);
    let mut v20: u64 = v19 as u64;
    let mut v21: u64 = v1
        .wrapping_add(18446744073709551304 as u64);
    let mut v22: u64 = prefix_read_sized::<8>(ctx, v21);
    let mut v23: u64 = v22.wrapping_add(v20);
    let mut v24: u64 = prefix_read_sized::<1>(ctx, v23);
    let mut v25: u64 = v24 & (255 as u64);
    let mut v26: u64 = v25 ^ (1329070024 as u64);
    let mut v27: u64 = v24 << 1 as u64;
    let mut v28: u64 = v27 & (500 as u64);
    let mut v29: u64 = v28 ^ (100 as u64);
    let mut v30: u64 = v29.wrapping_add(v26);
    let mut v31: u32 = v30 as u32;
    let mut v32: u32 = v31.wrapping_mul(6419u32);
    let mut v33: u32 = v32.wrapping_add(2827173310u32);
    let mut v34: u64 = v33 as u64;
    let mut v35: u64 = v34
        .wrapping_mul(125400505 as u64);
    let mut v36: u64 = v35 >> 40 as u64;
    let mut v37: u32 = v36 as u32;
    let mut v38: u32 = v37.wrapping_mul(4294958528u32);
    let mut v39: u32 = v38.wrapping_add(v33);
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v1
        .wrapping_add(18446744073709551096 as u64);
    let mut v42: u64 = prefix_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v1
        .wrapping_add(18446744073709551248 as u64);
    prefix_write_sized::<8>(ctx, v43, v42);
    let mut v45: u64 = v40 << 2 as u64;
    let mut v46: u64 = v45.wrapping_add(v42);
    let mut v47: u64 = prefix_read_sized::<4>(ctx, v46);
    let mut v48: u64 = v1
        .wrapping_add(18446744073709551552 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v49
        .wrapping_add(3414 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v51 & (255 as u64);
    let mut v53: u64 = v1
        .wrapping_add(18446744073709551224 as u64);
    prefix_write_sized::<8>(ctx, v53, v52);
    let mut v55: u64 = v1
        .wrapping_add(18446744073709551520 as u64);
    let mut v56: u64 = prefix_read_sized::<8>(ctx, v55);
    let mut v57: u64 = v56
        .wrapping_add(1988 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v58 & (255 as u64);
    let mut v60: u64 = v1
        .wrapping_add(18446744073709550576 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v1
        .wrapping_add(18446744073709551472 as u64);
    let mut v63: u64 = prefix_read_sized::<8>(ctx, v62);
    let mut v64: u64 = v63
        .wrapping_add(4878 as u64);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v65 & (255 as u64);
    let mut v67: u64 = v1
        .wrapping_add(18446744073709551048 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v49
        .wrapping_add(6122 as u64);
    let mut v70: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v71: u64 = v70 & (255 as u64);
    let mut v72: u64 = v1
        .wrapping_add(18446744073709551040 as u64);
    prefix_write_sized::<8>(ctx, v72, v71);
    let mut v74: u32 = v47 as u32;
    let mut v75: u32 = (v74 as u64 >> 8 as u64)
        as u32;
    let mut v76: u32 = v75 & 255u32;
    let mut v77: u32 = v76 ^ 76u32;
    let mut v78: u32 = v77 << 1 as u64;
    let mut v79: u32 = v78 & 128u32;
    let mut v80: u32 = v77.wrapping_add(635712u32);
    let mut v81: u32 = v80.wrapping_sub(v79);
    let mut v82: u32 = v81 ^ 373328u32;
    let mut v83: u32 = v82 << 1 as u64;
    let mut v84: u32 = v74 & 255u32;
    let mut v85: u32 = v84 ^ 157u32;
    let mut v86: u32 = v85 << 1 as u64;
    let mut v87: u32 = v83 & 538174u32;
    let mut v88: u32 = v86 & 280u32;
    let mut v89: u32 = v85.wrapping_add(3842261388u32);
    let mut v90: u32 = v89.wrapping_sub(v88);
    let mut v91: u32 = v90 ^ 564409892u32;
    let mut v92: u32 = v91 << 1 as u64;
    let mut v93: u32 = v92 & 2164310978u32;
    let mut v94: u32 = v82.wrapping_add(37051167u32);
    let mut v95: u32 = v94.wrapping_sub(v87);
    let mut v96: u32 = v91.wrapping_add(3365396961u32);
    let mut v97: u32 = v96.wrapping_sub(v93);
    let mut v98: u32 = v95 ^ 37313180u32;
    let mut v99: u32 = (v74 as u64 >> 16 as u64)
        as u32;
    let mut v100: u32 = v99 & 255u32;
    let mut v101: u32 = v100 ^ 216u32;
    let mut v102: u32 = v101 << 1 as u64;
    let mut v103: u32 = v98.wrapping_mul(5621u32);
    let mut v104: u32 = v102 & 280u32;
    let mut v105: u32 = v101.wrapping_add(1015591820u32);
    let mut v106: u32 = v105.wrapping_sub(v104);
    let mut v107: u32 = v98.wrapping_mul(11242u32);
    let mut v108: u32 = v106 ^ 412660921u32;
    let mut v109: u32 = v108 << 1 as u64;
    let mut v110: u32 = v109 & 5676u32;
    let mut v111: u32 = v103 ^ 2060967391u32;
    let mut v112: u32 = v108.wrapping_add(1133251350u32);
    let mut v113: u32 = v112.wrapping_sub(v110);
    let mut v114: u32 = v107 & 1974451134u32;
    let mut v115: u32 = (v74 as u64 >> 24 as u64)
        as u32;
    let mut v116: u32 = v115 ^ 77u32;
    let mut v117: u32 = v116.wrapping_mul(5621u32);
    let mut v118: u32 = v117 ^ 3082797049u32;
    let mut v119: u32 = v116.wrapping_mul(11242u32);
    let mut v120: u32 = v111.wrapping_add(2266028363u32);
    let mut v121: u32 = v120.wrapping_add(v114);
    let mut v122: u32 = v119 & 4161522u32;
    let mut v123: u32 = v113 ^ 1738279956u32;
    let mut v124: u32 = v123.wrapping_mul(5621u32);
    let mut v125: u32 = v124 ^ 3958890430u32;
    let mut v126: u32 = v123.wrapping_mul(11242u32);
    let mut v127: u32 = v126 & 1475329916u32;
    let mut v128: u32 = v127.wrapping_add(368105324u32);
    let mut v129: u32 = v128.wrapping_add(v125);
    let mut v130: u64 = v129 as u64;
    let mut v131: u64 = v130
        .wrapping_mul(2859588109 as u64);
    let mut v132: u64 = v131 >> 44 as u64;
    let mut v133: u32 = v132 as u32;
    let mut v134: u32 = v133.wrapping_mul(4294961144u32);
    let mut v135: u32 = v134.wrapping_add(v129);
    let mut v136: u64 = v135 as u64;
    let mut v137: u64 = v1
        .wrapping_add(18446744073709551376 as u64);
    let mut v138: u64 = prefix_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v138
        .wrapping_add(84 as u64);
    let mut v140: u64 = prefix_read_sized::<1>(ctx, v139);
    let mut v141: u64 = v140 & (255 as u64);
    let mut v142: u64 = v1
        .wrapping_add(18446744073709551168 as u64);
    prefix_write_sized::<8>(ctx, v142, v141);
    let mut v144: u32 = v122.wrapping_add(1244198705u32);
    let mut v145: u32 = v144.wrapping_add(v118);
    let mut v146: u64 = v145 as u64;
    let mut v147: u64 = v146
        .wrapping_mul(2859588109 as u64);
    let mut v148: u64 = v147 >> 44 as u64;
    let mut v149: u32 = v97 ^ 204969696u32;
    let mut v150: u32 = v148 as u32;
    let mut v151: u32 = v150.wrapping_mul(4294961144u32);
    let mut v152: u32 = v151.wrapping_add(v145);
    let mut v153: u64 = v152 as u64;
    let mut v154: u32 = v149.wrapping_mul(5621u32);
    let mut v155: u32 = v154 ^ 4226744319u32;
    let mut v156: u32 = v149.wrapping_mul(11242u32);
    let mut v157: u32 = v156 & 2011037694u32;
    let mut v158: u64 = v22.wrapping_add(v153);
    let mut v159: u64 = prefix_read_sized::<1>(ctx, v158);
    let mut v160: u32 = v159 as u32;
    let mut v161: u32 = v160 & 255u32;
    let mut v162: u32 = v155.wrapping_add(100251435u32);
    let mut v163: u32 = v162.wrapping_add(v157);
    let mut v164: u32 = v161 ^ 50u32;
    let mut v165: u32 = v164 << 1 as u64;
    let mut v166: u32 = v165 & 422u32;
    let mut v167: u32 = v164.wrapping_sub(v166);
    let mut v168: u64 = v121 as u64;
    let mut v169: u64 = v168
        .wrapping_mul(2859588109 as u64);
    let mut v170: u64 = v169 >> 44 as u64;
    let mut v171: u32 = v170 as u32;
    let mut v172: u32 = v171.wrapping_mul(4294961144u32);
    let mut v173: u32 = v172.wrapping_add(v121);
    let mut v174: u64 = v173 as u64;
    let mut v175: u64 = v163 as u64;
    let mut v176: u64 = v175
        .wrapping_mul(2859588109 as u64);
    let mut v177: u64 = v176 >> 44 as u64;
    let mut v178: u32 = v177 as u32;
    let mut v179: u32 = v178.wrapping_mul(4294961144u32);
    let mut v180: u32 = v179.wrapping_add(v163);
    let mut v181: u64 = v180 as u64;
    let mut v182: u64 = v1
        .wrapping_add(18446744073709551464 as u64);
    let mut v183: u64 = prefix_read_sized::<8>(ctx, v182);
    let mut v184: u64 = v183
        .wrapping_add(1965 as u64);
    let mut v185: u64 = prefix_read_sized::<1>(ctx, v184);
    let mut v186: u64 = v185 & (255 as u64);
    let mut v187: u64 = v1
        .wrapping_add(18446744073709551064 as u64);
    prefix_write_sized::<8>(ctx, v187, v186);
    let mut v189: u64 = v22.wrapping_add(v181);
    let mut v190: u64 = prefix_read_sized::<1>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u32 = v191 & 255u32;
    let mut v193: u64 = v22.wrapping_add(v136);
    let mut v194: u64 = prefix_read_sized::<1>(ctx, v193);
    let mut v195: u32 = v194 as u32;
    let mut v196: u32 = v195 & 255u32;
    let mut v197: u64 = v22.wrapping_add(v174);
    let mut v198: u64 = prefix_read_sized::<1>(ctx, v197);
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = v199 & 255u32;
    let mut v201: u32 = v196 ^ 50u32;
    let mut v202: u32 = v201 << 1 as u64;
    let mut v203: u32 = v202 & 48u32;
    let mut v204: u32 = v167 << 16 as u64;
    let mut v205: u32 = v201.wrapping_sub(v203);
    let mut v206: u32 = v205 << 8 as u64;
    let mut v207: u32 = v204.wrapping_add(2631073792u32);
    let mut v208: u32 = v207 ^ 2631073792u32;
    let mut v209: u32 = v208 << 1 as u64;
    let mut v210: u32 = v209 & 1314127872u32;
    let mut v211: u32 = v208.wrapping_add(657077827u32);
    let mut v212: u32 = v211.wrapping_sub(v210);
    let mut v213: u32 = v206.wrapping_add(2066487296u32);
    let mut v214: u32 = v213 ^ 2066487296u32;
    let mut v215: u32 = v214 << 1 as u64;
    let mut v216: u32 = v200 ^ 50u32;
    let mut v217: u32 = v215 & 1597907968u32;
    let mut v218: u32 = v214.wrapping_add(1872695864u32);
    let mut v219: u32 = v218.wrapping_sub(v217);
    let mut v220: u32 = v216 << 1 as u64;
    let mut v221: u32 = v220 & 310u32;
    let mut v222: u32 = v212 ^ 657077827u32;
    let mut v223: u32 = v216.wrapping_add(2037250715u32);
    let mut v224: u32 = v223.wrapping_sub(v221);
    let mut v225: u32 = v219 ^ 1872695864u32;
    let mut v226: u32 = v225 | v222;
    let mut v227: u32 = v226 << 1 as u64;
    let mut v228: u64 = v56
        .wrapping_add(5007 as u64);
    let mut v229: u64 = prefix_read_sized::<1>(ctx, v228);
    let mut v230: u32 = v227 & 709595938u32;
    let mut v231: u32 = v226.wrapping_add(354797969u32);
    let mut v232: u32 = v231.wrapping_sub(v230);
    let mut v233: u32 = v192 ^ 50u32;
    let mut v234: u32 = v233 << 1 as u64;
    let mut v235: u32 = v234 & 406u32;
    let mut v236: u32 = v232 ^ 354797969u32;
    let mut v237: u32 = v224 ^ 2037250715u32;
    let mut v238: u32 = v236 | v237;
    let mut v239: u32 = v238 << 1 as u64;
    let mut v240: u32 = v233.wrapping_add(1651872715u32);
    let mut v241: u32 = v240.wrapping_sub(v235);
    let mut v242: u32 = v239 & 3346988u32;
    let mut v243: u32 = v238.wrapping_sub(v242);
    let mut v244: u32 = v243 << 8 as u64;
    let mut v245: u32 = v244.wrapping_add(428414464u32);
    let mut v246: u32 = v245 ^ 428414464u32;
    let mut v247: u32 = v246 << 1 as u64;
    let mut v248: u32 = v247 & 3509936128u32;
    let mut v249: u32 = v246.wrapping_add(1754968135u32);
    let mut v250: u32 = v249.wrapping_sub(v248);
    let mut v251: u32 = v250 ^ 1754968135u32;
    let mut v252: u32 = v241 ^ 1651872715u32;
    let mut v253: u32 = v251 | v252;
    let mut v254: u32 = v253 << 1 as u64;
    let mut v255: u32 = v254 & 2615131752u32;
    let mut v256: u32 = v253.wrapping_add(1307565876u32);
    let mut v257: u32 = v256.wrapping_sub(v255);
    let mut v258: u64 = v257 as u64;
    let mut v259: u32 = v6.wrapping_mul(6419u32);
    let mut v260: u32 = v259.wrapping_add(2060136330u32);
    let mut v261: u64 = v260 as u64;
    let mut v262: u64 = v261
        .wrapping_mul(125400505 as u64);
    let mut v263: u64 = v1
        .wrapping_add(18446744073709551280 as u64);
    let mut v264: u64 = prefix_read_sized::<8>(ctx, v263);
    let mut v265: u64 = v264
        .wrapping_add(5978 as u64);
    let mut v266: u64 = prefix_read_sized::<1>(ctx, v265);
    let mut v267: u64 = v262 >> 40 as u64;
    let mut v268: u32 = v267 as u32;
    let mut v269: u32 = v268.wrapping_mul(4294958528u32);
    let mut v270: u32 = v269.wrapping_add(v260);
    let mut v271: u64 = v270 as u64;
    let mut v272: u64 = v1
        .wrapping_add(18446744073709551496 as u64);
    let mut v273: u64 = prefix_read_sized::<8>(ctx, v272);
    let mut v274: u64 = v273
        .wrapping_add(797 as u64);
    let mut v275: u64 = prefix_read_sized::<1>(ctx, v274);
    let mut v276: u64 = v138
        .wrapping_add(319 as u64);
    let mut v277: u64 = prefix_read_sized::<1>(ctx, v276);
    let mut v278: u64 = v1
        .wrapping_add(18446744073709551456 as u64);
    let mut v279: u64 = prefix_read_sized::<8>(ctx, v278);
    let mut v280: u64 = v279
        .wrapping_add(3012 as u64);
    let mut v281: u64 = prefix_read_sized::<1>(ctx, v280);
    let mut v282: u64 = v281 & (255 as u64);
    let mut v283: u64 = v1
        .wrapping_add(18446744073709551104 as u64);
    prefix_write_sized::<8>(ctx, v283, v282);
    let mut v285: u64 = v279
        .wrapping_add(2587 as u64);
    let mut v286: u64 = prefix_read_sized::<1>(ctx, v285);
    let mut v287: u64 = v286 & (255 as u64);
    let mut v288: u64 = v1
        .wrapping_add(18446744073709551232 as u64);
    prefix_write_sized::<8>(ctx, v288, v287);
    let mut v290: u64 = v264
        .wrapping_add(5136 as u64);
    let mut v291: u64 = prefix_read_sized::<1>(ctx, v290);
    let mut v292: u64 = v291 & (255 as u64);
    let mut v293: u64 = v1
        .wrapping_add(18446744073709551176 as u64);
    prefix_write_sized::<8>(ctx, v293, v292);
    let mut v295: u64 = v1
        .wrapping_add(18446744073709551384 as u64);
    let mut v296: u64 = prefix_read_sized::<8>(ctx, v295);
    let mut v297: u64 = v296
        .wrapping_add(1032 as u64);
    let mut v298: u64 = prefix_read_sized::<1>(ctx, v297);
    let mut v299: u64 = v63
        .wrapping_add(1457 as u64);
    let mut v300: u64 = prefix_read_sized::<1>(ctx, v299);
    let mut v301: u64 = v63
        .wrapping_add(5629 as u64);
    let mut v302: u64 = prefix_read_sized::<1>(ctx, v301);
    let mut v303: u64 = v302 & (255 as u64);
    let mut v304: u64 = v1
        .wrapping_add(18446744073709551272 as u64);
    prefix_write_sized::<8>(ctx, v304, v303);
    let mut v306: u64 = v1
        .wrapping_add(18446744073709551256 as u64);
    let mut v307: u64 = prefix_read_sized::<8>(ctx, v306);
    let mut v308: u64 = v307
        .wrapping_add(4294 as u64);
    let mut v309: u64 = prefix_read_sized::<1>(ctx, v308);
    let mut v310: u64 = v1
        .wrapping_add(18446744073709551240 as u64);
    let mut v311: u64 = prefix_read_sized::<8>(ctx, v310);
    let mut v312: u64 = v311
        .wrapping_add(3778 as u64);
    let mut v313: u64 = prefix_read_sized::<1>(ctx, v312);
    let mut v314: u64 = v313 & (255 as u64);
    let mut v315: u64 = v1
        .wrapping_add(18446744073709551192 as u64);
    prefix_write_sized::<8>(ctx, v315, v314);
    let mut v317: u64 = v63
        .wrapping_add(4643 as u64);
    let mut v318: u64 = prefix_read_sized::<1>(ctx, v317);
    let mut v319: u64 = v318 & (255 as u64);
    let mut v320: u64 = v1
        .wrapping_add(18446744073709551200 as u64);
    prefix_write_sized::<8>(ctx, v320, v319);
    let mut v322: u64 = v183
        .wrapping_add(3209 as u64);
    let mut v323: u64 = prefix_read_sized::<1>(ctx, v322);
    let mut v324: u64 = v63
        .wrapping_add(706 as u64);
    let mut v325: u64 = prefix_read_sized::<1>(ctx, v324);
    let mut v326: u64 = v325 & (255 as u64);
    let mut v327: u64 = v1
        .wrapping_add(18446744073709551072 as u64);
    prefix_write_sized::<8>(ctx, v327, v326);
    let mut v329: u64 = v49
        .wrapping_add(2534 as u64);
    let mut v330: u64 = prefix_read_sized::<1>(ctx, v329);
    let mut v331: u64 = v49
        .wrapping_add(4074 as u64);
    let mut v332: u64 = prefix_read_sized::<1>(ctx, v331);
    let mut v333: u64 = prefix_read_sized::<8>(ctx, v43);
    let mut v334: u64 = v271 << 2 as u64;
    let mut v335: u64 = v333.wrapping_add(v334);
    prefix_write_sized::<4>(ctx, v335, v258);
    let mut v337: u64 = v1
        .wrapping_add(18446744073709551352 as u64);
    let mut v338: u64 = prefix_read_sized::<8>(ctx, v337);
    let mut v339: u64 = v5 & (4294967295 as u64);
    let mut v340: u8 = ((v339 == (1905957243 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v341: u64 = v5.wrapping_add(1 as u64);
    let mut v342: u64 = v341 & (4294967295 as u64);
    let mut v343: u64 = v332 & (255 as u64);
    let mut v344: u64 = v330 & (255 as u64);
    let mut v345: u64 = v323 & (255 as u64);
    let mut v346: u64 = v309 & (255 as u64);
    let mut v347: u64 = v300 & (255 as u64);
    let mut v348: u64 = v298 & (255 as u64);
    let mut v349: u64 = v277 & (255 as u64);
    let mut v350: u64 = v275 & (255 as u64);
    let mut v351: u64 = v266 & (255 as u64);
    let mut v352: u64 = v229 & (255 as u64);
    let mut v353: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v354: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v355: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v356: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v357: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v358: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v359: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v360: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v361: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v362: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v363: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v364: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v365: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v366: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v367: u64 = (if v340 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v368: u64 = v338.wrapping_add(v367);
    let mut v369: u64 = v368 & (4294967295 as u64);
    prefix_write_sized::<8>(ctx, v337, v369);
    let mut v371: u64 = v340 as u64;
    let mut v372: u64 = v338.wrapping_add(v371);
    let mut v373: u64 = v372 << 32 as u64;
    let mut v374: u64 = p1
        .wrapping_add(29520 as u64);
    let mut v375: u64 = (v373 as i64 >> 30 as u64)
        as u64;
    let mut v376: u64 = v374.wrapping_add(v375);
    let mut v377: u64 = prefix_read_sized::<4>(ctx, v376);
    let mut v378: u64 = v377 << 32 as u64;
    let mut v379: u64 = (v378 as i64 >> 32 as u64)
        as u64;
    let mut v380: u64 = p1
        .wrapping_add(3065888 as u64);
    let mut v381: u64 = v379.wrapping_add(v380);
    let mut v382: u8 = ((v381 < v379) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v383: u64 = (18446744073706485727 as u64)
        .wrapping_sub(p1);
    let mut v384: u64 = v383 ^ v379;
    let mut v385: u64 = v381 ^ v379;
    let mut v386: u64 = v385 & v384;
    let mut v387: u8 = ((v381 == (0 as u64))
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v388: u8 = v381 as u8;
    let mut v389: u8 = (v388 as u64 >> 4 as u64)
        as u8;
    let mut v390: u8 = v389 ^ v388;
    let mut v391: u8 = (v390 as u64 >> 2 as u64)
        as u8;
    let mut v392: u8 = v391 ^ v390;
    let mut v393: u8 = (v392 as u64 >> 1 as u64)
        as u8;
    let mut v394: u8 = v393 ^ v392;
    *p0 = v381;
    *v366 = v348;
    *v365 = v380;
    *v364 = v349;
    *v363 = v369;
    *v362 = v347;
    *v0 = v1;
    *v2 = v3;
    *v361 = v352;
    *v360 = v351;
    *v359 = v345;
    *v358 = v350;
    *v4 = v342;
    *v357 = v344;
    *v356 = v343;
    *v355 = v346;
    let mut v411: u8 = v394 << 2 as u64;
    let mut v412: u8 = v411 & 4u8;
    let mut v413: u8 = v382;
    let mut v414: u8 = v412 | v413;
    let mut v415: u8 = v414 ^ 4u8;
    let mut v416: u64 = v415 as u64;
    let mut v417: u64 = (if v387 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v418: u64 = v381 >> 56 as u64;
    let mut v419: u64 = v418 & (128 as u64);
    let mut v420: u64 = v386 >> 52 as u64;
    let mut v421: u64 = v420 & (2048 as u64);
    let mut v422: u64 = v419 | v417;
    let mut v423: u64 = v422 | v421;
    let mut v424: u64 = v423 | v416;
    *v354 = v424;
    *v353 = 2245 as u64;
    let mut v427: u64 = v381.wrapping_sub(p1);
    return v427;
}
