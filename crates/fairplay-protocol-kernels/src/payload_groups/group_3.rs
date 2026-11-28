#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::super::payload_runtime::{temari_payload_read_sized,temari_payload_write_sized};

pub(crate) unsafe fn temari_payload_block_3cd2b6(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v1257: u64 = 0;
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u32 = v11 as u32;
    let mut v24: u32 = (v23 as u64)
        .wrapping_add(70413988 as u64 as u64) as u32;
    let mut v25: u32 = (v24 as u64 >> 10 as u64)
        as u32;
    let mut v26: u32 = (v25 as u64
        ^ 2138956699 as u64 as u64) as u32;
    let mut v27: u32 = (v26 as u64).wrapping_add(v23 as u64) as u32;
    let mut v28: u32 = (v24 as u64 >> 9 as u64)
        as u32;
    let mut v29: u32 = (v28 as u64
        & 8111926 as u64 as u64) as u32;
    let mut v30: u32 = (v27 as u64).wrapping_add(v29 as u64) as u32;
    let mut v31: u32 = (v30 as u64)
        .wrapping_add(2226424585 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64 >> 7 as u64)
        as u32;
    let mut v33: u32 = (v32 as u64
        ^ 4292525556 as u64 as u64) as u32;
    let mut v34: u32 = (v33 as u64).wrapping_add(v30 as u64) as u32;
    let mut v35: u32 = (v31 as u64 >> 6 as u64)
        as u32;
    let mut v36: u32 = (v35 as u64
        & 62225384 as u64 as u64) as u32;
    let mut v37: u32 = (v34 as u64).wrapping_add(v36 as u64) as u32;
    let mut v38: u32 = ((v37 as u64) << 1 as u64)
        as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_add(162765354 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64
        & 676283614 as u64 as u64) as u32;
    let mut v41: u32 = (v37 as u64).wrapping_sub(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(2567008132 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64
        ^ 338141807 as u64 as u64) as u32;
    let mut v44: u32 = (v43 as u64)
        .wrapping_add(1012878727 as u64 as u64) as u32;
    let mut v45: u32 = (v44 as u64
        ^ 2390605821 as u64 as u64) as u32;
    let mut v46: u32 = ((v44 as u64) << 1 as u64)
        as u32;
    let mut v47: u32 = (v46 as u64
        & 486244346 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_add(v45 as u64) as u32;
    let mut v49: u32 = (v48 as u64)
        .wrapping_add(1904361475 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64 >> 12 as u64)
        as u32;
    let mut v51: u32 = (v50 as u64
        ^ 1350584322 as u64 as u64) as u32;
    let mut v52: u32 = (v51 as u64).wrapping_add(v48 as u64) as u32;
    let mut v53: u32 = (v49 as u64 >> 11 as u64)
        as u32;
    let mut v54: u32 = (v53 as u64
        & 2060282 as u64 as u64) as u32;
    let mut v55: u32 = (v52 as u64).wrapping_sub(v54 as u64) as u32;
    let mut v56: u32 = (v55 as u64)
        .wrapping_add(553777153 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64 >> 7 as u64)
        as u32;
    let mut v58: u32 = (v57 as u64
        ^ 2232519008 as u64 as u64) as u32;
    let mut v59: u32 = (v56 as u64 >> 6 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        & 31255870 as u64 as u64) as u32;
    let mut v61: u32 = (v55 as u64)
        .wrapping_add(2616225441 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64).wrapping_add(v58 as u64) as u32;
    let mut v63: u32 = (v62 as u64).wrapping_sub(v60 as u64) as u32;
    let mut v64: u32 = ((v63 as u64) << 1 as u64)
        as u32;
    let mut v65: u32 = (v64 as u64
        & 3951714506 as u64 as u64) as u32;
    let mut v66: u32 = (v63 as u64).wrapping_sub(v65 as u64) as u32;
    let mut v67: u32 = (v66 as u64)
        .wrapping_add(1975857253 as u64 as u64) as u32;
    let mut v68: u64 = v67 as u64;
    let mut v69: u64 = v6
        .wrapping_add(18446744073709551384 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v69, v68);
    let mut v71: u32 = (v67 as u64 >> 15 as u64)
        as u32;
    let mut v72: u32 = (v71 as u64
        ^ 2466561714 as u64 as u64) as u32;
    let mut v73: u32 = (v67 as u64
        ^ 2605283724 as u64 as u64) as u32;
    let mut v74: u32 = (v67 as u64 >> 14 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64
        & 61374 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64
        ^ 4294939355 as u64 as u64) as u32;
    let mut v77: u32 = (v73 as u64)
        .wrapping_add(1828354017 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64).wrapping_add(v72 as u64) as u32;
    let mut v79: u32 = (v78 as u64).wrapping_add(v76 as u64) as u32;
    let mut v80: u32 = (v79 as u64
        ^ 4206868475 as u64 as u64) as u32;
    let mut v81: u32 = ((v79 as u64) << 1 as u64)
        as u32;
    let mut v82: u32 = (v81 as u64
        & 4118769654 as u64 as u64) as u32;
    let mut v83: u32 = (v82 as u64).wrapping_add(v80 as u64) as u32;
    let mut v84: u32 = (v83 as u64)
        .wrapping_add(88098821 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64 >> 5 as u64)
        as u32;
    let mut v86: u32 = (v85 as u64
        ^ 3220669432 as u64 as u64) as u32;
    let mut v87: u32 = (v86 as u64).wrapping_add(v83 as u64) as u32;
    let mut v88: u32 = (v84 as u64 >> 4 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 267323376 as u64 as u64) as u32;
    let mut v90: u32 = (v87 as u64).wrapping_add(v89 as u64) as u32;
    let mut v91: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v91 as u64)
        .wrapping_add(2324793370 as u64 as u64) as u32;
    let mut v93: u32 = (v92 as u64
        & 4089758292 as u64 as u64) as u32;
    let mut v94: u32 = (v90 as u64).wrapping_sub(v93 as u64) as u32;
    let mut v95: u32 = (v94 as u64)
        .wrapping_add(3207275831 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64 >> 14 as u64)
        as u32;
    let mut v97: u32 = (v96 as u64
        ^ 1878607587 as u64 as u64) as u32;
    let mut v98: u32 = (v95 as u64
        ^ 784534233 as u64 as u64) as u32;
    let mut v99: u32 = (v95 as u64 >> 13 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64
        & 261086 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64
        ^ 94744 as u64 as u64) as u32;
    let mut v102: u32 = (v98 as u64)
        .wrapping_add(2416312849 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64).wrapping_add(v97 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64).wrapping_add(v101 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        ^ 2143236081 as u64 as u64) as u32;
    let mut v106: u32 = ((v104 as u64) << 1 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64
        & 4286472162 as u64 as u64) as u32;
    let mut v108: u32 = (v107 as u64).wrapping_add(v105 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64)
        .wrapping_add(2151731215 as u64 as u64) as u32;
    let mut v110: u32 = (v109 as u64 >> 7 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        ^ 2149613568 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64).wrapping_add(v108 as u64)
        as u32;
    let mut v113: u32 = (v109 as u64 >> 6 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 62849022 as u64 as u64) as u32;
    let mut v115: u32 = (v112 as u64).wrapping_sub(v114 as u64)
        as u32;
    let mut v116: u32 = ((v115 as u64) << 1 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64)
        .wrapping_add(4235294 as u64 as u64) as u32;
    let mut v118: u32 = (v117 as u64
        & 1484269528 as u64 as u64) as u32;
    let mut v119: u32 = v20 as u32;
    let mut v120: u32 = (v115 as u64)
        .wrapping_add(744252411 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        ^ 742134764 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64)
        .wrapping_add(1823944505 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64
        ^ 4108144599 as u64 as u64) as u32;
    let mut v125: u32 = ((v123 as u64) << 1 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64
        & 3921321902 as u64 as u64) as u32;
    let mut v127: u32 = (v126 as u64).wrapping_add(v124 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64)
        .wrapping_add(186822697 as u64 as u64) as u32;
    let mut v129: u32 = (v128 as u64 >> 8 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64
        ^ 2148049184 as u64 as u64) as u32;
    let mut v131: u32 = (v130 as u64).wrapping_add(v127 as u64)
        as u32;
    let mut v132: u32 = (v128 as u64 >> 7 as u64)
        as u32;
    let mut v133: u32 = (v132 as u64
        & 32423358 as u64 as u64) as u32;
    let mut v134: u32 = (v131 as u64).wrapping_sub(v133 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64)
        .wrapping_add(2333740809 as u64 as u64) as u32;
    let mut v136: u32 = (v135 as u64 >> 4 as u64)
        as u32;
    let mut v137: u32 = (v136 as u64
        ^ 3883903966 as u64 as u64) as u32;
    let mut v138: u32 = (v137 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v139: u32 = (v135 as u64 >> 3 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64
        & 251615164 as u64 as u64) as u32;
    let mut v141: u32 = (v138 as u64).wrapping_add(v140 as u64)
        as u32;
    let mut v142: u32 = ((v141 as u64) << 1 as u64)
        as u32;
    let mut v143: u32 = (v142 as u64)
        .wrapping_add(120899158 as u64 as u64) as u32;
    let mut v144: u32 = (v143 as u64
        & 621407704 as u64 as u64) as u32;
    let mut v145: u32 = (v141 as u64)
        .wrapping_add(3055507991 as u64 as u64) as u32;
    let mut v146: u32 = (v145 as u64).wrapping_sub(v144 as u64)
        as u32;
    let mut v147: u64 = v146 as u64;
    let mut v148: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v148, v147);
    let mut v150: u32 = (v146 as u64
        ^ 310703852 as u64 as u64) as u32;
    let mut v151: u32 = (v150 as u64)
        .wrapping_add(2365516487 as u64 as u64) as u32;
    let mut v152: u32 = (v151 as u64
        ^ 3992909559 as u64 as u64) as u32;
    let mut v153: u32 = ((v151 as u64) << 1 as u64)
        as u32;
    let mut v154: u32 = (v153 as u64
        & 3690851822 as u64 as u64) as u32;
    let mut v155: u32 = (v154 as u64).wrapping_add(v152 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64)
        .wrapping_add(302057737 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64 >> 10 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        ^ 1405083639 as u64 as u64) as u32;
    let mut v159: u32 = (v158 as u64).wrapping_add(v155 as u64)
        as u32;
    let mut v160: u32 = (v156 as u64 >> 9 as u64)
        as u32;
    let mut v161: u32 = (v160 as u64
        & 8372206 as u64 as u64) as u32;
    let mut v162: u32 = (v159 as u64).wrapping_add(v161 as u64)
        as u32;
    let mut v163: u32 = (v162 as u64)
        .wrapping_add(3191941394 as u64 as u64) as u32;
    let mut v164: u32 = (v163 as u64
        & 3181854200 as u64 as u64) as u32;
    let mut v165: u32 = (v164 as u64).wrapping_add(v162 as u64)
        as u32;
    let mut v166: u32 = (v163 as u64 >> 1 as u64)
        as u32;
    let mut v167: u32 = (v166 as u64
        ^ 1590927100 as u64 as u64) as u32;
    let mut v168: u32 = (v165 as u64).wrapping_add(v167 as u64)
        as u32;
    let mut v169: u32 = ((v168 as u64) << 1 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64)
        .wrapping_add(3202028588 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64
        & 2189009804 as u64 as u64) as u32;
    let mut v172: u32 = (v168 as u64).wrapping_sub(v171 as u64)
        as u32;
    let mut v173: u32 = (v172 as u64)
        .wrapping_add(2695519196 as u64 as u64) as u32;
    let mut v174: u32 = (v173 as u64
        ^ 1094504902 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64)
        .wrapping_add(3194235058 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64
        ^ 3350425470 as u64 as u64) as u32;
    let mut v177: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64
        & 2405883644 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64).wrapping_add(v176 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64)
        .wrapping_add(944541826 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64 >> 10 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        ^ 4244634493 as u64 as u64) as u32;
    let mut v183: u32 = (v182 as u64).wrapping_add(v179 as u64)
        as u32;
    let mut v184: u32 = (v180 as u64 >> 9 as u64)
        as u32;
    let mut v185: u32 = (v184 as u64
        & 8386298 as u64 as u64) as u32;
    let mut v186: u32 = (v183 as u64).wrapping_add(v185 as u64)
        as u32;
    let mut v187: u32 = (v186 as u64)
        .wrapping_add(994874629 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64 >> 8 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64
        ^ 4289722803 as u64 as u64) as u32;
    let mut v190: u32 = (v189 as u64).wrapping_add(v186 as u64)
        as u32;
    let mut v191: u32 = (v187 as u64 >> 7 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64
        & 23065446 as u64 as u64) as u32;
    let mut v193: u32 = (v190 as u64).wrapping_add(v192 as u64)
        as u32;
    let mut v194: u32 = ((v193 as u64) << 1 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64)
        .wrapping_add(2000238244 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        & 2161058538 as u64 as u64) as u32;
    let mut v197: u32 = (v193 as u64).wrapping_sub(v196 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64)
        .wrapping_add(2080648391 as u64 as u64) as u32;
    let mut v199: u32 = (v198 as u64
        ^ 1080529269 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64)
        .wrapping_add(2389116918 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        ^ 518389719 as u64 as u64) as u32;
    let mut v202: u32 = ((v200 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 1036779438 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_add(v201 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64)
        .wrapping_add(3776577577 as u64 as u64) as u32;
    let mut v206: u32 = (v205 as u64 >> 10 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64
        ^ 2142109607 as u64 as u64) as u32;
    let mut v208: u32 = (v207 as u64).wrapping_add(v204 as u64)
        as u32;
    let mut v209: u32 = (v205 as u64 >> 9 as u64)
        as u32;
    let mut v210: u32 = (v209 as u64
        & 6029134 as u64 as u64) as u32;
    let mut v211: u32 = (v208 as u64).wrapping_add(v210 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64)
        .wrapping_add(1634467970 as u64 as u64) as u32;
    let mut v213: u32 = (v212 as u64 >> 2 as u64)
        as u32;
    let mut v214: u32 = (v213 as u64
        ^ 420626592 as u64 as u64) as u32;
    let mut v215: u32 = (v212 as u64 >> 1 as u64)
        as u32;
    let mut v216: u32 = (v215 as u64
        & 1306230462 as u64 as u64) as u32;
    let mut v217: u32 = (v211 as u64)
        .wrapping_add(1213841378 as u64 as u64) as u32;
    let mut v218: u32 = (v217 as u64).wrapping_add(v214 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64).wrapping_sub(v216 as u64)
        as u32;
    let mut v220: u32 = ((v219 as u64) << 1 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64
        & 2131092134 as u64 as u64) as u32;
    let mut v222: u32 = (v219 as u64).wrapping_sub(v221 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64)
        .wrapping_add(1065546067 as u64 as u64) as u32;
    let mut v224: u32 = (v223 as u64
        ^ 1065546067 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64)
        .wrapping_add(4004812012 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64
        ^ 2037876477 as u64 as u64) as u32;
    let mut v227: u32 = ((v225 as u64) << 1 as u64)
        as u32;
    let mut v228: u32 = (v227 as u64
        & 4075752954 as u64 as u64) as u32;
    let mut v229: u32 = (v228 as u64).wrapping_add(v226 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64)
        .wrapping_add(2257090819 as u64 as u64) as u32;
    let mut v231: u32 = (v230 as u64 >> 8 as u64)
        as u32;
    let mut v232: u32 = (v231 as u64
        ^ 2254459192 as u64 as u64) as u32;
    let mut v233: u32 = (v232 as u64).wrapping_add(v229 as u64)
        as u32;
    let mut v234: u32 = (v230 as u64 >> 7 as u64)
        as u32;
    let mut v235: u32 = (v234 as u64
        & 20929934 as u64 as u64) as u32;
    let mut v236: u32 = (v233 as u64).wrapping_sub(v235 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64)
        .wrapping_add(2631627 as u64 as u64) as u32;
    let mut v238: u32 = (v237 as u64 >> 4 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64
        ^ 538052696 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64).wrapping_add(v236 as u64)
        as u32;
    let mut v241: u32 = (v237 as u64 >> 3 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64
        & 534507342 as u64 as u64) as u32;
    let mut v243: u32 = (v240 as u64).wrapping_sub(v242 as u64)
        as u32;
    let mut v244: u32 = ((v243 as u64) << 1 as u64)
        as u32;
    let mut v245: u32 = (v244 as u64)
        .wrapping_add(2899686 as u64 as u64) as u32;
    let mut v246: u32 = (v245 as u64
        & 29912932 as u64 as u64) as u32;
    let mut v247: u32 = (v243 as u64)
        .wrapping_add(3774502693 as u64 as u64) as u32;
    let mut v248: u32 = (v247 as u64).wrapping_sub(v246 as u64)
        as u32;
    let mut v249: u32 = (v248 as u64 ^ v119 as u64) as u32;
    let mut v250: u32 = (v249 as u64 ^ v95 as u64) as u32;
    let mut v251: u32 = (v250 as u64 ^ v173 as u64) as u32;
    let mut v252: u64 = v251 as u64;
    let mut v253: u32 = (v251 as u64
        & 7 as u64 as u64) as u32;
    let mut v254: u32 = (v253 as u64
        ^ 6 as u64 as u64) as u32;
    let mut v255: u32 = ((v254 as u64) << 1 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        & 4 as u64 as u64) as u32;
    let mut v257: u32 = (v254 as u64)
        .wrapping_add(72884890 as u64 as u64) as u32;
    let mut v258: u32 = (v257 as u64).wrapping_sub(v256 as u64)
        as u32;
    let mut v259: u32 = (v258 as u64
        ^ 49816474 as u64 as u64) as u32;
    let mut v260: u32 = ((v259 as u64) << 1 as u64)
        as u32;
    let mut v261: u32 = (v260 as u64
        & 201327080 as u64 as u64) as u32;
    let mut v262: u32 = (v259 as u64).wrapping_sub(v261 as u64)
        as u32;
    let mut v263: u32 = (v262 as u64)
        .wrapping_add(105455348 as u64 as u64) as u32;
    let mut v264: u32 = (v251 as u64
        ^ 831350755 as u64 as u64) as u32;
    let mut v265: u32 = (v264 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v266: u32 = (v265 as u64
        ^ 6 as u64 as u64) as u32;
    let mut v267: u32 = ((v265 as u64) << 1 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64
        & 4 as u64 as u64) as u32;
    let mut v269: u32 = (v266 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v270: u32 = (v269 as u64).wrapping_add(v268 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64
        & 7 as u64 as u64) as u32;
    let mut v272: u32 = (v267 as u64
        & 2 as u64 as u64) as u32;
    let mut v273: u32 = (v271 as u64).wrapping_sub(v272 as u64)
        as u32;
    let mut v274: u32 = (v273 as u64)
        .wrapping_add(1293109825 as u64 as u64) as u32;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v6
        .wrapping_add(18446744073709551192 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v276, v275);
    let mut v278: u8 = ((v263 == 15278070 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v279: u32 = (v263 as u64
        ^ 1154804129 as u64 as u64) as u32;
    let mut v280: u64 = v279 as u64;
    let mut v281: u32 = (if v278 as i32 != 0 {
        0 as u64
    } else {
        255 as u64
    }) as u32;
    let mut v282: u32 = (v274 as u64
        ^ 1293109825 as u64 as u64) as u32;
    let mut v283: u64 = v282 as u64;
    let mut v284: u64 = v6
        .wrapping_add(18446744073709550976 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v284, v283);
    let mut v286: u32 = (v282 as u64
        & 31 as u64 as u64) as u32;
    let mut v287: u32 = ((v281 as u64) << v286) as u32;
    let mut v288: u32 = ((v287 as u64) << 1 as u64)
        as u32;
    let mut v289: u32 = (v288 as u64
        & 3397619264 as u64 as u64) as u32;
    let mut v290: u32 = (v287 as u64).wrapping_sub(v289 as u64)
        as u32;
    let mut v291: u32 = (v290 as u64)
        .wrapping_add(1698809632 as u64 as u64) as u32;
    let mut v292: u64 = v291 as u64;
    let mut v293: u64 = v6
        .wrapping_add(18446744073709551240 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v293, v292);
    let mut v295: u64 = v6
        .wrapping_add(18446744073709549696 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v295, v280);
    let mut v297: u32 = (v291 as u64
        ^ 2596157663 as u64 as u64) as u32;
    let mut v298: u32 = (if v278 as i32 != 0 {
        0 as u64
    } else {
        v297 as u64
    }) as u32;
    let mut v299: u32 = v14 as u32;
    let mut v300: u32 = (v42 as u64 ^ v299 as u64) as u32;
    let mut v301: u32 = (v300 as u64 ^ v121 as u64) as u32;
    let mut v302: u32 = (v301 as u64 ^ v198 as u64) as u32;
    let mut v303: u64 = v302 as u64;
    let mut v304: u64 = v6
        .wrapping_add(18446744073709551408 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v304, v303);
    let mut v306: u32 = (v302 as u64
        & 127 as u64 as u64) as u32;
    let mut v307: u32 = (v306 as u64
        ^ 71 as u64 as u64) as u32;
    let mut v308: u32 = ((v307 as u64) << 1 as u64)
        as u32;
    let mut v309: u32 = (v308 as u64
        & 234 as u64 as u64) as u32;
    let mut v310: u32 = (v307 as u64)
        .wrapping_add(2018037 as u64 as u64) as u32;
    let mut v311: u32 = (v310 as u64).wrapping_sub(v309 as u64)
        as u32;
    let mut v312: u32 = (v311 as u64
        ^ 677545 as u64 as u64) as u32;
    let mut v313: u32 = ((v312 as u64) << 1 as u64)
        as u32;
    let mut v314: u32 = (v313 as u64
        & 592760 as u64 as u64) as u32;
    let mut v315: u32 = (v312 as u64).wrapping_sub(v314 as u64)
        as u32;
    let mut v316: u32 = (v315 as u64)
        .wrapping_add(1613546940 as u64 as u64) as u32;
    let mut v317: u64 = v316 as u64;
    let mut v318: u64 = v6
        .wrapping_add(18446744073709549832 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v318, v317);
    let mut v320: u32 = (v316 as u64
        ^ 1614305758 as u64 as u64) as u32;
    let mut v321: u64 = v320 as u64;
    let mut v322: u64 = v6
        .wrapping_add(18446744073709550088 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v322, v321);
    let mut v324: u32 = (v320 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v325: u64 = v324 as u64;
    let mut v326: u64 = v6
        .wrapping_add(18446744073709550648 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v326, v325);
    let mut v328: u32 = (v324 as u64
        & 1558133196 as u64 as u64) as u32;
    let mut v329: u32 = (v320 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v330: u32 = (v329 as u64).wrapping_sub(v328 as u64)
        as u32;
    let mut v331: u64 = v6
        .wrapping_add(18446744073709550208 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v331, v252);
    let mut v333: u32 = (v251 as u64
        & 4294967288 as u64 as u64) as u32;
    let mut v334: u32 = (v333 as u64
        ^ 3382851640 as u64 as u64) as u32;
    let mut v335: u32 = ((v334 as u64) << 1 as u64)
        as u32;
    let mut v336: u32 = (v335 as u64
        & 6315072 as u64 as u64) as u32;
    let mut v337: u32 = (v334 as u64)
        .wrapping_add(3157537 as u64 as u64) as u32;
    let mut v338: u32 = (v337 as u64).wrapping_sub(v336 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        ^ 1521201 as u64 as u64) as u32;
    let mut v340: u32 = ((v339 as u64) << 1 as u64)
        as u32;
    let mut v341: u32 = (v340 as u64
        & 2423505024 as u64 as u64) as u32;
    let mut v342: u32 = (v339 as u64)
        .wrapping_add(1211752512 as u64 as u64) as u32;
    let mut v343: u32 = (v342 as u64).wrapping_sub(v341 as u64)
        as u32;
    let mut v344: u64 = v6
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v345: u64 = temari_payload_read_sized::<4>(ctx, v344);
    let mut v346: u32 = v345 as u32;
    let mut v347: u32 = (v346 as u64
        ^ 133748694 as u64 as u64) as u32;
    let mut v348: u64 = v347 as u64;
    let mut v349: u64 = v348
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v350: u64 = v349 >> 40 as u64;
    let mut v351: u32 = v350 as u32;
    let mut v352: u64 = v6
        .wrapping_add(18446744073709550376 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v352, v348);
    let mut v354: u32 = (v351 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v355: u32 = (v354 as u64).wrapping_add(v347 as u64)
        as u32;
    let mut v356: u64 = v355 as u64;
    let mut v357: u32 = (v346 as u64
        & 255 as u64 as u64) as u32;
    let mut v358: u32 = (v357 as u64
        ^ 94 as u64 as u64) as u32;
    let mut v359: u32 = ((v358 as u64) << 1 as u64)
        as u32;
    let mut v360: u32 = (v359 as u64
        & 54 as u64 as u64) as u32;
    let mut v361: u32 = (v358 as u64)
        .wrapping_add(1882580507 as u64 as u64) as u32;
    let mut v362: u32 = (v361 as u64).wrapping_sub(v360 as u64)
        as u32;
    let mut v363: u32 = (v362 as u64
        ^ 950044179 as u64 as u64) as u32;
    let mut v364: u32 = ((v363 as u64) << 1 as u64)
        as u32;
    let mut v365: u32 = (v364 as u64
        & 2167029834 as u64 as u64) as u32;
    let mut v366: u32 = (v363 as u64).wrapping_sub(v365 as u64)
        as u32;
    let mut v367: u32 = (v366 as u64)
        .wrapping_add(1134406693 as u64 as u64) as u32;
    let mut v368: u32 = (v263 as u64
        ^ 15278070 as u64 as u64) as u32;
    let mut v369: u64 = v368 as u64;
    let mut v370: u64 = v6
        .wrapping_add(18446744073709550936 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v370, v369);
    let mut v372: u32 = (v343 as u64
        ^ 2956044168 as u64 as u64) as u32;
    let mut v373: u32 = (v368 as u64 | v372 as u64) as u32;
    let mut v374: u32 = ((v373 as u64) << 1 as u64)
        as u32;
    let mut v375: u32 = (v374 as u64
        & 1237109428 as u64 as u64) as u32;
    let mut v376: u32 = (v373 as u64).wrapping_sub(v375 as u64)
        as u32;
    let mut v377: u32 = (v376 as u64)
        .wrapping_add(618554714 as u64 as u64) as u32;
    let mut v378: u64 = v377 as u64;
    let mut v379: u64 = v6
        .wrapping_add(18446744073709550872 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v379, v378);
    let mut v381: u64 = v6
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v382: u64 = temari_payload_read_sized::<8>(ctx, v381);
    let mut v383: u32 = v382 as u32;
    let mut v384: u32 = (v367 as u64
        ^ 185126053 as u64 as u64) as u32;
    let mut v385: u32 = (v383 as u64
        ^ 1873643140 as u64 as u64) as u32;
    let mut v386: u32 = (v384 as u64).wrapping_add(v385 as u64)
        as u32;
    let mut v387: u64 = v386 as u64;
    let mut v388: u64 = v6
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v388, v387);
    let mut v390: u32 = (v384 as u64 | v385 as u64) as u32;
    let mut v391: u32 = (v390 as u64
        ^ 4290772990 as u64 as u64) as u32;
    let mut v392: u32 = ((v390 as u64) << 1 as u64)
        as u32;
    let mut v393: u32 = (v392 as u64
        & 4286578684 as u64 as u64) as u32;
    let mut v394: u32 = (v391 as u64)
        .wrapping_add(4194306 as u64 as u64) as u32;
    let mut v395: u32 = (v394 as u64).wrapping_add(v393 as u64)
        as u32;
    let mut v396: u64 = v395 as u64;
    let mut v397: u64 = v6
        .wrapping_add(18446744073709550752 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v397, v396);
    let mut v399: u32 = (v330 as u64)
        .wrapping_add(779066598 as u64 as u64) as u32;
    let mut v400: u64 = v399 as u64;
    let mut v401: u64 = v6
        .wrapping_add(18446744073709550256 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v401, v400);
    let mut v403: u32 = (v399 as u64
        ^ 779066598 as u64 as u64) as u32;
    let mut v404: u64 = v403 as u64;
    let mut v405: u64 = v404
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v406: u32 = (v377 as u64
        ^ 3304541594 as u64 as u64) as u32;
    let mut v407: u64 = v406 as u64;
    let mut v408: u64 = v6
        .wrapping_add(18446744073709550152 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v408, v407);
    let mut v410: u64 = v407
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v411: u64 = v6
        .wrapping_add(18446744073709550136 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v411, v410);
    let mut v413: u32 = (v251 as u64
        ^ 3517206308 as u64 as u64) as u32;
    let mut v414: u64 = v413 as u64;
    let mut v415: u64 = v6
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v415, v414);
    let mut v417: u64 = v414
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v418: u64 = v6
        .wrapping_add(18446744073709550048 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v418, v417);
    let mut v420: u64 = v396
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v421: u64 = v6
        .wrapping_add(18446744073709550200 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v421, v420);
    let mut v423: u64 = v6
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v424: u64 = temari_payload_read_sized::<8>(ctx, v423);
    let mut v425: u64 = v424 & 4294967295 as u64 as u64;
    let mut v426: u64 = v425 ^ 96455700 as u64 as u64;
    let mut v427: u64 = v6
        .wrapping_add(18446744073709550232 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v427, v426);
    let mut v429: u64 = v426
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v430: u64 = v6
        .wrapping_add(18446744073709550184 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v430, v429);
    let mut v432: u32 = (v367 as u64 ^ v383 as u64) as u32;
    let mut v433: u32 = (v432 as u64
        ^ 1688554017 as u64 as u64) as u32;
    let mut v434: u64 = v433 as u64;
    let mut v435: u64 = v434
        .wrapping_mul(4278255361 as u64 as u64);
    let mut v436: u64 = v435 >> 40 as u64;
    let mut v437: u32 = v436 as u32;
    let mut v438: u32 = (v437 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v439: u32 = (v438 as u64).wrapping_add(v433 as u64)
        as u32;
    let mut v440: u64 = v439 as u64;
    let mut v441: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v442: u64 = temari_payload_read_sized::<8>(ctx, v441);
    let mut v443: u64 = v442 << 32 as u64;
    let mut v444: u64 = v443
        .wrapping_add(442381631488 as u64 as u64);
    let mut v445: u64 = p1
        .wrapping_add(6880032 as u64 as u64);
    let mut v446: u64 = (v444 as i64 >> 29 as u64)
        as u64;
    let mut v447: u64 = v446.wrapping_add(v445);
    let mut v448: u64 = temari_payload_read_sized::<8>(ctx, v447);
    let mut v449: u64 = v448
        .wrapping_add(18446744072626674210 as u64 as u64);
    let mut v450: u64 = v356 << 2 as u64;
    let mut v451: u64 = v449.wrapping_add(v450);
    let mut v452: u64 = temari_payload_read_sized::<4>(ctx, v451);
    let mut v453: u32 = v452 as u32;
    let mut v454: u32 = (v453 as u64
        ^ 3585775880 as u64 as u64) as u32;
    let mut v455: u64 = v440 << 2 as u64;
    let mut v456: u64 = v455.wrapping_add(v449);
    let mut v457: u64 = temari_payload_read_sized::<4>(ctx, v456);
    let mut v458: u64 = v457 & 4294967295 as u64 as u64;
    let mut v459: u64 = v458 ^ 3585775880 as u64 as u64;
    let mut v460: u64 = v6
        .wrapping_add(18446744073709550808 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v460, v459);
    let mut v462: u64 = temari_payload_read_sized::<8>(ctx, v69);
    let mut v463: u64 = v462 ^ v17;
    let mut v464: u64 = temari_payload_read_sized::<4>(ctx, v148);
    let mut v465: u64 = v463 ^ v464;
    let mut v466: u32 = v465 as u32;
    let mut v467: u32 = (v223 as u64 ^ v466 as u64) as u32;
    let mut v468: u64 = v467 as u64;
    temari_payload_write_sized::<8>(ctx, v69, v468);
    let mut v470: u64 = temari_payload_read_sized::<8>(ctx, v304);
    let mut v471: u32 = v470 as u32;
    let mut v472: u32 = (v471 as u64
        & 4294967168 as u64 as u64) as u32;
    let mut v473: u32 = (v472 as u64
        ^ 701145088 as u64 as u64) as u32;
    let mut v474: u32 = ((v473 as u64) << 1 as u64)
        as u32;
    let mut v475: u32 = (v474 as u64
        & 90392576 as u64 as u64) as u32;
    let mut v476: u32 = (v473 as u64)
        .wrapping_add(45196349 as u64 as u64) as u32;
    let mut v477: u32 = (v476 as u64).wrapping_sub(v475 as u64)
        as u32;
    let mut v478: u32 = (v477 as u64
        ^ 2358377 as u64 as u64) as u32;
    let mut v479: u32 = ((v478 as u64) << 1 as u64)
        as u32;
    let mut v480: u32 = (v479 as u64
        & 270147720 as u64 as u64) as u32;
    let mut v481: u32 = (v478 as u64)
        .wrapping_add(135073893 as u64 as u64) as u32;
    let mut v482: u32 = (v481 as u64).wrapping_sub(v480 as u64)
        as u32;
    let mut v483: u64 = v482 as u64;
    temari_payload_write_sized::<4>(ctx, v148, v483);
    let mut v485: u64 = temari_payload_read_sized::<1>(ctx, v293);
    let mut v486: u32 = v485 as u32;
    let mut v487: u32 = (v486 as u64
        & 255 as u64 as u64) as u32;
    let mut v488: u32 = (v487 as u64
        ^ 136 as u64 as u64) as u32;
    let mut v489: u32 = ((v488 as u64) << 1 as u64)
        as u32;
    let mut v490: u32 = (v489 as u64
        & 378 as u64 as u64) as u32;
    let mut v491: u32 = (v488 as u64)
        .wrapping_add(348699325 as u64 as u64) as u32;
    let mut v492: u32 = (v491 as u64).wrapping_sub(v490 as u64)
        as u32;
    let mut v493: u32 = (v492 as u64
        ^ 130657845 as u64 as u64) as u32;
    let mut v494: u32 = ((v493 as u64) << 1 as u64)
        as u32;
    let mut v495: u32 = (v494 as u64
        & 33696206 as u64 as u64) as u32;
    let mut v496: u32 = (v493 as u64)
        .wrapping_add(1698018535 as u64 as u64) as u32;
    let mut v497: u32 = (v496 as u64).wrapping_sub(v495 as u64)
        as u32;
    let mut v498: u32 = (v497 as u64
        ^ 1983160519 as u64 as u64) as u32;
    let mut v499: u32 = (v498 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v500: u32 = (v499 as u64
        & 3289372220 as u64 as u64) as u32;
    let mut v501: u32 = (v498 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v502: u32 = (v501 as u64).wrapping_sub(v500 as u64)
        as u32;
    let mut v503: u32 = (v498 as u64)
        .wrapping_mul(2768240640 as u64 as u64) as u32;
    let mut v504: u32 = (v498 as u64)
        .wrapping_mul(167772160 as u64 as u64) as u32;
    let mut v505: u32 = (v504 as u64
        & 536870912 as u64 as u64) as u32;
    let mut v506: u32 = (v503 as u64).wrapping_sub(v505 as u64)
        as u32;
    let mut v507: u64 = v506 as u64;
    let mut v508: u64 = v6
        .wrapping_add(18446744073709550744 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v508, v507);
    let mut v510: u32 = (v471 as u64
        ^ 727242810 as u64 as u64) as u32;
    let mut v511: u32 = (v298 as u64 & v510 as u64) as u32;
    let mut v512: u32 = ((v511 as u64) << 1 as u64)
        as u32;
    let mut v513: u32 = (v512 as u64
        & 78 as u64 as u64) as u32;
    let mut v514: u32 = (v511 as u64)
        .wrapping_add(39 as u64 as u64) as u32;
    let mut v515: u32 = (v514 as u64).wrapping_sub(v513 as u64)
        as u32;
    let mut v516: u32 = (v515 as u64
        & 255 as u64 as u64) as u32;
    let mut v517: u32 = (v516 as u64
        ^ 141 as u64 as u64) as u32;
    let mut v518: u32 = ((v517 as u64) << 1 as u64)
        as u32;
    let mut v519: u32 = (v518 as u64
        & 242 as u64 as u64) as u32;
    let mut v520: u32 = (v517 as u64)
        .wrapping_add(4154338169 as u64 as u64) as u32;
    let mut v521: u32 = (v520 as u64).wrapping_sub(v519 as u64)
        as u32;
    let mut v522: u32 = (v521 as u64
        ^ 1377811443 as u64 as u64) as u32;
    let mut v523: u32 = ((v522 as u64) << 1 as u64)
        as u32;
    let mut v524: u32 = (v523 as u64
        & 1208160728 as u64 as u64) as u32;
    let mut v525: u32 = (v522 as u64)
        .wrapping_add(4098459884 as u64 as u64) as u32;
    let mut v526: u32 = (v525 as u64).wrapping_sub(v524 as u64)
        as u32;
    let mut v527: u32 = (v471 as u64 >> 16 as u64)
        as u32;
    let mut v528: u32 = (v527 as u64
        & 255 as u64 as u64) as u32;
    let mut v529: u32 = (v528 as u64
        ^ 203 as u64 as u64) as u32;
    let mut v530: u32 = ((v529 as u64) << 1 as u64)
        as u32;
    let mut v531: u32 = (v530 as u64
        & 332 as u64 as u64) as u32;
    let mut v532: u32 = (v529 as u64)
        .wrapping_add(4144853158 as u64 as u64) as u32;
    let mut v533: u32 = (v532 as u64).wrapping_sub(v531 as u64)
        as u32;
    let mut v534: u32 = (v533 as u64
        ^ 792572846 as u64 as u64) as u32;
    let mut v535: u32 = ((v534 as u64) << 1 as u64)
        as u32;
    let mut v536: u32 = (v535 as u64
        & 809533716 as u64 as u64) as u32;
    let mut v537: u32 = (v534 as u64)
        .wrapping_add(2606915722 as u64 as u64) as u32;
    let mut v538: u32 = (v537 as u64).wrapping_sub(v536 as u64)
        as u32;
    let mut v539: u32 = (v471 as u64 >> 24 as u64)
        as u32;
    let mut v540: u64 = v470 >> 8 as u64;
    let mut v541: u64 = v540 ^ v470;
    let mut v542: u32 = v541 as u32;
    let mut v543: u32 = (v542 as u64
        & 255 as u64 as u64) as u32;
    let mut v544: u32 = (v543 as u64
        ^ 179 as u64 as u64) as u32;
    let mut v545: u32 = ((v544 as u64) << 1 as u64)
        as u32;
    let mut v546: u32 = (v545 as u64
        & 74 as u64 as u64) as u32;
    let mut v547: u32 = (v544 as u64)
        .wrapping_add(22553893 as u64 as u64) as u32;
    let mut v548: u32 = (v547 as u64).wrapping_sub(v546 as u64)
        as u32;
    let mut v549: u32 = (v548 as u64
        ^ 7873900 as u64 as u64) as u32;
    let mut v550: u32 = ((v549 as u64) << 1 as u64)
        as u32;
    let mut v551: u32 = (v550 as u64
        & 33556420 as u64 as u64) as u32;
    let mut v552: u32 = (v549 as u64)
        .wrapping_add(1904729058 as u64 as u64) as u32;
    let mut v553: u32 = (v552 as u64).wrapping_sub(v551 as u64)
        as u32;
    let mut v554: u64 = temari_payload_read_sized::<8>(ctx, v69);
    let mut v555: u64 = v554 >> 8 as u64;
    let mut v556: u64 = v554 >> 16 as u64;
    let mut v557: u64 = v556 ^ v555;
    let mut v558: u64 = v557 ^ v554;
    let mut v559: u32 = v558 as u32;
    let mut v560: u32 = (v559 as u64
        & 255 as u64 as u64) as u32;
    let mut v561: u32 = (v560 as u64
        ^ 212 as u64 as u64) as u32;
    let mut v562: u32 = ((v561 as u64) << 1 as u64)
        as u32;
    let mut v563: u32 = (v562 as u64
        & 150 as u64 as u64) as u32;
    let mut v564: u32 = (v561 as u64)
        .wrapping_add(3234891 as u64 as u64) as u32;
    let mut v565: u32 = (v564 as u64).wrapping_sub(v563 as u64)
        as u32;
    let mut v566: u32 = (v565 as u64
        ^ 8607755 as u64 as u64) as u32;
    let mut v567: u32 = ((v566 as u64) << 1 as u64)
        as u32;
    let mut v568: u32 = (v567 as u64
        & 21237316 as u64 as u64) as u32;
    let mut v569: u32 = (v566 as u64)
        .wrapping_add(1454257954 as u64 as u64) as u32;
    let mut v570: u32 = (v569 as u64).wrapping_sub(v568 as u64)
        as u32;
    let mut v571: u32 = v554 as u32;
    let mut v572: u32 = (v571 as u64 >> 24 as u64)
        as u32;
    let mut v573: u32 = (v539 as u64 ^ v538 as u64) as u32;
    let mut v574: u32 = (v573 as u64 ^ v553 as u64) as u32;
    let mut v575: u32 = (v574 as u64
        ^ 871725109 as u64 as u64) as u32;
    let mut v576: u32 = (v575 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v577: u32 = (v575 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v578: u32 = (v577 as u64
        & 1277959490 as u64 as u64) as u32;
    let mut v579: u32 = (v576 as u64).wrapping_sub(v578 as u64)
        as u32;
    let mut v580: u32 = (v572 as u64 ^ v570 as u64) as u32;
    let mut v581: u32 = (v580 as u64
        ^ 1444688689 as u64 as u64) as u32;
    let mut v582: u32 = (v581 as u64)
        .wrapping_mul(16843009 as u64 as u64) as u32;
    let mut v583: u32 = (v581 as u64)
        .wrapping_mul(33686018 as u64 as u64) as u32;
    let mut v584: u32 = (v583 as u64
        & 2282636258 as u64 as u64) as u32;
    let mut v585: u32 = (v582 as u64).wrapping_sub(v584 as u64)
        as u32;
    let mut v586: u64 = temari_payload_read_sized::<4>(ctx, v370);
    let mut v587: u32 = v586 as u32;
    let mut v588: u32 = (v587 as u64)
        .wrapping_mul(1905882538 as u64 as u64) as u32;
    let mut v589: u32 = (v588 as u64
        & 1117665928 as u64 as u64) as u32;
    let mut v590: u32 = (v587 as u64)
        .wrapping_mul(2026683093 as u64 as u64) as u32;
    let mut v591: u64 = v6
        .wrapping_add(18446744073709550544 as u64 as u64);
    let mut v592: u64 = temari_payload_read_sized::<4>(ctx, v591);
    let mut v593: u32 = v592 as u32;
    let mut v594: u32 = (v593 as u64
        ^ 466165149 as u64 as u64) as u32;
    let mut v595: u64 = v594 as u64;
    let mut v596: u32 = (v594 as u64)
        .wrapping_mul(1905882538 as u64 as u64) as u32;
    let mut v597: u32 = (v596 as u64
        & 1271548878 as u64 as u64) as u32;
    let mut v598: u32 = (v594 as u64)
        .wrapping_mul(2026683093 as u64 as u64) as u32;
    let mut v599: u64 = v405 >> 40 as u64;
    let mut v600: u32 = v599 as u32;
    let mut v601: u64 = v6
        .wrapping_add(18446744073709550952 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v601, v404);
    let mut v603: u32 = (v600 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v604: u32 = (v603 as u64).wrapping_add(v403 as u64)
        as u32;
    let mut v605: u64 = v604 as u64;
    let mut v606: u32 = (v598 as u64)
        .wrapping_add(635774439 as u64 as u64) as u32;
    let mut v607: u32 = (v606 as u64).wrapping_sub(v597 as u64)
        as u32;
    let mut v608: u64 = v6
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v609: u64 = temari_payload_read_sized::<8>(ctx, v608);
    let mut v610: u32 = v609 as u32;
    let mut v611: u32 = (v590 as u64)
        .wrapping_add(558832964 as u64 as u64) as u32;
    let mut v612: u32 = (v611 as u64).wrapping_sub(v589 as u64)
        as u32;
    let mut v613: u32 = (v612 as u64 ^ v610 as u64) as u32;
    let mut v614: u32 = (v613 as u64 ^ v607 as u64) as u32;
    let mut v615: u64 = v614 as u64;
    temari_payload_write_sized::<8>(ctx, v608, v615);
    let mut v617: u64 = v6
        .wrapping_add(18446744073709550896 as u64 as u64);
    let mut v618: u64 = temari_payload_read_sized::<4>(ctx, v617);
    let mut v619: u32 = v618 as u32;
    let mut v620: u64 = v618
        .wrapping_mul(356632148 as u64 as u64);
    let mut v621: u64 = v620 & 3199671736 as u64 as u64;
    let mut v622: u64 = v6
        .wrapping_add(18446744073709551032 as u64 as u64);
    let mut v623: u64 = temari_payload_read_sized::<4>(ctx, v622);
    let mut v624: u64 = v621.wrapping_add(v623);
    let mut v625: u64 = v618
        .wrapping_mul(178316074 as u64 as u64);
    let mut v626: u64 = v625 ^ 1599835869 as u64 as u64;
    let mut v627: u64 = v624.wrapping_add(v626);
    let mut v628: u64 = v618
        .wrapping_mul(4116651222 as u64 as u64);
    let mut v629: u64 = v628 & 3485465854 as u64 as u64;
    let mut v630: u64 = v627.wrapping_add(v629);
    let mut v631: u64 = v618
        .wrapping_mul(4205809259 as u64 as u64);
    let mut v632: u64 = v631 ^ 3890216575 as u64 as u64;
    let mut v633: u64 = v630.wrapping_add(v632);
    let mut v634: u64 = temari_payload_read_sized::<4>(ctx, v284);
    let mut v635: u64 = v634
        .wrapping_mul(4116651222 as u64 as u64);
    let mut v636: u64 = v635 & 4294440664 as u64 as u64;
    let mut v637: u64 = v633.wrapping_add(v636);
    let mut v638: u64 = v634
        .wrapping_mul(4205809259 as u64 as u64);
    let mut v639: u64 = v638 ^ 2147220332 as u64 as u64;
    let mut v640: u64 = v637.wrapping_add(v639);
    let mut v641: u64 = v640 & 4294967295 as u64 as u64;
    let mut v642: u64 = v6
        .wrapping_add(18446744073709551104 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v642, v641);
    let mut v644: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v645: u64 = temari_payload_read_sized::<8>(ctx, v644);
    let mut v646: u64 = v6
        .wrapping_add(18446744073709551336 as u64 as u64);
    let mut v647: u64 = temari_payload_read_sized::<4>(ctx, v646);
    let mut v648: u64 = v647 ^ v645;
    let mut v649: u32 = v648 as u32;
    let mut v650: u32 = (v579 as u64)
        .wrapping_add(638979745 as u64 as u64) as u32;
    let mut v651: u64 = v650 as u64;
    let mut v652: u32 = (v585 as u64)
        .wrapping_add(1141318129 as u64 as u64) as u32;
    let mut v653: u64 = v652 as u64;
    let mut v654: u64 = v6
        .wrapping_add(18446744073709551000 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v654, v653);
    let mut v656: u64 = v6
        .wrapping_add(18446744073709550888 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v656, v651);
    let mut v658: u32 = (v652 as u64 ^ v650 as u64) as u32;
    let mut v659: u32 = (v658 as u64
        ^ 4135959492 as u64 as u64) as u32;
    let mut v660: u64 = v6
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v661: u64 = temari_payload_read_sized::<8>(ctx, v660);
    let mut v662: u32 = v661 as u32;
    let mut v663: u32 = (v662 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v664: u32 = (v663 as u64).wrapping_add(v659 as u64)
        as u32;
    let mut v665: u32 = (v664 as u64
        ^ 4126604523 as u64 as u64) as u32;
    let mut v666: u32 = (v649 as u64
        ^ 1027660473 as u64 as u64) as u32;
    let mut v667: u32 = (v665 as u64).wrapping_add(v666 as u64)
        as u32;
    let mut v668: u32 = ((v664 as u64) << 1 as u64)
        as u32;
    let mut v669: u32 = (v668 as u64
        & 3958241750 as u64 as u64) as u32;
    let mut v670: u32 = (v667 as u64).wrapping_add(v669 as u64)
        as u32;
    let mut v671: u64 = v670 as u64;
    let mut v672: u64 = v6
        .wrapping_add(18446744073709550288 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v672, v671);
    let mut v674: u32 = (v670 as u64)
        .wrapping_add(168362773 as u64 as u64) as u32;
    let mut v675: u64 = v674 as u64;
    let mut v676: u64 = v6
        .wrapping_add(18446744073709550560 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v676, v675);
    let mut v678: u32 = (v594 as u64)
        .wrapping_mul(1669227986 as u64 as u64) as u32;
    let mut v679: u32 = (v678 as u64
        & 3722313658 as u64 as u64) as u32;
    let mut v680: u64 = v6
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v681: u64 = temari_payload_read_sized::<4>(ctx, v680);
    let mut v682: u32 = v681 as u32;
    let mut v683: u32 = (v594 as u64)
        .wrapping_mul(834613993 as u64 as u64) as u32;
    let mut v684: u32 = (v683 as u64
        ^ 1861156829 as u64 as u64) as u32;
    let mut v685: u32 = (v502 as u64)
        .wrapping_add(1644686110 as u64 as u64) as u32;
    let mut v686: u64 = v685 as u64;
    temari_payload_write_sized::<4>(ctx, v646, v686);
    let mut v688: u32 = (v526 as u64 ^ v685 as u64) as u32;
    let mut v689: u64 = v688 as u64;
    let mut v690: u32 = ((v688 as u64) << 1 as u64)
        as u32;
    let mut v691: u32 = (v690 as u64
        ^ 2557657423 as u64 as u64) as u32;
    let mut v692: u64 = v6
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v693: u64 = temari_payload_read_sized::<8>(ctx, v692);
    let mut v694: u32 = v693 as u32;
    temari_payload_write_sized::<8>(ctx, v293, v689);
    let mut v696: u32 = ((v688 as u64) << 2 as u64)
        as u32;
    let mut v697: u32 = (v696 as u64
        & 4292496852 as u64 as u64) as u32;
    let mut v698: u32 = (v697 as u64
        ^ 3474607424 as u64 as u64) as u32;
    let mut v699: u32 = (v690 as u64
        ^ 2556434522 as u64 as u64) as u32;
    let mut v700: u32 = (v699 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v701: u32 = (v700 as u64
        ^ 1004518295 as u64 as u64) as u32;
    let mut v702: u32 = ((v700 as u64) << 1 as u64)
        as u32;
    let mut v703: u32 = (v702 as u64
        & 2009036588 as u64 as u64) as u32;
    let mut v704: u64 = temari_payload_read_sized::<8>(ctx, v441);
    let mut v705: u64 = v704 << 32 as u64;
    let mut v706: u64 = v705
        .wrapping_add(2461016260608 as u64 as u64);
    let mut v707: u64 = (v706 as i64 >> 29 as u64)
        as u64;
    let mut v708: u64 = v707.wrapping_add(v445);
    let mut v709: u64 = temari_payload_read_sized::<8>(ctx, v708);
    temari_payload_write_sized::<8>(ctx, v381, v709);
    let mut v711: u64 = v709
        .wrapping_add(18446744072898150602 as u64 as u64);
    let mut v712: u64 = v605 << 2 as u64;
    let mut v713: u64 = v711.wrapping_add(v712);
    let mut v714: u64 = temari_payload_read_sized::<4>(ctx, v713);
    let mut v715: u32 = v714 as u32;
    let mut v716: u32 = (v715 as u64
        ^ 4108397917 as u64 as u64) as u32;
    let mut v717: u32 = (v694 as u64)
        .wrapping_add(93710046 as u64 as u64) as u32;
    let mut v718: u32 = (v717 as u64).wrapping_add(v716 as u64)
        as u32;
    let mut v719: u32 = (v718 as u64).wrapping_add(v691 as u64)
        as u32;
    let mut v720: u32 = (v719 as u64).wrapping_add(v698 as u64)
        as u32;
    let mut v721: u32 = (v720 as u64).wrapping_add(v701 as u64)
        as u32;
    let mut v722: u32 = (v721 as u64).wrapping_add(v703 as u64)
        as u32;
    let mut v723: u64 = temari_payload_read_sized::<4>(ctx, v370);
    let mut v724: u32 = v723 as u32;
    let mut v725: u32 = (v724 as u64)
        .wrapping_mul(478255662 as u64 as u64) as u32;
    let mut v726: u32 = (v725 as u64
        & 786295740 as u64 as u64) as u32;
    let mut v727: u64 = v6
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v728: u64 = temari_payload_read_sized::<8>(ctx, v727);
    let mut v729: u32 = v728 as u32;
    let mut v730: u32 = (v729 as u64
        ^ 1091815297 as u64 as u64) as u32;
    let mut v731: u64 = temari_payload_read_sized::<8>(ctx, v276);
    let mut v732: u32 = v731 as u32;
    let mut v733: u32 = (v732 as u64
        ^ 3001857470 as u64 as u64) as u32;
    let mut v734: u32 = (v730 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v735: u32 = (v734 as u64).wrapping_add(v733 as u64)
        as u32;
    let mut v736: u32 = (v735 as u64
        ^ 3938418110 as u64 as u64) as u32;
    let mut v737: u32 = (v736 as u64).wrapping_add(v619 as u64)
        as u32;
    let mut v738: u32 = ((v735 as u64) << 1 as u64)
        as u32;
    let mut v739: u32 = (v738 as u64
        & 3581868924 as u64 as u64) as u32;
    let mut v740: u32 = (v737 as u64).wrapping_add(v739 as u64)
        as u32;
    let mut v741: u64 = v740 as u64;
    temari_payload_write_sized::<8>(ctx, v727, v741);
    let mut v743: u32 = (v740 as u64)
        .wrapping_add(356549186 as u64 as u64) as u32;
    let mut v744: u64 = v743 as u64;
    let mut v745: u64 = v6
        .wrapping_add(18446744073709550568 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v745, v744);
    let mut v747: u32 = (v722 as u64
        ^ 2364524459 as u64 as u64) as u32;
    let mut v748: u32 = ((v722 as u64) << 1 as u64)
        as u32;
    let mut v749: u32 = (v748 as u64
        & 434081622 as u64 as u64) as u32;
    let mut v750: u32 = (v454 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v751: u32 = (v750 as u64
        ^ 4294431213 as u64 as u64) as u32;
    let mut v752: u32 = ((v750 as u64) << 1 as u64)
        as u32;
    let mut v753: u32 = (v752 as u64
        & 4293895130 as u64 as u64) as u32;
    let mut v754: u32 = (v753 as u64).wrapping_add(v751 as u64)
        as u32;
    let mut v755: u32 = (v754 as u64).wrapping_add(v747 as u64)
        as u32;
    let mut v756: u32 = (v755 as u64).wrapping_add(v749 as u64)
        as u32;
    let mut v757: u64 = v756 as u64;
    temari_payload_write_sized::<8>(ctx, v276, v757);
    let mut v759: u32 = (v724 as u64)
        .wrapping_mul(3460353303 as u64 as u64) as u32;
    let mut v760: u32 = (v759 as u64
        ^ 2540631518 as u64 as u64) as u32;
    let mut v761: u32 = (v679 as u64)
        .wrapping_add(2960144007 as u64 as u64) as u32;
    let mut v762: u32 = (v761 as u64).wrapping_add(v684 as u64)
        as u32;
    let mut v763: u32 = (v762 as u64).wrapping_add(v682 as u64)
        as u32;
    let mut v764: u32 = (v763 as u64).wrapping_add(v726 as u64)
        as u32;
    let mut v765: u32 = (v764 as u64).wrapping_add(v760 as u64)
        as u32;
    let mut v766: u64 = v765 as u64;
    temari_payload_write_sized::<8>(ctx, v622, v766);
    let mut v768: u32 = (v666 as u64)
        .wrapping_mul(602206855 as u64 as u64) as u32;
    let mut v769: u32 = (v768 as u64
        ^ 2146655997 as u64 as u64) as u32;
    let mut v770: u32 = (v666 as u64)
        .wrapping_mul(1204413710 as u64 as u64) as u32;
    let mut v771: u32 = (v770 as u64
        & 4293311994 as u64 as u64) as u32;
    let mut v772: u32 = (v771 as u64).wrapping_add(v769 as u64)
        as u32;
    let mut v773: u32 = (v658 as u64
        ^ 159007803 as u64 as u64) as u32;
    let mut v774: u32 = (v773 as u64)
        .wrapping_mul(3090553586 as u64 as u64) as u32;
    let mut v775: u32 = (v774 as u64
        & 3858497396 as u64 as u64) as u32;
    let mut v776: u64 = v6
        .wrapping_add(18446744073709551176 as u64 as u64);
    let mut v777: u64 = temari_payload_read_sized::<8>(ctx, v776);
    let mut v778: u32 = v777 as u32;
    let mut v779: u32 = (v773 as u64)
        .wrapping_mul(3692760441 as u64 as u64) as u32;
    let mut v780: u32 = (v779 as u64
        ^ 1929248698 as u64 as u64) as u32;
    let mut v781: u32 = (v775 as u64)
        .wrapping_add(2365718598 as u64 as u64) as u32;
    let mut v782: u32 = (v781 as u64).wrapping_add(v780 as u64)
        as u32;
    let mut v783: u32 = (v782 as u64).wrapping_add(v778 as u64)
        as u32;
    let mut v784: u32 = (v783 as u64
        ^ 2680422391 as u64 as u64) as u32;
    let mut v785: u32 = (v772 as u64).wrapping_add(v784 as u64)
        as u32;
    let mut v786: u32 = ((v783 as u64) << 1 as u64)
        as u32;
    let mut v787: u32 = (v786 as u64
        & 1065877486 as u64 as u64) as u32;
    let mut v788: u32 = (v785 as u64).wrapping_add(v787 as u64)
        as u32;
    let mut v789: u64 = v788 as u64;
    temari_payload_write_sized::<8>(ctx, v776, v789);
    let mut v791: u64 = v6
        .wrapping_add(18446744073709550760 as u64 as u64);
    let mut v792: u64 = temari_payload_read_sized::<4>(ctx, v791);
    let mut v793: u64 = v792
        .wrapping_mul(395508558 as u64 as u64);
    let mut v794: u64 = v793 & 2009844986 as u64 as u64;
    let mut v795: u64 = v6
        .wrapping_add(18446744073709550832 as u64 as u64);
    let mut v796: u64 = temari_payload_read_sized::<4>(ctx, v795);
    let mut v797: u64 = v794.wrapping_add(v796);
    let mut v798: u64 = v792
        .wrapping_mul(2345237927 as u64 as u64);
    let mut v799: u64 = v798 ^ 1004922493 as u64 as u64;
    let mut v800: u64 = v797.wrapping_add(v799);
    let mut v801: u64 = temari_payload_read_sized::<4>(ctx, v322);
    let mut v802: u64 = v801
        .wrapping_mul(3899458738 as u64 as u64);
    let mut v803: u64 = v802 & 4022326168 as u64 as u64;
    let mut v804: u64 = v800.wrapping_add(v803);
    let mut v805: u64 = v801
        .wrapping_mul(1949729369 as u64 as u64);
    let mut v806: u64 = v805 ^ 4158646732 as u64 as u64;
    let mut v807: u64 = v804.wrapping_add(v806);
    let mut v808: u64 = v807 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v660, v808);
    let mut v810: u64 = temari_payload_read_sized::<4>(ctx, v284);
    let mut v811: u32 = v810 as u32;
    let mut v812: u32 = (v811 as u64)
        .wrapping_mul(3766987282 as u64 as u64) as u32;
    let mut v813: u32 = (v812 as u64
        & 4109270810 as u64 as u64) as u32;
    let mut v814: u64 = v6
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v815: u64 = temari_payload_read_sized::<8>(ctx, v814);
    let mut v816: u32 = v815 as u32;
    let mut v817: u32 = (v816 as u64
        ^ 1384401996 as u64 as u64) as u32;
    let mut v818: u32 = (v811 as u64)
        .wrapping_mul(4030977289 as u64 as u64) as u32;
    let mut v819: u32 = (v818 as u64
        ^ 4202119053 as u64 as u64) as u32;
    let mut v820: u32 = (v813 as u64)
        .wrapping_add(92848243 as u64 as u64) as u32;
    let mut v821: u32 = (v820 as u64).wrapping_add(v817 as u64)
        as u32;
    let mut v822: u32 = (v821 as u64).wrapping_add(v819 as u64)
        as u32;
    let mut v823: u64 = temari_payload_read_sized::<8>(ctx, v388);
    let mut v824: u64 = v823 << 1 as u64;
    let mut v825: u64 = v824 & 2205605370 as u64 as u64;
    let mut v826: u64 = v823.wrapping_sub(v825);
    let mut v827: u64 = v826 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v388, v827);
    let mut v829: u32 = (v619 as u64)
        .wrapping_mul(263990007 as u64 as u64) as u32;
    let mut v830: u32 = (v829 as u64
        ^ 2092294044 as u64 as u64) as u32;
    let mut v831: u32 = (v619 as u64)
        .wrapping_mul(527980014 as u64 as u64) as u32;
    let mut v832: u32 = (v831 as u64
        & 4184588088 as u64 as u64) as u32;
    let mut v833: u32 = (v832 as u64).wrapping_add(v830 as u64)
        as u32;
    let mut v834: u32 = (v822 as u64
        ^ 3956473467 as u64 as u64) as u32;
    let mut v835: u32 = (v833 as u64).wrapping_add(v834 as u64)
        as u32;
    let mut v836: u64 = v6
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v837: u64 = temari_payload_read_sized::<4>(ctx, v836);
    let mut v838: u32 = v837 as u32;
    let mut v839: u32 = (v666 as u64).wrapping_add(v838 as u64)
        as u32;
    let mut v840: u32 = (v839 as u64
        ^ 3053404150 as u64 as u64) as u32;
    let mut v841: u32 = ((v839 as u64) << 1 as u64)
        as u32;
    let mut v842: u32 = (v841 as u64
        & 1811841004 as u64 as u64) as u32;
    let mut v843: u32 = (v840 as u64).wrapping_add(v659 as u64)
        as u32;
    let mut v844: u32 = (v843 as u64).wrapping_add(v842 as u64)
        as u32;
    let mut v845: u32 = ((v844 as u64) << 1 as u64)
        as u32;
    let mut v846: u32 = (v845 as u64)
        .wrapping_add(335642646 as u64 as u64) as u32;
    let mut v847: u32 = (v846 as u64
        & 369702062 as u64 as u64) as u32;
    let mut v848: u32 = ((v822 as u64) << 1 as u64)
        as u32;
    let mut v849: u32 = (v848 as u64
        & 3617979638 as u64 as u64) as u32;
    let mut v850: u32 = (v835 as u64).wrapping_add(v849 as u64)
        as u32;
    let mut v851: u64 = v850 as u64;
    temari_payload_write_sized::<8>(ctx, v814, v851);
    let mut v853: u64 = temari_payload_read_sized::<8>(ctx, v423);
    let mut v854: u32 = v853 as u32;
    let mut v855: u32 = ((v854 as u64) << 2 as u64)
        as u32;
    let mut v856: u32 = (v855 as u64
        ^ 385822800 as u64 as u64) as u32;
    let mut v857: u32 = ((v856 as u64) << 1 as u64)
        as u32;
    let mut v858: u32 = (v857 as u64
        & 3943836680 as u64 as u64) as u32;
    let mut v859: u32 = (v856 as u64)
        .wrapping_add(1971918341 as u64 as u64) as u32;
    let mut v860: u32 = (v859 as u64).wrapping_sub(v858 as u64)
        as u32;
    let mut v861: u64 = v6
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v862: u64 = temari_payload_read_sized::<4>(ctx, v861);
    let mut v863: u64 = v862 ^ v853;
    let mut v864: u32 = v863 as u32;
    let mut v865: u32 = (v860 as u64 ^ v864 as u64) as u32;
    let mut v866: u64 = v865 as u64;
    let mut v867: u64 = v6
        .wrapping_add(18446744073709550784 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v867, v866);
    let mut v869: u64 = v6
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v870: u64 = temari_payload_read_sized::<8>(ctx, v869);
    let mut v871: u32 = v870 as u32;
    let mut v872: u32 = (v871 as u64
        ^ 81466584 as u64 as u64) as u32;
    let mut v873: u32 = (v872 as u64)
        .wrapping_mul(589419421 as u64 as u64) as u32;
    let mut v874: u32 = (v872 as u64)
        .wrapping_mul(1178838842 as u64 as u64) as u32;
    let mut v875: u32 = (v874 as u64
        & 3491390238 as u64 as u64) as u32;
    let mut v876: u32 = (v873 as u64)
        .wrapping_add(1745695119 as u64 as u64) as u32;
    let mut v877: u32 = (v876 as u64).wrapping_sub(v875 as u64)
        as u32;
    let mut v878: u64 = v6
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v879: u64 = temari_payload_read_sized::<4>(ctx, v878);
    let mut v880: u32 = v879 as u32;
    let mut v881: u32 = (v877 as u64 ^ v880 as u64) as u32;
    let mut v882: u64 = v6
        .wrapping_add(18446744073709551400 as u64 as u64);
    let mut v883: u64 = temari_payload_read_sized::<8>(ctx, v882);
    let mut v884: u32 = v883 as u32;
    let mut v885: u32 = (v884 as u64
        ^ 240286916 as u64 as u64) as u32;
    temari_payload_write_sized::<4>(ctx, v591, v595);
    let mut v887: u32 = (v885 as u64 | v594 as u64) as u32;
    let mut v888: u32 = ((v887 as u64) << 1 as u64)
        as u32;
    let mut v889: u32 = (v888 as u64
        & 322287976 as u64 as u64) as u32;
    let mut v890: u32 = (v887 as u64)
        .wrapping_add(161143988 as u64 as u64) as u32;
    let mut v891: u32 = (v890 as u64).wrapping_sub(v889 as u64)
        as u32;
    let mut v892: u32 = (v891 as u64
        ^ 161143988 as u64 as u64) as u32;
    let mut v893: u32 = (v892 as u64)
        .wrapping_mul(589419421 as u64 as u64) as u32;
    let mut v894: u32 = (v892 as u64)
        .wrapping_mul(1178838842 as u64 as u64) as u32;
    let mut v895: u32 = (v894 as u64
        & 3169587342 as u64 as u64) as u32;
    let mut v896: u32 = (v893 as u64)
        .wrapping_add(1584793671 as u64 as u64) as u32;
    let mut v897: u32 = (v896 as u64).wrapping_sub(v895 as u64)
        as u32;
    let mut v898: u32 = (v881 as u64 ^ v897 as u64) as u32;
    let mut v899: u64 = temari_payload_read_sized::<1>(ctx, v401);
    let mut v900: u32 = v899 as u32;
    let mut v901: u32 = (v900 as u64
        & 255 as u64 as u64) as u32;
    let mut v902: u32 = (v901 as u64
        ^ 6 as u64 as u64) as u32;
    let mut v903: u32 = ((v902 as u64) << 1 as u64)
        as u32;
    let mut v904: u32 = (v903 as u64
        & 298 as u64 as u64) as u32;
    let mut v905: u32 = (v902 as u64)
        .wrapping_add(150747541 as u64 as u64) as u32;
    let mut v906: u32 = (v905 as u64).wrapping_sub(v904 as u64)
        as u32;
    let mut v907: u32 = (v906 as u64
        ^ 79542773 as u64 as u64) as u32;
    let mut v908: u32 = ((v907 as u64) << 1 as u64)
        as u32;
    let mut v909: u32 = (v908 as u64
        & 276958448 as u64 as u64) as u32;
    let mut v910: u32 = (v907 as u64)
        .wrapping_add(191829624 as u64 as u64) as u32;
    let mut v911: u32 = (v910 as u64).wrapping_sub(v909 as u64)
        as u32;
    let mut v912: u64 = temari_payload_read_sized::<4>(ctx, v148);
    let mut v913: u32 = v912 as u32;
    let mut v914: u32 = (v913 as u64
        ^ 3894679729 as u64 as u64) as u32;
    let mut v915: u64 = v914 as u64;
    temari_payload_write_sized::<4>(ctx, v148, v915);
    let mut v917: u32 = (v911 as u64
        ^ 120493816 as u64 as u64) as u32;
    let mut v918: u32 = (v917 as u64 | v914 as u64) as u32;
    let mut v919: u32 = ((v918 as u64) << 1 as u64)
        as u32;
    let mut v920: u32 = (v919 as u64
        & 1414816118 as u64 as u64) as u32;
    let mut v921: u32 = (v918 as u64).wrapping_sub(v920 as u64)
        as u32;
    let mut v922: u32 = (v921 as u64)
        .wrapping_add(707408059 as u64 as u64) as u32;
    let mut v923: u64 = v922 as u64;
    let mut v924: u64 = v6
        .wrapping_add(18446744073709549760 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v924, v923);
    let mut v926: u32 = (v922 as u64
        ^ 3587559236 as u64 as u64) as u32;
    let mut v927: u64 = v6
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v928: u64 = temari_payload_read_sized::<8>(ctx, v927);
    let mut v929: u32 = v928 as u32;
    let mut v930: u32 = (v929 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v931: u32 = (v930 as u64).wrapping_add(v926 as u64)
        as u32;
    let mut v932: u64 = temari_payload_read_sized::<8>(ctx, v408);
    let mut v933: u32 = v932 as u32;
    let mut v934: u32 = (v510 as u64 & v933 as u64) as u32;
    let mut v935: u32 = ((v934 as u64) << 1 as u64)
        as u32;
    let mut v936: u32 = (v935 as u64
        & 1328109776 as u64 as u64) as u32;
    let mut v937: u32 = (v934 as u64).wrapping_sub(v936 as u64)
        as u32;
    let mut v938: u32 = (v931 as u64
        ^ 1681628927 as u64 as u64) as u32;
    let mut v939: u64 = temari_payload_read_sized::<8>(ctx, v304);
    let mut v940: u32 = v939 as u32;
    let mut v941: u32 = (v940 as u64
        ^ 3413242105 as u64 as u64) as u32;
    let mut v942: u32 = ((v931 as u64) << 1 as u64)
        as u32;
    let mut v943: u32 = (v942 as u64
        & 3363257854 as u64 as u64) as u32;
    let mut v944: u32 = (v941 as u64)
        .wrapping_add(2613338369 as u64 as u64) as u32;
    let mut v945: u32 = (v944 as u64).wrapping_add(v938 as u64)
        as u32;
    let mut v946: u32 = (v945 as u64).wrapping_add(v943 as u64)
        as u32;
    let mut v947: u64 = v946 as u64;
    temari_payload_write_sized::<8>(ctx, v927, v947);
    let mut v949: u32 = (v510 as u64).wrapping_add(v933 as u64)
        as u32;
    let mut v950: u32 = (v949 as u64
        ^ 3411017051 as u64 as u64) as u32;
    let mut v951: u32 = ((v949 as u64) << 1 as u64)
        as u32;
    let mut v952: u32 = (v951 as u64
        & 2527066806 as u64 as u64) as u32;
    let mut v953: u32 = (v952 as u64).wrapping_add(v950 as u64)
        as u32;
    let mut v954: u32 = ((v937 as u64) << 1 as u64)
        as u32;
    let mut v955: u32 = (v954 as u64)
        .wrapping_add(3475593424 as u64 as u64) as u32;
    let mut v956: u32 = (v955 as u64
        ^ 819373870 as u64 as u64) as u32;
    let mut v957: u32 = (v956 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v958: u32 = (v957 as u64
        ^ 3221153774 as u64 as u64) as u32;
    let mut v959: u32 = (v953 as u64).wrapping_add(v958 as u64)
        as u32;
    let mut v960: u32 = ((v957 as u64) << 1 as u64)
        as u32;
    let mut v961: u32 = (v960 as u64
        & 2147340252 as u64 as u64) as u32;
    let mut v962: u32 = (v959 as u64).wrapping_add(v961 as u64)
        as u32;
    let mut v963: u64 = v962 as u64;
    let mut v964: u64 = v6
        .wrapping_add(18446744073709550192 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v964, v963);
    let mut v966: u32 = (v962 as u64)
        .wrapping_add(4042499599 as u64 as u64) as u32;
    let mut v967: u64 = v966 as u64;
    temari_payload_write_sized::<4>(ctx, v795, v967);
    let mut v969: u64 = temari_payload_read_sized::<8>(ctx, v411);
    let mut v970: u64 = v969 >> 40 as u64;
    let mut v971: u64 = v970
        .wrapping_mul(4294967039 as u64 as u64);
    let mut v972: u64 = v971.wrapping_add(v932);
    let mut v973: u64 = temari_payload_read_sized::<8>(ctx, v418);
    let mut v974: u64 = v973 >> 40 as u64;
    let mut v975: u64 = v974
        .wrapping_mul(4294967039 as u64 as u64);
    let mut v976: u64 = temari_payload_read_sized::<8>(ctx, v415);
    let mut v977: u64 = v975.wrapping_add(v976);
    let mut v978: u64 = temari_payload_read_sized::<8>(ctx, v441);
    let mut v979: u64 = v978 << 32 as u64;
    let mut v980: u64 = v979
        .wrapping_add(18446742939838185472 as u64 as u64);
    let mut v981: u64 = (v980 as i64 >> 29 as u64)
        as u64;
    let mut v982: u64 = v981.wrapping_add(v445);
    let mut v983: u64 = temari_payload_read_sized::<8>(ctx, v982);
    temari_payload_write_sized::<8>(ctx, v882, v983);
    let mut v985: u64 = v983
        .wrapping_add(18446744071848121425 as u64 as u64);
    let mut v986: u64 = v972 << 2 as u64;
    let mut v987: u64 = v986 & 17179869180 as u64 as u64;
    let mut v988: u64 = v985.wrapping_add(v987);
    let mut v989: u64 = temari_payload_read_sized::<4>(ctx, v988);
    let mut v990: u32 = v989 as u32;
    let mut v991: u32 = (v990 as u64
        ^ 4170927646 as u64 as u64) as u32;
    let mut v992: u32 = (v991 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v993: u32 = (v992 as u64
        ^ 2079030271 as u64 as u64) as u32;
    let mut v994: u64 = v6
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v995: u64 = temari_payload_read_sized::<8>(ctx, v994);
    let mut v996: u32 = v995 as u32;
    let mut v997: u32 = (v996 as u64
        ^ 658480777 as u64 as u64) as u32;
    let mut v998: u32 = ((v992 as u64) << 1 as u64)
        as u32;
    let mut v999: u32 = (v998 as u64
        & 4158060542 as u64 as u64) as u32;
    let mut v1000: u32 = (v997 as u64)
        .wrapping_add(2215937025 as u64 as u64) as u32;
    let mut v1001: u32 = (v1000 as u64).wrapping_add(v993 as u64)
        as u32;
    let mut v1002: u32 = (v1001 as u64).wrapping_add(v999 as u64)
        as u32;
    let mut v1003: u64 = temari_payload_read_sized::<8>(ctx, v421);
    let mut v1004: u64 = v1003 >> 40 as u64;
    let mut v1005: u64 = v1004
        .wrapping_mul(4294967039 as u64 as u64);
    let mut v1006: u64 = temari_payload_read_sized::<8>(ctx, v397);
    let mut v1007: u64 = v1005.wrapping_add(v1006);
    let mut v1008: u64 = v977 << 2 as u64;
    let mut v1009: u64 = v1008
        & 17179869180 as u64 as u64;
    let mut v1010: u64 = v1009.wrapping_add(v985);
    let mut v1011: u64 = temari_payload_read_sized::<4>(ctx, v1010);
    let mut v1012: u32 = v1011 as u32;
    let mut v1013: u32 = (v1012 as u64
        ^ 124039649 as u64 as u64) as u32;
    let mut v1014: u32 = (v1002 as u64
        ^ 2138278879 as u64 as u64) as u32;
    let mut v1015: u32 = ((v1002 as u64) << 1 as u64)
        as u32;
    let mut v1016: u32 = (v1015 as u64
        & 4276557758 as u64 as u64) as u32;
    let mut v1017: u32 = (v1013 as u64)
        .wrapping_add(2156688417 as u64 as u64) as u32;
    let mut v1018: u32 = (v1017 as u64).wrapping_add(v1014 as u64)
        as u32;
    let mut v1019: u32 = (v1018 as u64).wrapping_add(v1016 as u64)
        as u32;
    let mut v1020: u64 = v1019 as u64;
    temari_payload_write_sized::<8>(ctx, v692, v1020);
    let mut v1022: u64 = temari_payload_read_sized::<8>(ctx, v430);
    let mut v1023: u64 = v1022 >> 40 as u64;
    let mut v1024: u32 = v1023 as u32;
    let mut v1025: u64 = temari_payload_read_sized::<8>(ctx, v427);
    let mut v1026: u32 = v1025 as u32;
    let mut v1027: u32 = (v1024 as u64)
        .wrapping_mul(4294967039 as u64 as u64) as u32;
    let mut v1028: u32 = (v1027 as u64).wrapping_add(v1026 as u64)
        as u32;
    let mut v1029: u32 = ((v1028 as u64) << 1 as u64)
        as u32;
    let mut v1030: u32 = (v1029 as u64
        & 122 as u64 as u64) as u32;
    let mut v1031: u32 = (v1028 as u64).wrapping_sub(v1030 as u64)
        as u32;
    let mut v1032: u64 = temari_payload_read_sized::<4>(ctx, v148);
    let mut v1033: u32 = v1032 as u32;
    let mut v1034: u32 = (v917 as u64).wrapping_add(v1033 as u64)
        as u32;
    let mut v1035: u32 = ((v1034 as u64) << 1 as u64)
        as u32;
    let mut v1036: u32 = (v1035 as u64
        & 701114388 as u64 as u64) as u32;
    let mut v1037: u32 = (v1034 as u64).wrapping_sub(v1036 as u64)
        as u32;
    let mut v1038: u64 = temari_payload_read_sized::<8>(ctx, v381);
    let mut v1039: u64 = v1007 << 2 as u64;
    let mut v1040: u64 = v1039
        & 17179869180 as u64 as u64;
    let mut v1041: u64 = v1040
        .wrapping_add(18446744072898150602 as u64 as u64);
    let mut v1042: u64 = v1041.wrapping_add(v1038);
    let mut v1043: u64 = temari_payload_read_sized::<4>(ctx, v1042);
    let mut v1044: u32 = v1043 as u32;
    let mut v1045: u32 = (v1044 as u64
        ^ 4108397917 as u64 as u64) as u32;
    let mut v1046: u64 = v6
        .wrapping_add(18446744073709551456 as u64 as u64);
    let mut v1047: u64 = temari_payload_read_sized::<8>(ctx, v1046);
    let mut v1048: u32 = v1047 as u32;
    let mut v1049: u32 = (v1048 as u64
        ^ 556804731 as u64 as u64) as u32;
    let mut v1050: u32 = (v1049 as u64).wrapping_add(v1045 as u64)
        as u32;
    let mut v1051: u32 = (v1031 as u64)
        .wrapping_add(604018237 as u64 as u64) as u32;
    let mut v1052: u32 = (v1051 as u64
        ^ 604018237 as u64 as u64) as u32;
    let mut v1053: u64 = v1052 as u64;
    let mut v1054: u32 = ((v1052 as u64) << 1 as u64)
        as u32;
    let mut v1055: u32 = (v1054 as u64)
        .wrapping_add(1927980980 as u64 as u64) as u32;
    let mut v1056: u32 = (v1055 as u64
        & 2091052548 as u64 as u64) as u32;
    let mut v1057: u32 = (v1052 as u64)
        .wrapping_add(3083258588 as u64 as u64) as u32;
    let mut v1058: u32 = (v1057 as u64).wrapping_sub(v1056 as u64)
        as u32;
    let mut v1059: u64 = v979
        .wrapping_add(18446743751587004416 as u64 as u64);
    let mut v1060: u64 = (v1059 as i64 >> 29 as u64)
        as u64;
    let mut v1061: u64 = v1060.wrapping_add(v445);
    let mut v1062: u64 = temari_payload_read_sized::<8>(ctx, v1061);
    let mut v1063: u64 = v1062
        .wrapping_add(18446744072085224786 as u64 as u64);
    let mut v1064: u64 = v1053 << 2 as u64;
    let mut v1065: u64 = v1063.wrapping_add(v1064);
    let mut v1066: u64 = temari_payload_read_sized::<4>(ctx, v1065);
    let mut v1067: u32 = v1066 as u32;
    let mut v1068: u32 = (v1050 as u64
        ^ 3489525503 as u64 as u64) as u32;
    let mut v1069: u32 = ((v1050 as u64) << 1 as u64)
        as u32;
    let mut v1070: u32 = (v1069 as u64
        & 2684083710 as u64 as u64) as u32;
    let mut v1071: u32 = (v1070 as u64).wrapping_add(v1068 as u64)
        as u32;
    let mut v1072: u32 = (v1058 as u64 ^ v1067 as u64) as u32;
    let mut v1073: u32 = (v1072 as u64 ^ v1051 as u64) as u32;
    let mut v1074: u32 = (v1073 as u64
        ^ 4185377566 as u64 as u64) as u32;
    let mut v1075: u32 = (v1074 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v1076: u32 = (v1075 as u64
        ^ 3481270015 as u64 as u64) as u32;
    let mut v1077: u32 = (v1071 as u64).wrapping_add(v1076 as u64)
        as u32;
    let mut v1078: u32 = ((v1075 as u64) << 1 as u64)
        as u32;
    let mut v1079: u32 = (v1078 as u64
        & 2667572734 as u64 as u64) as u32;
    let mut v1080: u32 = (v1077 as u64).wrapping_add(v1079 as u64)
        as u32;
    let mut v1081: u64 = v1080 as u64;
    temari_payload_write_sized::<8>(ctx, v994, v1081);
    let mut v1083: u64 = v939 << 3 as u64;
    let mut v1084: u64 = v1083 & 4294967288 as u64 as u64;
    let mut v1085: u64 = v1084 ^ 1536133064 as u64 as u64;
    let mut v1086: u64 = v1085 << 1 as u64;
    let mut v1087: u64 = v1086 & 4027582704 as u64 as u64;
    let mut v1088: u64 = v1085.wrapping_sub(v1087);
    let mut v1089: u32 = v1088 as u32;
    let mut v1090: u32 = (v1089 as u64)
        .wrapping_add(2013791357 as u64 as u64) as u32;
    let mut v1091: u32 = (v888 as u64
        & 3707091316 as u64 as u64) as u32;
    let mut v1092: u32 = (v887 as u64).wrapping_sub(v1091 as u64)
        as u32;
    let mut v1093: u32 = (v1092 as u64)
        .wrapping_add(1853545658 as u64 as u64) as u32;
    let mut v1094: u64 = v1093 as u64;
    temari_payload_write_sized::<8>(ctx, v148, v1094);
    let mut v1096: u32 = ((v1093 as u64) << 2 as u64)
        as u32;
    let mut v1097: u32 = (v1096 as u64
        ^ 3119215336 as u64 as u64) as u32;
    let mut v1098: u32 = ((v1097 as u64) << 1 as u64)
        as u32;
    let mut v1099: u32 = (v1098 as u64
        & 1917211248 as u64 as u64) as u32;
    let mut v1100: u32 = (v1097 as u64)
        .wrapping_add(958605627 as u64 as u64) as u32;
    let mut v1101: u32 = (v1100 as u64).wrapping_sub(v1099 as u64)
        as u32;
    let mut v1102: u64 = v1101 as u64;
    temari_payload_write_sized::<4>(ctx, v644, v1102);
    let mut v1104: u64 = temari_payload_read_sized::<8>(ctx, v869);
    let mut v1105: u64 = v1104 << 2 as u64;
    let mut v1106: u64 = v1105 & 4294967292 as u64 as u64;
    let mut v1107: u64 = v1106 ^ 325866336 as u64 as u64;
    let mut v1108: u64 = v1107 << 1 as u64;
    let mut v1109: u64 = v1108 & 3523463296 as u64 as u64;
    let mut v1110: u64 = v1107
        .wrapping_add(1761731651 as u64 as u64);
    let mut v1111: u64 = v1110.wrapping_sub(v1109);
    let mut v1112: u64 = v1111 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v1046, v1112);
    let mut v1114: u64 = v932
        .wrapping_mul(1594368321 as u64 as u64);
    let mut v1115: u64 = v932
        .wrapping_mul(3188736642 as u64 as u64);
    let mut v1116: u64 = v1114 ^ 4159499122 as u64 as u64;
    let mut v1117: u64 = v1115 & 4024030948 as u64 as u64;
    let mut v1118: u64 = v1117.wrapping_add(v1116);
    let mut v1119: u64 = temari_payload_read_sized::<8>(ctx, v415);
    let mut v1120: u32 = v1119 as u32;
    let mut v1121: u32 = (v1120 as u64)
        .wrapping_mul(2700598975 as u64 as u64) as u32;
    let mut v1122: u32 = (v1120 as u64)
        .wrapping_mul(1106230654 as u64 as u64) as u32;
    let mut v1123: u32 = (v1121 as u64
        ^ 4018142579 as u64 as u64) as u32;
    let mut v1124: u32 = (v1122 as u64
        & 3741317862 as u64 as u64) as u32;
    let mut v1125: u32 = (v1124 as u64).wrapping_add(v1123 as u64)
        as u32;
    let mut v1126: u32 = (v844 as u64)
        .wrapping_add(1426414178 as u64 as u64) as u32;
    let mut v1127: u32 = (v1126 as u64).wrapping_sub(v847 as u64)
        as u32;
    let mut v1128: u64 = temari_payload_read_sized::<4>(ctx, v331);
    let mut v1129: u32 = v1128 as u32;
    let mut v1130: u64 = temari_payload_read_sized::<4>(ctx, v379);
    let mut v1131: u32 = v1130 as u32;
    let mut v1132: u32 = (v1131 as u64
        ^ 3070605703 as u64 as u64) as u32;
    let mut v1133: u64 = v1132 as u64;
    let mut v1134: u64 = v6
        .wrapping_add(18446744073709549720 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v1134, v1133);
    let mut v1136: u64 = v1130 ^ v1128;
    let mut v1137: u32 = v1136 as u32;
    let mut v1138: u32 = (v1137 as u64 >> 2 as u64)
        as u32;
    let mut v1139: u32 = (v1127 as u64 ^ v1129 as u64) as u32;
    let mut v1140: u32 = (v1139 as u64 ^ v1138 as u64) as u32;
    let mut v1141: u32 = (v1140 as u64 ^ v1132 as u64) as u32;
    let mut v1142: u32 = (v1141 as u64
        ^ 2886132161 as u64 as u64) as u32;
    let mut v1143: u32 = v1118 as u32;
    let mut v1144: u32 = (v1143 as u64)
        .wrapping_add(135468174 as u64 as u64) as u32;
    let mut v1145: u32 = (v1144 as u64).wrapping_add(v1142 as u64)
        as u32;
    let mut v1146: u32 = (v1145 as u64
        ^ 1474228166 as u64 as u64) as u32;
    let mut v1147: u32 = (v1125 as u64).wrapping_add(v1146 as u64)
        as u32;
    let mut v1148: u32 = (v940 as u64
        ^ 3471313867 as u64 as u64) as u32;
    let mut v1149: u64 = v1148 as u64;
    temari_payload_write_sized::<4>(ctx, v397, v1149);
    let mut v1151: u32 = (v898 as u64 ^ v1090 as u64) as u32;
    let mut v1152: u32 = (v1151 as u64 ^ v1148 as u64) as u32;
    let mut v1153: u64 = v1152 as u64;
    temari_payload_write_sized::<4>(ctx, v379, v1153);
    let mut v1155: u32 = ((v1145 as u64) << 1 as u64)
        as u32;
    let mut v1156: u32 = (v1155 as u64
        & 2948456332 as u64 as u64) as u32;
    let mut v1157: u32 = (v1147 as u64).wrapping_add(v1156 as u64)
        as u32;
    let mut v1158: u64 = v1157 as u64;
    temari_payload_write_sized::<8>(ctx, v836, v1158);
    let mut v1160: u64 = temari_payload_read_sized::<8>(ctx, v508);
    let mut v1161: u32 = v1160 as u32;
    let mut v1162: u32 = (v1161 as u64)
        .wrapping_add(280644730 as u64 as u64) as u32;
    let mut v1163: u32 = (v1162 as u64
        ^ 280644730 as u64 as u64) as u32;
    let mut v1164: u64 = temari_payload_read_sized::<8>(ctx, v69);
    let mut v1165: u32 = v1164 as u32;
    let mut v1166: u32 = (v1165 as u64
        ^ 10974418 as u64 as u64) as u32;
    let mut v1167: u32 = (v1163 as u64 & v1166 as u64) as u32;
    let mut v1168: u64 = temari_payload_read_sized::<8>(ctx, v460);
    let mut v1169: u32 = v1168 as u32;
    let mut v1170: u32 = (v1169 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v1171: u32 = (v1170 as u64
        ^ 3287154463 as u64 as u64) as u32;
    let mut v1172: u64 = v6
        .wrapping_add(18446744073709551464 as u64 as u64);
    let mut v1173: u64 = temari_payload_read_sized::<8>(ctx, v1172);
    let mut v1174: u32 = v1173 as u32;
    let mut v1175: u32 = (v1174 as u64
        ^ 1844555611 as u64 as u64) as u32;
    let mut v1176: u32 = ((v1170 as u64) << 1 as u64)
        as u32;
    let mut v1177: u32 = (v1176 as u64
        & 2279341630 as u64 as u64) as u32;
    let mut v1178: u32 = (v1171 as u64)
        .wrapping_add(1007812833 as u64 as u64) as u32;
    let mut v1179: u32 = (v1178 as u64).wrapping_add(v1175 as u64)
        as u32;
    let mut v1180: u32 = (v1179 as u64).wrapping_add(v1177 as u64)
        as u32;
    let mut v1181: u32 = (v887 as u64
        ^ 4225644319 as u64 as u64) as u32;
    let mut v1182: u64 = v6
        .wrapping_add(18446744073709551496 as u64 as u64);
    let mut v1183: u64 = temari_payload_read_sized::<8>(ctx, v1182);
    let mut v1184: u32 = v1183 as u32;
    let mut v1185: u32 = (v1184 as u64
        ^ 1743338376 as u64 as u64) as u32;
    let mut v1186: u32 = (v888 as u64
        & 4156321342 as u64 as u64) as u32;
    let mut v1187: u32 = (v1181 as u64)
        .wrapping_add(69322977 as u64 as u64) as u32;
    let mut v1188: u32 = (v1187 as u64).wrapping_add(v1186 as u64)
        as u32;
    let mut v1189: u32 = (v1188 as u64).wrapping_add(v1185 as u64)
        as u32;
    let mut v1190: u64 = temari_payload_read_sized::<8>(ctx, v381);
    let mut v1191: u64 = v1190
        .wrapping_add(18446744072898150602 as u64 as u64);
    let mut v1192: u64 = v1191.wrapping_add(v1064);
    let mut v1193: u64 = temari_payload_read_sized::<4>(ctx, v1192);
    let mut v1194: u32 = v1193 as u32;
    let mut v1195: u32 = (v1194 as u64
        ^ 4108397917 as u64 as u64) as u32;
    let mut v1196: u32 = (v1180 as u64
        ^ 3116212087 as u64 as u64) as u32;
    let mut v1197: u32 = ((v1180 as u64) << 1 as u64)
        as u32;
    let mut v1198: u32 = (v1197 as u64
        & 1937456878 as u64 as u64) as u32;
    let mut v1199: u32 = (v1195 as u64)
        .wrapping_add(1178755209 as u64 as u64) as u32;
    let mut v1200: u32 = (v1199 as u64).wrapping_add(v1196 as u64)
        as u32;
    let mut v1201: u32 = (v1200 as u64).wrapping_add(v1198 as u64)
        as u32;
    let mut v1202: u64 = v1201 as u64;
    let mut v1203: u32 = (v1189 as u64
        ^ 1602146540 as u64 as u64) as u32;
    let mut v1204: u64 = temari_payload_read_sized::<8>(ctx, v869);
    let mut v1205: u32 = v1204 as u32;
    let mut v1206: u32 = (v1205 as u64
        ^ 4213500711 as u64 as u64) as u32;
    let mut v1207: u32 = (v1203 as u64).wrapping_add(v1206 as u64)
        as u32;
    let mut v1208: u32 = ((v1189 as u64) << 1 as u64)
        as u32;
    let mut v1209: u32 = (v1208 as u64
        & 3204293080 as u64 as u64) as u32;
    let mut v1210: u32 = (v1207 as u64).wrapping_add(v1209 as u64)
        as u32;
    let mut v1211: u64 = v1210 as u64;
    let mut v1212: u64 = v1128 << 32 as u64;
    let mut v1213: u64 = (v1212 as i64 >> 32 as u64)
        as u64;
    let mut v1214: u64 = v1213
        ^ 18446744073120997480 as u64 as u64;
    let mut v1215: u64 = v1214
        .wrapping_mul(763989166 as u64 as u64);
    let mut v1216: u64 = v1215 & 998959994 as u64 as u64;
    let mut v1217: u64 = v1214
        .wrapping_mul(2529478231 as u64 as u64);
    let mut v1218: u64 = v1217.wrapping_sub(v1216);
    let mut v1219: u32 = v1214 as u32;
    let mut v1220: u32 = (v1219 as u64)
        .wrapping_mul(3327590400 as u64 as u64) as u32;
    let mut v1221: u32 = (v1219 as u64)
        .wrapping_mul(212729856 as u64 as u64) as u32;
    let mut v1222: u32 = (v1221 as u64
        & 853671936 as u64 as u64) as u32;
    let mut v1223: u64 = v6
        .wrapping_add(18446744073709550856 as u64 as u64);
    let mut v1224: u64 = temari_payload_read_sized::<4>(ctx, v1223);
    let mut v1225: u64 = temari_payload_read_sized::<4>(ctx, v423);
    let mut v1226: u64 = temari_payload_read_sized::<4>(ctx, v1046);
    let mut v1227: u64 = temari_payload_read_sized::<4>(ctx, v148);
    let mut v1228: u64 = temari_payload_read_sized::<4>(ctx, v644);
    let mut v1229: u64 = v1224 ^ v1225;
    let mut v1230: u64 = v1229 ^ v1226;
    let mut v1231: u64 = v1230 ^ v1227;
    let mut v1232: u64 = v1231 ^ v1228;
    let mut v1233: u64 = v1232 ^ v1204;
    let mut v1234: u64 = v1233 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v1223, v1234);
    let mut v1236: u64 = v6
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v1237: u64 = temari_payload_read_sized::<8>(ctx, v1236);
    let mut v1238: u32 = (v1220 as u64)
        .wrapping_add(426865724 as u64 as u64) as u32;
    let mut v1239: u32 = (v1238 as u64).wrapping_sub(v1222 as u64)
        as u32;
    let mut v1240: u32 = v1218 as u32;
    let mut v1241: u32 = (v1240 as u64)
        .wrapping_add(499479997 as u64 as u64) as u32;
    let mut v1242: u32 = (v1241 as u64 >> 16 as u64)
        as u32;
    let mut v1243: u32 = (v1239 as u64
        ^ 426865724 as u64 as u64) as u32;
    let mut v1244: u32 = (v1242 as u64 | v1243 as u64) as u32;
    let mut v1245: u32 = (v1244 as u64
        ^ 7621 as u64 as u64) as u32;
    let mut v1246: u32 = ((v1245 as u64) << 1 as u64)
        as u32;
    let mut v1247: u32 = (v1246 as u64
        & 2823363242 as u64 as u64) as u32;
    let mut v1248: u32 = (v1245 as u64)
        .wrapping_add(1411681621 as u64 as u64) as u32;
    let mut v1249: u32 = (v1248 as u64).wrapping_sub(v1247 as u64)
        as u32;
    let mut v1250: u64 = v1249 as u64;
    temari_payload_write_sized::<4>(ctx, v460, v1250);
    let mut v1252: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v1253: u64 = temari_payload_read_sized::<4>(ctx, v1252);
    let mut v1254: u32 = v1253 as u32;
    let mut v1255: u8 = ((v1254 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    if v1255 != 0 {
        v1257 = 9223372036858766919 as u64 as u64;
    } else {
        let mut v1259: u32 = v1237 as u32;
        let mut v1260: u32 = (v1259 as u64
            ^ 2716215158 as u64 as u64) as u32;
        let mut v1261: u32 = (v1260 as u64)
            .wrapping_mul(2189955641 as u64 as u64)
            as u32;
        let mut v1262: u32 = (v1260 as u64)
            .wrapping_mul(84943986 as u64 as u64) as u32;
        let mut v1263: u32 = (v1262 as u64
            & 4053975772 as u64 as u64) as u32;
        let mut v1264: u32 = (v1166 as u64)
            .wrapping_mul(2189955641 as u64 as u64)
            as u32;
        let mut v1265: u32 = (v1166 as u64)
            .wrapping_mul(84943986 as u64 as u64) as u32;
        let mut v1266: u32 = (v1265 as u64
            & 1423788694 as u64 as u64) as u32;
        let mut v1267: u32 = (3859954644 as u64 as u64)
            .wrapping_rem(v1254 as u64) as u32;
        let mut v1268: u64 = v1267 as u64;
        let mut v1269: u64 = v6
            .wrapping_add(18446744073709546456 as u64 as u64);
        let mut v1270: u64 = temari_payload_read_sized::<8>(ctx, v1269);
        let mut v1271: u64 = v1268 << 3 as u64;
        let mut v1272: u64 = v1271.wrapping_add(v1270);
        let mut v1273: u64 = temari_payload_read_sized::<8>(ctx, v1272);
        let mut v1274: u32 = (v1264 as u64)
            .wrapping_add(711894347 as u64 as u64) as u32;
        let mut v1275: u32 = (v1274 as u64).wrapping_sub(v1266 as u64)
            as u32;
        let mut v1276: u32 = (v1261 as u64)
            .wrapping_add(2026987886 as u64 as u64)
            as u32;
        let mut v1277: u32 = (v1276 as u64).wrapping_sub(v1263 as u64)
            as u32;
        let mut v1278: u32 = (v1277 as u64 ^ v1275 as u64) as u32;
        let mut v1279: u64 = v1278 as u64;
        temari_payload_write_sized::<4>(ctx, v331, v1279);
        let mut v1281: u64 = v6
            .wrapping_add(18446744073709550792 as u64 as u64);
        let mut v1282: u64 = temari_payload_read_sized::<8>(ctx, v1281);
        let mut v1283: u8 = ((v1282 == 0 as u64 as u64)
            as i32 as u8 as u64
            & 1 as u64) as u8;
        if v1283 != 0 {
            v1257 = 9223372036858767037 as u64 as u64;
        } else {
            let mut v1285: u64 = v1273
                ^ 289360691352306692 as u64 as u64;
            let mut v1286: u64 = v1285
                .wrapping_add(2804918185 as u64 as u64);
            let mut v1287: u64 = v1286
                ^ 9168765576764811251 as u64 as u64;
            let mut v1288: u64 = v1286 << 1 as u64;
            let mut v1289: u64 = v1288
                & 18337531153529622502 as u64 as u64;
            let mut v1290: u64 = v1287
                .wrapping_add(
                    9277978496944740365 as u64 as u64,
                );
            let mut v1291: u64 = v1290.wrapping_add(v1289);
            let mut v1292: u64 = v1291.wrapping_rem(v1282);
            let mut v1293: u64 = v1292 << 3 as u64;
            let mut v1294: u64 = v1293.wrapping_add(v1270);
            let mut v1295: u64 = temari_payload_read_sized::<8>(ctx, v1294);
            let mut v1296: u64 = v1295
                ^ 289360691352306692 as u64 as u64;
            let mut v1297: u64 = v1296
                .wrapping_add(2110984877 as u64 as u64);
            let mut v1298: u64 = v1297
                ^ 7734201428514389439 as u64 as u64;
            let mut v1299: u64 = v1297 << 1 as u64;
            let mut v1300: u64 = v1299
                & 15468402857028778878 as u64 as u64;
            let mut v1301: u64 = v1298
                .wrapping_add(
                    10712542645195162177 as u64 as u64,
                );
            let mut v1302: u64 = v1301.wrapping_add(v1300);
            let mut v1303: u64 = v1302.wrapping_rem(v1282);
            let mut v1304: u64 = v1303 << 3 as u64;
            let mut v1305: u64 = v1304.wrapping_add(v1270);
            let mut v1306: u64 = temari_payload_read_sized::<8>(ctx, v1305);
            let mut v1307: u64 = v1306
                ^ 289360691352306692 as u64 as u64;
            let mut v1308: u64 = v1307
                .wrapping_add(1722258706 as u64 as u64);
            let mut v1309: u64 = v1308
                ^ 6826813769183573999 as u64 as u64;
            let mut v1310: u64 = v1308 << 1 as u64;
            let mut v1311: u64 = v1310
                & 13653627538367147998 as u64 as u64;
            let mut v1312: u64 = v1309
                .wrapping_add(
                    11619930304525977617 as u64 as u64,
                );
            let mut v1313: u64 = v1312.wrapping_add(v1311);
            let mut v1314: u64 = v1313.wrapping_rem(v1282);
            temari_payload_write_sized::<8>(ctx, v878, v1270);
            let mut v1316: u64 = v1314 << 3 as u64;
            let mut v1317: u64 = v1316.wrapping_add(v1270);
            let mut v1318: u64 = temari_payload_read_sized::<8>(ctx, v1317);
            let mut v1319: u64 = v1318
                ^ 289360691352306692 as u64 as u64;
            let mut v1320: u64 = v1319
                .wrapping_add(834037788 as u64 as u64);
            let mut v1321: u64 = v1320
                ^ 18404291379936099790 as u64 as u64;
            let mut v1322: u64 = v1320 << 1 as u64;
            let mut v1323: u64 = v1322
                & 18361838686162647964 as u64 as u64;
            let mut v1324: u64 = v1321
                .wrapping_add(42452693773451826 as u64 as u64);
            let mut v1325: u64 = v1324.wrapping_add(v1323);
            let mut v1326: u64 = v1325.wrapping_rem(v1282);
            let mut v1327: u32 = v1326 as u32;
            let mut v1328: u32 = ((v1327 as u64)
                << 1 as u64) as u32;
            let mut v1329: u32 = (v1328 as u64
                & 192670684 as u64 as u64) as u32;
            let mut v1330: u32 = (v1327 as u64).wrapping_sub(v1329 as u64)
                as u32;
            let mut v1331: u32 = (v1330 as u64)
                .wrapping_add(96335342 as u64 as u64)
                as u32;
            let mut v1332: u32 = (v1331 as u64
                ^ 2077106753 as u64 as u64) as u32;
            let mut v1333: u32 = ((v1330 as u64)
                << 1 as u64) as u32;
            let mut v1334: u32 = (v1333 as u64)
                .wrapping_add(192670684 as u64 as u64)
                as u32;
            let mut v1335: u32 = (v1334 as u64
                & 4243042142 as u64 as u64) as u32;
            let mut v1336: u32 = (v1335 as u64
                ^ 140749660 as u64 as u64) as u32;
            let mut v1337: u32 = (v1332 as u64)
                .wrapping_add(3400007944 as u64 as u64)
                as u32;
            let mut v1338: u32 = (v1337 as u64).wrapping_add(v1336 as u64)
                as u32;
            let mut v1339: u64 = v1338 as u64;
            temari_payload_write_sized::<4>(ctx, v644, v1339);
            let mut v1341: u64 = temari_payload_read_sized::<8>(ctx, v441);
            let mut v1342: u64 = v1341 << 32 as u64;
            let mut v1343: u64 = p1
                .wrapping_add(29520 as u64 as u64);
            let mut v1344: u64 = (v1342 as i64
                >> 30 as u64) as u64;
            let mut v1345: u64 = v1343.wrapping_add(v1344);
            let mut v1346: u64 = temari_payload_read_sized::<4>(ctx, v1345);
            let mut v1347: u64 = v1346 << 32 as u64;
            let mut v1348: u64 = (v1347 as i64
                >> 32 as u64) as u64;
            let mut v1349: u64 = p1
                .wrapping_add(3986102 as u64 as u64);
            let mut v1350: u64 = v1349.wrapping_add(v1348);
            let mut v1351: u64 = v1341
                .wrapping_add(4294967294 as u64 as u64);
            let mut v1352: u64 = v1351
                & 4294967295 as u64 as u64;
            let mut v1353: u32 = ((v1167 as u64)
                << 1 as u64) as u32;
            let mut v1354: u64 = v1353 as u64;
            let mut v1355: u64 = v6
                .wrapping_add(
                    18446744073709549632 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1355, v1354);
            let mut v1357: u32 = (v1167 as u64)
                .wrapping_add(67080087 as u64 as u64)
                as u32;
            let mut v1358: u64 = v1357 as u64;
            temari_payload_write_sized::<8>(ctx, v508, v1358);
            let mut v1360: u64 = temari_payload_read_sized::<4>(ctx, v401);
            let mut v1361: u64 = v1360 >> 3 as u64;
            let mut v1362: u64 = v1361
                & 536870911 as u64 as u64;
            let mut v1363: u64 = v6
                .wrapping_add(
                    18446744073709549616 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1363, v1362);
            let mut v1365: u64 = v6
                .wrapping_add(
                    18446744073709549864 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v1365, v1191);
            let mut v1367: u64 = temari_payload_read_sized::<8>(ctx, v608);
            let mut v1368: u32 = v1367 as u32;
            let mut v1369: u32 = (v1368 as u64
                ^ 1279038837 as u64 as u64) as u32;
            let mut v1370: u64 = temari_payload_read_sized::<8>(ctx, v672);
            let mut v1371: u64 = v1370 << 1 as u64;
            let mut v1372: u64 = v1371
                .wrapping_add(336725546 as u64 as u64);
            let mut v1373: u64 = v1372
                & 4294967294 as u64 as u64;
            let mut v1374: u64 = v6
                .wrapping_add(
                    18446744073709549984 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1374, v1373);
            let mut v1376: u64 = temari_payload_read_sized::<8>(ctx, v727);
            let mut v1377: u64 = v1376 << 1 as u64;
            let mut v1378: u64 = v1377
                .wrapping_add(713098372 as u64 as u64);
            let mut v1379: u64 = v1378
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v411, v1379);
            let mut v1381: u64 = temari_payload_read_sized::<8>(ctx, v388);
            let mut v1382: u32 = v1381 as u32;
            let mut v1383: u32 = (v1382 as u64)
                .wrapping_add(1102802685 as u64 as u64)
                as u32;
            let mut v1384: u64 = temari_payload_read_sized::<4>(ctx, v867);
            let mut v1385: u32 = v1384 as u32;
            let mut v1386: u32 = (v1383 as u64 ^ v1385 as u64)
                as u32;
            let mut v1387: u64 = v1386 as u64;
            temari_payload_write_sized::<4>(ctx, v867, v1387);
            let mut v1389: u32 = ((v1383 as u64)
                << 2 as u64) as u32;
            let mut v1390: u32 = (v1389 as u64
                ^ 116243444 as u64 as u64) as u32;
            let mut v1391: u32 = ((v1390 as u64)
                << 1 as u64) as u32;
            let mut v1392: u64 = v1391 as u64;
            let mut v1393: u64 = v6
                .wrapping_add(
                    18446744073709549648 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1393, v1392);
            let mut v1395: u32 = (v1390 as u64)
                .wrapping_add(241380806 as u64 as u64)
                as u32;
            let mut v1396: u64 = v1395 as u64;
            let mut v1397: u64 = v6
                .wrapping_add(
                    18446744073709549672 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v1397, v1396);
            let mut v1399: u64 = temari_payload_read_sized::<4>(ctx, v964);
            let mut v1400: u64 = v1399 << 1 as u64;
            let mut v1401: u64 = v1400
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v964, v1401);
            let mut v1403: u64 = temari_payload_read_sized::<8>(ctx, v882);
            let mut v1404: u64 = v1403
                .wrapping_add(
                    18446744071848121425 as u64 as u64,
                );
            let mut v1405: u64 = v6
                .wrapping_add(
                    18446744073709549392 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v1405, v1404);
            let mut v1407: u32 = (v1037 as u64)
                .wrapping_add(350557194 as u64 as u64)
                as u32;
            let mut v1408: u64 = v1407 as u64;
            let mut v1409: u64 = v6
                .wrapping_add(
                    18446744073709549704 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v1409, v1408);
            let mut v1411: u32 = ((v1407 as u64)
                << 3 as u64) as u32;
            let mut v1412: u32 = (v1411 as u64
                ^ 2804457552 as u64 as u64) as u32;
            let mut v1413: u64 = v1412 as u64;
            let mut v1414: u64 = v1204 << 32 as u64;
            let mut v1415: u64 = (v1414 as i64
                >> 32 as u64) as u64;
            let mut v1416: u64 = v1415
                ^ 160709524 as u64 as u64;
            let mut v1417: u64 = v1416
                .wrapping_mul(2529478231 as u64 as u64);
            let mut v1418: u64 = v1416
                .wrapping_mul(763989166 as u64 as u64);
            let mut v1419: u64 = v1418
                & 4294967294 as u64 as u64;
            let mut v1420: u64 = v6
                .wrapping_add(
                    18446744073709549664 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1420, v1419);
            let mut v1422: u64 = v1417
                .wrapping_add(1160962851 as u64 as u64);
            let mut v1423: u64 = v1422
                & 4294967295 as u64 as u64;
            let mut v1424: u64 = v6
                .wrapping_add(
                    18446744073709549688 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1424, v1423);
            let mut v1426: u32 = (if 16 as u64
                & 31 as u64 == 0 as u64
            {
                v1369 as u64
            } else {
                (v1369 as u64)
                    << (16 as u64 & 31 as u64)
                    | v1369 as u64
                        >> (32 as u64)
                            .wrapping_sub(
                                16 as u64
                                    & 31 as u64,
                            )
            }) as u32;
            let mut v1427: u64 = v1426 as u64;
            temari_payload_write_sized::<8>(ctx, v608, v1427);
            let mut v1429: u64 = v6
                .wrapping_add(
                    18446744073709550824 as u64 as u64,
                );
            let mut v1430: u64 = temari_payload_read_sized::<8>(ctx, v1429);
            let mut v1431: u64 = v1430
                & 4294967295 as u64 as u64;
            let mut v1432: u64 = v1431
                ^ 3695001571 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v148, v1432);
            let mut v1434: u64 = v6
                .wrapping_add(
                    18446744073709551440 as u64 as u64,
                );
            let mut v1435: u64 = temari_payload_read_sized::<4>(ctx, v1434);
            let mut v1436: u64 = v1435
                & 4294967295 as u64 as u64;
            let mut v1437: u64 = v1436
                ^ 3554274326 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v441, v1437);
            let mut v1439: u64 = v6
                .wrapping_add(
                    18446744073709551544 as u64 as u64,
                );
            let mut v1440: u64 = temari_payload_read_sized::<4>(ctx, v1439);
            let mut v1441: u64 = v1440
                & 4294967295 as u64 as u64;
            let mut v1442: u64 = v1441
                ^ 3783663367 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v388, v1442);
            let mut v1444: u64 = temari_payload_read_sized::<8>(ctx, v642);
            let mut v1445: u32 = v1444 as u32;
            let mut v1446: u32 = ((v1445 as u64)
                << 1 as u64) as u32;
            let mut v1447: u32 = (v1446 as u64)
                .wrapping_add(3516722938 as u64 as u64)
                as u32;
            let mut v1448: u8 = ((v1446
                > 778244357 as u64 as u32)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            let mut v1449: u32 = (778244356 as u64 as u64)
                .wrapping_sub(v1446 as u64) as u32;
            let mut v1450: u32 = (v1449 as u64 & v1446 as u64)
                as u32;
            let mut v1451: u8 = ((v1447
                == 0 as u64 as u32) as i32
                as u8 as u64 & 1 as u64)
                as u8;
            let mut v1452: u8 = v1447 as u8;
            let mut v1453: u8 = (v1452 as u64 >> 4 as u64)
                as u8;
            let mut v1454: u8 = (v1453 as u64 ^ v1452 as u64) as u8;
            let mut v1455: u8 = (v1454 as u64 >> 2 as u64)
                as u8;
            let mut v1456: u8 = (v1455 as u64 ^ v1454 as u64) as u8;
            let mut v1457: u8 = (v1456 as u64 >> 1 as u64)
                as u8;
            let mut v1458: u8 = (v1457 as u64 ^ v1456 as u64) as u8;
            let mut v1459: u64 = v1447 as u64;
            let mut v1460: u64 = v6
                .wrapping_add(
                    18446744073709549896 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1460, v1459);
            let mut v1462: u64 = temari_payload_read_sized::<8>(ctx, v276);
            let mut v1463: u64 = v1462 << 1 as u64;
            let mut v1464: u64 = v1463
                .wrapping_add(1714474192 as u64 as u64);
            let mut v1465: u64 = v1464
                & 4294967294 as u64 as u64;
            let mut v1466: u64 = v6
                .wrapping_add(
                    18446744073709550104 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1466, v1465);
            let mut v1468: u64 = temari_payload_read_sized::<8>(ctx, v622);
            let mut v1469: u64 = v1468 << 1 as u64;
            let mut v1470: u64 = v1469
                .wrapping_add(282476458 as u64 as u64);
            let mut v1471: u64 = v1470
                & 4294967294 as u64 as u64;
            let mut v1472: u64 = v6
                .wrapping_add(
                    18446744073709549856 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1472, v1471);
            let mut v1474: u64 = temari_payload_read_sized::<8>(ctx, v776);
            let mut v1475: u64 = v1474 << 1 as u64;
            let mut v1476: u64 = v1475
                .wrapping_add(3230745112 as u64 as u64);
            let mut v1477: u64 = v1476
                & 4294967294 as u64 as u64;
            let mut v1478: u64 = v6
                .wrapping_add(
                    18446744073709550064 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1478, v1477);
            let mut v1480: u64 = temari_payload_read_sized::<8>(ctx, v660);
            let mut v1481: u64 = v1480 << 1 as u64;
            let mut v1482: u64 = v1481
                .wrapping_add(530950324 as u64 as u64);
            let mut v1483: u64 = v1482
                & 4294967294 as u64 as u64;
            let mut v1484: u64 = v6
                .wrapping_add(
                    18446744073709550080 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1484, v1483);
            let mut v1486: u64 = temari_payload_read_sized::<8>(ctx, v814);
            let mut v1487: u64 = v1486 << 1 as u64;
            let mut v1488: u64 = v1487
                .wrapping_add(787366866 as u64 as u64);
            let mut v1489: u64 = v1488
                & 4294967294 as u64 as u64;
            let mut v1490: u64 = v6
                .wrapping_add(
                    18446744073709550056 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1490, v1489);
            let mut v1492: u64 = temari_payload_read_sized::<8>(ctx, v927);
            let mut v1493: u64 = v1492 << 1 as u64;
            let mut v1494: u64 = v1493
                & 4294967294 as u64 as u64;
            let mut v1495: u64 = v6
                .wrapping_add(
                    18446744073709550024 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1495, v1494);
            let mut v1497: u64 = temari_payload_read_sized::<8>(ctx, v692);
            let mut v1498: u64 = v1497 << 1 as u64;
            let mut v1499: u64 = v1498
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v418, v1499);
            let mut v1501: u64 = temari_payload_read_sized::<8>(ctx, v994);
            let mut v1502: u64 = v1501 << 1 as u64;
            let mut v1503: u64 = v1502
                .wrapping_add(17052676 as u64 as u64);
            let mut v1504: u64 = v1503
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v421, v1504);
            temari_payload_write_sized::<8>(ctx, v672, v1413);
            let mut v1507: u32 = ((v1412 as u64)
                << 1 as u64) as u32;
            let mut v1508: u64 = v1507 as u64;
            let mut v1509: u64 = v6
                .wrapping_add(
                    18446744073709549656 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v1509, v1508);
            let mut v1511: u64 = temari_payload_read_sized::<8>(ctx, v836);
            let mut v1512: u64 = v1511 << 1 as u64;
            let mut v1513: u64 = v1512
                .wrapping_add(1900160398 as u64 as u64);
            let mut v1514: u64 = v1513
                & 4294967294 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v430, v1514);
            temari_payload_write_sized::<8>(ctx, v861, v1202);
            let mut v1517: u32 = ((v1201 as u64)
                << 1 as u64) as u32;
            let mut v1518: u64 = v1517 as u64;
            temari_payload_write_sized::<4>(ctx, v408, v1518);
            temari_payload_write_sized::<8>(ctx, v680, v1211);
            let mut v1521: u32 = ((v1210 as u64)
                << 1 as u64) as u32;
            let mut v1522: u32 = (v1521 as u64)
                .wrapping_add(16932394 as u64 as u64)
                as u32;
            let mut v1523: u64 = v1522 as u64;
            temari_payload_write_sized::<4>(ctx, v427, v1523);
            let mut v1525: u64 = v1350.wrapping_sub(p1);
            *p0 = v1350;
            *v0 = v1358;
            *v1 = v1523;
            *v2 = 70267347 as u64 as u64;
            *v3 = 16707076285520348063 as u64 as u64;
            *v4 = 14967408497331144510 as u64 as u64;
            *v5 = v6;
            *v7 = v8;
            *v9 = 4294967296 as u64 as u64;
            *v10 = v1211;
            *v12 = 289360691352306692 as u64 as u64;
            *v13 = v1204;
            *v15 = 8589934592 as u64 as u64;
            *v16 = 3888652582970238648 as u64 as u64;
            *v18 = v1352;
            *v19 = v1408;
            let mut v1542: u8 = ((v1458 as u64)
                << 2 as u64) as u8;
            let mut v1543: u8 = (v1542 as u64
                & 4 as u64 as u64) as u8;
            let mut v1544: u8 = v1448;
            let mut v1545: u8 = (v1543 as u64 | v1544 as u64) as u8;
            let mut v1546: u8 = (v1545 as u64
                ^ 4 as u64 as u64) as u8;
            let mut v1547: u64 = v1546 as u64;
            let mut v1548: u64 = (if v1451 as i32 != 0 {
                64 as u64
            } else {
                0 as u64
            }) as u64;
            let mut v1549: u32 = (v1447 as u64
                >> 24 as u64) as u32;
            let mut v1550: u32 = (v1549 as u64
                & 128 as u64 as u64) as u32;
            let mut v1551: u64 = v1550 as u64;
            let mut v1552: u32 = (v1450 as u64
                >> 20 as u64) as u32;
            let mut v1553: u32 = (v1552 as u64
                & 2048 as u64 as u64) as u32;
            let mut v1554: u64 = v1553 as u64;
            let mut v1555: u64 = v1548 | v1551;
            let mut v1556: u64 = v1555 | v1554;
            let mut v1557: u64 = v1556 | v1547;
            *v21 = v1557;
            *v22 = 2245 as u64 as u64;
            v1257 = v1525;
        }
    }
    return v1257;
}
pub(crate) unsafe fn temari_payload_block_3cea40(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v27, v23);
    let mut v29: u32 = v3 as u32;
    let mut v30: u64 = v3 & 4294967295 as u64 as u64;
    let mut v31: u64 = v9
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v33: u32 = v32 as u32;
    let mut v34: u8 = ((v33 < 1226561719 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v35: u64 = v9
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v36: u64 = v34 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v36);
    let mut v38: u8 = ((v29 < 70267347 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u64 = if v38 as i32 != 0 {
        v13
    } else {
        0 as u64
    };
    let mut v40: u64 = v39.wrapping_add(v30);
    let mut v41: u64 = v9
        .wrapping_add(18446744073709551360 as u64 as u64);
    let mut v42: u64 = temari_payload_read_sized::<8>(ctx, v41);
    let mut v43: u64 = v40 << 3 as u64;
    let mut v44: u64 = v43
        .wrapping_add(18446744073147412840 as u64 as u64);
    let mut v45: u64 = v44.wrapping_add(v42);
    let mut v46: u64 = temari_payload_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46 ^ v16;
    let mut v48: u64 = v47.wrapping_mul(v5);
    let mut v49: u64 = v47.wrapping_mul(v7);
    let mut v50: u64 = v49
        & 9867870765842367622 as u64 as u64;
    let mut v51: u64 = v48.wrapping_sub(v50);
    let mut v52: u64 = v51
        .wrapping_add(4933935382921183811 as u64 as u64);
    let mut v53: u64 = v21 ^ v52;
    let mut v54: u64 = v53
        ^ 656615553205524747 as u64 as u64;
    let mut v55: u64 = v40
        .wrapping_add(18446744073639284269 as u64 as u64);
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = v56
        ^ 16068693799236238271 as u64 as u64;
    let mut v58: u64 = v56 << 1 as u64;
    let mut v59: u64 = v58
        & 13690643524762924926 as u64 as u64;
    let mut v60: u64 = v59.wrapping_add(v57);
    let mut v61: u64 = v60
        .wrapping_add(2378050274473313345 as u64 as u64);
    let mut v62: u64 = v61 >> 32 as u64;
    let mut v63: u64 = v61 >> 31 as u64;
    let mut v64: u64 = v62
        ^ 3447992595983098815 as u64 as u64;
    let mut v65: u64 = v63 & 3749693310 as u64 as u64;
    let mut v66: u64 = v64.wrapping_add(v60);
    let mut v67: u64 = v66.wrapping_add(v65);
    let mut v68: u64 = v67
        .wrapping_add(17376801752199766146 as u64 as u64);
    let mut v69: u64 = v68 >> 16 as u64;
    let mut v70: u64 = v68 >> 15 as u64;
    let mut v71: u64 = v69
        ^ 4757142632742847233 as u64 as u64;
    let mut v72: u64 = v70
        & 131897287899644 as u64 as u64;
    let mut v73: u64 = v71.wrapping_add(v67);
    let mut v74: u64 = v73.wrapping_sub(v72);
    let mut v75: u64 = v74
        .wrapping_add(12619659119456918913 as u64 as u64);
    let mut v76: u64 = v75 >> 8 as u64;
    let mut v77: u64 = v75 >> 7 as u64;
    let mut v78: u64 = v76
        ^ 18121340855326335991 as u64 as u64;
    let mut v79: u64 = v78.wrapping_add(v74);
    let mut v80: u64 = v77
        & 69769503612848110 as u64 as u64;
    let mut v81: u64 = v79.wrapping_add(v80);
    let mut v82: u64 = v81
        .wrapping_add(1819854131442039703 as u64 as u64);
    let mut v83: u64 = v81
        .wrapping_add(12945062337840134538 as u64 as u64);
    let mut v84: u64 = v83 >> 1 as u64;
    let mut v85: u32 = v83 as u32;
    let mut v86: u32 = (v85 as u64
        & 517560312 as u64 as u64) as u32;
    let mut v87: u32 = v84 as u32;
    let mut v88: u32 = (v87 as u64).wrapping_sub(v86 as u64) as u32;
    let mut v89: u32 = (v88 as u64)
        .wrapping_add(1332521980 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64
        ^ 807408640 as u64 as u64) as u32;
    let mut v92: u32 = ((v89 as u64) << 1 as u64)
        as u32;
    let mut v93: u32 = (v92 as u64
        & 76333248 as u64 as u64) as u32;
    let mut v94: u32 = (v91 as u64).wrapping_sub(v93 as u64) as u32;
    let mut v95: u32 = (v94 as u64)
        .wrapping_add(1180100849 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64
        ^ 1947919553 as u64 as u64) as u32;
    let mut v97: u64 = v82 << 1 as u64;
    let mut v98: u64 = v97
        .wrapping_add(2574929278 as u64 as u64);
    let mut v99: u32 = ((v96 as u64) << 1 as u64)
        as u32;
    let mut v100: u64 = v98 & 3591950266 as u64 as u64;
    let mut v101: u64 = v82.wrapping_sub(v100);
    let mut v102: u64 = v101
        .wrapping_add(3083439772 as u64 as u64);
    let mut v103: u64 = v102 & 4294967295 as u64 as u64;
    let mut v104: u64 = v9
        .wrapping_add(18446744073709551464 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v104, v103);
    let mut v106: u32 = (v99 as u64
        & 1736899764 as u64 as u64) as u32;
    let mut v107: u64 = v97
        .wrapping_add(1921705095254744854 as u64 as u64);
    let mut v108: u64 = v107
        & 3340443620060346002 as u64 as u64;
    let mut v109: u64 = v82.wrapping_sub(v108);
    let mut v110: u64 = v109
        .wrapping_add(9548603385298627284 as u64 as u64);
    let mut v111: u64 = v9
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v111, v110);
    let mut v113: u64 = v110 >> 1 as u64;
    let mut v114: u64 = v113 & 870741866 as u64 as u64;
    let mut v115: u32 = (v96 as u64)
        .wrapping_add(3015933534 as u64 as u64) as u32;
    let mut v116: u32 = (v115 as u64).wrapping_sub(v106 as u64)
        as u32;
    let mut v117: u64 = v114 ^ 8394538 as u64 as u64;
    let mut v118: u64 = v117 << 1 as u64;
    let mut v119: u64 = v118 & 638363668 as u64 as u64;
    let mut v120: u64 = v117
        .wrapping_add(1595888799 as u64 as u64);
    let mut v121: u64 = v120.wrapping_sub(v119);
    let mut v122: u32 = v102 as u32;
    let mut v123: u32 = (v122 as u64 >> 1 as u64)
        as u32;
    let mut v124: u32 = (v123 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v125: u32 = (v124 as u64
        ^ 12609058 as u64 as u64) as u32;
    let mut v126: u32 = ((v125 as u64) << 1 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64
        & 88140992 as u64 as u64) as u32;
    let mut v128: u32 = (v125 as u64)
        .wrapping_add(1117879909 as u64 as u64) as u32;
    let mut v129: u32 = (v128 as u64).wrapping_sub(v127 as u64)
        as u32;
    let mut v130: u64 = v52 ^ v110;
    let mut v131: u64 = v130
        ^ 6004721027866351882 as u64 as u64;
    let mut v132: u64 = v55.wrapping_add(v131);
    let mut v133: u64 = v132
        ^ 4168824722843155775 as u64 as u64;
    let mut v134: u64 = v132 << 1 as u64;
    let mut v135: u64 = v134
        & 8337649445686311550 as u64 as u64;
    let mut v136: u64 = v135.wrapping_add(v133);
    let mut v137: u64 = v136
        .wrapping_add(14277919350866395841 as u64 as u64);
    let mut v138: u64 = v137 >> 32 as u64;
    let mut v139: u64 = v138 << 1 as u64;
    let mut v140: u64 = v19
        .wrapping_add(8589737982 as u64 as u64);
    let mut v141: u64 = v139 & v140;
    let mut v142: u64 = v138
        ^ 15273755688648474623 as u64 as u64;
    let mut v143: u64 = v142.wrapping_add(v136);
    let mut v144: u64 = v143.wrapping_add(v141);
    let mut v145: u32 = (v129 as u64
        ^ 1386310509 as u64 as u64) as u32;
    let mut v146: u32 = ((v145 as u64) << 1 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64
        & 2345315648 as u64 as u64) as u32;
    let mut v148: u64 = v144
        .wrapping_add(17450907735927472834 as u64 as u64);
    let mut v149: u64 = v148 >> 16 as u64;
    let mut v150: u64 = v148 >> 15 as u64;
    let mut v151: u64 = v149
        ^ 12430643066711449746 as u64 as u64;
    let mut v152: u64 = v151.wrapping_add(v144);
    let mut v153: u64 = v150
        & 272659522502362 as u64 as u64;
    let mut v154: u64 = v152.wrapping_sub(v153);
    let mut v155: u32 = (v116 as u64 ^ v85 as u64) as u32;
    let mut v156: u32 = (v155 as u64
        ^ 2999665926 as u64 as u64) as u32;
    let mut v157: u32 = ((v156 as u64) << 1 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        & 1405720038 as u64 as u64) as u32;
    let mut v159: u32 = (v156 as u64).wrapping_sub(v158 as u64)
        as u32;
    let mut v160: u64 = v159 as u64;
    let mut v161: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v161, v160);
    let mut v163: u64 = v154
        .wrapping_add(5020264669216023088 as u64 as u64);
    let mut v164: u64 = v163 >> 8 as u64;
    let mut v165: u64 = v163 >> 7 as u64;
    let mut v166: u64 = v164
        ^ 13826048143705198446 as u64 as u64;
    let mut v167: u64 = v166.wrapping_add(v154);
    let mut v168: u64 = v165
        & 126095364921925340 as u64 as u64;
    let mut v169: u64 = v167.wrapping_add(v168);
    let mut v170: u32 = v169 as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(3255915202 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64
        & 822106918 as u64 as u64) as u32;
    let mut v173: u32 = (v171 as u64 >> 1 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64)
        .wrapping_add(411053459 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        ^ 291518216 as u64 as u64) as u32;
    let mut v178: u32 = ((v177 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 570458772 as u64 as u64) as u32;
    let mut v180: u32 = (v177 as u64)
        .wrapping_add(1427163599 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_sub(v179 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        ^ 1427231573 as u64 as u64) as u32;
    let mut v183: u32 = ((v182 as u64) << 1 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64
        & 2330682784 as u64 as u64) as u32;
    let mut v185: u32 = (v182 as u64)
        .wrapping_add(1165341393 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64).wrapping_sub(v184 as u64)
        as u32;
    let mut v187: u64 = v169
        .wrapping_add(16411666607786670153 as u64 as u64);
    let mut v188: u32 = v187 as u32;
    let mut v189: u32 = ((v188 as u64) << 1 as u64)
        as u32;
    let mut v190: u32 = (v189 as u64)
        .wrapping_add(3050866314 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64
        & 2756653578 as u64 as u64) as u32;
    let mut v192: u32 = (v188 as u64).wrapping_sub(v191 as u64)
        as u32;
    let mut v193: u32 = (v192 as u64)
        .wrapping_add(756276298 as u64 as u64) as u32;
    let mut v194: u32 = (v193 as u64 >> 1 as u64)
        as u32;
    let mut v195: u32 = (v194 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        ^ 568590626 as u64 as u64) as u32;
    let mut v197: u32 = ((v196 as u64) << 1 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64
        & 1119907332 as u64 as u64) as u32;
    let mut v199: u32 = (v196 as u64)
        .wrapping_add(561002259 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_sub(v198 as u64)
        as u32;
    let mut v201: u32 = (v200 as u64
        ^ 3910154018 as u64 as u64) as u32;
    let mut v202: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 3517040204 as u64 as u64) as u32;
    let mut v204: u64 = v187 << 1 as u64;
    let mut v205: u64 = v204
        .wrapping_add(16858422868027234338 as u64 as u64);
    let mut v206: u64 = v205
        & 11642362290180044830 as u64 as u64;
    let mut v207: u64 = v187.wrapping_sub(v206);
    let mut v208: u64 = v207
        .wrapping_add(14250392579103639584 as u64 as u64);
    let mut v209: u32 = v208 as u32;
    let mut v210: u32 = (v209 as u64 >> 1 as u64)
        as u32;
    let mut v211: u32 = (v210 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64
        ^ 858153738 as u64 as u64) as u32;
    let mut v213: u32 = ((v212 as u64) << 1 as u64)
        as u32;
    let mut v214: u32 = (v213 as u64
        & 105433728 as u64 as u64) as u32;
    let mut v215: u32 = (v212 as u64)
        .wrapping_add(2335469012 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64).wrapping_sub(v214 as u64)
        as u32;
    let mut v217: u32 = (v216 as u64
        ^ 2335697100 as u64 as u64) as u32;
    let mut v218: u32 = ((v217 as u64) << 1 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64
        & 862362884 as u64 as u64) as u32;
    let mut v220: u32 = (v217 as u64)
        .wrapping_add(3652406915 as u64 as u64) as u32;
    let mut v221: u32 = (v220 as u64).wrapping_sub(v219 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64 ^ v209 as u64) as u32;
    let mut v223: u64 = v222 as u64;
    let mut v224: u64 = v9
        .wrapping_add(18446744073709551456 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v224, v223);
    let mut v226: u64 = v52 ^ v208;
    let mut v227: u64 = v226
        ^ 1490728302346067532 as u64 as u64;
    let mut v228: u64 = v55.wrapping_add(v227);
    let mut v229: u64 = v228
        ^ 5592542680559753084 as u64 as u64;
    let mut v230: u64 = v228 << 1 as u64;
    let mut v231: u64 = v230
        & 11185085361119506168 as u64 as u64;
    let mut v232: u64 = v231.wrapping_add(v229);
    let mut v233: u64 = v232
        .wrapping_add(12854201393149798532 as u64 as u64);
    let mut v234: u64 = v233 >> 32 as u64;
    let mut v235: u64 = v234 << 1 as u64;
    let mut v236: u64 = v19
        .wrapping_add(8111244150 as u64 as u64);
    let mut v237: u64 = v235 & v236;
    let mut v238: u64 = v234
        ^ 18146971518171341243 as u64 as u64;
    let mut v239: u64 = v238.wrapping_add(v232);
    let mut v240: u64 = v239.wrapping_add(v237);
    let mut v241: u64 = v240
        .wrapping_add(13153973948688008905 as u64 as u64);
    let mut v242: u64 = v241 >> 16 as u64;
    let mut v243: u64 = v241 >> 15 as u64;
    let mut v244: u64 = v242
        ^ 9520709429633789478 as u64 as u64;
    let mut v245: u64 = v244.wrapping_add(v240);
    let mut v246: u32 = (v201 as u64)
        .wrapping_add(3906003878 as u64 as u64) as u32;
    let mut v247: u32 = (v246 as u64).wrapping_sub(v203 as u64)
        as u32;
    let mut v248: u32 = (v247 as u64 ^ v193 as u64) as u32;
    let mut v249: u64 = v248 as u64;
    let mut v250: u64 = v9
        .wrapping_add(18446744073709551400 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v250, v249);
    let mut v252: u64 = v243
        & 363315208299442 as u64 as u64;
    let mut v253: u64 = v245.wrapping_sub(v252);
    let mut v254: u32 = (v171 as u64 ^ v186 as u64) as u32;
    let mut v255: u32 = (v254 as u64
        ^ 1150597697 as u64 as u64) as u32;
    let mut v256: u32 = ((v255 as u64) << 1 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 14999892 as u64 as u64) as u32;
    let mut v258: u64 = v253
        .wrapping_add(3633264519054219427 as u64 as u64);
    let mut v259: u64 = v258 >> 8 as u64;
    let mut v260: u64 = v258 >> 7 as u64;
    let mut v261: u64 = v259
        ^ 16804592205811908599 as u64 as u64;
    let mut v262: u64 = v261.wrapping_add(v253);
    let mut v263: u64 = v260
        & 30345589949399022 as u64 as u64;
    let mut v264: u64 = v262.wrapping_add(v263);
    let mut v265: u64 = v264
        .wrapping_add(12360644830827723391 as u64 as u64);
    let mut v266: u32 = v264 as u32;
    let mut v267: u32 = (v266 as u64)
        .wrapping_add(3934935212 as u64 as u64) as u32;
    let mut v268: u32 = (v267 as u64
        & 200497406 as u64 as u64) as u32;
    let mut v269: u32 = (v267 as u64 >> 1 as u64)
        as u32;
    let mut v270: u32 = (v269 as u64).wrapping_sub(v268 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64)
        .wrapping_add(100248703 as u64 as u64) as u32;
    let mut v272: u32 = (v271 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v273: u32 = (v272 as u64
        ^ 585388392 as u64 as u64) as u32;
    let mut v274: u32 = ((v273 as u64) << 1 as u64)
        as u32;
    let mut v275: u32 = (v274 as u64
        & 1132490448 as u64 as u64) as u32;
    let mut v276: u32 = (v273 as u64)
        .wrapping_add(3787472760 as u64 as u64) as u32;
    let mut v277: u32 = (v276 as u64).wrapping_sub(v275 as u64)
        as u32;
    let mut v278: u32 = (v277 as u64
        ^ 3267457918 as u64 as u64) as u32;
    let mut v279: u32 = ((v278 as u64) << 1 as u64)
        as u32;
    let mut v280: u32 = (v279 as u64
        & 1786071740 as u64 as u64) as u32;
    let mut v281: u32 = (v278 as u64)
        .wrapping_add(3040519518 as u64 as u64) as u32;
    let mut v282: u32 = (v281 as u64).wrapping_sub(v280 as u64)
        as u32;
    let mut v283: u64 = v265 << 1 as u64;
    let mut v284: u64 = v283
        .wrapping_add(2563739122 as u64 as u64);
    let mut v285: u64 = v284 & 2506274174 as u64 as u64;
    let mut v286: u64 = v265.wrapping_sub(v285);
    let mut v287: u32 = v286 as u32;
    let mut v288: u32 = (v287 as u64)
        .wrapping_add(387523000 as u64 as u64) as u32;
    let mut v289: u32 = (v288 as u64 >> 1 as u64)
        as u32;
    let mut v290: u32 = (v289 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v291: u32 = (v290 as u64
        ^ 57021248 as u64 as u64) as u32;
    let mut v292: u32 = ((v291 as u64) << 1 as u64)
        as u32;
    let mut v293: u32 = (v292 as u64
        & 93069904 as u64 as u64) as u32;
    let mut v294: u32 = (v291 as u64)
        .wrapping_add(1188960552 as u64 as u64) as u32;
    let mut v295: u32 = (v294 as u64).wrapping_sub(v293 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64
        ^ 14551328 as u64 as u64) as u32;
    let mut v297: u32 = ((v296 as u64) << 1 as u64)
        as u32;
    let mut v298: u32 = (v297 as u64
        & 3513930148 as u64 as u64) as u32;
    let mut v299: u64 = v121 & 4294967294 as u64 as u64;
    let mut v300: u64 = v299 ^ 446588444 as u64 as u64;
    let mut v301: u32 = (v145 as u64)
        .wrapping_add(3321714357 as u64 as u64) as u32;
    let mut v302: u32 = (v301 as u64).wrapping_sub(v147 as u64)
        as u32;
    let mut v303: u64 = v300 << 1 as u64;
    let mut v304: u64 = v303 & 971738980 as u64 as u64;
    let mut v305: u64 = temari_payload_read_sized::<4>(ctx, v161);
    let mut v306: u32 = v305 as u32;
    let mut v307: u32 = (v306 as u64)
        .wrapping_add(702860019 as u64 as u64) as u32;
    let mut v308: u32 = (v255 as u64)
        .wrapping_add(7499946 as u64 as u64) as u32;
    let mut v309: u32 = (v308 as u64).wrapping_sub(v257 as u64)
        as u32;
    let mut v310: u32 = (v267 as u64 ^ v282 as u64) as u32;
    let mut v311: u32 = (v310 as u64
        ^ 3040844890 as u64 as u64) as u32;
    let mut v312: u64 = v311 as u64;
    let mut v313: u32 = ((v311 as u64) << 1 as u64)
        as u32;
    let mut v314: u32 = (v313 as u64
        & 708140934 as u64 as u64) as u32;
    let mut v315: u32 = (v296 as u64)
        .wrapping_add(3904448722 as u64 as u64) as u32;
    let mut v316: u32 = (v315 as u64).wrapping_sub(v298 as u64)
        as u32;
    let mut v317: u64 = v3.wrapping_add(1 as u64 as u64);
    let mut v318: u64 = v317 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v161, v318);
    let mut v320: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v321: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v322: u32 = (v29 as u64)
        .wrapping_add(1156294373 as u64 as u64) as u32;
    let mut v323: u8 = ((v322 < 1226561719 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v324: u64 = v323 as u64;
    let mut v325: u64 = v320 & 255 as u64 as u64;
    let mut v326: u8 = ((v325 == v324) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v327: u32 = v321 as u32;
    let mut v328: u8 = ((v322 < v327) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v329: u64 = v328 as u64;
    let mut v330: u64 = if v326 as i32 != 0 { v329 } else { v320 };
    let mut v331: u64 = v300.wrapping_sub(v304);
    let mut v332: u32 = v331 as u32;
    let mut v333: u32 = (v332 as u64)
        .wrapping_add(485869490 as u64 as u64) as u32;
    let mut v334: u64 = v9
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v335: u64 = temari_payload_read_sized::<4>(ctx, v334);
    let mut v336: u32 = v335 as u32;
    let mut v337: u32 = (v311 as u64)
        .wrapping_add(354070467 as u64 as u64) as u32;
    let mut v338: u32 = (v337 as u64).wrapping_sub(v314 as u64)
        as u32;
    let mut v339: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v340: u32 = (v316 as u64 ^ v288 as u64) as u32;
    let mut v341: u64 = v340 as u64;
    let mut v342: u64 = temari_payload_read_sized::<4>(ctx, v104);
    let mut v343: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v344: u64 = temari_payload_read_sized::<4>(ctx, v343);
    let mut v345: u64 = v344 ^ v342;
    let mut v346: u64 = temari_payload_read_sized::<8>(ctx, v27);
    let mut v347: u64 = temari_payload_read_sized::<4>(ctx, v250);
    let mut v348: u64 = v330 & 255 as u64 as u64;
    let mut v349: u64 = v283
        .wrapping_add(16229377997408100234 as u64 as u64);
    let mut v350: u64 = v349
        & 11153217898571413136 as u64 as u64;
    let mut v351: u64 = v265.wrapping_sub(v350);
    let mut v352: u64 = v351
        .wrapping_add(13691297947989756685 as u64 as u64);
    let mut v353: u32 = v352 as u32;
    let mut v354: u64 = v348.wrapping_add(v346);
    let mut v355: u64 = v330 << 3 as u64;
    let mut v356: u64 = v355 & 2040 as u64 as u64;
    let mut v357: u64 = v356 ^ 8 as u64 as u64;
    let mut v358: u64 = v357.wrapping_add(v346);
    let mut v359: u64 = v358 & 4294967295 as u64 as u64;
    let mut v360: u32 = (v353 as u64 >> 1 as u64)
        as u32;
    let mut v361: u32 = (v360 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v362: u32 = (v361 as u64
        ^ 847511658 as u64 as u64) as u32;
    let mut v363: u32 = ((v362 as u64) << 1 as u64)
        as u32;
    let mut v364: u32 = (v363 as u64
        & 608462852 as u64 as u64) as u32;
    let mut v365: u32 = (v362 as u64)
        .wrapping_add(1446755479 as u64 as u64) as u32;
    let mut v366: u32 = (v365 as u64).wrapping_sub(v364 as u64)
        as u32;
    let mut v367: u32 = (v366 as u64
        ^ 3828789527 as u64 as u64) as u32;
    let mut v368: u32 = ((v367 as u64) << 1 as u64)
        as u32;
    let mut v369: u32 = (v368 as u64
        & 1117297544 as u64 as u64) as u32;
    let mut v370: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v371: u64 = temari_payload_read_sized::<4>(ctx, v370);
    let mut v372: u64 = temari_payload_read_sized::<4>(ctx, v111);
    let mut v373: u64 = v372 ^ v371;
    let mut v374: u64 = temari_payload_read_sized::<4>(ctx, v224);
    let mut v375: u32 = (v367 as u64)
        .wrapping_add(2706132421 as u64 as u64) as u32;
    let mut v376: u32 = (v375 as u64).wrapping_sub(v369 as u64)
        as u32;
    let mut v377: u64 = v374 ^ v373;
    let mut v378: u32 = v377 as u32;
    let mut v379: u32 = (v333 as u64 ^ v378 as u64) as u32;
    let mut v380: u32 = (v379 as u64 ^ v376 as u64) as u32;
    let mut v381: u32 = (v380 as u64 ^ v353 as u64) as u32;
    let mut v382: u32 = (v307 as u64 ^ v336 as u64) as u32;
    let mut v383: u32 = (v382 as u64 ^ v309 as u64) as u32;
    let mut v384: u32 = (v383 as u64 ^ v338 as u64) as u32;
    let mut v385: u32 = (v384 as u64
        ^ 1015813530 as u64 as u64) as u32;
    let mut v386: u64 = v385 as u64;
    temari_payload_write_sized::<4>(ctx, v334, v386);
    let mut v388: u64 = v345 ^ v347;
    let mut v389: u32 = v388 as u32;
    let mut v390: u32 = (v302 as u64 ^ v389 as u64) as u32;
    let mut v391: u32 = (v390 as u64 ^ v340 as u64) as u32;
    let mut v392: u32 = (v391 as u64
        ^ 1005066997 as u64 as u64) as u32;
    let mut v393: u64 = v392 as u64;
    temari_payload_write_sized::<4>(ctx, v343, v393);
    let mut v395: u64 = v354 << 32 as u64;
    let mut v396: u64 = (v395 as i64 >> 30 as u64)
        as u64;
    let mut v397: u64 = v396.wrapping_add(v339);
    let mut v398: u64 = temari_payload_read_sized::<4>(ctx, v397);
    let mut v399: u64 = v398 << 32 as u64;
    let mut v400: u64 = (v399 as i64 >> 32 as u64)
        as u64;
    let mut v401: u64 = p1
        .wrapping_add(3992128 as u64 as u64);
    let mut v402: u64 = v400.wrapping_add(v401);
    let mut v403: u32 = (v381 as u64
        ^ 1703850152 as u64 as u64) as u32;
    let mut v404: u8 = ((v381 == 1703850152 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v405: u8 = v403 as u8;
    let mut v406: u8 = (v405 as u64 >> 4 as u64)
        as u8;
    let mut v407: u8 = (v406 as u64 ^ v405 as u64) as u8;
    let mut v408: u8 = (v407 as u64 >> 2 as u64)
        as u8;
    let mut v409: u8 = (v408 as u64 ^ v407 as u64) as u8;
    let mut v410: u8 = (v409 as u64 >> 1 as u64)
        as u8;
    let mut v411: u8 = (v410 as u64 ^ v409 as u64) as u8;
    let mut v412: u64 = v403 as u64;
    temari_payload_write_sized::<4>(ctx, v370, v412);
    let mut v414: u64 = temari_payload_read_sized::<8>(ctx, v161);
    *p0 = v402;
    *v0 = v393;
    *v1 = v401;
    *v2 = v414;
    *v4 = 16707076285520348063 as u64 as u64;
    *v6 = 14967408497331144510 as u64 as u64;
    *v8 = v9;
    *v10 = v11;
    *v12 = 4294967296 as u64 as u64;
    *v14 = v341;
    *v15 = 289360691352306692 as u64 as u64;
    *v17 = v339;
    *v18 = 8589934592 as u64 as u64;
    *v20 = v352;
    *v22 = v359;
    *v24 = v312;
    let mut v431: u8 = ((v411 as u64) << 2 as u64)
        as u8;
    let mut v432: u8 = (v431 as u64
        & 4 as u64 as u64) as u8;
    let mut v433: u8 = (v432 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v434: u64 = v433 as u64;
    let mut v435: u64 = (if v404 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v436: u32 = (v381 as u64 >> 24 as u64)
        as u32;
    let mut v437: u32 = (v436 as u64
        & 128 as u64 as u64) as u32;
    let mut v438: u64 = v437 as u64;
    let mut v439: u64 = v435 | v438;
    let mut v440: u64 = v439 | v434;
    *v25 = v440;
    *v26 = 2245 as u64 as u64;
    let mut v443: u64 = v402.wrapping_sub(p1);
    return v443;
}
pub(crate) unsafe fn temari_payload_block_3cf265(ctx: *mut super::super::payload_runtime::payload_context, 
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
        .wrapping_add(18446744073709549632 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v28 & 134160174 as u64 as u64;
    let mut v30: u64 = v9
        .wrapping_add(18446744073709550744 as u64 as u64);
    let mut v31: u64 = temari_payload_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31.wrapping_sub(v29);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v30, v33);
    let mut v35: u64 = v9
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v36: u64 = temari_payload_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v9
        .wrapping_add(18446744073709550280 as u64 as u64);
    let mut v38: u64 = temari_payload_read_sized::<8>(ctx, v37);
    let mut v39: u64 = v38 ^ v36;
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = v36 as u32;
    let mut v42: u32 = (v41 as u64 >> 3 as u64)
        as u32;
    let mut v43: u32 = (v42 as u64 ^ v40 as u64) as u32;
    let mut v44: u64 = v9
        .wrapping_add(18446744073709550256 as u64 as u64);
    let mut v45: u64 = temari_payload_read_sized::<4>(ctx, v44);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = (v43 as u64 ^ v46 as u64) as u32;
    let mut v48: u64 = v9
        .wrapping_add(18446744073709549616 as u64 as u64);
    let mut v49: u64 = temari_payload_read_sized::<4>(ctx, v48);
    let mut v50: u32 = v49 as u32;
    let mut v51: u32 = (v47 as u64 ^ v50 as u64) as u32;
    let mut v52: u64 = v51 as u64;
    temari_payload_write_sized::<4>(ctx, v35, v52);
    let mut v54: u64 = v9
        .wrapping_add(18446744073709549648 as u64 as u64);
    let mut v55: u64 = temari_payload_read_sized::<4>(ctx, v54);
    let mut v56: u64 = v55 & 482761608 as u64 as u64;
    let mut v57: u64 = v9
        .wrapping_add(18446744073709549672 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v58.wrapping_sub(v56);
    let mut v60: u64 = v9
        .wrapping_add(18446744073709550784 as u64 as u64);
    let mut v61: u64 = temari_payload_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v59 ^ v61;
    let mut v63: u64 = v62 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v60, v63);
    let mut v65: u64 = v9
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v66: u64 = temari_payload_read_sized::<8>(ctx, v65);
    let mut v67: u64 = v9
        .wrapping_add(18446744073709550752 as u64 as u64);
    let mut v68: u64 = temari_payload_read_sized::<4>(ctx, v67);
    let mut v69: u64 = v68 ^ v66;
    let mut v70: u64 = v69 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v67, v70);
    let mut v72: u64 = v9
        .wrapping_add(18446744073709549656 as u64 as u64);
    let mut v73: u64 = temari_payload_read_sized::<4>(ctx, v72);
    let mut v74: u64 = v73 & 2294477616 as u64 as u64;
    let mut v75: u64 = v9
        .wrapping_add(18446744073709550288 as u64 as u64);
    let mut v76: u64 = temari_payload_read_sized::<8>(ctx, v75);
    let mut v77: u64 = v9
        .wrapping_add(18446744073709549704 as u64 as u64);
    let mut v78: u64 = temari_payload_read_sized::<8>(ctx, v77);
    let mut v79: u64 = v9
        .wrapping_add(18446744073709550872 as u64 as u64);
    let mut v80: u64 = temari_payload_read_sized::<4>(ctx, v79);
    let mut v81: u64 = v80 ^ v78;
    let mut v82: u64 = v81 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v79, v82);
    let mut v84: u64 = v9
        .wrapping_add(18446744073709549664 as u64 as u64);
    let mut v85: u64 = temari_payload_read_sized::<4>(ctx, v84);
    let mut v86: u32 = v85 as u32;
    let mut v87: u32 = (v86 as u64
        & 2321925702 as u64 as u64) as u32;
    let mut v88: u64 = v9
        .wrapping_add(18446744073709549688 as u64 as u64);
    let mut v89: u64 = temari_payload_read_sized::<4>(ctx, v88);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = (v90 as u64).wrapping_sub(v87 as u64) as u32;
    let mut v92: u64 = v91 as u64;
    let mut v93: u64 = v22
        .wrapping_add(4294967292 as u64 as u64);
    let mut v94: u64 = v93 & 4294967295 as u64 as u64;
    let mut v95: u64 = v9
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v95, v94);
    let mut v97: u64 = v9
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v98: u64 = temari_payload_read_sized::<8>(ctx, v97);
    let mut v99: u64 = v98
        .wrapping_add(761709777 as u64 as u64);
    let mut v100: u64 = v99 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v97, v100);
    let mut v102: u64 = v9
        .wrapping_add(18446744073709550560 as u64 as u64);
    let mut v103: u64 = temari_payload_read_sized::<4>(ctx, v102);
    let mut v104: u64 = v103
        .wrapping_add(1197684987 as u64 as u64);
    let mut v105: u64 = v104 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v102, v105);
    let mut v107: u64 = v9
        .wrapping_add(18446744073709550568 as u64 as u64);
    let mut v108: u64 = temari_payload_read_sized::<4>(ctx, v107);
    let mut v109: u64 = v108
        .wrapping_add(94254102 as u64 as u64);
    let mut v110: u64 = v109 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v107, v110);
    let mut v112: u64 = v9
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v113: u64 = temari_payload_read_sized::<8>(ctx, v112);
    let mut v114: u64 = v113
        .wrapping_add(2686007690 as u64 as u64);
    let mut v115: u64 = v114 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v112, v115);
    let mut v117: u64 = v9
        .wrapping_add(18446744073709551032 as u64 as u64);
    let mut v118: u64 = temari_payload_read_sized::<8>(ctx, v117);
    let mut v119: u64 = v118
        .wrapping_add(2664154034 as u64 as u64);
    let mut v120: u64 = v119 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v117, v120);
    let mut v122: u64 = v9
        .wrapping_add(18446744073709551176 as u64 as u64);
    let mut v123: u64 = temari_payload_read_sized::<8>(ctx, v122);
    let mut v124: u64 = v123
        .wrapping_add(581274432 as u64 as u64);
    let mut v125: u64 = v124 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v122, v125);
    let mut v127: u64 = v9
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v128: u64 = temari_payload_read_sized::<8>(ctx, v127);
    let mut v129: u64 = v128
        .wrapping_add(3254661448 as u64 as u64);
    let mut v130: u64 = v129 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v127, v130);
    let mut v132: u64 = v9
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v133: u64 = temari_payload_read_sized::<8>(ctx, v132);
    let mut v134: u64 = v133
        .wrapping_add(40472167 as u64 as u64);
    let mut v135: u64 = v134 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v132, v135);
    let mut v137: u64 = v9
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v138: u64 = temari_payload_read_sized::<8>(ctx, v137);
    let mut v139: u64 = v138
        .wrapping_add(1500751528 as u64 as u64);
    let mut v140: u64 = v139 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v137, v140);
    let mut v142: u64 = v9
        .wrapping_add(18446744073709550192 as u64 as u64);
    let mut v143: u64 = temari_payload_read_sized::<4>(ctx, v142);
    let mut v144: u32 = v143 as u32;
    let mut v145: u32 = (v144 as u64)
        .wrapping_add(3915527534 as u64 as u64) as u32;
    let mut v146: u64 = v9
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v147: u64 = temari_payload_read_sized::<8>(ctx, v146);
    let mut v148: u64 = v147
        .wrapping_add(501748872 as u64 as u64);
    let mut v149: u64 = v148 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v146, v149);
    let mut v151: u64 = v9
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v152: u64 = temari_payload_read_sized::<8>(ctx, v151);
    let mut v153: u64 = v152
        .wrapping_add(1762951367 as u64 as u64);
    let mut v154: u64 = v153 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v151, v154);
    let mut v156: u64 = v9
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v157: u64 = temari_payload_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v157
        .wrapping_add(58557021 as u64 as u64);
    let mut v159: u64 = v158 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v156, v159);
    let mut v161: u64 = v9
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v162: u64 = temari_payload_read_sized::<8>(ctx, v161);
    let mut v163: u64 = v162
        .wrapping_add(13348943 as u64 as u64);
    let mut v164: u64 = v163 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v161, v164);
    let mut v166: u64 = v9
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v167: u64 = temari_payload_read_sized::<8>(ctx, v166);
    let mut v168: u64 = v167
        .wrapping_add(2874029055 as u64 as u64);
    let mut v169: u64 = v168 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v166, v169);
    let mut v171: u64 = v9
        .wrapping_add(18446744073709550856 as u64 as u64);
    let mut v172: u64 = temari_payload_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v9
        .wrapping_add(18446744073709549720 as u64 as u64);
    let mut v174: u64 = temari_payload_read_sized::<4>(ctx, v173);
    let mut v175: u64 = v174 ^ v172;
    let mut v176: u32 = v175 as u32;
    let mut v177: u64 = v9
        .wrapping_add(18446744073709550808 as u64 as u64);
    let mut v178: u64 = temari_payload_read_sized::<4>(ctx, v177);
    let mut v179: u64 = v9
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v180: u64 = temari_payload_read_sized::<4>(ctx, v179);
    let mut v181: u64 = v180 ^ v178;
    let mut v182: u32 = v181 as u32;
    let mut v183: u32 = (v182 as u64
        ^ 1452845142 as u64 as u64) as u32;
    let mut v184: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v183 as u64
    } else {
        (v183 as u64)
            << (16 as u64 & 31 as u64)
            | v183 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v185: u32 = (v184 as u64 ^ v91 as u64) as u32;
    let mut v186: u64 = v185 as u64;
    temari_payload_write_sized::<4>(ctx, v177, v186);
    let mut v188: u64 = v9
        .wrapping_add(18446744073709549896 as u64 as u64);
    let mut v189: u64 = temari_payload_read_sized::<4>(ctx, v188);
    let mut v190: u64 = v189 & 2301663912 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v188, v190);
    let mut v192: u64 = v9
        .wrapping_add(18446744073709549984 as u64 as u64);
    let mut v193: u64 = temari_payload_read_sized::<4>(ctx, v192);
    let mut v194: u64 = v193 & 2395369974 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v192, v194);
    let mut v196: u64 = v9
        .wrapping_add(18446744073709550136 as u64 as u64);
    let mut v197: u64 = temari_payload_read_sized::<4>(ctx, v196);
    let mut v198: u64 = v197 & 188508204 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v196, v198);
    let mut v200: u64 = v9
        .wrapping_add(18446744073709550104 as u64 as u64);
    let mut v201: u64 = temari_payload_read_sized::<4>(ctx, v200);
    let mut v202: u64 = v201 & 1510057540 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v200, v202);
    let mut v204: u64 = v9
        .wrapping_add(18446744073709549856 as u64 as u64);
    let mut v205: u64 = temari_payload_read_sized::<4>(ctx, v204);
    let mut v206: u64 = v205 & 750864314 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v204, v206);
    let mut v208: u64 = v9
        .wrapping_add(18446744073709550064 as u64 as u64);
    let mut v209: u64 = temari_payload_read_sized::<4>(ctx, v208);
    let mut v210: u64 = v209 & 2226771048 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v208, v210);
    let mut v212: u64 = v9
        .wrapping_add(18446744073709550080 as u64 as u64);
    let mut v213: u64 = temari_payload_read_sized::<4>(ctx, v212);
    let mut v214: u64 = v213 & 1683405276 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v212, v214);
    let mut v216: u64 = v9
        .wrapping_add(18446744073709550056 as u64 as u64);
    let mut v217: u64 = temari_payload_read_sized::<4>(ctx, v216);
    let mut v218: u64 = v217 & 3588544764 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v216, v218);
    let mut v220: u64 = v9
        .wrapping_add(18446744073709550024 as u64 as u64);
    let mut v221: u64 = temari_payload_read_sized::<4>(ctx, v220);
    let mut v222: u64 = v221 & 3001503056 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v220, v222);
    let mut v224: u32 = (v145 as u64
        & 4169471664 as u64 as u64) as u32;
    let mut v225: u64 = v224 as u64;
    let mut v226: u64 = v9
        .wrapping_add(18446744073709550832 as u64 as u64);
    let mut v227: u64 = temari_payload_read_sized::<4>(ctx, v226);
    let mut v228: u32 = v227 as u32;
    let mut v229: u32 = (v228 as u64).wrapping_sub(v224 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64 ^ v176 as u64) as u32;
    let mut v231: u64 = v230 as u64;
    temari_payload_write_sized::<4>(ctx, v226, v231);
    let mut v233: u64 = v9
        .wrapping_add(18446744073709550048 as u64 as u64);
    let mut v234: u64 = temari_payload_read_sized::<4>(ctx, v233);
    let mut v235: u64 = v234 & 1003497744 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v233, v235);
    let mut v237: u64 = v9
        .wrapping_add(18446744073709550200 as u64 as u64);
    let mut v238: u64 = temari_payload_read_sized::<4>(ctx, v237);
    let mut v239: u64 = v238 & 287624586 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v237, v239);
    let mut v241: u64 = v76.wrapping_sub(v74);
    let mut v242: u64 = v241
        .wrapping_add(1147238812 as u64 as u64);
    let mut v243: u64 = v242 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v75, v243);
    let mut v245: u64 = v9
        .wrapping_add(18446744073709550184 as u64 as u64);
    let mut v246: u64 = temari_payload_read_sized::<4>(ctx, v245);
    let mut v247: u64 = v246 & 2511920940 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v245, v247);
    let mut v249: u64 = v9
        .wrapping_add(18446744073709550152 as u64 as u64);
    let mut v250: u64 = temari_payload_read_sized::<4>(ctx, v249);
    let mut v251: u64 = v250 & 26697886 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v249, v251);
    let mut v253: u64 = v9
        .wrapping_add(18446744073709550232 as u64 as u64);
    let mut v254: u64 = temari_payload_read_sized::<4>(ctx, v253);
    let mut v255: u64 = v254 & 362416596 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v253, v255);
    let mut v257: u64 = v9
        .wrapping_add(18446744073709551000 as u64 as u64);
    let mut v258: u64 = temari_payload_read_sized::<4>(ctx, v257);
    let mut v259: u64 = v258 & 4294967295 as u64 as u64;
    let mut v260: u64 = v259 ^ 1429912773 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v179, v260);
    let mut v262: u64 = v9
        .wrapping_add(18446744073709546456 as u64 as u64);
    let mut v263: u64 = temari_payload_read_sized::<8>(ctx, v262);
    let mut v264: u64 = v9
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v264, v263);
    let mut v266: u64 = v22 << 32 as u64;
    let mut v267: u64 = (v266 as i64 >> 30 as u64)
        as u64;
    let mut v268: u64 = v267.wrapping_add(v16);
    let mut v269: u64 = temari_payload_read_sized::<4>(ctx, v268);
    let mut v270: u64 = v269 << 32 as u64;
    let mut v271: u64 = (v270 as i64 >> 32 as u64)
        as u64;
    let mut v272: u64 = p1
        .wrapping_add(3994213 as u64 as u64);
    let mut v273: u64 = v272.wrapping_add(v271);
    let mut v274: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v274, 90541390983 as u64);
    let mut v276: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v277: u64 = temari_payload_read_sized::<4>(ctx, v276);
    let mut v278: u64 = v277 & 4294967295 as u64 as u64;
    let mut v279: u64 = v273.wrapping_sub(p1);
    *p0 = v273;
    *v0 = v225;
    *v1 = v3;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = 90541390983 as u64 as u64;
    *v13 = v243;
    *v14 = v92;
    *v15 = v278;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = 4 as u64 as u64;
    *v26 = 2245 as u64 as u64;
    return v279;
}
pub(crate) unsafe fn temari_payload_block_3cf540(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v25, v2);
    let mut v27: u32 = v2 as u32;
    let mut v28: u32 = (v27 as u64)
        .wrapping_add(4224699949 as u64 as u64) as u32;
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = v29
        .wrapping_add(3129252284051485871 as u64 as u64);
    let mut v31: u32 = ((v28 as u64) << 1 as u64)
        as u32;
    let mut v32: u32 = (v31 as u64
        & 3874482526 as u64 as u64) as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v30.wrapping_sub(v33);
    let mut v35: u64 = v34
        ^ 3129252284051485871 as u64 as u64;
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v35 << 3 as u64;
    let mut v39: u64 = v37.wrapping_add(v38);
    let mut v40: u64 = temari_payload_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v40
        ^ 289360691352306692 as u64 as u64;
    let mut v42: u64 = v41.wrapping_mul(v5);
    let mut v43: u64 = v41.wrapping_mul(v7);
    let mut v44: u64 = v43
        & 15544139187392303006 as u64 as u64;
    let mut v45: u64 = v42.wrapping_sub(v44);
    let mut v46: u64 = v45
        .wrapping_add(7772069593696151503 as u64 as u64);
    let mut v47: u64 = v46 ^ v20;
    let mut v48: u64 = v34 ^ v47;
    let mut v49: u64 = v48
        ^ 996067419503462440 as u64 as u64;
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    let mut v51: u64 = temari_payload_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v47 ^ v51;
    let mut v53: u64 = v52 & v35;
    let mut v54: u64 = v53 << 1 as u64;
    let mut v55: u64 = v54
        & 4174780852783096668 as u64 as u64;
    let mut v56: u64 = v53.wrapping_sub(v55);
    let mut v57: u64 = v56 << 1 as u64;
    let mut v58: u64 = v57
        .wrapping_add(13398152889637872476 as u64 as u64);
    let mut v59: u64 = v58
        ^ 4833755400547523617 as u64 as u64;
    let mut v60: u64 = v58 << 1 as u64;
    let mut v61: u64 = v60
        & 17723494088772157176 as u64 as u64;
    let mut v62: u64 = v61
        ^ 8202772496621651640 as u64 as u64;
    let mut v63: u64 = v49
        .wrapping_add(361624992468697219 as u64 as u64);
    let mut v64: u64 = v63.wrapping_add(v59);
    let mut v65: u64 = v64.wrapping_add(v62);
    let mut v66: u64 = v65
        ^ 6898388724761987933 as u64 as u64;
    let mut v67: u64 = v65 << 1 as u64;
    let mut v68: u64 = v67
        & 13796777449523975866 as u64 as u64;
    let mut v69: u64 = v68.wrapping_add(v66);
    let mut v70: u64 = v69
        .wrapping_add(11548355348947563683 as u64 as u64);
    let mut v71: u64 = v70 >> 32 as u64;
    let mut v72: u64 = v71
        ^ 17291002836820809598 as u64 as u64;
    let mut v73: u64 = v18
        .wrapping_add(7884484348 as u64 as u64);
    let mut v74: u64 = v71 << 1 as u64;
    let mut v75: u64 = v74 & v73;
    let mut v76: u64 = v72.wrapping_add(v69);
    let mut v77: u64 = v76.wrapping_add(v75);
    let mut v78: u64 = v77
        .wrapping_add(12704096585836305701 as u64 as u64);
    let mut v79: u64 = v78 >> 16 as u64;
    let mut v80: u64 = v78 >> 15 as u64;
    let mut v81: u64 = v79
        ^ 13331790148276568146 as u64 as u64;
    let mut v82: u64 = v80
        & 544247247306586 as u64 as u64;
    let mut v83: u64 = v81.wrapping_add(v77);
    let mut v84: u64 = v83.wrapping_sub(v82);
    let mut v85: u64 = v84
        .wrapping_add(17819050511269289171 as u64 as u64);
    let mut v86: u64 = v85 >> 8 as u64;
    let mut v87: u64 = v85 >> 7 as u64;
    let mut v88: u64 = v86
        ^ 4458561061258803167 as u64 as u64;
    let mut v89: u64 = v87
        & 126095649890398142 as u64 as u64;
    let mut v90: u64 = v88.wrapping_add(v84);
    let mut v91: u64 = v90.wrapping_add(v89);
    let mut v92: u32 = v91 as u32;
    let mut v93: u32 = (v92 as u64)
        .wrapping_add(758818036 as u64 as u64) as u32;
    let mut v94: u64 = v91
        .wrapping_add(3157644734349252636 as u64 as u64);
    let mut v95: u32 = (v93 as u64
        & 812685822 as u64 as u64) as u32;
    let mut v96: u32 = (v93 as u64 >> 1 as u64)
        as u32;
    let mut v97: u32 = (v96 as u64).wrapping_sub(v95 as u64) as u32;
    let mut v98: u32 = (v97 as u64)
        .wrapping_add(406342911 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v100: u32 = (v99 as u64
        ^ 845555552 as u64 as u64) as u32;
    let mut v101: u32 = v94 as u32;
    let mut v102: u32 = ((v101 as u64) << 1 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64)
        .wrapping_add(589851464 as u64 as u64) as u32;
    let mut v104: u32 = ((v100 as u64) << 1 as u64)
        as u32;
    let mut v105: u32 = (v103 as u64
        & 1701701664 as u64 as u64) as u32;
    let mut v106: u32 = (v101 as u64).wrapping_sub(v105 as u64)
        as u32;
    let mut v107: u32 = (v106 as u64)
        .wrapping_add(3293260212 as u64 as u64) as u32;
    let mut v108: u32 = (v104 as u64
        & 1728069760 as u64 as u64) as u32;
    let mut v109: u32 = (v107 as u64 >> 1 as u64)
        as u32;
    let mut v110: u32 = (v109 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v111: u64 = v94 << 1 as u64;
    let mut v112: u64 = v111
        .wrapping_add(76978113781021920 as u64 as u64);
    let mut v113: u64 = v112
        & 3012050970834695816 as u64 as u64;
    let mut v114: u64 = v94.wrapping_sub(v113);
    let mut v115: u64 = v114
        .wrapping_add(8462043569948940724 as u64 as u64);
    let mut v116: u32 = (v110 as u64
        ^ 839123818 as u64 as u64) as u32;
    let mut v117: u64 = v115 ^ v16;
    let mut v118: u32 = v117 as u32;
    let mut v119: u64 = v46 ^ v115;
    let mut v120: u64 = v119
        ^ 9168636342897466507 as u64 as u64;
    let mut v121: u32 = (v100 as u64)
        .wrapping_add(998254800 as u64 as u64) as u32;
    let mut v122: u32 = (v121 as u64).wrapping_sub(v108 as u64)
        as u32;
    let mut v123: u32 = v115 as u32;
    let mut v124: u32 = (v123 as u64 >> 1 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v126: u32 = (v125 as u64
        ^ 543429442 as u64 as u64) as u32;
    let mut v127: u32 = ((v126 as u64) << 1 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64
        & 1724154512 as u64 as u64) as u32;
    let mut v129: u32 = (v126 as u64)
        .wrapping_add(3077261645 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64).wrapping_sub(v128 as u64)
        as u32;
    let mut v131: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        & 109348436 as u64 as u64) as u32;
    let mut v133: u64 = v120.wrapping_add(v35);
    let mut v134: u32 = (v116 as u64)
        .wrapping_add(189451183 as u64 as u64) as u32;
    let mut v135: u32 = (v134 as u64).wrapping_sub(v132 as u64)
        as u32;
    let mut v136: u64 = v133
        ^ 9077532653481555965 as u64 as u64;
    let mut v137: u64 = v133 << 1 as u64;
    let mut v138: u64 = v137
        & 18155065306963111930 as u64 as u64;
    let mut v139: u64 = v138.wrapping_add(v136);
    let mut v140: u64 = v139
        .wrapping_add(9369211420227995651 as u64 as u64);
    let mut v141: u64 = v140 >> 32 as u64;
    let mut v142: u64 = v140 >> 31 as u64;
    let mut v143: u64 = v141
        ^ 18151613709911686939 as u64 as u64;
    let mut v144: u64 = v143.wrapping_add(v139);
    let mut v145: u32 = (v122 as u64
        ^ 2039441984 as u64 as u64) as u32;
    let mut v146: u32 = ((v145 as u64) << 1 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64
        & 4290523108 as u64 as u64) as u32;
    let mut v148: u32 = (v145 as u64)
        .wrapping_add(2145261554 as u64 as u64) as u32;
    let mut v149: u32 = (v148 as u64).wrapping_sub(v147 as u64)
        as u32;
    let mut v150: u32 = (v130 as u64
        ^ 3614133517 as u64 as u64) as u32;
    let mut v151: u64 = v142 & 3737845302 as u64 as u64;
    let mut v152: u64 = v144.wrapping_add(v151);
    let mut v153: u64 = v152
        .wrapping_add(9664341784025860328 as u64 as u64);
    let mut v154: u64 = v153 >> 16 as u64;
    let mut v155: u64 = v153 >> 15 as u64;
    let mut v156: u32 = (v135 as u64
        ^ 3947801372 as u64 as u64) as u32;
    let mut v157: u64 = v154
        ^ 11760596295718331524 as u64 as u64;
    let mut v158: u64 = v157.wrapping_add(v152);
    let mut v159: u32 = ((v150 as u64) << 1 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64
        & 471961876 as u64 as u64) as u32;
    let mut v161: u64 = v155
        & 545312366016246 as u64 as u64;
    let mut v162: u64 = v158.wrapping_sub(v161);
    let mut v163: u64 = v162
        .wrapping_add(16350489562017080420 as u64 as u64);
    let mut v164: u64 = v163 >> 8 as u64;
    let mut v165: u64 = v163 >> 7 as u64;
    let mut v166: u32 = (v93 as u64 ^ v149 as u64) as u32;
    let mut v167: u32 = (v166 as u64
        ^ 530003560 as u64 as u64) as u32;
    let mut v168: u64 = v164
        ^ 16129060418139182591 as u64 as u64;
    let mut v169: u64 = v165
        & 120433895362505726 as u64 as u64;
    let mut v170: u32 = ((v156 as u64) << 1 as u64)
        as u32;
    let mut v171: u32 = ((v167 as u64) << 1 as u64)
        as u32;
    let mut v172: u32 = (v170 as u64
        & 3187455710 as u64 as u64) as u32;
    let mut v173: u32 = (v150 as u64)
        .wrapping_add(2383464586 as u64 as u64) as u32;
    let mut v174: u32 = (v173 as u64).wrapping_sub(v160 as u64)
        as u32;
    let mut v175: u32 = (v156 as u64)
        .wrapping_add(1593727855 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64).wrapping_sub(v172 as u64)
        as u32;
    let mut v177: u64 = v176 as u64;
    let mut v178: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v178, v177);
    let mut v180: u64 = v162
        .wrapping_add(1755114238185102807 as u64 as u64);
    let mut v181: u64 = v180.wrapping_add(v168);
    let mut v182: u64 = v181.wrapping_add(v169);
    let mut v183: u64 = v182 << 1 as u64;
    let mut v184: u64 = v183
        .wrapping_add(15379373885095141660 as u64 as u64);
    let mut v185: u64 = v184
        & 16885183441678346336 as u64 as u64;
    let mut v186: u32 = (v174 as u64 ^ v118 as u64) as u32;
    let mut v187: u64 = v182.wrapping_sub(v185);
    let mut v188: u64 = v187
        .wrapping_add(6908906626531968190 as u64 as u64);
    let mut v189: u32 = v188 as u32;
    let mut v190: u64 = v188 >> 1 as u64;
    let mut v191: u32 = (v171 as u64
        & 215718564 as u64 as u64) as u32;
    let mut v192: u64 = v190 & 870741866 as u64 as u64;
    let mut v193: u64 = v192 ^ 268698210 as u64 as u64;
    let mut v194: u64 = v193 << 1 as u64;
    let mut v195: u64 = v194 & 1141147152 as u64 as u64;
    let mut v196: u64 = v193
        .wrapping_add(1712573325 as u64 as u64);
    let mut v197: u64 = v196.wrapping_sub(v195);
    let mut v198: u32 = (v167 as u64)
        .wrapping_add(2255342930 as u64 as u64) as u32;
    let mut v199: u32 = (v198 as u64).wrapping_sub(v191 as u64)
        as u32;
    let mut v200: u64 = v197 & 4294967290 as u64 as u64;
    let mut v201: u64 = v200 ^ 36973530 as u64 as u64;
    let mut v202: u64 = v201 << 1 as u64;
    let mut v203: u64 = v202 & 683936128 as u64 as u64;
    let mut v204: u64 = v9
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v205: u64 = temari_payload_read_sized::<4>(ctx, v204);
    let mut v206: u32 = v205 as u32;
    let mut v207: u64 = v201.wrapping_sub(v203);
    let mut v208: u32 = v207 as u32;
    let mut v209: u32 = (v208 as u64)
        .wrapping_add(341968065 as u64 as u64) as u32;
    let mut v210: u64 = v188
        ^ 8442591720839173168 as u64 as u64;
    let mut v211: u32 = v210 as u32;
    let mut v212: u32 = ((v211 as u64) << 1 as u64)
        as u32;
    let mut v213: u32 = (v212 as u64)
        .wrapping_add(2755482008 as u64 as u64) as u32;
    let mut v214: u32 = (v213 as u64
        & 4270914450 as u64 as u64) as u32;
    let mut v215: u32 = (v211 as u64).wrapping_sub(v214 as u64)
        as u32;
    let mut v216: u32 = (v215 as u64)
        .wrapping_add(1365714581 as u64 as u64) as u32;
    let mut v217: u64 = v210 << 1 as u64;
    let mut v218: u64 = v217
        .wrapping_add(11953090811450270512 as u64 as u64);
    let mut v219: u32 = (v216 as u64 >> 1 as u64)
        as u32;
    let mut v220: u64 = v218
        & 10405433431003833918 as u64 as u64;
    let mut v221: u64 = v210.wrapping_sub(v220);
    let mut v222: u64 = v221
        .wrapping_add(1955890084372276407 as u64 as u64);
    let mut v223: u32 = v222 as u32;
    let mut v224: u32 = (v219 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v225: u32 = (v223 as u64 >> 1 as u64)
        as u32;
    let mut v226: u32 = (v225 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v227: u32 = (v226 as u64
        ^ 321140226 as u64 as u64) as u32;
    let mut v228: u32 = (v224 as u64
        ^ 837161578 as u64 as u64) as u32;
    let mut v229: u32 = ((v227 as u64) << 1 as u64)
        as u32;
    let mut v230: u32 = (v229 as u64
        & 51145808 as u64 as u64) as u32;
    let mut v231: u32 = (v227 as u64)
        .wrapping_add(1099314744 as u64 as u64) as u32;
    let mut v232: u32 = (v231 as u64).wrapping_sub(v230 as u64)
        as u32;
    let mut v233: u32 = ((v228 as u64) << 1 as u64)
        as u32;
    let mut v234: u64 = v46 ^ v222;
    let mut v235: u64 = v234
        ^ 2587374437290816720 as u64 as u64;
    let mut v236: u32 = (v233 as u64
        & 1157901844 as u64 as u64) as u32;
    let mut v237: u64 = v235.wrapping_add(v35);
    let mut v238: u64 = v237
        ^ 13179766406998081532 as u64 as u64;
    let mut v239: u64 = v237 << 1 as u64;
    let mut v240: u64 = v239
        & 7912788740286611448 as u64 as u64;
    let mut v241: u64 = v240.wrapping_add(v238);
    let mut v242: u64 = v241
        .wrapping_add(5266977666711470084 as u64 as u64);
    let mut v243: u64 = v242 >> 32 as u64;
    let mut v244: u32 = (v228 as u64)
        .wrapping_add(578950938 as u64 as u64) as u32;
    let mut v245: u32 = (v244 as u64).wrapping_sub(v236 as u64)
        as u32;
    let mut v246: u64 = v243 << 1 as u64;
    let mut v247: u64 = v246 & 7503042034 as u64 as u64;
    let mut v248: u32 = (v232 as u64
        ^ 1367745081 as u64 as u64) as u32;
    let mut v249: u32 = ((v248 as u64) << 1 as u64)
        as u32;
    let mut v250: u32 = (v249 as u64
        & 3643366516 as u64 as u64) as u32;
    let mut v251: u32 = (v248 as u64)
        .wrapping_add(1821683258 as u64 as u64) as u32;
    let mut v252: u32 = (v251 as u64).wrapping_sub(v250 as u64)
        as u32;
    let mut v253: u32 = (v245 as u64
        ^ 549458707 as u64 as u64) as u32;
    let mut v254: u64 = v243
        ^ 6845186397555108601 as u64 as u64;
    let mut v255: u64 = v254.wrapping_add(v241);
    let mut v256: u32 = ((v253 as u64) << 1 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 235581828 as u64 as u64) as u32;
    let mut v258: u64 = v255.wrapping_add(v247);
    let mut v259: u32 = (v253 as u64)
        .wrapping_add(117790914 as u64 as u64) as u32;
    let mut v260: u32 = (v259 as u64).wrapping_sub(v257 as u64)
        as u32;
    let mut v261: u64 = v258
        .wrapping_add(16868535342865913099 as u64 as u64);
    let mut v262: u64 = v261 >> 16 as u64;
    let mut v263: u64 = v261 >> 15 as u64;
    let mut v264: u64 = v262
        ^ 6052970391990501640 as u64 as u64;
    let mut v265: u64 = v263
        & 297964344311278 as u64 as u64;
    let mut v266: u64 = v264.wrapping_add(v258);
    let mut v267: u64 = v266.wrapping_sub(v265);
    let mut v268: u64 = v267
        .wrapping_add(10815564950875411459 as u64 as u64);
    let mut v269: u64 = v268 >> 8 as u64;
    let mut v270: u64 = v268 >> 7 as u64;
    let mut v271: u64 = v269
        ^ 17250893211321130751 as u64 as u64;
    let mut v272: u64 = v271.wrapping_add(v267);
    let mut v273: u64 = v270
        & 58256472512708094 as u64 as u64;
    let mut v274: u32 = (v186 as u64 ^ v252 as u64) as u32;
    let mut v275: u32 = (v274 as u64 ^ v223 as u64) as u32;
    let mut v276: u64 = v272.wrapping_add(v273);
    let mut v277: u64 = v276
        .wrapping_add(6435063671058170604 as u64 as u64);
    let mut v278: u32 = (v275 as u64
        ^ 1211212421 as u64 as u64) as u32;
    let mut v279: u32 = ((v278 as u64) << 1 as u64)
        as u32;
    let mut v280: u32 = (v279 as u64
        & 426 as u64 as u64) as u32;
    let mut v281: u32 = (v278 as u64)
        .wrapping_add(969 as u64 as u64) as u32;
    let mut v282: u32 = (v281 as u64).wrapping_sub(v280 as u64)
        as u32;
    let mut v283: u64 = v282 as u64;
    let mut v284: u64 = v283 << 54 as u64;
    let mut v285: u64 = v284
        .wrapping_add(4827858800541171712 as u64 as u64);
    let mut v286: u64 = v285
        ^ 3837066882519662592 as u64 as u64;
    let mut v287: u64 = v286 << 1 as u64;
    let mut v288: u64 = v287
        & 15960757079401037824 as u64 as u64;
    let mut v289: u64 = v286
        .wrapping_add(7981838120524434616 as u64 as u64);
    let mut v290: u32 = v276 as u32;
    let mut v291: u32 = (v290 as u64)
        .wrapping_add(4279874820 as u64 as u64) as u32;
    let mut v292: u32 = (v291 as u64
        & 626534306 as u64 as u64) as u32;
    let mut v293: u64 = v289.wrapping_sub(v288);
    let mut v294: u32 = (v291 as u64 >> 1 as u64)
        as u32;
    let mut v295: u32 = (v294 as u64).wrapping_sub(v292 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64)
        .wrapping_add(850138065 as u64 as u64) as u32;
    let mut v297: u32 = (v296 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v298: u32 = (v297 as u64
        ^ 570713154 as u64 as u64) as u32;
    let mut v299: u32 = ((v298 as u64) << 1 as u64)
        as u32;
    let mut v300: u32 = (v299 as u64
        & 591437956 as u64 as u64) as u32;
    let mut v301: u32 = (v298 as u64)
        .wrapping_add(497144007 as u64 as u64) as u32;
    let mut v302: u32 = (v301 as u64).wrapping_sub(v300 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64
        ^ 497660869 as u64 as u64) as u32;
    let mut v304: u32 = ((v303 as u64) << 1 as u64)
        as u32;
    let mut v305: u32 = (v304 as u64
        & 1254698756 as u64 as u64) as u32;
    let mut v306: u64 = v277 << 1 as u64;
    let mut v307: u64 = v306
        .wrapping_add(2844636616 as u64 as u64);
    let mut v308: u32 = (v303 as u64)
        .wrapping_add(627349378 as u64 as u64) as u32;
    let mut v309: u32 = (v308 as u64).wrapping_sub(v305 as u64)
        as u32;
    let mut v310: u64 = v307 & 3143298290 as u64 as u64;
    let mut v311: u64 = v277.wrapping_sub(v310);
    let mut v312: u32 = v311 as u32;
    let mut v313: u32 = (v312 as u64)
        .wrapping_add(846483805 as u64 as u64) as u32;
    let mut v314: u64 = v313 as u64;
    let mut v315: u32 = (v313 as u64 >> 1 as u64)
        as u32;
    let mut v316: u32 = (v315 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v317: u32 = (v316 as u64
        ^ 29381888 as u64 as u64) as u32;
    let mut v318: u32 = ((v317 as u64) << 1 as u64)
        as u32;
    let mut v319: u32 = (v318 as u64
        & 1741450372 as u64 as u64) as u32;
    let mut v320: u32 = (v317 as u64)
        .wrapping_add(3018243794 as u64 as u64) as u32;
    let mut v321: u32 = (v320 as u64).wrapping_sub(v319 as u64)
        as u32;
    let mut v322: u32 = (v321 as u64
        ^ 4058217554 as u64 as u64) as u32;
    let mut v323: u32 = ((v322 as u64) << 1 as u64)
        as u32;
    let mut v324: u32 = (v323 as u64
        & 3614937280 as u64 as u64) as u32;
    let mut v325: u32 = (v275 as u64 >> 10 as u64)
        as u32;
    let mut v326: u32 = (v325 as u64
        ^ 1182824 as u64 as u64) as u32;
    let mut v327: u64 = v326 as u64;
    let mut v328: u64 = v327
        .wrapping_add(8026792371441086775 as u64 as u64);
    let mut v329: u32 = ((v326 as u64) << 1 as u64)
        as u32;
    let mut v330: u32 = (v329 as u64
        & 2056814 as u64 as u64) as u32;
    let mut v331: u64 = v330 as u64;
    let mut v332: u64 = v328.wrapping_sub(v331);
    let mut v333: u64 = v332
        ^ 8026792371441086775 as u64 as u64;
    let mut v334: u64 = v293
        ^ 7981838120524434616 as u64 as u64;
    let mut v335: u64 = v334 | v333;
    let mut v336: u64 = v335 << 1 as u64;
    let mut v337: u64 = v336
        & 10058206878707241424 as u64 as u64;
    let mut v338: u32 = (v291 as u64 ^ v309 as u64) as u32;
    let mut v339: u32 = (v338 as u64
        ^ 902595458 as u64 as u64) as u32;
    let mut v340: u32 = ((v339 as u64) << 1 as u64)
        as u32;
    let mut v341: u32 = (v322 as u64)
        .wrapping_add(3954952288 as u64 as u64) as u32;
    let mut v342: u32 = (v341 as u64).wrapping_sub(v324 as u64)
        as u32;
    let mut v343: u64 = v335
        .wrapping_add(5029103439353620712 as u64 as u64);
    let mut v344: u64 = v343.wrapping_sub(v337);
    let mut v345: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v346: u64 = temari_payload_read_sized::<4>(ctx, v345);
    let mut v347: u64 = temari_payload_read_sized::<4>(ctx, v178);
    let mut v348: u64 = v347 ^ v346;
    let mut v349: u32 = v348 as u32;
    let mut v350: u32 = (v340 as u64
        & 492712082 as u64 as u64) as u32;
    let mut v351: u64 = v306
        .wrapping_add(4659051022152042336 as u64 as u64);
    let mut v352: u64 = v351
        & 11153217898571413136 as u64 as u64;
    let mut v353: u32 = (v260 as u64 ^ v349 as u64) as u32;
    let mut v354: u32 = (v353 as u64 ^ v342 as u64) as u32;
    let mut v355: u32 = (v354 as u64 ^ v107 as u64) as u32;
    let mut v356: u32 = (v355 as u64 ^ v216 as u64) as u32;
    let mut v357: u32 = (v356 as u64 ^ v313 as u64) as u32;
    let mut v358: u64 = v357 as u64;
    let mut v359: u64 = v277.wrapping_sub(v352);
    let mut v360: u64 = v359
        .wrapping_add(7906134460361727736 as u64 as u64);
    let mut v361: u64 = v360 >> 1 as u64;
    let mut v362: u64 = v361 & 870741866 as u64 as u64;
    let mut v363: u64 = v362 ^ 572674378 as u64 as u64;
    let mut v364: u64 = v363 << 1 as u64;
    let mut v365: u32 = (v357 as u64
        ^ 5415191 as u64 as u64) as u32;
    let mut v366: u64 = v365 as u64;
    temari_payload_write_sized::<4>(ctx, v345, v366);
    let mut v368: u64 = v364 & 55369808 as u64 as u64;
    let mut v369: u64 = v363
        .wrapping_add(12128444207157114924 as u64 as u64);
    let mut v370: u64 = v369.wrapping_sub(v368);
    let mut v371: u32 = (v339 as u64)
        .wrapping_add(246356041 as u64 as u64) as u32;
    let mut v372: u32 = (v371 as u64).wrapping_sub(v350 as u64)
        as u32;
    let mut v373: u64 = v370
        ^ 4131958337504710763 as u64 as u64;
    let mut v374: u64 = v373 << 1 as u64;
    let mut v375: u64 = v374
        & 145242188730767904 as u64 as u64;
    let mut v376: u32 = (v199 as u64 ^ v206 as u64) as u32;
    let mut v377: u32 = (v376 as u64 ^ v189 as u64) as u32;
    let mut v378: u32 = (v377 as u64 ^ v209 as u64) as u32;
    let mut v379: u32 = (v378 as u64 ^ v372 as u64) as u32;
    let mut v380: u64 = v379 as u64;
    temari_payload_write_sized::<4>(ctx, v178, v380);
    let mut v382: u64 = v373
        .wrapping_add(12480093524388826384 as u64 as u64);
    let mut v383: u64 = v382.wrapping_sub(v375);
    let mut v384: u64 = temari_payload_read_sized::<8>(ctx, v25);
    let mut v385: u64 = v384
        .wrapping_add(1 as u64 as u64);
    let mut v386: u64 = v385 & 4294967295 as u64 as u64;
    let mut v387: u32 = (v379 as u64
        ^ 2699331026 as u64 as u64) as u32;
    let mut v388: u64 = v387 as u64;
    temari_payload_write_sized::<4>(ctx, v204, v388);
    let mut v390: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v391: u64 = temari_payload_read_sized::<4>(ctx, v390);
    let mut v392: u32 = v384 as u32;
    let mut v393: u32 = (v392 as u64)
        .wrapping_add(4224699950 as u64 as u64) as u32;
    let mut v394: u32 = v391 as u32;
    let mut v395: u8 = ((v393 >= v394) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v396: u8 = ((v395 as u64
        ^ 1 as u64 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v397: u64 = v360 ^ v383;
    let mut v398: u64 = v397
        ^ 8165416670483679861 as u64 as u64;
    let mut v399: u64 = if 54 as u64
        & 63 as u64 == 0 as u64
    {
        v398
    } else {
        v398 << (54 as u64 & 63 as u64)
            | v398
                >> (64 as u64)
                    .wrapping_sub(
                        54 as u64 & 63 as u64,
                    )
    };
    let mut v400: u64 = v9
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v401: u64 = temari_payload_read_sized::<8>(ctx, v400);
    let mut v402: u32 = v401 as u32;
    let mut v403: u64 = v399 ^ v344;
    let mut v404: u32 = v403 as u32;
    let mut v405: u32 = ((v404 as u64) << 10 as u64)
        as u32;
    let mut v406: u64 = -(v395 as i32) as u64;
    let mut v407: u64 = v401.wrapping_add(v406);
    let mut v408: u64 = v407 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v400, v408);
    let mut v410: u32 = (v405 as u64
        ^ 1214448640 as u64 as u64) as u32;
    let mut v411: u32 = ((v410 as u64) << 1 as u64)
        as u32;
    let mut v412: u32 = (v411 as u64
        & 3936901120 as u64 as u64) as u32;
    let mut v413: u64 = v403 >> 54 as u64;
    let mut v414: u32 = (v410 as u64)
        .wrapping_add(1968450682 as u64 as u64) as u32;
    let mut v415: u32 = (v414 as u64).wrapping_sub(v412 as u64)
        as u32;
    let mut v416: u32 = (v415 as u64
        ^ 1968450682 as u64 as u64) as u32;
    let mut v417: u32 = v413 as u32;
    let mut v418: u32 = (v416 as u64 | v417 as u64) as u32;
    let mut v419: u32 = (v418 as u64
        ^ 605 as u64 as u64) as u32;
    let mut v420: u32 = (v419 as u64
        & 1981930982 as u64 as u64) as u32;
    let mut v421: u32 = (v416 as u64
        & 33572864 as u64 as u64) as u32;
    let mut v422: u32 = (v420 as u64 ^ v421 as u64) as u32;
    let mut v423: u32 = v396 as u32;
    let mut v424: u32 = (v423 as u64).wrapping_add(v402 as u64)
        as u32;
    let mut v425: u64 = v424 as u64;
    let mut v426: u32 = ((v422 as u64) << 1 as u64)
        as u32;
    let mut v427: u32 = (v419 as u64).wrapping_sub(v426 as u64)
        as u32;
    let mut v428: u32 = (v427 as u64)
        .wrapping_add(1948358118 as u64 as u64) as u32;
    let mut v429: u64 = v428 as u64;
    let mut v430: u64 = v424 as i32 as u64;
    let mut v431: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v432: u64 = v430 << 2 as u64;
    let mut v433: u64 = v431.wrapping_add(v432);
    let mut v434: u64 = temari_payload_read_sized::<4>(ctx, v433);
    let mut v435: u64 = v434 << 32 as u64;
    let mut v436: u64 = (v435 as i64 >> 32 as u64)
        as u64;
    let mut v437: u64 = p1
        .wrapping_add(3994944 as u64 as u64);
    let mut v438: u64 = v437.wrapping_add(v436);
    let mut v439: u32 = (v428 as u64
        ^ 13656043 as u64 as u64) as u32;
    let mut v440: u8 = ((v428 == 13656043 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v441: u8 = v439 as u8;
    let mut v442: u8 = (v441 as u64 >> 4 as u64)
        as u8;
    let mut v443: u8 = (v442 as u64 ^ v441 as u64) as u8;
    let mut v444: u8 = (v443 as u64 >> 2 as u64)
        as u8;
    let mut v445: u8 = (v444 as u64 ^ v443 as u64) as u8;
    let mut v446: u8 = (v445 as u64 >> 1 as u64)
        as u8;
    let mut v447: u8 = (v446 as u64 ^ v445 as u64) as u8;
    let mut v448: u64 = v439 as u64;
    *p0 = v438;
    *v0 = v277;
    *v1 = v386;
    *v3 = v408;
    *v4 = 16707076285520348063 as u64 as u64;
    *v6 = 14967408497331144510 as u64 as u64;
    *v8 = v9;
    *v10 = v11;
    *v12 = v386;
    *v13 = v358;
    *v14 = v425;
    *v15 = v448;
    *v17 = 8589934592 as u64 as u64;
    *v19 = v360;
    *v21 = v314;
    *v22 = v429;
    let mut v465: u8 = ((v447 as u64) << 2 as u64)
        as u8;
    let mut v466: u8 = (v465 as u64
        & 4 as u64 as u64) as u8;
    let mut v467: u8 = (v466 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v468: u64 = v467 as u64;
    let mut v469: u64 = (if v440 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v470: u32 = (v428 as u64 >> 24 as u64)
        as u32;
    let mut v471: u32 = (v470 as u64
        & 128 as u64 as u64) as u32;
    let mut v472: u64 = v471 as u64;
    let mut v473: u64 = v469 | v472;
    let mut v474: u64 = v473 | v468;
    *v23 = v474;
    *v24 = 2245 as u64 as u64;
    let mut v477: u64 = v438.wrapping_sub(p1);
    return v477;
}
pub(crate) unsafe fn temari_payload_block_3cfe7c(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = v7
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v23: u64 = temari_payload_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v7
        .wrapping_add(18446744073709549896 as u64 as u64);
    let mut v25: u64 = temari_payload_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v23.wrapping_sub(v25);
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v22, v27);
    let mut v29: u64 = v7
        .wrapping_add(18446744073709549984 as u64 as u64);
    let mut v30: u64 = temari_payload_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v7
        .wrapping_add(18446744073709550560 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v33: u64 = v32.wrapping_sub(v30);
    let mut v34: u64 = v33 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v31, v34);
    let mut v36: u64 = v7
        .wrapping_add(18446744073709550136 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709550568 as u64 as u64);
    let mut v39: u64 = temari_payload_read_sized::<4>(ctx, v38);
    let mut v40: u64 = v39.wrapping_sub(v37);
    let mut v41: u64 = v40 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v38, v41);
    let mut v43: u64 = v7
        .wrapping_add(18446744073709551192 as u64 as u64);
    let mut v44: u64 = temari_payload_read_sized::<8>(ctx, v43);
    let mut v45: u64 = v7
        .wrapping_add(18446744073709550104 as u64 as u64);
    let mut v46: u64 = temari_payload_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v44.wrapping_sub(v46);
    let mut v48: u64 = v47 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v43, v48);
    let mut v50: u64 = v7
        .wrapping_add(18446744073709551032 as u64 as u64);
    let mut v51: u64 = temari_payload_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v7
        .wrapping_add(18446744073709549856 as u64 as u64);
    let mut v53: u64 = temari_payload_read_sized::<4>(ctx, v52);
    let mut v54: u64 = v51.wrapping_sub(v53);
    let mut v55: u64 = v54 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v50, v55);
    let mut v57: u64 = v7
        .wrapping_add(18446744073709551176 as u64 as u64);
    let mut v58: u64 = temari_payload_read_sized::<8>(ctx, v57);
    let mut v59: u64 = v7
        .wrapping_add(18446744073709550064 as u64 as u64);
    let mut v60: u64 = temari_payload_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v58.wrapping_sub(v60);
    let mut v62: u64 = v61 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v57, v62);
    let mut v64: u64 = v7
        .wrapping_add(18446744073709550880 as u64 as u64);
    let mut v65: u64 = temari_payload_read_sized::<8>(ctx, v64);
    let mut v66: u64 = v7
        .wrapping_add(18446744073709550080 as u64 as u64);
    let mut v67: u64 = temari_payload_read_sized::<4>(ctx, v66);
    let mut v68: u64 = v65.wrapping_sub(v67);
    let mut v69: u64 = v68 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v64, v69);
    let mut v71: u64 = v7
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v72: u64 = temari_payload_read_sized::<8>(ctx, v71);
    let mut v73: u64 = v7
        .wrapping_add(18446744073709550056 as u64 as u64);
    let mut v74: u64 = temari_payload_read_sized::<4>(ctx, v73);
    let mut v75: u64 = v72.wrapping_sub(v74);
    let mut v76: u64 = v75 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v71, v76);
    let mut v78: u64 = v7
        .wrapping_add(18446744073709550528 as u64 as u64);
    let mut v79: u64 = temari_payload_read_sized::<8>(ctx, v78);
    let mut v80: u64 = v7
        .wrapping_add(18446744073709550024 as u64 as u64);
    let mut v81: u64 = temari_payload_read_sized::<4>(ctx, v80);
    let mut v82: u64 = v79.wrapping_sub(v81);
    let mut v83: u64 = v82 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v78, v83);
    let mut v85: u64 = v7
        .wrapping_add(18446744073709549760 as u64 as u64);
    let mut v86: u64 = temari_payload_read_sized::<4>(ctx, v85);
    let mut v87: u64 = v7
        .wrapping_add(18446744073709550752 as u64 as u64);
    let mut v88: u64 = temari_payload_read_sized::<4>(ctx, v87);
    let mut v89: u64 = v88 ^ v86;
    let mut v90: u64 = v89 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v87, v90);
    let mut v92: u64 = v7
        .wrapping_add(18446744073709550616 as u64 as u64);
    let mut v93: u64 = temari_payload_read_sized::<8>(ctx, v92);
    let mut v94: u64 = v7
        .wrapping_add(18446744073709550048 as u64 as u64);
    let mut v95: u64 = temari_payload_read_sized::<4>(ctx, v94);
    let mut v96: u64 = v93.wrapping_sub(v95);
    let mut v97: u64 = v7
        .wrapping_add(18446744073709550208 as u64 as u64);
    let mut v98: u64 = temari_payload_read_sized::<4>(ctx, v97);
    let mut v99: u64 = v96 ^ v98;
    let mut v100: u64 = v99 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v97, v100);
    let mut v102: u64 = v7
        .wrapping_add(18446744073709551184 as u64 as u64);
    let mut v103: u64 = temari_payload_read_sized::<8>(ctx, v102);
    let mut v104: u64 = v7
        .wrapping_add(18446744073709550200 as u64 as u64);
    let mut v105: u64 = temari_payload_read_sized::<4>(ctx, v104);
    let mut v106: u64 = v103.wrapping_sub(v105);
    let mut v107: u64 = v106 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v102, v107);
    let mut v109: u64 = v7
        .wrapping_add(18446744073709550288 as u64 as u64);
    let mut v110: u64 = temari_payload_read_sized::<8>(ctx, v109);
    let mut v111: u64 = v7
        .wrapping_add(18446744073709550872 as u64 as u64);
    let mut v112: u64 = temari_payload_read_sized::<4>(ctx, v111);
    let mut v113: u64 = v112 ^ v110;
    let mut v114: u64 = v113 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<4>(ctx, v111, v114);
    let mut v116: u64 = v7
        .wrapping_add(18446744073709551024 as u64 as u64);
    let mut v117: u64 = temari_payload_read_sized::<8>(ctx, v116);
    let mut v118: u64 = v7
        .wrapping_add(18446744073709550184 as u64 as u64);
    let mut v119: u64 = temari_payload_read_sized::<4>(ctx, v118);
    let mut v120: u64 = v117.wrapping_sub(v119);
    let mut v121: u64 = v120 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v116, v121);
    let mut v123: u64 = v7
        .wrapping_add(18446744073709551056 as u64 as u64);
    let mut v124: u64 = temari_payload_read_sized::<8>(ctx, v123);
    let mut v125: u64 = v7
        .wrapping_add(18446744073709550152 as u64 as u64);
    let mut v126: u64 = temari_payload_read_sized::<4>(ctx, v125);
    let mut v127: u64 = v124.wrapping_sub(v126);
    let mut v128: u64 = v127 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v123, v128);
    let mut v130: u64 = v7
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v131: u64 = temari_payload_read_sized::<8>(ctx, v130);
    let mut v132: u64 = v7
        .wrapping_add(18446744073709550232 as u64 as u64);
    let mut v133: u64 = temari_payload_read_sized::<4>(ctx, v132);
    let mut v134: u64 = v131.wrapping_sub(v133);
    let mut v135: u64 = v134 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v130, v135);
    let mut v137: u64 = v1
        .wrapping_add(5652501123358275443 as u64 as u64);
    let mut v138: u64 = v137 >> 30 as u64;
    let mut v139: u64 = v138
        ^ 2449967406244835856 as u64 as u64;
    let mut v140: u64 = v138 << 1 as u64;
    let mut v141: u64 = v140 & 33268931550 as u64 as u64;
    let mut v142: u64 = v139.wrapping_add(v1);
    let mut v143: u64 = v142.wrapping_sub(v141);
    let mut v144: u64 = v143
        .wrapping_add(3202533717113439587 as u64 as u64);
    let mut v145: u64 = v144 >> 12 as u64;
    let mut v146: u64 = v144 >> 11 as u64;
    let mut v147: u64 = v145
        ^ 5080201955757098240 as u64 as u64;
    let mut v148: u64 = v147.wrapping_add(v143);
    let mut v149: u64 = v146
        & 8724047088383486 as u64 as u64;
    let mut v150: u64 = v148.wrapping_sub(v149);
    let mut v151: u64 = v150
        .wrapping_add(16569075835065892963 as u64 as u64);
    let mut v152: u64 = v151 >> 2 as u64;
    let mut v153: u64 = v151 >> 1 as u64;
    let mut v154: u64 = v152
        ^ 681170564900074756 as u64 as u64;
    let mut v155: u64 = v153
        & 7861030907054626294 as u64 as u64;
    let mut v156: u64 = v150
        .wrapping_add(15887905270165818207 as u64 as u64);
    let mut v157: u64 = v156.wrapping_add(v154);
    let mut v158: u64 = v157.wrapping_sub(v155);
    let mut v159: u64 = v158 << 1 as u64;
    let mut v160: u64 = v159
        & 16900861966982827218 as u64 as u64;
    let mut v161: u64 = v158.wrapping_sub(v160);
    let mut v162: u64 = v161
        .wrapping_add(8450430983491413609 as u64 as u64);
    let mut v163: u64 = v162
        ^ 7165124525566519274 as u64 as u64;
    let mut v164: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v165: u64 = temari_payload_read_sized::<4>(ctx, v164);
    let mut v166: u64 = v165 ^ v162;
    let mut v167: u32 = v166 as u32;
    let mut v168: u32 = v162 as u32;
    let mut v169: u32 = (v168 as u64 >> 1 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64
        ^ 851584872 as u64 as u64) as u32;
    let mut v172: u32 = ((v171 as u64) << 1 as u64)
        as u32;
    let mut v173: u32 = (v172 as u64
        & 1187824320 as u64 as u64) as u32;
    let mut v174: u32 = (v171 as u64)
        .wrapping_add(795861493 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64).wrapping_sub(v173 as u64)
        as u32;
    let mut v176: u32 = (v175 as u64
        ^ 90652021 as u64 as u64) as u32;
    let mut v177: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64
        & 3341880788 as u64 as u64) as u32;
    let mut v179: u32 = (v176 as u64).wrapping_sub(v178 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64)
        .wrapping_add(1670940410 as u64 as u64) as u32;
    let mut v181: u64 = v180 as u64;
    let mut v182: u64 = v162 >> 30 as u64;
    let mut v183: u64 = v162 >> 29 as u64;
    let mut v184: u64 = v182
        ^ 2456823554565191980 as u64 as u64;
    let mut v185: u64 = v183 & 34356960254 as u64 as u64;
    let mut v186: u64 = v185
        ^ 18446744060366089639 as u64 as u64;
    let mut v187: u64 = v163
        .wrapping_add(15989920525814779393 as u64 as u64);
    let mut v188: u64 = v187.wrapping_add(v184);
    let mut v189: u64 = v188.wrapping_add(v186);
    let mut v190: u64 = v189
        ^ 7331048752166730735 as u64 as u64;
    let mut v191: u64 = v189 << 1 as u64;
    let mut v192: u64 = v191
        & 14662097504333461470 as u64 as u64;
    let mut v193: u64 = v192.wrapping_add(v190);
    let mut v194: u64 = v193
        .wrapping_add(11115695321542820881 as u64 as u64);
    let mut v195: u64 = v194 >> 11 as u64;
    let mut v196: u64 = v194 >> 10 as u64;
    let mut v197: u64 = v195
        ^ 579347599545608224 as u64 as u64;
    let mut v198: u64 = v196
        & 12240704025112510 as u64 as u64;
    let mut v199: u64 = v197.wrapping_add(v193);
    let mut v200: u64 = v199.wrapping_sub(v198);
    let mut v201: u64 = v200
        .wrapping_add(10536347721997212657 as u64 as u64);
    let mut v202: u64 = v201 >> 2 as u64;
    let mut v203: u64 = v201 >> 1 as u64;
    let mut v204: u64 = v202
        ^ 10399474013088041024 as u64 as u64;
    let mut v205: u64 = v204.wrapping_add(v200);
    let mut v206: u64 = v203
        & 6871168084388245374 as u64 as u64;
    let mut v207: u64 = v205.wrapping_sub(v206);
    let mut v208: u64 = v207
        .wrapping_add(6034245353770310974 as u64 as u64);
    let mut v209: u32 = v207 as u32;
    let mut v210: u32 = (v209 as u64)
        .wrapping_add(3198096305 as u64 as u64) as u32;
    let mut v211: u32 = (v210 as u64 >> 1 as u64)
        as u32;
    let mut v212: u32 = (v210 as u64
        & 638568378 as u64 as u64) as u32;
    let mut v213: u32 = (v211 as u64).wrapping_sub(v212 as u64)
        as u32;
    let mut v214: u32 = (v213 as u64)
        .wrapping_add(856155101 as u64 as u64) as u32;
    let mut v215: u32 = (v214 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64
        ^ 331489378 as u64 as u64) as u32;
    let mut v217: u32 = ((v216 as u64) << 1 as u64)
        as u32;
    let mut v218: u32 = (v217 as u64
        & 29895812 as u64 as u64) as u32;
    let mut v219: u32 = (v216 as u64)
        .wrapping_add(15572566 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64).wrapping_sub(v218 as u64)
        as u32;
    let mut v221: u32 = (v220 as u64
        ^ 6935639 as u64 as u64) as u32;
    let mut v222: u32 = ((v221 as u64) << 1 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        & 1012061380 as u64 as u64) as u32;
    let mut v224: u32 = (v221 as u64)
        .wrapping_add(506030690 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v226: u64 = v207
        .wrapping_add(8653934059581920458 as u64 as u64);
    let mut v227: u64 = v226 >> 25 as u64;
    let mut v228: u64 = v227
        ^ 5764132533132824043 as u64 as u64;
    let mut v229: u64 = v227 << 1 as u64;
    let mut v230: u64 = v229
        & 1097755204566 as u64 as u64;
    let mut v231: u64 = v208 << 1 as u64;
    let mut v232: u64 = v231
        .wrapping_add(523136230 as u64 as u64);
    let mut v233: u64 = v232 & 3634160396 as u64 as u64;
    let mut v234: u64 = v208.wrapping_sub(v233);
    let mut v235: u32 = v234 as u32;
    let mut v236: u32 = (v235 as u64)
        .wrapping_add(2078648313 as u64 as u64) as u32;
    let mut v237: u64 = v228.wrapping_add(v208);
    let mut v238: u64 = v237.wrapping_add(v230);
    let mut v239: u64 = v238
        .wrapping_add(15302300246388337057 as u64 as u64);
    let mut v240: u64 = v239 >> 9 as u64;
    let mut v241: u64 = v239 >> 8 as u64;
    let mut v242: u64 = v240
        ^ 2351445116812585542 as u64 as u64;
    let mut v243: u64 = v241
        & 52910972878072690 as u64 as u64;
    let mut v244: u64 = v242.wrapping_add(v238);
    let mut v245: u64 = v244.wrapping_sub(v243);
    let mut v246: u64 = v245
        .wrapping_add(12950855129575751515 as u64 as u64);
    let mut v247: u64 = v246 >> 6 as u64;
    let mut v248: u64 = v246 >> 5 as u64;
    let mut v249: u64 = v247
        ^ 144141662522966336 as u64 as u64;
    let mut v250: u64 = v248
        & 288177427257490814 as u64 as u64;
    let mut v251: u64 = v245
        .wrapping_add(12806713467052785179 as u64 as u64);
    let mut v252: u64 = v251.wrapping_add(v249);
    let mut v253: u64 = v252.wrapping_sub(v250);
    let mut v254: u64 = v253 << 1 as u64;
    let mut v255: u64 = v254
        & 4814404329575322596 as u64 as u64;
    let mut v256: u64 = v253.wrapping_sub(v255);
    let mut v257: u64 = v256
        .wrapping_add(2407202164787661298 as u64 as u64);
    let mut v258: u32 = v257 as u32;
    let mut v259: u32 = (v258 as u64 >> 1 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v261: u32 = (v260 as u64
        ^ 57026154 as u64 as u64) as u32;
    let mut v262: u32 = ((v261 as u64) << 1 as u64)
        as u32;
    let mut v263: u32 = (v262 as u64
        & 88654416 as u64 as u64) as u32;
    let mut v264: u32 = (v261 as u64)
        .wrapping_add(2192337341 as u64 as u64) as u32;
    let mut v265: u32 = (v264 as u64).wrapping_sub(v263 as u64)
        as u32;
    let mut v266: u32 = (v265 as u64
        ^ 2394743103 as u64 as u64) as u32;
    let mut v267: u32 = ((v266 as u64) << 1 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64
        & 2934158820 as u64 as u64) as u32;
    let mut v269: u32 = (v266 as u64)
        .wrapping_add(3614563063 as u64 as u64) as u32;
    let mut v270: u32 = (v269 as u64).wrapping_sub(v268 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64 ^ v258 as u64) as u32;
    let mut v272: u64 = v271 as u64;
    let mut v273: u64 = v257
        ^ 2407202164787661298 as u64 as u64;
    let mut v274: u64 = v273
        .wrapping_add(13372611725876336308 as u64 as u64);
    let mut v275: u64 = v274
        ^ 11222618006367289335 as u64 as u64;
    let mut v276: u64 = v274 << 1 as u64;
    let mut v277: u64 = v276
        & 3998491939025027054 as u64 as u64;
    let mut v278: u64 = v277.wrapping_add(v275);
    let mut v279: u64 = v278
        .wrapping_add(7224126067342262281 as u64 as u64);
    let mut v280: u64 = v279 >> 29 as u64;
    let mut v281: u64 = v280
        ^ 6840947939686087163 as u64 as u64;
    let mut v282: u64 = v280 << 1 as u64;
    let mut v283: u64 = v282 & 68717114358 as u64 as u64;
    let mut v284: u64 = v281.wrapping_add(v278);
    let mut v285: u64 = v284.wrapping_add(v283);
    let mut v286: u64 = v285
        .wrapping_add(383178127656175118 as u64 as u64);
    let mut v287: u64 = v286 >> 14 as u64;
    let mut v288: u64 = v286 >> 13 as u64;
    let mut v289: u64 = v287
        ^ 6254847871888064501 as u64 as u64;
    let mut v290: u64 = v288
        & 947778754576362 as u64 as u64;
    let mut v291: u64 = v289.wrapping_add(v285);
    let mut v292: u64 = v291.wrapping_add(v290);
    let mut v293: u64 = v292
        .wrapping_add(12575074329477662233 as u64 as u64);
    let mut v294: u64 = v293 >> 5 as u64;
    let mut v295: u64 = v293 >> 4 as u64;
    let mut v296: u64 = v294
        ^ 15024602647254533172 as u64 as u64;
    let mut v297: u64 = v295
        & 1079675329875802006 as u64 as u64;
    let mut v298: u64 = v292
        .wrapping_add(15997215755932680677 as u64 as u64);
    let mut v299: u64 = v298.wrapping_add(v296);
    let mut v300: u64 = v299.wrapping_sub(v297);
    let mut v301: u64 = v300 << 1 as u64;
    let mut v302: u64 = v301
        & 13601116949289013554 as u64 as u64;
    let mut v303: u64 = v300.wrapping_sub(v302);
    let mut v304: u64 = v303
        .wrapping_add(6800558474644506777 as u64 as u64);
    let mut v305: u32 = v304 as u32;
    let mut v306: u32 = (v305 as u64 >> 1 as u64)
        as u32;
    let mut v307: u32 = (v306 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v308: u32 = (v307 as u64
        ^ 853946658 as u64 as u64) as u32;
    let mut v309: u32 = ((v308 as u64) << 1 as u64)
        as u32;
    let mut v310: u32 = (v309 as u64
        & 1724418132 as u64 as u64) as u32;
    let mut v311: u32 = (v308 as u64)
        .wrapping_add(1065110715 as u64 as u64) as u32;
    let mut v312: u32 = (v311 as u64).wrapping_sub(v310 as u64)
        as u32;
    let mut v313: u32 = (v312 as u64
        ^ 2921648571 as u64 as u64) as u32;
    let mut v314: u32 = ((v313 as u64) << 1 as u64)
        as u32;
    let mut v315: u32 = (v314 as u64
        & 1528021388 as u64 as u64) as u32;
    let mut v316: u64 = v304 >> 26 as u64;
    let mut v317: u64 = v304 >> 25 as u64;
    let mut v318: u64 = v316
        ^ 9088123046216769330 as u64 as u64;
    let mut v319: u32 = (v313 as u64)
        .wrapping_add(2911494342 as u64 as u64) as u32;
    let mut v320: u32 = (v319 as u64).wrapping_sub(v315 as u64)
        as u32;
    let mut v321: u64 = v304
        ^ 13221618271900080202 as u64 as u64;
    let mut v322: u64 = v317 & 409495854166 as u64 as u64;
    let mut v323: u64 = v322 ^ 391216021522 as u64 as u64;
    let mut v324: u64 = v321
        .wrapping_add(9358620833294225877 as u64 as u64);
    let mut v325: u64 = v324.wrapping_add(v318);
    let mut v326: u64 = v325.wrapping_add(v323);
    let mut v327: u64 = v326
        ^ 18396956982330743727 as u64 as u64;
    let mut v328: u64 = v326 << 1 as u64;
    let mut v329: u64 = v328
        & 18347169890951935838 as u64 as u64;
    let mut v330: u64 = v329.wrapping_add(v327);
    let mut v331: u64 = v330
        .wrapping_add(49787091378807889 as u64 as u64);
    let mut v332: u64 = v331 >> 9 as u64;
    let mut v333: u64 = v331 >> 8 as u64;
    let mut v334: u64 = v332
        ^ 3025291398258081663 as u64 as u64;
    let mut v335: u64 = v333
        & 69802491368144638 as u64 as u64;
    let mut v336: u64 = v334.wrapping_add(v330);
    let mut v337: u64 = v336.wrapping_add(v335);
    let mut v338: u64 = v337
        .wrapping_add(15471239766830277842 as u64 as u64);
    let mut v339: u64 = v338 >> 4 as u64;
    let mut v340: u64 = v338 >> 3 as u64;
    let mut v341: u64 = v339
        ^ 9215199362562390779 as u64 as u64;
    let mut v342: u64 = v340
        & 2289497660628923894 as u64 as u64;
    let mut v343: u64 = v341.wrapping_add(v337);
    let mut v344: u64 = v343.wrapping_add(v342);
    let mut v345: u64 = v344 << 1 as u64;
    let mut v346: u64 = v345
        .wrapping_add(982865762467304366 as u64 as u64);
    let mut v347: u64 = v346
        & 1289617917747860802 as u64 as u64;
    let mut v348: u64 = v344.wrapping_sub(v347);
    let mut v349: u64 = v348
        .wrapping_add(6900849363141817464 as u64 as u64);
    let mut v350: u32 = v12 as u32;
    let mut v351: u64 = v349
        ^ 14725718602010057628 as u64 as u64;
    let mut v352: u32 = v349 as u32;
    let mut v353: u32 = (v352 as u64 >> 1 as u64)
        as u32;
    let mut v354: u32 = (v353 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v355: u32 = (v354 as u64
        ^ 805324328 as u64 as u64) as u32;
    let mut v356: u32 = ((v355 as u64) << 1 as u64)
        as u32;
    let mut v357: u32 = (v356 as u64
        & 562596564 as u64 as u64) as u32;
    let mut v358: u32 = (v355 as u64)
        .wrapping_add(3571238398 as u64 as u64) as u32;
    let mut v359: u32 = (v358 as u64).wrapping_sub(v357 as u64)
        as u32;
    let mut v360: u32 = (v359 as u64
        ^ 382518858 as u64 as u64) as u32;
    let mut v361: u32 = ((v360 as u64) << 1 as u64)
        as u32;
    let mut v362: u32 = (v361 as u64
        & 3756794548 as u64 as u64) as u32;
    let mut v363: u32 = (v360 as u64).wrapping_sub(v362 as u64)
        as u32;
    let mut v364: u32 = (v363 as u64)
        .wrapping_add(4025880922 as u64 as u64) as u32;
    let mut v365: u64 = v364 as u64;
    let mut v366: u64 = v349 >> 29 as u64;
    let mut v367: u64 = v366
        ^ 10941054312487298968 as u64 as u64;
    let mut v368: u64 = v366 << 1 as u64;
    let mut v369: u64 = v368 & 31907872756 as u64 as u64;
    let mut v370: u64 = v369 ^ 18350092484 as u64 as u64;
    let mut v371: u64 = v351
        .wrapping_add(7505689770300948486 as u64 as u64);
    let mut v372: u64 = v371.wrapping_add(v367);
    let mut v373: u64 = v372.wrapping_add(v370);
    let mut v374: u64 = v373
        ^ 3780471703234527007 as u64 as u64;
    let mut v375: u64 = v373 << 1 as u64;
    let mut v376: u64 = v375
        & 7560943406469054014 as u64 as u64;
    let mut v377: u64 = v376.wrapping_add(v374);
    let mut v378: u64 = v377
        .wrapping_add(14666272370475024609 as u64 as u64);
    let mut v379: u64 = v378 >> 9 as u64;
    let mut v380: u64 = v378 >> 8 as u64;
    let mut v381: u64 = v379
        ^ 16137223183600807891 as u64 as u64;
    let mut v382: u64 = v380
        & 64701832247828390 as u64 as u64;
    let mut v383: u64 = v381.wrapping_add(v377);
    let mut v384: u64 = v383.wrapping_add(v382);
    let mut v385: u64 = v384
        .wrapping_add(16975793260583768334 as u64 as u64);
    let mut v386: u64 = v385 >> 4 as u64;
    let mut v387: u64 = v385 >> 3 as u64;
    let mut v388: u64 = v386
        ^ 17858788477046804407 as u64 as u64;
    let mut v389: u64 = v387
        & 1129931815888199534 as u64 as u64;
    let mut v390: u64 = v388.wrapping_add(v384);
    let mut v391: u64 = v390.wrapping_add(v389);
    let mut v392: u64 = v391 << 1 as u64;
    let mut v393: u64 = v392
        .wrapping_add(16680753640783479470 as u64 as u64);
    let mut v394: u64 = v393
        & 13333576879864854636 as u64 as u64;
    let mut v395: u64 = v391.wrapping_sub(v394);
    let mut v396: u64 = v395
        .wrapping_add(5783793223469391245 as u64 as u64);
    let mut v397: u32 = v396 as u32;
    let mut v398: u32 = (v397 as u64 >> 1 as u64)
        as u32;
    let mut v399: u32 = (v398 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v400: u32 = (v399 as u64
        ^ 826410344 as u64 as u64) as u32;
    let mut v401: u32 = ((v400 as u64) << 1 as u64)
        as u32;
    let mut v402: u32 = (v401 as u64
        & 1128812180 as u64 as u64) as u32;
    let mut v403: u32 = (v400 as u64)
        .wrapping_add(3988107215 as u64 as u64) as u32;
    let mut v404: u32 = (v403 as u64).wrapping_sub(v402 as u64)
        as u32;
    let mut v405: u32 = (v404 as u64
        ^ 3920859053 as u64 as u64) as u32;
    let mut v406: u32 = ((v405 as u64) << 1 as u64)
        as u32;
    let mut v407: u32 = (v406 as u64
        & 3103740836 as u64 as u64) as u32;
    let mut v408: u32 = (v405 as u64)
        .wrapping_add(1551870419 as u64 as u64) as u32;
    let mut v409: u32 = (v408 as u64).wrapping_sub(v407 as u64)
        as u32;
    let mut v410: u32 = (v409 as u64 ^ v397 as u64) as u32;
    let mut v411: u64 = v410 as u64;
    let mut v412: u64 = v396
        ^ 18430885772439215261 as u64 as u64;
    let mut v413: u64 = v396 >> 29 as u64;
    let mut v414: u64 = v413
        ^ 13904135559057072318 as u64 as u64;
    let mut v415: u64 = v413 << 1 as u64;
    let mut v416: u64 = v415 & 65891971546 as u64 as u64;
    let mut v417: u64 = v416
        ^ 18446744007868251815 as u64 as u64;
    let mut v418: u64 = v412
        .wrapping_add(4542608546163579119 as u64 as u64);
    let mut v419: u64 = v418.wrapping_add(v414);
    let mut v420: u64 = v419.wrapping_add(v417);
    let mut v421: u64 = v420
        ^ 18427444885368253951 as u64 as u64;
    let mut v422: u64 = v420 << 1 as u64;
    let mut v423: u64 = v422
        & 18408145697026956286 as u64 as u64;
    let mut v424: u64 = v423.wrapping_add(v421);
    let mut v425: u64 = v424
        .wrapping_add(19299188341297665 as u64 as u64);
    let mut v426: u64 = v425 >> 11 as u64;
    let mut v427: u64 = v425 >> 10 as u64;
    let mut v428: u64 = v426
        ^ 17707022040868830895 as u64 as u64;
    let mut v429: u64 = v427
        & 15751010605563230 as u64 as u64;
    let mut v430: u64 = v428.wrapping_add(v424);
    let mut v431: u64 = v430.wrapping_add(v429);
    let mut v432: u64 = v431
        .wrapping_add(759021221182018386 as u64 as u64);
    let mut v433: u64 = v432 >> 8 as u64;
    let mut v434: u64 = v432 >> 7 as u64;
    let mut v435: u64 = v433
        ^ 396598242454545458 as u64 as u64;
    let mut v436: u64 = v434
        & 71494643546044314 as u64 as u64;
    let mut v437: u64 = v431
        .wrapping_add(362422978727472928 as u64 as u64);
    let mut v438: u64 = v437.wrapping_add(v435);
    let mut v439: u64 = v438.wrapping_sub(v436);
    let mut v440: u64 = v439 << 1 as u64;
    let mut v441: u64 = v440
        & 7970636766462014714 as u64 as u64;
    let mut v442: u64 = v439.wrapping_sub(v441);
    let mut v443: u64 = v442
        .wrapping_add(3985318383231007357 as u64 as u64);
    let mut v444: u32 = v443 as u32;
    let mut v445: u32 = (v444 as u64 >> 1 as u64)
        as u32;
    let mut v446: u32 = (v445 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v447: u32 = (v446 as u64
        ^ 46159210 as u64 as u64) as u32;
    let mut v448: u32 = ((v447 as u64) << 1 as u64)
        as u32;
    let mut v449: u32 = (v448 as u64
        & 1129107008 as u64 as u64) as u32;
    let mut v450: u32 = (v447 as u64)
        .wrapping_add(700411829 as u64 as u64) as u32;
    let mut v451: u32 = (v450 as u64).wrapping_sub(v449 as u64)
        as u32;
    let mut v452: u32 = (v451 as u64
        ^ 697782049 as u64 as u64) as u32;
    let mut v453: u32 = ((v452 as u64) << 1 as u64)
        as u32;
    let mut v454: u32 = (v453 as u64
        & 1566060380 as u64 as u64) as u32;
    let mut v455: u32 = (v452 as u64)
        .wrapping_add(783030190 as u64 as u64) as u32;
    let mut v456: u32 = (v455 as u64).wrapping_sub(v454 as u64)
        as u32;
    let mut v457: u64 = v443
        ^ 11732022499874149223 as u64 as u64;
    let mut v458: u64 = v443 >> 30 as u64;
    let mut v459: u64 = v443 >> 29 as u64;
    let mut v460: u64 = v458
        ^ 12483976450967134205 as u64 as u64;
    let mut v461: u64 = v459 & 25618652554 as u64 as u64;
    let mut v462: u64 = v461 ^ 21852585984 as u64 as u64;
    let mut v463: u64 = v457
        .wrapping_add(5962767611816128827 as u64 as u64);
    let mut v464: u64 = v463.wrapping_add(v460);
    let mut v465: u64 = v464.wrapping_add(v462);
    let mut v466: u64 = v465
        ^ 7599501525693497279 as u64 as u64;
    let mut v467: u64 = v465 << 1 as u64;
    let mut v468: u64 = v467
        & 15199003051386994558 as u64 as u64;
    let mut v469: u64 = v468.wrapping_add(v466);
    let mut v470: u64 = v469
        .wrapping_add(10847242548016054337 as u64 as u64);
    let mut v471: u64 = v470 >> 14 as u64;
    let mut v472: u64 = v470 >> 13 as u64;
    let mut v473: u64 = v471
        ^ 18410406983522680563 as u64 as u64;
    let mut v474: u64 = v472
        & 1635213477871078 as u64 as u64;
    let mut v475: u64 = v473.wrapping_add(v469);
    let mut v476: u64 = v475.wrapping_add(v474);
    let mut v477: u64 = v476
        .wrapping_add(10883579638202925390 as u64 as u64);
    let mut v478: u64 = v477 >> 5 as u64;
    let mut v479: u64 = v477 >> 4 as u64;
    let mut v480: u64 = v478
        ^ 16244556574188881153 as u64 as u64;
    let mut v481: u64 = v479
        & 945610485220799996 as u64 as u64;
    let mut v482: u64 = v480.wrapping_add(v476);
    let mut v483: u64 = v482.wrapping_sub(v481);
    let mut v484: u64 = v483
        .wrapping_add(2940662606932837727 as u64 as u64);
    let mut v485: u32 = v483 as u32;
    let mut v486: u32 = (v485 as u64)
        .wrapping_add(1635695693 as u64 as u64) as u32;
    let mut v487: u32 = (v486 as u64 >> 1 as u64)
        as u32;
    let mut v488: u32 = (v486 as u64
        & 407752700 as u64 as u64) as u32;
    let mut v489: u64 = v483
        .wrapping_add(1186261530777101256 as u64 as u64);
    let mut v490: u64 = v489 >> 30 as u64;
    let mut v491: u64 = v489 >> 29 as u64;
    let mut v492: u64 = v490
        ^ 9268419028296664395 as u64 as u64;
    let mut v493: u64 = v491 & 34255926632 as u64 as u64;
    let mut v494: u32 = (v487 as u64).wrapping_sub(v488 as u64)
        as u32;
    let mut v495: u32 = (v494 as u64)
        .wrapping_add(203876350 as u64 as u64) as u32;
    let mut v496: u32 = (v495 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v497: u32 = (v496 as u64
        ^ 31614024 as u64 as u64) as u32;
    let mut v498: u32 = ((v497 as u64) << 1 as u64)
        as u32;
    let mut v499: u32 = (v498 as u64
        & 50382912 as u64 as u64) as u32;
    let mut v500: u32 = (v497 as u64)
        .wrapping_add(92824608 as u64 as u64) as u32;
    let mut v501: u32 = (v500 as u64).wrapping_sub(v499 as u64)
        as u32;
    let mut v502: u32 = (v501 as u64
        ^ 17327632 as u64 as u64) as u32;
    let mut v503: u32 = ((v502 as u64) << 1 as u64)
        as u32;
    let mut v504: u32 = (v503 as u64
        & 1304517300 as u64 as u64) as u32;
    let mut v505: u32 = (v502 as u64)
        .wrapping_add(653307230 as u64 as u64) as u32;
    let mut v506: u32 = (v505 as u64).wrapping_sub(v504 as u64)
        as u32;
    let mut v507: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v508: u64 = temari_payload_read_sized::<8>(ctx, v507);
    let mut v509: u64 = v508
        .wrapping_add(11 as u64 as u64);
    let mut v510: u64 = v509 & 4294967295 as u64 as u64;
    let mut v511: u32 = v484 as u32;
    let mut v512: u32 = ((v511 as u64) << 1 as u64)
        as u32;
    let mut v513: u32 = (v512 as u64)
        .wrapping_add(771386844 as u64 as u64) as u32;
    let mut v514: u32 = (v513 as u64
        & 1198191498 as u64 as u64) as u32;
    let mut v515: u32 = (v511 as u64)
        .wrapping_add(4206014643 as u64 as u64) as u32;
    let mut v516: u32 = (v515 as u64).wrapping_sub(v514 as u64)
        as u32;
    let mut v517: u64 = v7
        .wrapping_add(18446744073709550888 as u64 as u64);
    let mut v518: u64 = temari_payload_read_sized::<4>(ctx, v517);
    let mut v519: u64 = v518 & 4294967295 as u64 as u64;
    let mut v520: u64 = v519 ^ 2085904606 as u64 as u64;
    let mut v521: u64 = v7
        .wrapping_add(18446744073709550280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v521, v520);
    let mut v523: u32 = (v320 as u64 ^ v167 as u64) as u32;
    let mut v524: u32 = (v523 as u64 ^ v456 as u64) as u32;
    let mut v525: u32 = (v524 as u64 ^ v180 as u64) as u32;
    let mut v526: u32 = (v525 as u64 ^ v305 as u64) as u32;
    let mut v527: u32 = (v526 as u64 ^ v444 as u64) as u32;
    let mut v528: u32 = (v527 as u64
        ^ 2091117413 as u64 as u64) as u32;
    let mut v529: u64 = v528 as u64;
    temari_payload_write_sized::<4>(ctx, v164, v529);
    let mut v531: u32 = (v236 as u64 ^ v350 as u64) as u32;
    let mut v532: u32 = (v531 as u64 ^ v225 as u64) as u32;
    let mut v533: u32 = (v532 as u64 ^ v516 as u64) as u32;
    let mut v534: u32 = (v533 as u64 ^ v506 as u64) as u32;
    let mut v535: u32 = (v534 as u64 ^ v352 as u64) as u32;
    let mut v536: u32 = (v535 as u64 ^ v364 as u64) as u32;
    let mut v537: u32 = (v536 as u64
        ^ 3350991749 as u64 as u64) as u32;
    let mut v538: u64 = v537 as u64;
    let mut v539: u64 = v492.wrapping_add(v484);
    let mut v540: u64 = v539.wrapping_sub(v493);
    let mut v541: u64 = v540
        .wrapping_add(7423923969257150750 as u64 as u64);
    let mut v542: u64 = v541 >> 8 as u64;
    let mut v543: u64 = v541 >> 7 as u64;
    let mut v544: u64 = v542
        ^ 8637303751385382649 as u64 as u64;
    let mut v545: u64 = v544.wrapping_add(v540);
    let mut v546: u64 = v7
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v547: u64 = temari_payload_read_sized::<8>(ctx, v546);
    let mut v548: u64 = v543
        & 124900121743916530 as u64 as u64;
    let mut v549: u64 = v545.wrapping_add(v548);
    let mut v550: u64 = v549
        .wrapping_add(17233364291581319717 as u64 as u64);
    let mut v551: u64 = v550 >> 5 as u64;
    let mut v552: u64 = v550 >> 4 as u64;
    let mut v553: u32 = v551 as u32;
    let mut v554: u32 = (v553 as u64
        ^ 2219902040 as u64 as u64) as u32;
    let mut v555: u32 = v549 as u32;
    let mut v556: u32 = (v554 as u64).wrapping_add(v555 as u64)
        as u32;
    let mut v557: u32 = v552 as u32;
    let mut v558: u32 = (v557 as u64
        & 4150130510 as u64 as u64) as u32;
    let mut v559: u32 = (v556 as u64).wrapping_sub(v558 as u64)
        as u32;
    let mut v560: u32 = ((v559 as u64) << 1 as u64)
        as u32;
    let mut v561: u32 = (v560 as u64)
        .wrapping_add(2694065050 as u64 as u64) as u32;
    let mut v562: u32 = (v561 as u64
        & 2825258288 as u64 as u64) as u32;
    let mut v563: u32 = (v559 as u64)
        .wrapping_add(612178021 as u64 as u64) as u32;
    let mut v564: u32 = (v563 as u64).wrapping_sub(v562 as u64)
        as u32;
    let mut v565: u32 = (v559 as u64)
        .wrapping_add(3494516173 as u64 as u64) as u32;
    let mut v566: u32 = (v565 as u64 >> 1 as u64)
        as u32;
    let mut v567: u32 = (v565 as u64
        & 1029388892 as u64 as u64) as u32;
    let mut v568: u32 = (v566 as u64).wrapping_sub(v567 as u64)
        as u32;
    let mut v569: u32 = (v568 as u64)
        .wrapping_add(514694446 as u64 as u64) as u32;
    let mut v570: u32 = (v569 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v571: u32 = (v570 as u64
        ^ 12997186 as u64 as u64) as u32;
    let mut v572: u32 = ((v571 as u64) << 1 as u64)
        as u32;
    let mut v573: u32 = (v572 as u64
        & 1640024256 as u64 as u64) as u32;
    let mut v574: u32 = (v571 as u64)
        .wrapping_add(3170495600 as u64 as u64) as u32;
    let mut v575: u32 = (v574 as u64).wrapping_sub(v573 as u64)
        as u32;
    let mut v576: u32 = (v575 as u64
        ^ 987475480 as u64 as u64) as u32;
    let mut v577: u32 = ((v576 as u64) << 1 as u64)
        as u32;
    let mut v578: u32 = (v577 as u64
        & 1919017668 as u64 as u64) as u32;
    let mut v579: u32 = (v576 as u64)
        .wrapping_add(3106992487 as u64 as u64) as u32;
    let mut v580: u32 = (v579 as u64).wrapping_sub(v578 as u64)
        as u32;
    let mut v581: u64 = v547
        .wrapping_add(4 as u64 as u64);
    let mut v582: u64 = temari_payload_read_sized::<1>(ctx, v581);
    let mut v583: u32 = v19 as u32;
    let mut v584: u32 = (v564 as u64 ^ v583 as u64) as u32;
    let mut v585: u32 = (v584 as u64 ^ v580 as u64) as u32;
    let mut v586: u32 = (v585 as u64 ^ v271 as u64) as u32;
    let mut v587: u32 = (v586 as u64 ^ v410 as u64) as u32;
    let mut v588: u32 = (v587 as u64
        ^ 1121734121 as u64 as u64) as u32;
    let mut v589: u64 = v588 as u64;
    let mut v590: u64 = v582
        .wrapping_add(5 as u64 as u64);
    let mut v591: u64 = v590 & 15 as u64 as u64;
    let mut v592: u64 = v591.wrapping_add(v547);
    let mut v593: u64 = temari_payload_read_sized::<1>(ctx, v592);
    let mut v594: u64 = v593
        .wrapping_add(7 as u64 as u64);
    let mut v595: u64 = v594 & 15 as u64 as u64;
    let mut v596: u64 = v595.wrapping_add(v547);
    let mut v597: u64 = temari_payload_read_sized::<1>(ctx, v596);
    let mut v598: u64 = v597
        .wrapping_add(9 as u64 as u64);
    let mut v599: u64 = v598 & 15 as u64 as u64;
    let mut v600: u64 = v7
        .wrapping_add(18446744073709551504 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v600, v547);
    let mut v602: u64 = v599.wrapping_add(v547);
    let mut v603: u64 = temari_payload_read_sized::<1>(ctx, v602);
    let mut v604: u64 = v603
        .wrapping_add(12 as u64 as u64);
    let mut v605: u64 = v604 & 15 as u64 as u64;
    let mut v606: u64 = v604 << 1 as u64;
    let mut v607: u64 = v606 & 26 as u64 as u64;
    let mut v608: u64 = v605.wrapping_sub(v607);
    let mut v609: u32 = v608 as u32;
    let mut v610: u32 = (v609 as u64)
        .wrapping_add(109 as u64 as u64) as u32;
    let mut v611: u32 = (v610 as u64
        ^ 1986752418 as u64 as u64) as u32;
    let mut v612: u32 = ((v610 as u64) << 1 as u64)
        as u32;
    let mut v613: u32 = (v612 as u64
        & 414 as u64 as u64) as u32;
    let mut v614: u32 = (v613 as u64
        ^ 154 as u64 as u64) as u32;
    let mut v615: u32 = (v611 as u64)
        .wrapping_add(3751700498 as u64 as u64) as u32;
    let mut v616: u32 = (v615 as u64).wrapping_add(v614 as u64)
        as u32;
    let mut v617: u64 = v616 as u64;
    let mut v618: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v618, v617);
    let mut v620: u64 = v508 << 32 as u64;
    let mut v621: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v622: u64 = (v620 as i64 >> 30 as u64)
        as u64;
    let mut v623: u64 = v621.wrapping_add(v622);
    let mut v624: u64 = temari_payload_read_sized::<4>(ctx, v623);
    let mut v625: u64 = v624 << 32 as u64;
    let mut v626: u64 = (v625 as i64 >> 32 as u64)
        as u64;
    let mut v627: u64 = p1
        .wrapping_add(3997308 as u64 as u64);
    let mut v628: u64 = v626.wrapping_add(v627);
    let mut v629: u8 = ((v628 < v627) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v630: u64 = (18446744073705554307 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v631: u64 = v630 ^ v626;
    let mut v632: u64 = v628 ^ v627;
    let mut v633: u64 = v632 & v631;
    let mut v634: u8 = ((v628 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v635: u8 = v628 as u8;
    let mut v636: u8 = (v635 as u64 >> 4 as u64)
        as u8;
    let mut v637: u8 = (v636 as u64 ^ v635 as u64) as u8;
    let mut v638: u8 = (v637 as u64 >> 2 as u64)
        as u8;
    let mut v639: u8 = (v638 as u64 ^ v637 as u64) as u8;
    let mut v640: u8 = (v639 as u64 >> 1 as u64)
        as u8;
    let mut v641: u8 = (v640 as u64 ^ v639 as u64) as u8;
    let mut v642: u64 = v628.wrapping_sub(p1);
    *p0 = v626;
    *v0 = v540;
    *v2 = 732135343 as u64 as u64;
    *v3 = v628;
    *v4 = 3192377245 as u64 as u64;
    *v5 = v547;
    *v6 = v7;
    *v8 = v9;
    *v10 = v365;
    *v11 = v538;
    *v13 = v529;
    *v14 = v510;
    *v15 = v411;
    *v16 = v181;
    *v17 = v272;
    *v18 = v589;
    let mut v659: u8 = ((v641 as u64) << 2 as u64)
        as u8;
    let mut v660: u8 = (v659 as u64
        & 4 as u64 as u64) as u8;
    let mut v661: u8 = v629;
    let mut v662: u8 = (v660 as u64 | v661 as u64) as u8;
    let mut v663: u8 = (v662 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v664: u64 = v663 as u64;
    let mut v665: u64 = (if v634 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v666: u64 = v628 >> 56 as u64;
    let mut v667: u64 = v666 & 128 as u64 as u64;
    let mut v668: u64 = v633 >> 52 as u64;
    let mut v669: u64 = v668 & 2048 as u64 as u64;
    let mut v670: u64 = v667 | v665;
    let mut v671: u64 = v670 | v669;
    let mut v672: u64 = v671 | v664;
    *v20 = v672;
    *v21 = 2245 as u64 as u64;
    return v642;
}
pub(crate) unsafe fn temari_payload_block_3d0bb0(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v24: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v24, v16);
    let mut v26: u32 = v2 as u32;
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v28: u64 = temari_payload_read_sized::<4>(ctx, v27);
    let mut v29: u32 = v28 as u32;
    let mut v30: u8 = ((v29 < 1443485665 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v32: u64 = v30 as u64;
    temari_payload_write_sized::<4>(ctx, v31, v32);
    let mut v34: u64 = v2
        .wrapping_add(3562831953 as u64 as u64);
    let mut v35: u64 = v34 & 4294967295 as u64 as u64;
    let mut v36: u64 = v8
        .wrapping_add(18446744073709551504 as u64 as u64);
    let mut v37: u64 = temari_payload_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v37.wrapping_add(v35);
    let mut v39: u64 = temari_payload_read_sized::<1>(ctx, v38);
    let mut v40: u64 = v39 & 255 as u64 as u64;
    let mut v41: u64 = v40 ^ 2147433947 as u64 as u64;
    let mut v42: u64 = v39 << 1 as u64;
    let mut v43: u64 = v42 & 438 as u64 as u64;
    let mut v44: u64 = v43.wrapping_add(v41);
    let mut v45: u32 = v44 as u32;
    let mut v46: u32 = (v45 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v47: u32 = (v45 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64)
        .wrapping_add(4273489430 as u64 as u64) as u32;
    let mut v49: u32 = (v48 as u64
        & 3808215150 as u64 as u64) as u32;
    let mut v50: u32 = (v46 as u64).wrapping_sub(v49 as u64) as u32;
    let mut v51: u32 = (v50 as u64)
        .wrapping_add(4040852290 as u64 as u64) as u32;
    let mut v52: u32 = v5 as u32;
    let mut v53: u32 = (v51 as u64 ^ v52 as u64) as u32;
    let mut v54: u32 = (v53 as u64
        ^ 2087015115 as u64 as u64) as u32;
    let mut v55: u32 = (v26 as u64)
        .wrapping_add(3562831953 as u64 as u64) as u32;
    let mut v56: u32 = (v55 as u64).wrapping_add(v54 as u64) as u32;
    let mut v57: u32 = (v56 as u64
        ^ 4210555901 as u64 as u64) as u32;
    let mut v58: u32 = ((v56 as u64) << 1 as u64)
        as u32;
    let mut v59: u32 = (v58 as u64
        & 4126144506 as u64 as u64) as u32;
    let mut v60: u32 = (v59 as u64).wrapping_add(v57 as u64) as u32;
    let mut v61: u32 = (v60 as u64)
        .wrapping_add(84411395 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64 >> 16 as u64)
        as u32;
    let mut v63: u32 = (v62 as u64
        ^ 153231873 as u64 as u64) as u32;
    let mut v64: u32 = (v63 as u64).wrapping_add(v60 as u64) as u32;
    let mut v65: u32 = (v61 as u64 >> 15 as u64)
        as u32;
    let mut v66: u32 = (v65 as u64
        & 113660 as u64 as u64) as u32;
    let mut v67: u32 = (v64 as u64).wrapping_sub(v66 as u64) as u32;
    let mut v68: u32 = (v67 as u64)
        .wrapping_add(4226146818 as u64 as u64) as u32;
    let mut v69: u32 = (v68 as u64 >> 8 as u64)
        as u32;
    let mut v70: u32 = (v69 as u64
        ^ 2142122841 as u64 as u64) as u32;
    let mut v71: u32 = (v70 as u64).wrapping_add(v67 as u64) as u32;
    let mut v72: u32 = (v68 as u64 >> 7 as u64)
        as u32;
    let mut v73: u32 = (v72 as u64
        & 22832818 as u64 as u64) as u32;
    let mut v74: u32 = (v71 as u64).wrapping_add(v73 as u64) as u32;
    let mut v75: u32 = ((v74 as u64) << 1 as u64)
        as u32;
    let mut v76: u32 = (v75 as u64)
        .wrapping_add(946822482 as u64 as u64) as u32;
    let mut v77: u32 = (v76 as u64
        & 604752032 as u64 as u64) as u32;
    let mut v78: u32 = (v74 as u64)
        .wrapping_add(2386399993 as u64 as u64) as u32;
    let mut v79: u32 = (v78 as u64).wrapping_sub(v77 as u64) as u32;
    let mut v80: u32 = (v79 as u64 >> 1 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64
        ^ 38041186 as u64 as u64) as u32;
    let mut v83: u32 = ((v82 as u64) << 1 as u64)
        as u32;
    let mut v84: u32 = (v83 as u64
        & 544452 as u64 as u64) as u32;
    let mut v85: u32 = (v82 as u64)
        .wrapping_add(897015 as u64 as u64) as u32;
    let mut v86: u32 = (v85 as u64).wrapping_sub(v84 as u64) as u32;
    let mut v87: u32 = (v86 as u64
        ^ 4435903 as u64 as u64) as u32;
    let mut v88: u32 = ((v87 as u64) << 1 as u64)
        as u32;
    let mut v89: u32 = (v79 as u64
        ^ 302376016 as u64 as u64) as u32;
    let mut v90: u32 = ((v89 as u64) << 1 as u64)
        as u32;
    let mut v91: u32 = (v88 as u64
        & 1709259060 as u64 as u64) as u32;
    let mut v92: u32 = (v87 as u64)
        .wrapping_add(1928371354 as u64 as u64) as u32;
    let mut v93: u32 = (v92 as u64).wrapping_sub(v91 as u64) as u32;
    let mut v94: u64 = v93 as u64;
    let mut v95: u64 = v8
        .wrapping_add(18446744073709551280 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v95, v94);
    let mut v97: u32 = (v90 as u64)
        .wrapping_add(836237528 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64
        & 813897680 as u64 as u64) as u32;
    let mut v99: u32 = (v89 as u64).wrapping_sub(v98 as u64) as u32;
    let mut v100: u32 = (v99 as u64)
        .wrapping_add(2972551252 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64 >> 1 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64
        ^ 8529000 as u64 as u64) as u32;
    let mut v104: u32 = ((v103 as u64) << 1 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        & 264272 as u64 as u64) as u32;
    let mut v106: u32 = (v103 as u64)
        .wrapping_add(132268 as u64 as u64) as u32;
    let mut v107: u32 = (v106 as u64).wrapping_sub(v105 as u64)
        as u32;
    let mut v108: u32 = (v51 as u64 ^ v100 as u64) as u32;
    let mut v109: u32 = (v108 as u64
        ^ 1765796831 as u64 as u64) as u32;
    let mut v110: u32 = (v55 as u64).wrapping_add(v109 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        ^ 1435343579 as u64 as u64) as u32;
    let mut v112: u32 = ((v110 as u64) << 1 as u64)
        as u32;
    let mut v113: u32 = (v112 as u64
        & 2870687158 as u64 as u64) as u32;
    let mut v114: u32 = (v113 as u64).wrapping_add(v111 as u64)
        as u32;
    let mut v115: u32 = (v114 as u64)
        .wrapping_add(2859623717 as u64 as u64) as u32;
    let mut v116: u32 = (v107 as u64
        ^ 66724 as u64 as u64) as u32;
    let mut v117: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        & 432521892 as u64 as u64) as u32;
    let mut v119: u32 = (v116 as u64)
        .wrapping_add(216260950 as u64 as u64) as u32;
    let mut v120: u32 = (v119 as u64).wrapping_sub(v118 as u64)
        as u32;
    let mut v121: u64 = v120 as u64;
    let mut v122: u64 = v8
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v122, v121);
    let mut v124: u32 = (v115 as u64 >> 16 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        ^ 2308980745 as u64 as u64) as u32;
    let mut v126: u32 = (v125 as u64).wrapping_add(v114 as u64)
        as u32;
    let mut v127: u32 = (v115 as u64 >> 15 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64
        & 98284 as u64 as u64) as u32;
    let mut v129: u32 = (v126 as u64).wrapping_sub(v128 as u64)
        as u32;
    let mut v130: u32 = (v129 as u64)
        .wrapping_add(550642972 as u64 as u64) as u32;
    let mut v131: u32 = (v130 as u64 >> 8 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        ^ 2938076629 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64).wrapping_add(v129 as u64)
        as u32;
    let mut v134: u32 = (v130 as u64 >> 7 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        & 4127658 as u64 as u64) as u32;
    let mut v136: u32 = (v133 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(3509540015 as u64 as u64) as u32;
    let mut v138: u32 = ((v136 as u64) << 1 as u64)
        as u32;
    let mut v139: u32 = (v138 as u64)
        .wrapping_add(2085702394 as u64 as u64) as u32;
    let mut v140: u32 = (v139 as u64
        & 1993461542 as u64 as u64) as u32;
    let mut v141: u32 = (v137 as u64).wrapping_sub(v140 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64)
        .wrapping_add(677525601 as u64 as u64) as u32;
    let mut v143: u64 = v142 as u64;
    let mut v144: u8 = ((v141 == 319205170 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v145: u32 = (v142 as u64
        ^ 996730771 as u64 as u64) as u32;
    let mut v146: u32 = (v142 as u64
        ^ 2740713145 as u64 as u64) as u32;
    let mut v147: u32 = (v136 as u64)
        .wrapping_add(1907533639 as u64 as u64) as u32;
    let mut v148: u32 = (v147 as u64 >> 1 as u64)
        as u32;
    let mut v149: u32 = (v147 as u64
        & 897288374 as u64 as u64) as u32;
    let mut v150: u32 = (v148 as u64).wrapping_sub(v149 as u64)
        as u32;
    let mut v151: u32 = (v150 as u64)
        .wrapping_add(448644187 as u64 as u64) as u32;
    let mut v152: u32 = (v151 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v153: u32 = (v152 as u64
        ^ 304108832 as u64 as u64) as u32;
    let mut v154: u32 = ((v153 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        & 29671424 as u64 as u64) as u32;
    let mut v156: u32 = (v153 as u64)
        .wrapping_add(15362065 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64).wrapping_sub(v155 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        ^ 6975768 as u64 as u64) as u32;
    let mut v159: u32 = ((v158 as u64) << 1 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64
        & 574957776 as u64 as u64) as u32;
    let mut v161: u32 = (v158 as u64)
        .wrapping_add(287478908 as u64 as u64) as u32;
    let mut v162: u32 = (v161 as u64).wrapping_sub(v160 as u64)
        as u32;
    let mut v163: u32 = (v147 as u64 ^ v162 as u64) as u32;
    let mut v164: u32 = (v163 as u64
        ^ 287743007 as u64 as u64) as u32;
    let mut v165: u32 = ((v164 as u64) << 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 1205108540 as u64 as u64) as u32;
    let mut v167: u32 = (v164 as u64)
        .wrapping_add(602554270 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v169: u32 = (v90 as u64)
        .wrapping_add(2565602412 as u64 as u64) as u32;
    let mut v170: u32 = (v169 as u64
        & 3596430184 as u64 as u64) as u32;
    let mut v171: u32 = (v89 as u64).wrapping_sub(v170 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64)
        .wrapping_add(3081016298 as u64 as u64) as u32;
    let mut v173: u32 = (v172 as u64 >> 1 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 597956448 as u64 as u64) as u32;
    let mut v176: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v177: u32 = (v176 as u64
        & 114034692 as u64 as u64) as u32;
    let mut v178: u32 = (v175 as u64)
        .wrapping_add(125275154 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64).wrapping_sub(v177 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64
        ^ 22467722 as u64 as u64) as u32;
    let mut v181: u32 = ((v180 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        & 901872048 as u64 as u64) as u32;
    let mut v183: u32 = (v180 as u64)
        .wrapping_add(450936025 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v185: u32 = (if v144 as i32 != 0 {
        1741483732 as u64
    } else {
        v146 as u64
    }) as u32;
    let mut v186: u32 = (v185 as u64 & v145 as u64) as u32;
    let mut v187: u32 = ((v186 as u64) << 1 as u64)
        as u32;
    let mut v188: u32 = (v187 as u64
        & 1976724704 as u64 as u64) as u32;
    let mut v189: u32 = (v186 as u64)
        .wrapping_add(988362352 as u64 as u64) as u32;
    let mut v190: u32 = (v189 as u64).wrapping_sub(v188 as u64)
        as u32;
    let mut v191: u32 = (v138 as u64)
        .wrapping_add(356337510 as u64 as u64) as u32;
    let mut v192: u32 = (v191 as u64
        & 1604778674 as u64 as u64) as u32;
    let mut v193: u32 = (v137 as u64).wrapping_sub(v192 as u64)
        as u32;
    let mut v194: u32 = v13 as u32;
    let mut v195: u32 = (v190 as u64 >> 1 as u64)
        as u32;
    let mut v196: u32 = (v142 as u64 ^ v195 as u64) as u32;
    let mut v197: u32 = (v196 as u64
        ^ 639401131 as u64 as u64) as u32;
    let mut v198: u32 = (v184 as u64 ^ v194 as u64) as u32;
    let mut v199: u32 = (v198 as u64 ^ v172 as u64) as u32;
    let mut v200: u32 = (v199 as u64
        ^ 1833954723 as u64 as u64) as u32;
    let mut v201: u32 = (v197 as u64 & v200 as u64) as u32;
    let mut v202: u32 = (v197 as u64).wrapping_add(v200 as u64)
        as u32;
    let mut v203: u32 = (v193 as u64)
        .wrapping_add(1765985373 as u64 as u64) as u32;
    let mut v204: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v205: u64 = temari_payload_read_sized::<4>(ctx, v122);
    let mut v206: u64 = v205 ^ v21;
    let mut v207: u32 = v206 as u32;
    let mut v208: u32 = (v202 as u64
        ^ 3176920501 as u64 as u64) as u32;
    let mut v209: u32 = (v204 as u64
        & 799895474 as u64 as u64) as u32;
    let mut v210: u32 = (v203 as u64 >> 1 as u64)
        as u32;
    let mut v211: u32 = (v210 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v212: u32 = (v201 as u64).wrapping_sub(v209 as u64)
        as u32;
    let mut v213: u32 = (v211 as u64
        ^ 8663850 as u64 as u64) as u32;
    let mut v214: u32 = ((v213 as u64) << 1 as u64)
        as u32;
    let mut v215: u32 = (v214 as u64
        & 545835668 as u64 as u64) as u32;
    let mut v216: u32 = (v213 as u64)
        .wrapping_add(408710603 as u64 as u64) as u32;
    let mut v217: u32 = (v216 as u64).wrapping_sub(v215 as u64)
        as u32;
    let mut v218: u32 = (v217 as u64
        ^ 156591306 as u64 as u64) as u32;
    let mut v219: u32 = ((v218 as u64) << 1 as u64)
        as u32;
    let mut v220: u32 = (v219 as u64
        & 809934250 as u64 as u64) as u32;
    let mut v221: u32 = (v218 as u64)
        .wrapping_add(404967125 as u64 as u64) as u32;
    let mut v222: u32 = (v221 as u64).wrapping_sub(v220 as u64)
        as u32;
    let mut v223: u32 = ((v212 as u64) << 1 as u64)
        as u32;
    let mut v224: u32 = (v223 as u64)
        .wrapping_add(2947379122 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64
        ^ 1347588172 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v227: u32 = ((v202 as u64) << 1 as u64)
        as u32;
    let mut v228: u32 = (v227 as u64
        & 2058873706 as u64 as u64) as u32;
    let mut v229: u32 = (v228 as u64).wrapping_add(v208 as u64)
        as u32;
    let mut v230: u32 = (v226 as u64
        ^ 3660507131 as u64 as u64) as u32;
    let mut v231: u32 = (v51 as u64 ^ v203 as u64) as u32;
    let mut v232: u32 = (v231 as u64
        ^ 1588403566 as u64 as u64) as u32;
    let mut v233: u32 = (v55 as u64).wrapping_add(v232 as u64)
        as u32;
    let mut v234: u32 = (v233 as u64
        ^ 3855052269 as u64 as u64) as u32;
    let mut v235: u32 = (v229 as u64).wrapping_add(v230 as u64)
        as u32;
    let mut v236: u32 = ((v233 as u64) << 1 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64
        & 3415137242 as u64 as u64) as u32;
    let mut v238: u32 = (v237 as u64).wrapping_add(v234 as u64)
        as u32;
    let mut v239: u32 = (v238 as u64)
        .wrapping_add(439915027 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64 >> 16 as u64)
        as u32;
    let mut v241: u32 = (v240 as u64
        ^ 16793608 as u64 as u64) as u32;
    let mut v242: u32 = (v241 as u64).wrapping_add(v238 as u64)
        as u32;
    let mut v243: u32 = ((v226 as u64) << 1 as u64)
        as u32;
    let mut v244: u32 = (v243 as u64
        & 3026046964 as u64 as u64) as u32;
    let mut v245: u32 = (v235 as u64).wrapping_add(v244 as u64)
        as u32;
    let mut v246: u32 = (v239 as u64 >> 15 as u64)
        as u32;
    let mut v247: u32 = (v246 as u64
        & 98286 as u64 as u64) as u32;
    let mut v248: u32 = (v242 as u64).wrapping_sub(v247 as u64)
        as u32;
    let mut v249: u32 = ((v245 as u64) << 1 as u64)
        as u32;
    let mut v250: u32 = (v249 as u64)
        .wrapping_add(3505013920 as u64 as u64) as u32;
    let mut v251: u32 = (v248 as u64)
        .wrapping_add(423121419 as u64 as u64) as u32;
    let mut v252: u32 = (v251 as u64 >> 8 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64
        ^ 2113929085 as u64 as u64) as u32;
    let mut v254: u32 = (v250 as u64
        & 4207525852 as u64 as u64) as u32;
    let mut v255: u32 = (v253 as u64).wrapping_add(v248 as u64)
        as u32;
    let mut v256: u32 = (v251 as u64 >> 7 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 33554170 as u64 as u64) as u32;
    let mut v258: u32 = (v245 as u64).wrapping_sub(v254 as u64)
        as u32;
    let mut v259: u32 = (v255 as u64).wrapping_add(v257 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64)
        .wrapping_add(604820329 as u64 as u64) as u32;
    let mut v261: u32 = (v259 as u64)
        .wrapping_add(2604159630 as u64 as u64) as u32;
    let mut v262: u64 = v261 as u64;
    let mut v263: u32 = (v261 as u64 >> 1 as u64)
        as u32;
    let mut v264: u32 = (v261 as u64
        & 475454048 as u64 as u64) as u32;
    let mut v265: u32 = ((v259 as u64) << 1 as u64)
        as u32;
    let mut v266: u32 = (v265 as u64)
        .wrapping_add(1331470728 as u64 as u64) as u32;
    let mut v267: u32 = (v266 as u64
        & 1325619218 as u64 as u64) as u32;
    let mut v268: u32 = (v260 as u64).wrapping_sub(v267 as u64)
        as u32;
    let mut v269: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v270: u64 = temari_payload_read_sized::<4>(ctx, v269);
    let mut v271: u32 = (v263 as u64).wrapping_sub(v264 as u64)
        as u32;
    let mut v272: u32 = (v271 as u64)
        .wrapping_add(774597936 as u64 as u64) as u32;
    let mut v273: u32 = (v272 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v274: u32 = (v273 as u64
        ^ 562329344 as u64 as u64) as u32;
    let mut v275: u64 = temari_payload_read_sized::<4>(ctx, v95);
    let mut v276: u64 = v275 ^ v270;
    let mut v277: u32 = v276 as u32;
    let mut v278: u32 = ((v274 as u64) << 1 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 25223376 as u64 as u64) as u32;
    let mut v280: u32 = (v268 as u64)
        .wrapping_add(3944950116 as u64 as u64) as u32;
    let mut v281: u32 = (v274 as u64)
        .wrapping_add(215611625 as u64 as u64) as u32;
    let mut v282: u32 = (v281 as u64).wrapping_sub(v279 as u64)
        as u32;
    let mut v283: u32 = (v280 as u64 >> 1 as u64)
        as u32;
    let mut v284: u32 = (v283 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v285: u32 = (v284 as u64
        ^ 285615392 as u64 as u64) as u32;
    let mut v286: u32 = (v282 as u64
        ^ 64612952 as u64 as u64) as u32;
    let mut v287: u32 = ((v285 as u64) << 1 as u64)
        as u32;
    let mut v288: u32 = (v287 as u64
        & 1191233040 as u64 as u64) as u32;
    let mut v289: u32 = (v285 as u64)
        .wrapping_add(4019774216 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64).wrapping_sub(v288 as u64)
        as u32;
    let mut v291: u32 = ((v286 as u64) << 1 as u64)
        as u32;
    let mut v292: u32 = (v291 as u64
        & 171622180 as u64 as u64) as u32;
    let mut v293: u32 = (v286 as u64)
        .wrapping_add(85811090 as u64 as u64) as u32;
    let mut v294: u32 = (v293 as u64).wrapping_sub(v292 as u64)
        as u32;
    let mut v295: u32 = (v265 as u64)
        .wrapping_add(138976756 as u64 as u64) as u32;
    let mut v296: u32 = (v295 as u64
        & 439772664 as u64 as u64) as u32;
    let mut v297: u32 = (v260 as u64).wrapping_sub(v296 as u64)
        as u32;
    let mut v298: u32 = (v258 as u64)
        .wrapping_add(3856269886 as u64 as u64) as u32;
    let mut v299: u64 = v298 as u64;
    let mut v300: u32 = (v290 as u64
        ^ 1767416632 as u64 as u64) as u32;
    let mut v301: u32 = (v261 as u64 ^ v294 as u64) as u32;
    let mut v302: u32 = (v301 as u64
        ^ 163274499 as u64 as u64) as u32;
    let mut v303: u32 = ((v300 as u64) << 1 as u64)
        as u32;
    let mut v304: u32 = (v303 as u64
        & 2358154000 as u64 as u64) as u32;
    let mut v305: u32 = (v300 as u64)
        .wrapping_add(3326560648 as u64 as u64) as u32;
    let mut v306: u32 = (v305 as u64).wrapping_sub(v304 as u64)
        as u32;
    let mut v307: u32 = ((v302 as u64) << 1 as u64)
        as u32;
    let mut v308: u32 = (v307 as u64
        & 1050107962 as u64 as u64) as u32;
    let mut v309: u32 = (v297 as u64)
        .wrapping_add(489860749 as u64 as u64) as u32;
    let mut v310: u64 = v309 as u64;
    let mut v311: u32 = (v309 as u64 >> 1 as u64)
        as u32;
    let mut v312: u32 = (v311 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v313: u32 = (v302 as u64)
        .wrapping_add(525053981 as u64 as u64) as u32;
    let mut v314: u32 = (v313 as u64).wrapping_sub(v308 as u64)
        as u32;
    let mut v315: u32 = (v312 as u64
        ^ 562443104 as u64 as u64) as u32;
    let mut v316: u32 = ((v315 as u64) << 1 as u64)
        as u32;
    let mut v317: u32 = (v316 as u64
        & 42231444 as u64 as u64) as u32;
    let mut v318: u32 = (v315 as u64)
        .wrapping_add(3378164558 as u64 as u64) as u32;
    let mut v319: u32 = (v318 as u64).wrapping_sub(v317 as u64)
        as u32;
    let mut v320: u32 = (v319 as u64
        ^ 1749693254 as u64 as u64) as u32;
    let mut v321: u32 = ((v320 as u64) << 1 as u64)
        as u32;
    let mut v322: u32 = (v321 as u64
        & 1112444720 as u64 as u64) as u32;
    let mut v323: u32 = (v320 as u64)
        .wrapping_add(1629964185 as u64 as u64) as u32;
    let mut v324: u32 = (v323 as u64).wrapping_sub(v322 as u64)
        as u32;
    let mut v325: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v326: u64 = v2.wrapping_add(1 as u64 as u64);
    let mut v327: u64 = v326 & 4294967295 as u64 as u64;
    let mut v328: u32 = (v298 as u64 ^ v306 as u64) as u32;
    let mut v329: u32 = (v328 as u64 ^ v280 as u64) as u32;
    let mut v330: u32 = (v329 as u64
        ^ 270974979 as u64 as u64) as u32;
    let mut v331: u64 = v330 as u64;
    let mut v332: u32 = (v168 as u64 ^ v277 as u64) as u32;
    let mut v333: u32 = (v332 as u64 ^ v314 as u64) as u32;
    let mut v334: u32 = (v333 as u64 ^ v79 as u64) as u32;
    let mut v335: u32 = (v334 as u64
        ^ 1599927115 as u64 as u64) as u32;
    let mut v336: u64 = v335 as u64;
    temari_payload_write_sized::<4>(ctx, v269, v336);
    let mut v338: u32 = (v222 as u64 ^ v207 as u64) as u32;
    let mut v339: u32 = (v338 as u64 ^ v324 as u64) as u32;
    let mut v340: u32 = (v339 as u64 ^ v100 as u64) as u32;
    let mut v341: u32 = (v340 as u64 ^ v203 as u64) as u32;
    let mut v342: u32 = (v341 as u64 ^ v309 as u64) as u32;
    let mut v343: u32 = (v342 as u64
        ^ 3484476246 as u64 as u64) as u32;
    let mut v344: u64 = v343 as u64;
    let mut v345: u32 = (v26 as u64)
        .wrapping_add(711350323 as u64 as u64) as u32;
    let mut v346: u64 = v345 as u64;
    let mut v347: u64 = temari_payload_read_sized::<4>(ctx, v31);
    let mut v348: u64 = temari_payload_read_sized::<4>(ctx, v27);
    let mut v349: u8 = ((v345 < 1443485665 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v350: u64 = v349 as u64;
    let mut v351: u64 = v347 & 255 as u64 as u64;
    let mut v352: u8 = ((v351 == v350) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v353: u32 = v348 as u32;
    let mut v354: u8 = ((v345 < v353) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v355: u64 = v354 as u64;
    let mut v356: u64 = if v352 as i32 != 0 { v355 } else { v347 };
    let mut v357: u64 = temari_payload_read_sized::<8>(ctx, v24);
    let mut v358: u64 = v356 & 255 as u64 as u64;
    let mut v359: u64 = v358.wrapping_add(v357);
    let mut v360: u64 = v358 ^ 1 as u64 as u64;
    let mut v361: u64 = v360 << 1 as u64;
    let mut v362: u64 = v361.wrapping_add(v357);
    let mut v363: u64 = v362 & 4294967295 as u64 as u64;
    let mut v364: u64 = v359 << 32 as u64;
    let mut v365: u64 = (v364 as i64 >> 30 as u64)
        as u64;
    let mut v366: u64 = v365.wrapping_add(v325);
    let mut v367: u64 = temari_payload_read_sized::<4>(ctx, v366);
    let mut v368: u64 = v367 << 32 as u64;
    let mut v369: u64 = (v368 as i64 >> 32 as u64)
        as u64;
    let mut v370: u64 = p1
        .wrapping_add(4000688 as u64 as u64);
    let mut v371: u64 = v369.wrapping_add(v370);
    let mut v372: u8 = ((v371 < v369) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v373: u64 = (18446744073705550927 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v374: u64 = v373 ^ v369;
    let mut v375: u64 = v371 ^ v369;
    let mut v376: u64 = v375 & v374;
    let mut v377: u8 = ((v371 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v378: u8 = v371 as u8;
    let mut v379: u8 = (v378 as u64 >> 4 as u64)
        as u8;
    let mut v380: u8 = (v379 as u64 ^ v378 as u64) as u8;
    let mut v381: u8 = (v380 as u64 >> 2 as u64)
        as u8;
    let mut v382: u8 = (v381 as u64 ^ v380 as u64) as u8;
    let mut v383: u8 = (v382 as u64 >> 1 as u64)
        as u8;
    let mut v384: u8 = (v383 as u64 ^ v382 as u64) as u8;
    *p0 = v371;
    *v0 = v325;
    *v1 = v327;
    *v3 = v370;
    *v4 = v310;
    *v6 = v360;
    *v7 = v8;
    *v9 = v10;
    *v11 = v299;
    *v12 = v331;
    *v14 = v336;
    *v15 = v363;
    *v17 = v346;
    *v18 = v143;
    *v19 = v262;
    *v20 = v344;
    let mut v401: u8 = ((v384 as u64) << 2 as u64)
        as u8;
    let mut v402: u8 = (v401 as u64
        & 4 as u64 as u64) as u8;
    let mut v403: u8 = v372;
    let mut v404: u8 = (v402 as u64 | v403 as u64) as u8;
    let mut v405: u8 = (v404 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v406: u64 = v405 as u64;
    let mut v407: u64 = (if v377 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v408: u64 = v371 >> 56 as u64;
    let mut v409: u64 = v408 & 128 as u64 as u64;
    let mut v410: u64 = v376 >> 52 as u64;
    let mut v411: u64 = v410 & 2048 as u64 as u64;
    let mut v412: u64 = v409 | v407;
    let mut v413: u64 = v412 | v411;
    let mut v414: u64 = v413 | v406;
    *v22 = v414;
    *v23 = 2245 as u64 as u64;
    let mut v417: u64 = v371.wrapping_sub(p1);
    return v417;
}
pub(crate) unsafe fn temari_payload_block_3d11cf(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v31: u64 = v11
        .wrapping_add(18446744073709547136 as u64 as u64);
    let mut v32: u64 = temari_payload_read_sized::<8>(ctx, v31);
    let mut v33: u64 = v11
        .wrapping_add(18446744073709551520 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v33, v32);
    let mut v35: u64 = v3 & 4294967295 as u64 as u64;
    let mut v36: u64 = v20 << 32 as u64;
    let mut v37: u64 = v20
        .wrapping_add(4294967289 as u64 as u64);
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    let mut v39: u64 = v11
        .wrapping_add(18446744073709551536 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v39, v38);
    let mut v41: u64 = (v36 as i64 >> 30 as u64)
        as u64;
    let mut v42: u64 = v41.wrapping_add(v1);
    let mut v43: u64 = temari_payload_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 << 32 as u64;
    let mut v45: u64 = (v44 as i64 >> 32 as u64)
        as u64;
    let mut v46: u64 = p1
        .wrapping_add(4002255 as u64 as u64);
    let mut v47: u64 = v45.wrapping_add(v46);
    let mut v48: u8 = ((v47 < v46) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v49: u64 = (18446744073705549360 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v50: u64 = v49 ^ v45;
    let mut v51: u64 = v47 ^ v46;
    let mut v52: u64 = v51 & v50;
    let mut v53: u8 = ((v47 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v54: u8 = v47 as u8;
    let mut v55: u8 = (v54 as u64 >> 4 as u64) as u8;
    let mut v56: u8 = (v55 as u64 ^ v54 as u64) as u8;
    let mut v57: u8 = (v56 as u64 >> 2 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u8 = (v58 as u64 >> 1 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u64 = v11
        .wrapping_add(18446744073709551528 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v61, v35);
    let mut v63: u64 = v47.wrapping_sub(p1);
    *p0 = v45;
    *v0 = v1;
    *v2 = v47;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v35;
    *v15 = v16;
    *v17 = v18;
    *v19 = v38;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v80: u8 = ((v60 as u64) << 2 as u64)
        as u8;
    let mut v81: u8 = (v80 as u64 & 4 as u64 as u64)
        as u8;
    let mut v82: u8 = v48;
    let mut v83: u8 = (v81 as u64 | v82 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v85: u64 = v84 as u64;
    let mut v86: u64 = (if v53 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v87: u64 = v47 >> 56 as u64;
    let mut v88: u64 = v87 & 128 as u64 as u64;
    let mut v89: u64 = v52 >> 52 as u64;
    let mut v90: u64 = v89 & 2048 as u64 as u64;
    let mut v91: u64 = v88 | v86;
    let mut v92: u64 = v91 | v90;
    let mut v93: u64 = v92 | v85;
    *v29 = v93;
    *v30 = 2245 as u64 as u64;
    return v63;
}
pub(crate) unsafe fn temari_payload_block_3d1200(ctx: *mut super::super::payload_runtime::payload_context, 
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
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: u32 = v11 as u32;
    let mut v24: u64 = v11
        .wrapping_add(3562831953 as u64 as u64);
    let mut v25: u64 = v24 & 4294967295 as u64 as u64;
    let mut v26: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v27: u64 = temari_payload_read_sized::<8>(ctx, v26);
    let mut v28: u64 = v27.wrapping_add(v25);
    let mut v29: u64 = temari_payload_read_sized::<1>(ctx, v28);
    let mut v30: u64 = v29 & 255 as u64 as u64;
    let mut v31: u64 = v30 ^ 142606198 as u64 as u64;
    let mut v32: u64 = v29 << 1 as u64;
    let mut v33: u64 = v32 & 236 as u64 as u64;
    let mut v34: u64 = v33.wrapping_add(v31);
    let mut v35: u32 = v34 as u32;
    let mut v36: u32 = (v35 as u64)
        .wrapping_mul(1123754718 as u64 as u64) as u32;
    let mut v37: u32 = (v35 as u64)
        .wrapping_mul(561877359 as u64 as u64) as u32;
    let mut v38: u32 = (v36 as u64)
        .wrapping_add(3160460204 as u64 as u64) as u32;
    let mut v39: u32 = (v38 as u64
        & 3204859606 as u64 as u64) as u32;
    let mut v40: u32 = (v37 as u64).wrapping_sub(v39 as u64) as u32;
    let mut v41: u32 = (v40 as u64)
        .wrapping_add(1035176257 as u64 as u64) as u32;
    let mut v42: u32 = v4 as u32;
    let mut v43: u32 = (v41 as u64 ^ v42 as u64) as u32;
    let mut v44: u32 = (v43 as u64
        ^ 1385697687 as u64 as u64) as u32;
    let mut v45: u32 = (v23 as u64)
        .wrapping_add(3562831953 as u64 as u64) as u32;
    let mut v46: u32 = (v45 as u64).wrapping_add(v44 as u64) as u32;
    let mut v47: u32 = (v46 as u64
        ^ 4226264760 as u64 as u64) as u32;
    let mut v48: u32 = ((v46 as u64) << 1 as u64)
        as u32;
    let mut v49: u32 = (v48 as u64
        & 4157562224 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64).wrapping_add(v47 as u64) as u32;
    let mut v51: u32 = (v50 as u64)
        .wrapping_add(68702536 as u64 as u64) as u32;
    let mut v52: u32 = (v51 as u64 >> 16 as u64)
        as u32;
    let mut v53: u32 = (v52 as u64
        ^ 151085090 as u64 as u64) as u32;
    let mut v54: u32 = (v51 as u64 >> 15 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        & 81850 as u64 as u64) as u32;
    let mut v56: u32 = (v53 as u64).wrapping_add(v50 as u64) as u32;
    let mut v57: u32 = (v56 as u64).wrapping_sub(v55 as u64) as u32;
    let mut v58: u32 = (v57 as u64)
        .wrapping_add(4212584742 as u64 as u64) as u32;
    let mut v59: u32 = (v58 as u64 >> 8 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        ^ 1073282542 as u64 as u64) as u32;
    let mut v61: u32 = (v58 as u64 >> 7 as u64)
        as u32;
    let mut v62: u32 = (v61 as u64
        & 32635868 as u64 as u64) as u32;
    let mut v63: u32 = (v57 as u64)
        .wrapping_add(1961800511 as u64 as u64) as u32;
    let mut v64: u32 = (v63 as u64).wrapping_add(v60 as u64) as u32;
    let mut v65: u32 = (v64 as u64).wrapping_add(v62 as u64) as u32;
    let mut v66: u32 = ((v65 as u64) << 1 as u64)
        as u32;
    let mut v67: u32 = (v66 as u64)
        .wrapping_add(2355003378 as u64 as u64) as u32;
    let mut v68: u32 = (v67 as u64
        & 2853859454 as u64 as u64) as u32;
    let mut v69: u32 = (v65 as u64).wrapping_sub(v68 as u64) as u32;
    let mut v70: u32 = (v69 as u64)
        .wrapping_add(2604431416 as u64 as u64) as u32;
    let mut v71: u32 = (v70 as u64 >> 1 as u64)
        as u32;
    let mut v72: u32 = (v71 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v73: u32 = (v72 as u64
        ^ 329413384 as u64 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64
        & 558688784 as u64 as u64) as u32;
    let mut v76: u32 = (v73 as u64)
        .wrapping_add(280919321 as u64 as u64) as u32;
    let mut v77: u32 = (v76 as u64).wrapping_sub(v75 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        ^ 25845535 as u64 as u64) as u32;
    let mut v79: u32 = (v70 as u64
        ^ 1426929727 as u64 as u64) as u32;
    let mut v80: u32 = ((v79 as u64) << 1 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64)
        .wrapping_add(2565602412 as u64 as u64) as u32;
    let mut v82: u32 = (v81 as u64
        & 2278255750 as u64 as u64) as u32;
    let mut v83: u32 = ((v78 as u64) << 1 as u64)
        as u32;
    let mut v84: u32 = (v79 as u64).wrapping_sub(v82 as u64) as u32;
    let mut v85: u32 = (v84 as u64)
        .wrapping_add(2421929081 as u64 as u64) as u32;
    let mut v86: u32 = v13 as u32;
    let mut v87: u32 = (v83 as u64
        & 4200290568 as u64 as u64) as u32;
    let mut v88: u32 = (v85 as u64 >> 1 as u64)
        as u32;
    let mut v89: u32 = (v88 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 601903904 as u64 as u64) as u32;
    let mut v91: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v91 as u64
        & 113533136 as u64 as u64) as u32;
    let mut v93: u32 = (v78 as u64)
        .wrapping_add(2100145284 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_sub(v87 as u64) as u32;
    let mut v95: u32 = (v90 as u64)
        .wrapping_add(3345723641 as u64 as u64) as u32;
    let mut v96: u32 = (v95 as u64).wrapping_sub(v92 as u64) as u32;
    let mut v97: u32 = (v80 as u64)
        .wrapping_add(836237528 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64
        & 3552335660 as u64 as u64) as u32;
    let mut v99: u32 = (v96 as u64
        ^ 1198108792 as u64 as u64) as u32;
    let mut v100: u32 = (v79 as u64).wrapping_sub(v98 as u64) as u32;
    let mut v101: u32 = (v100 as u64)
        .wrapping_add(46802946 as u64 as u64) as u32;
    let mut v102: u32 = ((v99 as u64) << 1 as u64)
        as u32;
    let mut v103: u32 = v20 as u32;
    let mut v104: u32 = (v101 as u64 >> 1 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v106: u32 = (v102 as u64
        & 3417244580 as u64 as u64) as u32;
    let mut v107: u32 = (v105 as u64
        ^ 864174410 as u64 as u64) as u32;
    let mut v108: u32 = ((v107 as u64) << 1 as u64)
        as u32;
    let mut v109: u32 = (v108 as u64
        & 100688896 as u64 as u64) as u32;
    let mut v110: u32 = (v107 as u64)
        .wrapping_add(50442756 as u64 as u64) as u32;
    let mut v111: u32 = (v110 as u64).wrapping_sub(v109 as u64)
        as u32;
    let mut v112: u32 = (v41 as u64 ^ v101 as u64) as u32;
    let mut v113: u32 = (v112 as u64
        ^ 912066813 as u64 as u64) as u32;
    let mut v114: u32 = (v99 as u64)
        .wrapping_add(3856105942 as u64 as u64) as u32;
    let mut v115: u32 = (v114 as u64).wrapping_sub(v106 as u64)
        as u32;
    let mut v116: u32 = (v45 as u64).wrapping_add(v113 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        ^ 4277038831 as u64 as u64) as u32;
    let mut v118: u32 = ((v116 as u64) << 1 as u64)
        as u32;
    let mut v119: u32 = (v118 as u64
        & 4259110366 as u64 as u64) as u32;
    let mut v120: u32 = (v119 as u64).wrapping_add(v117 as u64)
        as u32;
    let mut v121: u32 = (v120 as u64)
        .wrapping_add(17928465 as u64 as u64) as u32;
    let mut v122: u32 = (v121 as u64 >> 16 as u64)
        as u32;
    let mut v123: u32 = (v122 as u64
        ^ 8536448 as u64 as u64) as u32;
    let mut v124: u32 = (v111 as u64
        ^ 24765952 as u64 as u64) as u32;
    let mut v125: u32 = (v123 as u64).wrapping_add(v120 as u64)
        as u32;
    let mut v126: u32 = ((v124 as u64) << 1 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64
        & 2598574084 as u64 as u64) as u32;
    let mut v128: u32 = (v121 as u64 >> 15 as u64)
        as u32;
    let mut v129: u32 = (v128 as u64
        & 97534 as u64 as u64) as u32;
    let mut v130: u32 = (v125 as u64).wrapping_sub(v129 as u64)
        as u32;
    let mut v131: u32 = (v124 as u64)
        .wrapping_add(1299287187 as u64 as u64) as u32;
    let mut v132: u32 = (v131 as u64).wrapping_sub(v127 as u64)
        as u32;
    let mut v133: u32 = (v130 as u64)
        .wrapping_add(9392017 as u64 as u64) as u32;
    let mut v134: u32 = (v133 as u64 >> 8 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        ^ 4143283455 as u64 as u64) as u32;
    let mut v136: u32 = (v135 as u64).wrapping_add(v130 as u64)
        as u32;
    let mut v137: u32 = (v133 as u64 >> 7 as u64)
        as u32;
    let mut v138: u32 = (v137 as u64
        & 32176638 as u64 as u64) as u32;
    let mut v139: u32 = (v136 as u64).wrapping_add(v138 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64)
        .wrapping_add(1908190852 as u64 as u64) as u32;
    let mut v141: u32 = (v139 as u64)
        .wrapping_add(161075858 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64 >> 1 as u64)
        as u32;
    let mut v143: u32 = (v141 as u64
        & 1050124166 as u64 as u64) as u32;
    let mut v144: u32 = (v142 as u64).wrapping_sub(v143 as u64)
        as u32;
    let mut v145: u32 = (v144 as u64)
        .wrapping_add(1061932995 as u64 as u64) as u32;
    let mut v146: u32 = (v145 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v147: u32 = (v146 as u64
        ^ 830486312 as u64 as u64) as u32;
    let mut v148: u32 = ((v147 as u64) << 1 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64
        & 8406212 as u64 as u64) as u32;
    let mut v150: u32 = (v147 as u64)
        .wrapping_add(5251686 as u64 as u64) as u32;
    let mut v151: u32 = (v150 as u64).wrapping_sub(v149 as u64)
        as u32;
    let mut v152: u32 = ((v140 as u64) << 1 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64)
        .wrapping_add(3366339720 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64
        & 2742845448 as u64 as u64) as u32;
    let mut v155: u32 = (v140 as u64).wrapping_sub(v154 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64)
        .wrapping_add(907108936 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64 >> 1 as u64)
        as u32;
    let mut v158: u32 = (v157 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v159: u32 = (v158 as u64
        ^ 541479176 as u64 as u64) as u32;
    let mut v160: u32 = ((v159 as u64) << 1 as u64)
        as u32;
    let mut v161: u32 = (v160 as u64
        & 3216 as u64 as u64) as u32;
    let mut v162: u32 = (v159 as u64)
        .wrapping_add(36553 as u64 as u64) as u32;
    let mut v163: u32 = (v162 as u64).wrapping_sub(v161 as u64)
        as u32;
    let mut v164: u32 = (v151 as u64
        ^ 1581575 as u64 as u64) as u32;
    let mut v165: u32 = ((v164 as u64) << 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 70638776 as u64 as u64) as u32;
    let mut v167: u32 = (v164 as u64)
        .wrapping_add(35319388 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64).wrapping_sub(v166 as u64)
        as u32;
    let mut v169: u32 = (v152 as u64)
        .wrapping_add(1636974836 as u64 as u64) as u32;
    let mut v170: u32 = (v169 as u64
        & 3889897464 as u64 as u64) as u32;
    let mut v171: u32 = (v140 as u64).wrapping_sub(v170 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64)
        .wrapping_add(2763436150 as u64 as u64) as u32;
    let mut v173: u32 = (v172 as u64 >> 1 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 537018728 as u64 as u64) as u32;
    let mut v176: u32 = ((v175 as u64) << 1 as u64)
        as u32;
    let mut v177: u32 = (v176 as u64
        & 638379156 as u64 as u64) as u32;
    let mut v178: u32 = (v175 as u64)
        .wrapping_add(3541496415 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64).wrapping_sub(v177 as u64)
        as u32;
    let mut v180: u32 = (v163 as u64
        ^ 4043 as u64 as u64) as u32;
    let mut v181: u32 = ((v180 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        & 672757236 as u64 as u64) as u32;
    let mut v183: u32 = (v41 as u64 ^ v172 as u64) as u32;
    let mut v184: u32 = (v183 as u64
        ^ 745450647 as u64 as u64) as u32;
    let mut v185: u32 = (v45 as u64).wrapping_add(v184 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        ^ 3489490431 as u64 as u64) as u32;
    let mut v187: u32 = (v180 as u64)
        .wrapping_add(336378618 as u64 as u64) as u32;
    let mut v188: u32 = (v187 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v189: u32 = ((v185 as u64) << 1 as u64)
        as u32;
    let mut v190: u32 = (v189 as u64
        & 2684013566 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64).wrapping_add(v186 as u64)
        as u32;
    let mut v192: u32 = (v191 as u64)
        .wrapping_add(805476865 as u64 as u64) as u32;
    let mut v193: u32 = (v192 as u64 >> 16 as u64)
        as u32;
    let mut v194: u32 = (v179 as u64
        ^ 1270021727 as u64 as u64) as u32;
    let mut v195: u32 = (v193 as u64
        ^ 2184334240 as u64 as u64) as u32;
    let mut v196: u32 = (v195 as u64).wrapping_add(v191 as u64)
        as u32;
    let mut v197: u32 = ((v194 as u64) << 1 as u64)
        as u32;
    let mut v198: u32 = (v141 as u64 ^ v168 as u64) as u32;
    let mut v199: u32 = (v198 as u64
        ^ 9477719 as u64 as u64) as u32;
    let mut v200: u32 = (v197 as u64
        & 3701231416 as u64 as u64) as u32;
    let mut v201: u32 = (v192 as u64 >> 15 as u64)
        as u32;
    let mut v202: u32 = (v194 as u64)
        .wrapping_add(1850615708 as u64 as u64) as u32;
    let mut v203: u32 = (v202 as u64).wrapping_sub(v200 as u64)
        as u32;
    let mut v204: u32 = (v201 as u64
        & 92350 as u64 as u64) as u32;
    let mut v205: u32 = (v196 as u64).wrapping_sub(v204 as u64)
        as u32;
    let mut v206: u32 = (v205 as u64)
        .wrapping_add(2916109921 as u64 as u64) as u32;
    let mut v207: u32 = (v132 as u64 ^ v103 as u64) as u32;
    let mut v208: u32 = (v207 as u64 ^ v203 as u64) as u32;
    let mut v209: u32 = (v208 as u64 ^ v101 as u64) as u32;
    let mut v210: u32 = (v209 as u64 ^ v172 as u64) as u32;
    let mut v211: u32 = (v206 as u64 >> 8 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64
        ^ 4276089590 as u64 as u64) as u32;
    let mut v213: u32 = (v206 as u64 >> 7 as u64)
        as u32;
    let mut v214: u32 = (v212 as u64).wrapping_add(v205 as u64)
        as u32;
    let mut v215: u32 = (v213 as u64
        & 29353452 as u64 as u64) as u32;
    let mut v216: u32 = (v214 as u64).wrapping_add(v215 as u64)
        as u32;
    let mut v217: u32 = (3089344552 as u64 as u64)
        .wrapping_sub(v216 as u64) as u32;
    let mut v218: u32 = ((v199 as u64) << 1 as u64)
        as u32;
    let mut v219: u32 = (v218 as u64
        & 2912300806 as u64 as u64) as u32;
    let mut v220: u32 = (v199 as u64)
        .wrapping_add(1456150403 as u64 as u64) as u32;
    let mut v221: u32 = (v220 as u64).wrapping_sub(v219 as u64)
        as u32;
    let mut v222: u32 = (v216 as u64)
        .wrapping_add(1878226245 as u64 as u64) as u32;
    let mut v223: u64 = v222 as u64;
    let mut v224: u32 = (v216 as u64)
        .wrapping_add(2934987627 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64 >> 1 as u64)
        as u32;
    let mut v226: u32 = (v224 as u64
        & 411501582 as u64 as u64) as u32;
    let mut v227: u32 = (v225 as u64).wrapping_sub(v226 as u64)
        as u32;
    let mut v228: u32 = (v227 as u64)
        .wrapping_add(205750791 as u64 as u64) as u32;
    let mut v229: u32 = (v228 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v230: u32 = (v229 as u64
        ^ 579084650 as u64 as u64) as u32;
    let mut v231: u64 = v7
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v232: u64 = temari_payload_read_sized::<4>(ctx, v231);
    let mut v233: u32 = v232 as u32;
    let mut v234: u32 = ((v230 as u64) << 1 as u64)
        as u32;
    let mut v235: u32 = (v234 as u64
        & 1644700308 as u64 as u64) as u32;
    let mut v236: u32 = ((v222 as u64) << 1 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64)
        .wrapping_add(384157880 as u64 as u64) as u32;
    let mut v238: u32 = (v230 as u64)
        .wrapping_add(890542542 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64).wrapping_sub(v235 as u64)
        as u32;
    let mut v240: u32 = (v237 as u64
        & 2958634298 as u64 as u64) as u32;
    let mut v241: u32 = (v222 as u64).wrapping_sub(v240 as u64)
        as u32;
    let mut v242: u32 = (v241 as u64)
        .wrapping_add(3818879737 as u64 as u64) as u32;
    let mut v243: u32 = (v239 as u64
        ^ 319986659 as u64 as u64) as u32;
    let mut v244: u32 = (v242 as u64 >> 1 as u64)
        as u32;
    let mut v245: u32 = ((v243 as u64) << 1 as u64)
        as u32;
    let mut v246: u32 = (v244 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v247: u32 = (v246 as u64
        ^ 52695336 as u64 as u64) as u32;
    let mut v248: u32 = ((v247 as u64) << 1 as u64)
        as u32;
    let mut v249: u32 = (v245 as u64
        & 3368371054 as u64 as u64) as u32;
    let mut v250: u32 = (v248 as u64
        & 1682737812 as u64 as u64) as u32;
    let mut v251: u32 = (v247 as u64)
        .wrapping_add(3056518491 as u64 as u64) as u32;
    let mut v252: u32 = (v251 as u64).wrapping_sub(v250 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64
        ^ 1965427979 as u64 as u64) as u32;
    let mut v254: u32 = ((v253 as u64) << 1 as u64)
        as u32;
    let mut v255: u32 = (v210 as u64
        & 1024 as u64 as u64) as u32;
    let mut v256: u32 = (v243 as u64)
        .wrapping_add(1684185527 as u64 as u64) as u32;
    let mut v257: u32 = (v256 as u64).wrapping_sub(v249 as u64)
        as u32;
    let mut v258: u32 = (v255 as u64)
        .wrapping_mul(3 as u64 as u64) as u32;
    let mut v259: u32 = (v258 as u64
        ^ 1341871644 as u64 as u64) as u32;
    let mut v260: u64 = v259 as u64;
    let mut v261: u32 = (v236 as u64)
        .wrapping_add(265405732 as u64 as u64) as u32;
    let mut v262: u32 = (v261 as u64
        & 439772664 as u64 as u64) as u32;
    let mut v263: u32 = (v222 as u64).wrapping_sub(v262 as u64)
        as u32;
    let mut v264: u32 = (v263 as u64)
        .wrapping_add(3842250126 as u64 as u64) as u32;
    let mut v265: u64 = v264 as u64;
    let mut v266: u32 = (v254 as u64
        & 2359390744 as u64 as u64) as u32;
    let mut v267: u32 = (v217 as u64 >> 1 as u64)
        as u32;
    let mut v268: u32 = (v217 as u64
        & 296981504 as u64 as u64) as u32;
    let mut v269: u32 = (v267 as u64).wrapping_sub(v268 as u64)
        as u32;
    let mut v270: u32 = (v269 as u64)
        .wrapping_add(148490752 as u64 as u64) as u32;
    let mut v271: u32 = (v270 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v272: u32 = (v271 as u64
        ^ 541487138 as u64 as u64) as u32;
    let mut v273: u32 = (v224 as u64 ^ v257 as u64) as u32;
    let mut v274: u32 = (v273 as u64
        ^ 1621262578 as u64 as u64) as u32;
    let mut v275: u32 = ((v272 as u64) << 1 as u64)
        as u32;
    let mut v276: u32 = (v275 as u64
        & 1111813844 as u64 as u64) as u32;
    let mut v277: u32 = (v253 as u64)
        .wrapping_add(3327179020 as u64 as u64) as u32;
    let mut v278: u32 = (v277 as u64).wrapping_sub(v266 as u64)
        as u32;
    let mut v279: u32 = (v272 as u64)
        .wrapping_add(691173227 as u64 as u64) as u32;
    let mut v280: u32 = (v279 as u64).wrapping_sub(v276 as u64)
        as u32;
    let mut v281: u32 = (v280 as u64
        ^ 19720138 as u64 as u64) as u32;
    let mut v282: u32 = ((v281 as u64) << 1 as u64)
        as u32;
    let mut v283: u32 = ((v274 as u64) << 1 as u64)
        as u32;
    let mut v284: u32 = (v282 as u64
        & 619316378 as u64 as u64) as u32;
    let mut v285: u32 = (v281 as u64)
        .wrapping_add(309658189 as u64 as u64) as u32;
    let mut v286: u32 = (v285 as u64).wrapping_sub(v284 as u64)
        as u32;
    let mut v287: u32 = (v283 as u64
        & 1058389816 as u64 as u64) as u32;
    let mut v288: u32 = (v115 as u64 ^ v86 as u64) as u32;
    let mut v289: u32 = (v288 as u64 ^ v188 as u64) as u32;
    let mut v290: u32 = (v289 as u64 ^ v278 as u64) as u32;
    let mut v291: u32 = (v290 as u64 ^ v85 as u64) as u32;
    let mut v292: u32 = (v291 as u64 ^ v156 as u64) as u32;
    let mut v293: u32 = (v292 as u64 ^ v242 as u64) as u32;
    let mut v294: u64 = v293 as u64;
    let mut v295: u32 = (v286 as u64 ^ v264 as u64) as u32;
    let mut v296: u64 = v7
        .wrapping_add(18446744073709551512 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v296, v294);
    let mut v298: u32 = (v210 as u64
        & 4294966271 as u64 as u64) as u32;
    let mut v299: u32 = (v274 as u64)
        .wrapping_add(529194908 as u64 as u64) as u32;
    let mut v300: u32 = (v299 as u64).wrapping_sub(v287 as u64)
        as u32;
    let mut v301: u32 = (v298 as u64
        ^ 4107491897 as u64 as u64) as u32;
    let mut v302: u32 = ((v301 as u64) << 1 as u64)
        as u32;
    let mut v303: u32 = (v302 as u64
        & 31916320 as u64 as u64) as u32;
    let mut v304: u32 = (v293 as u64
        ^ 525764673 as u64 as u64) as u32;
    let mut v305: u64 = v304 as u64;
    let mut v306: u32 = (v301 as u64)
        .wrapping_add(15958160 as u64 as u64) as u32;
    let mut v307: u32 = (v306 as u64).wrapping_sub(v303 as u64)
        as u32;
    let mut v308: u32 = (v307 as u64
        ^ 24285456 as u64 as u64) as u32;
    let mut v309: u64 = v308 as u64;
    let mut v310: u32 = ((v308 as u64) << 1 as u64)
        as u32;
    let mut v311: u32 = (v310 as u64
        & 3506375336 as u64 as u64) as u32;
    let mut v312: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v313: u64 = temari_payload_read_sized::<8>(ctx, v312);
    let mut v314: u64 = v313
        .wrapping_add(1 as u64 as u64);
    let mut v315: u32 = (v23 as u64)
        .wrapping_add(3562831954 as u64 as u64) as u32;
    let mut v316: u32 = (v94 as u64 ^ v233 as u64) as u32;
    let mut v317: u32 = (v316 as u64 ^ v221 as u64) as u32;
    let mut v318: u32 = (v317 as u64 ^ v300 as u64) as u32;
    let mut v319: u32 = (v318 as u64 ^ v70 as u64) as u32;
    let mut v320: u32 = (v319 as u64
        ^ 1097931168 as u64 as u64) as u32;
    let mut v321: u64 = v320 as u64;
    temari_payload_write_sized::<4>(ctx, v231, v321);
    let mut v323: u32 = (v23 as u64)
        .wrapping_add(3562831938 as u64 as u64) as u32;
    let mut v324: u8 = ((v323 < 4294967280 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v325: u64 = v324 as u64;
    let mut v326: u64 = v7
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v327: u64 = temari_payload_read_sized::<8>(ctx, v326);
    let mut v328: u64 = (if v324 as i32 != 0 {
        8 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v329: u64 = v327.wrapping_add(v328);
    let mut v330: u64 = v329 & 4294967295 as u64 as u64;
    temari_payload_write_sized::<8>(ctx, v326, v330);
    let mut v332: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v333: u8 = ((v315 < 16 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v334: u32 = (v295 as u64
        ^ 605087064 as u64 as u64) as u32;
    let mut v335: u32 = (v295 as u64
        ^ 605086720 as u64 as u64) as u32;
    let mut v336: u32 = (v259 as u64)
        .wrapping_add(2953095652 as u64 as u64) as u32;
    let mut v337: u32 = (v335 as u64 & v336 as u64) as u32;
    let mut v338: u32 = ((v337 as u64) << 1 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        & 122015336 as u64 as u64) as u32;
    let mut v340: u8 = ((v337 == v339) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v341: u32 = (v259 as u64)
        .wrapping_add(3073355768 as u64 as u64) as u32;
    let mut v342: u32 = (1462131760 as u64 as u64)
        .wrapping_sub(v259 as u64) as u32;
    let mut v343: u32 = if v340 as i32 != 0 { v341 } else { v342 };
    let mut v344: u32 = (v343 as u64).wrapping_add(v334 as u64)
        as u32;
    let mut v345: u32 = ((v344 as u64) << 1 as u64)
        as u32;
    let mut v346: u32 = (v345 as u64)
        .wrapping_add(4054447064 as u64 as u64) as u32;
    let mut v347: u32 = (v346 as u64
        & 4026979306 as u64 as u64) as u32;
    let mut v348: u32 = (v344 as u64)
        .wrapping_add(1893229537 as u64 as u64) as u32;
    let mut v349: u32 = (v348 as u64).wrapping_sub(v347 as u64)
        as u32;
    let mut v350: u32 = (v308 as u64)
        .wrapping_add(1753187668 as u64 as u64) as u32;
    let mut v351: u32 = (v350 as u64).wrapping_sub(v311 as u64)
        as u32;
    let mut v352: u32 = (v351 as u64 ^ v349 as u64) as u32;
    let mut v353: u32 = (v352 as u64
        ^ 1417585275 as u64 as u64) as u32;
    let mut v354: u64 = v353 as u64;
    let mut v355: u64 = v344 as u64;
    let mut v356: u64 = v343 as u64;
    let mut v357: u64 = v333 as u64;
    let mut v358: u64 = v327.wrapping_add(v357);
    let mut v359: u64 = v358 << 32 as u64;
    let mut v360: u64 = (v359 as i64 >> 30 as u64)
        as u64;
    let mut v361: u64 = v360.wrapping_add(v332);
    let mut v362: u64 = temari_payload_read_sized::<4>(ctx, v361);
    let mut v363: u64 = v362 << 32 as u64;
    let mut v364: u64 = (v363 as i64 >> 32 as u64)
        as u64;
    let mut v365: u64 = p1
        .wrapping_add(4002304 as u64 as u64);
    let mut v366: u64 = v364.wrapping_add(v365);
    let mut v367: u8 = ((v366 < v364) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v368: u64 = (18446744073705549311 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v369: u64 = v368 ^ v364;
    let mut v370: u64 = v366 ^ v364;
    let mut v371: u64 = v370 & v369;
    let mut v372: u8 = ((v366 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v373: u8 = v366 as u8;
    let mut v374: u8 = (v373 as u64 >> 4 as u64)
        as u8;
    let mut v375: u8 = (v374 as u64 ^ v373 as u64) as u8;
    let mut v376: u8 = (v375 as u64 >> 2 as u64)
        as u8;
    let mut v377: u8 = (v376 as u64 ^ v375 as u64) as u8;
    let mut v378: u8 = (v377 as u64 >> 1 as u64)
        as u8;
    let mut v379: u8 = (v378 as u64 ^ v377 as u64) as u8;
    temari_payload_write_sized::<8>(ctx, v312, v314);
    *p0 = v366;
    *v0 = v356;
    *v1 = v365;
    *v2 = v355;
    *v3 = v265;
    *v5 = v309;
    *v6 = v7;
    *v8 = v9;
    *v10 = v314;
    *v12 = v305;
    *v14 = v260;
    *v15 = v332;
    *v16 = v325;
    *v17 = v314;
    *v18 = v223;
    *v19 = v354;
    let mut v397: u8 = ((v379 as u64) << 2 as u64)
        as u8;
    let mut v398: u8 = (v397 as u64
        & 4 as u64 as u64) as u8;
    let mut v399: u8 = v367;
    let mut v400: u8 = (v398 as u64 | v399 as u64) as u8;
    let mut v401: u8 = (v400 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v402: u64 = v401 as u64;
    let mut v403: u64 = (if v372 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v404: u64 = v366 >> 56 as u64;
    let mut v405: u64 = v404 & 128 as u64 as u64;
    let mut v406: u64 = v371 >> 52 as u64;
    let mut v407: u64 = v406 & 2048 as u64 as u64;
    let mut v408: u64 = v405 | v403;
    let mut v409: u64 = v408 | v407;
    let mut v410: u64 = v409 | v402;
    *v21 = v410;
    *v22 = 2245 as u64 as u64;
    let mut v413: u64 = v366.wrapping_sub(p1);
    return v413;
}
pub(crate) unsafe fn temari_payload_block_3d1846(ctx: *mut super::super::payload_runtime::payload_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v540: u64 = 0;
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
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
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
        .wrapping_add(18446744073709551424 as u64 as u64);
    let mut v23: u64 = temari_payload_read_sized::<8>(ctx, v22);
    let mut v24: u64 = v6
        .wrapping_add(18446744073709550824 as u64 as u64);
    let mut v25: u64 = temari_payload_read_sized::<4>(ctx, v24);
    let mut v26: u64 = v25 ^ v23;
    let mut v27: u64 = v26 & 4294967295 as u64 as u64;
    let mut v28: u64 = v6
        .wrapping_add(18446744073709551272 as u64 as u64);
    let mut v29: u64 = temari_payload_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v6
        .wrapping_add(18446744073709550856 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v30, v27);
    let mut v32: u64 = v6
        .wrapping_add(18446744073709550272 as u64 as u64);
    let mut v33: u64 = temari_payload_read_sized::<4>(ctx, v32);
    let mut v34: u32 = v17 as u32;
    let mut v35: u32 = (v34 as u64)
        .wrapping_add(3371721411 as u64 as u64) as u32;
    let mut v36: u32 = (v35 as u64 >> 10 as u64)
        as u32;
    let mut v37: u32 = (v36 as u64
        ^ 3724214262 as u64 as u64) as u32;
    let mut v38: u32 = (v37 as u64).wrapping_add(v34 as u64) as u32;
    let mut v39: u32 = (v35 as u64 >> 9 as u64)
        as u32;
    let mut v40: u32 = (v39 as u64
        & 7733228 as u64 as u64) as u32;
    let mut v41: u32 = (v38 as u64).wrapping_add(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64)
        .wrapping_add(3942474445 as u64 as u64) as u32;
    let mut v43: u32 = (v42 as u64 >> 6 as u64)
        as u32;
    let mut v44: u32 = (v43 as u64
        & 30143934 as u64 as u64) as u32;
    let mut v45: u32 = (v42 as u64 >> 7 as u64)
        as u32;
    let mut v46: u32 = (v45 as u64
        ^ 2129001183 as u64 as u64) as u32;
    let mut v47: u32 = (v46 as u64).wrapping_add(v41 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_add(v44 as u64) as u32;
    let mut v49: u32 = ((v48 as u64) << 1 as u64)
        as u32;
    let mut v50: u32 = (v49 as u64)
        .wrapping_add(405721052 as u64 as u64) as u32;
    let mut v51: u32 = (v50 as u64
        & 337668580 as u64 as u64) as u32;
    let mut v52: u32 = (v48 as u64).wrapping_sub(v51 as u64) as u32;
    let mut v53: u32 = (v52 as u64)
        .wrapping_add(1982307552 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64
        ^ 168834290 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64)
        .wrapping_add(1012878727 as u64 as u64) as u32;
    let mut v56: u32 = ((v55 as u64) << 1 as u64)
        as u32;
    let mut v57: u32 = (v56 as u64
        & 4286566390 as u64 as u64) as u32;
    let mut v58: u32 = (v55 as u64
        ^ 2143283195 as u64 as u64) as u32;
    let mut v59: u32 = (v57 as u64).wrapping_add(v58 as u64) as u32;
    let mut v60: u32 = (v59 as u64)
        .wrapping_add(2151684101 as u64 as u64) as u32;
    let mut v61: u32 = (v60 as u64 >> 12 as u64)
        as u32;
    let mut v62: u32 = (v61 as u64
        ^ 2129984 as u64 as u64) as u32;
    let mut v63: u32 = (v62 as u64).wrapping_add(v59 as u64) as u32;
    let mut v64: u32 = (v60 as u64 >> 11 as u64)
        as u32;
    let mut v65: u32 = (v64 as u64
        & 2031486 as u64 as u64) as u32;
    let mut v66: u32 = (v63 as u64).wrapping_sub(v65 as u64) as u32;
    let mut v67: u32 = (v66 as u64)
        .wrapping_add(2149554117 as u64 as u64) as u32;
    let mut v68: u32 = (v67 as u64 >> 7 as u64)
        as u32;
    let mut v69: u32 = (v68 as u64
        ^ 2214617665 as u64 as u64) as u32;
    let mut v70: u32 = (v69 as u64).wrapping_add(v66 as u64) as u32;
    let mut v71: u32 = (v67 as u64 >> 6 as u64)
        as u32;
    let mut v72: u32 = (v71 as u64
        & 67058556 as u64 as u64) as u32;
    let mut v73: u32 = (v70 as u64).wrapping_sub(v72 as u64) as u32;
    let mut v74: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v75: u32 = (v74 as u64)
        .wrapping_add(4164840200 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64
        & 2615828050 as u64 as u64) as u32;
    let mut v77: u32 = (v73 as u64)
        .wrapping_add(1242850477 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64).wrapping_sub(v76 as u64) as u32;
    let mut v79: u32 = (v78 as u64
        ^ 1304428544 as u64 as u64) as u32;
    let mut v80: u64 = v79 as u64;
    let mut v81: u32 = (v78 as u64
        ^ 3485481 as u64 as u64) as u32;
    let mut v82: u64 = v81 as u64;
    let mut v83: u32 = (v53 as u64 >> 1 as u64)
        as u32;
    let mut v84: u32 = (v83 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64
        ^ 44184160 as u64 as u64) as u32;
    let mut v86: u32 = ((v85 as u64) << 1 as u64)
        as u32;
    let mut v87: u32 = (v86 as u64
        & 80228052 as u64 as u64) as u32;
    let mut v88: u32 = (v85 as u64)
        .wrapping_add(41164783 as u64 as u64) as u32;
    let mut v89: u32 = (v88 as u64).wrapping_sub(v87 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 14098411 as u64 as u64) as u32;
    let mut v91: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v91 as u64
        & 2817548744 as u64 as u64) as u32;
    let mut v93: u32 = (v90 as u64)
        .wrapping_add(1408774373 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_sub(v92 as u64) as u32;
    let mut v95: u32 = v29 as u32;
    let mut v96: u32 = (v95 as u64 >> 1 as u64)
        as u32;
    let mut v97: u32 = (v96 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v98: u32 = (v97 as u64
        ^ 817910122 as u64 as u64) as u32;
    let mut v99: u32 = ((v98 as u64) << 1 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64
        & 608183892 as u64 as u64) as u32;
    let mut v101: u32 = (v98 as u64)
        .wrapping_add(1512575919 as u64 as u64) as u32;
    let mut v102: u32 = (v101 as u64).wrapping_sub(v100 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64
        ^ 521704366 as u64 as u64) as u32;
    let mut v104: u32 = ((v103 as u64) << 1 as u64)
        as u32;
    let mut v105: u32 = (v104 as u64
        & 792712654 as u64 as u64) as u32;
    let mut v106: u32 = (v103 as u64)
        .wrapping_add(396356327 as u64 as u64) as u32;
    let mut v107: u32 = (v106 as u64).wrapping_sub(v105 as u64)
        as u32;
    let mut v108: u64 = v29 ^ v26;
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = (v109 as u64 >> 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v112: u32 = (v111 as u64
        ^ 870728712 as u64 as u64) as u32;
    let mut v113: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 629182164 as u64 as u64) as u32;
    let mut v115: u32 = (v112 as u64)
        .wrapping_add(449431534 as u64 as u64) as u32;
    let mut v116: u32 = (v115 as u64).wrapping_sub(v114 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        ^ 162384446 as u64 as u64) as u32;
    let mut v118: u32 = ((v117 as u64) << 1 as u64)
        as u32;
    let mut v119: u32 = (v118 as u64
        & 74676548 as u64 as u64) as u32;
    let mut v120: u32 = (v117 as u64)
        .wrapping_add(37338274 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64).wrapping_sub(v119 as u64)
        as u32;
    let mut v122: u64 = v82 << 32 as u64;
    let mut v123: u64 = v122 | v80;
    let mut v124: u64 = v123 >> 22 as u64;
    let mut v125: u32 = v124 as u32;
    let mut v126: u32 = ((v78 as u64) << 9 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64
        ^ 3932049920 as u64 as u64) as u32;
    let mut v128: u32 = ((v127 as u64) << 1 as u64)
        as u32;
    let mut v129: u32 = (v128 as u64
        & 3093986304 as u64 as u64) as u32;
    let mut v130: u32 = (v127 as u64)
        .wrapping_add(1546993618 as u64 as u64) as u32;
    let mut v131: u32 = (v130 as u64).wrapping_sub(v129 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        & 2581440512 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64
        ^ 2437744640 as u64 as u64) as u32;
    let mut v134: u32 = ((v133 as u64) << 1 as u64)
        as u32;
    let mut v135: u32 = (v134 as u64
        & 597245952 as u64 as u64) as u32;
    let mut v136: u32 = (v133 as u64)
        .wrapping_add(3018777029 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64).wrapping_sub(v135 as u64)
        as u32;
    let mut v138: u32 = (v137 as u64
        ^ 1004454373 as u64 as u64) as u32;
    let mut v139: u32 = ((v138 as u64) << 1 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64
        & 1750470720 as u64 as u64) as u32;
    let mut v141: u32 = (v138 as u64)
        .wrapping_add(875236602 as u64 as u64) as u32;
    let mut v142: u32 = (v141 as u64).wrapping_sub(v140 as u64)
        as u32;
    let mut v143: u32 = (v78 as u64 >> 23 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64
        & 207 as u64 as u64) as u32;
    let mut v145: u32 = (v144 as u64
        ^ 1 as u64 as u64) as u32;
    let mut v146: u32 = (v78 as u64 >> 22 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64
        & 136 as u64 as u64) as u32;
    let mut v148: u32 = (v145 as u64).wrapping_sub(v147 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64)
        .wrapping_add(1523812980 as u64 as u64) as u32;
    let mut v150: u32 = (v149 as u64
        ^ 179932788 as u64 as u64) as u32;
    let mut v151: u32 = ((v150 as u64) << 1 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64
        & 2160068828 as u64 as u64) as u32;
    let mut v153: u32 = (v150 as u64)
        .wrapping_add(1249219694 as u64 as u64) as u32;
    let mut v154: u32 = (v153 as u64).wrapping_sub(v152 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        ^ 438276324 as u64 as u64) as u32;
    let mut v156: u32 = (v142 as u64
        ^ 893586650 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64 | v155 as u64) as u32;
    let mut v158: u32 = ((v157 as u64) << 1 as u64)
        as u32;
    let mut v159: u32 = (v158 as u64
        & 979159798 as u64 as u64) as u32;
    let mut v160: u32 = (v157 as u64)
        .wrapping_add(489579899 as u64 as u64) as u32;
    let mut v161: u32 = (v160 as u64).wrapping_sub(v159 as u64)
        as u32;
    let mut v162: u32 = (v161 as u64 ^ v125 as u64) as u32;
    let mut v163: u32 = (v162 as u64
        ^ 101263662 as u64 as u64) as u32;
    let mut v164: u32 = (if 22 as u64
        & 31 as u64 == 0 as u64
    {
        v163 as u64
    } else {
        (v163 as u64)
            << (22 as u64 & 31 as u64)
            | v163 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        22 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v165: u32 = (v78 as u64 >> 15 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        ^ 2215462646 as u64 as u64) as u32;
    let mut v167: u32 = (v78 as u64 >> 14 as u64)
        as u32;
    let mut v168: u32 = (v167 as u64
        & 262134 as u64 as u64) as u32;
    let mut v169: u32 = (v168 as u64
        ^ 4294799899 as u64 as u64) as u32;
    let mut v170: u32 = (v78 as u64
        ^ 2742642368 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64)
        .wrapping_add(2079588349 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64).wrapping_add(v166 as u64)
        as u32;
    let mut v173: u32 = (v172 as u64).wrapping_add(v169 as u64)
        as u32;
    let mut v174: u32 = (v173 as u64
        ^ 4194302367 as u64 as u64) as u32;
    let mut v175: u32 = ((v173 as u64) << 1 as u64)
        as u32;
    let mut v176: u32 = (v175 as u64
        & 4093637438 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64).wrapping_add(v174 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64)
        .wrapping_add(100664929 as u64 as u64) as u32;
    let mut v179: u32 = (v178 as u64 >> 5 as u64)
        as u32;
    let mut v180: u32 = (v179 as u64
        ^ 1068629303 as u64 as u64) as u32;
    let mut v181: u32 = (v180 as u64).wrapping_add(v177 as u64)
        as u32;
    let mut v182: u32 = (v178 as u64 >> 4 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64
        & 258210414 as u64 as u64) as u32;
    let mut v184: u32 = (v181 as u64).wrapping_add(v183 as u64)
        as u32;
    let mut v185: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64)
        .wrapping_add(211554900 as u64 as u64) as u32;
    let mut v187: u32 = (v186 as u64
        & 1227067890 as u64 as u64) as u32;
    let mut v188: u32 = (v184 as u64).wrapping_sub(v187 as u64)
        as u32;
    let mut v189: u32 = (v188 as u64)
        .wrapping_add(3940536867 as u64 as u64) as u32;
    let mut v190: u64 = v6
        .wrapping_add(18446744073709550248 as u64 as u64);
    let mut v191: u64 = temari_payload_read_sized::<4>(ctx, v190);
    let mut v192: u64 = v6
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v193: u64 = temari_payload_read_sized::<8>(ctx, v192);
    let mut v194: u64 = v193 ^ v191;
    let mut v195: u64 = v194 & 4294967295 as u64 as u64;
    let mut v196: u64 = v6
        .wrapping_add(18446744073709550600 as u64 as u64);
    let mut v197: u64 = temari_payload_read_sized::<4>(ctx, v196);
    let mut v198: u32 = v197 as u32;
    let mut v199: u32 = (v198 as u64 >> 1 as u64)
        as u32;
    let mut v200: u32 = (v199 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v201: u32 = (v200 as u64
        ^ 851574824 as u64 as u64) as u32;
    let mut v202: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 1702914768 as u64 as u64) as u32;
    let mut v204: u32 = (v201 as u64)
        .wrapping_add(4072717692 as u64 as u64) as u32;
    let mut v205: u32 = (v204 as u64).wrapping_sub(v203 as u64)
        as u32;
    let mut v206: u32 = (v205 as u64
        ^ 852789008 as u64 as u64) as u32;
    let mut v207: u32 = ((v206 as u64) << 1 as u64)
        as u32;
    let mut v208: u32 = (v207 as u64
        & 3195187044 as u64 as u64) as u32;
    let mut v209: u32 = (v206 as u64)
        .wrapping_add(1597593523 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64).wrapping_sub(v208 as u64)
        as u32;
    temari_payload_write_sized::<8>(ctx, v192, v195);
    let mut v212: u64 = v194 ^ v197;
    let mut v213: u32 = v212 as u32;
    let mut v214: u64 = v6
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v215: u64 = temari_payload_read_sized::<4>(ctx, v214);
    let mut v216: u32 = (v213 as u64 >> 1 as u64)
        as u32;
    let mut v217: u32 = (v216 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v218: u32 = (v217 as u64
        ^ 4609130 as u64 as u64) as u32;
    let mut v219: u32 = ((v218 as u64) << 1 as u64)
        as u32;
    let mut v220: u32 = (v219 as u64
        & 88623108 as u64 as u64) as u32;
    let mut v221: u32 = (v218 as u64)
        .wrapping_add(246785026 as u64 as u64) as u32;
    let mut v222: u32 = (v221 as u64).wrapping_sub(v220 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        ^ 2259984896 as u64 as u64) as u32;
    let mut v224: u32 = ((v223 as u64) << 1 as u64)
        as u32;
    let mut v225: u32 = (v224 as u64
        & 1971679516 as u64 as u64) as u32;
    let mut v226: u32 = (v223 as u64)
        .wrapping_add(3133323406 as u64 as u64) as u32;
    let mut v227: u32 = (v226 as u64).wrapping_sub(v225 as u64)
        as u32;
    let mut v228: u32 = (v189 as u64 >> 1 as u64)
        as u32;
    let mut v229: u32 = (v228 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v230: u32 = (v229 as u64
        ^ 807679586 as u64 as u64) as u32;
    let mut v231: u32 = ((v230 as u64) << 1 as u64)
        as u32;
    let mut v232: u32 = (v231 as u64
        & 1703160468 as u64 as u64) as u32;
    let mut v233: u32 = (v230 as u64)
        .wrapping_add(1053988170 as u64 as u64) as u32;
    let mut v234: u32 = (v233 as u64).wrapping_sub(v232 as u64)
        as u32;
    let mut v235: u32 = (v234 as u64
        ^ 452450112 as u64 as u64) as u32;
    let mut v236: u32 = ((v235 as u64) << 1 as u64)
        as u32;
    let mut v237: u32 = (v236 as u64
        & 446093304 as u64 as u64) as u32;
    let mut v238: u32 = (v235 as u64)
        .wrapping_add(223046652 as u64 as u64) as u32;
    let mut v239: u32 = (v238 as u64).wrapping_sub(v237 as u64)
        as u32;
    let mut v240: u32 = (v189 as u64 >> 14 as u64)
        as u32;
    let mut v241: u32 = (v240 as u64
        ^ 2682140077 as u64 as u64) as u32;
    let mut v242: u32 = (v189 as u64 >> 13 as u64)
        as u32;
    let mut v243: u32 = (v242 as u64
        & 521950 as u64 as u64) as u32;
    let mut v244: u32 = (v243 as u64
        ^ 234628 as u64 as u64) as u32;
    let mut v245: u32 = (v189 as u64
        ^ 1940955914 as u64 as u64) as u32;
    let mut v246: u32 = (v245 as u64)
        .wrapping_add(1612711057 as u64 as u64) as u32;
    let mut v247: u32 = (v246 as u64).wrapping_add(v241 as u64)
        as u32;
    let mut v248: u32 = (v247 as u64).wrapping_add(v244 as u64)
        as u32;
    let mut v249: u32 = (v248 as u64
        ^ 1924136319 as u64 as u64) as u32;
    let mut v250: u32 = ((v248 as u64) << 1 as u64)
        as u32;
    let mut v251: u32 = (v250 as u64
        & 3848272638 as u64 as u64) as u32;
    let mut v252: u32 = (v251 as u64).wrapping_add(v249 as u64)
        as u32;
    let mut v253: u32 = (v252 as u64)
        .wrapping_add(2370830977 as u64 as u64) as u32;
    let mut v254: u32 = (v253 as u64 >> 7 as u64)
        as u32;
    let mut v255: u32 = (v254 as u64
        ^ 49817875 as u64 as u64) as u32;
    let mut v256: u32 = (v253 as u64 >> 6 as u64)
        as u32;
    let mut v257: u32 = (v256 as u64
        & 34581976 as u64 as u64) as u32;
    let mut v258: u32 = (v252 as u64)
        .wrapping_add(2321013102 as u64 as u64) as u32;
    let mut v259: u32 = (v258 as u64).wrapping_add(v255 as u64)
        as u32;
    let mut v260: u32 = (v259 as u64).wrapping_sub(v257 as u64)
        as u32;
    let mut v261: u32 = ((v260 as u64) << 1 as u64)
        as u32;
    let mut v262: u32 = (v261 as u64
        & 3950116846 as u64 as u64) as u32;
    let mut v263: u32 = (v260 as u64).wrapping_sub(v262 as u64)
        as u32;
    let mut v264: u32 = (v263 as u64)
        .wrapping_add(1975058423 as u64 as u64) as u32;
    let mut v265: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v266: u64 = temari_payload_read_sized::<4>(ctx, v265);
    let mut v267: u32 = (v264 as u64 >> 1 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v269: u32 = (v268 as u64
        ^ 329253194 as u64 as u64) as u32;
    let mut v270: u32 = ((v269 as u64) << 1 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64
        & 109085776 as u64 as u64) as u32;
    let mut v272: u32 = (v269 as u64)
        .wrapping_add(1195952684 as u64 as u64) as u32;
    let mut v273: u32 = (v272 as u64).wrapping_sub(v271 as u64)
        as u32;
    let mut v274: u32 = (v273 as u64
        ^ 589863977 as u64 as u64) as u32;
    let mut v275: u32 = ((v274 as u64) << 1 as u64)
        as u32;
    let mut v276: u32 = (v275 as u64
        & 3868553968 as u64 as u64) as u32;
    let mut v277: u32 = (v274 as u64)
        .wrapping_add(1934276984 as u64 as u64) as u32;
    let mut v278: u32 = (v277 as u64).wrapping_sub(v276 as u64)
        as u32;
    let mut v279: u64 = v278 as u64;
    temari_payload_write_sized::<4>(ctx, v265, v279);
    let mut v281: u32 = (v264 as u64
        ^ 1975058423 as u64 as u64) as u32;
    let mut v282: u32 = (v281 as u64)
        .wrapping_add(1823944505 as u64 as u64) as u32;
    let mut v283: u32 = (v282 as u64
        ^ 1055889390 as u64 as u64) as u32;
    let mut v284: u32 = ((v282 as u64) << 1 as u64)
        as u32;
    let mut v285: u32 = (v284 as u64
        & 2111778780 as u64 as u64) as u32;
    let mut v286: u32 = (v285 as u64).wrapping_add(v283 as u64)
        as u32;
    let mut v287: u32 = (v286 as u64)
        .wrapping_add(3239077906 as u64 as u64) as u32;
    let mut v288: u32 = (v287 as u64 >> 8 as u64)
        as u32;
    let mut v289: u32 = (v288 as u64
        ^ 3594551628 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64).wrapping_add(v286 as u64)
        as u32;
    let mut v291: u32 = (v287 as u64 >> 7 as u64)
        as u32;
    let mut v292: u32 = (v291 as u64
        & 25099622 as u64 as u64) as u32;
    let mut v293: u32 = (v290 as u64).wrapping_sub(v292 as u64)
        as u32;
    let mut v294: u32 = (v293 as u64)
        .wrapping_add(3939493574 as u64 as u64) as u32;
    let mut v295: u32 = (v294 as u64 >> 4 as u64)
        as u32;
    let mut v296: u32 = (v295 as u64
        ^ 3791650687 as u64 as u64) as u32;
    let mut v297: u32 = (v296 as u64).wrapping_add(v293 as u64)
        as u32;
    let mut v298: u32 = (v294 as u64 >> 3 as u64)
        as u32;
    let mut v299: u32 = (v298 as u64
        & 67108606 as u64 as u64) as u32;
    let mut v300: u32 = (v297 as u64).wrapping_add(v299 as u64)
        as u32;
    let mut v301: u32 = ((v300 as u64) << 1 as u64)
        as u32;
    let mut v302: u32 = (v301 as u64)
        .wrapping_add(295685774 as u64 as u64) as u32;
    let mut v303: u32 = (v302 as u64
        & 439670038 as u64 as u64) as u32;
    let mut v304: u32 = (v300 as u64)
        .wrapping_add(367677906 as u64 as u64) as u32;
    let mut v305: u32 = (v304 as u64).wrapping_sub(v303 as u64)
        as u32;
    let mut v306: u64 = v6
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v307: u64 = temari_payload_read_sized::<4>(ctx, v306);
    let mut v308: u64 = v6
        .wrapping_add(18446744073709551376 as u64 as u64);
    let mut v309: u64 = temari_payload_read_sized::<8>(ctx, v308);
    let mut v310: u64 = v309 ^ v307;
    let mut v311: u32 = v310 as u32;
    let mut v312: u32 = (v311 as u64
        ^ 2031134508 as u64 as u64) as u32;
    let mut v313: u64 = v312 as u64;
    let mut v314: u64 = v6
        .wrapping_add(18446744073709550576 as u64 as u64);
    let mut v315: u64 = temari_payload_read_sized::<8>(ctx, v314);
    let mut v316: u32 = v315 as u32;
    let mut v317: u64 = v6
        .wrapping_add(18446744073709550616 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v317, v313);
    let mut v319: u32 = (v312 as u64 ^ v316 as u64) as u32;
    let mut v320: u32 = (v319 as u64 >> 1 as u64)
        as u32;
    let mut v321: u32 = (v320 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v322: u32 = (v321 as u64
        ^ 818300512 as u64 as u64) as u32;
    let mut v323: u32 = ((v322 as u64) << 1 as u64)
        as u32;
    let mut v324: u32 = (v323 as u64
        & 130600128 as u64 as u64) as u32;
    let mut v325: u32 = (v322 as u64)
        .wrapping_add(66907873 as u64 as u64) as u32;
    let mut v326: u32 = (v325 as u64).wrapping_sub(v324 as u64)
        as u32;
    let mut v327: u32 = (v326 as u64
        ^ 29228771 as u64 as u64) as u32;
    let mut v328: u32 = ((v327 as u64) << 1 as u64)
        as u32;
    let mut v329: u32 = (v328 as u64
        & 2443322384 as u64 as u64) as u32;
    let mut v330: u32 = (v327 as u64)
        .wrapping_add(1221661193 as u64 as u64) as u32;
    let mut v331: u32 = (v330 as u64).wrapping_sub(v329 as u64)
        as u32;
    let mut v332: u32 = (v316 as u64 >> 1 as u64)
        as u32;
    let mut v333: u32 = (v332 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v334: u32 = (v333 as u64
        ^ 31602176 as u64 as u64) as u32;
    let mut v335: u32 = ((v334 as u64) << 1 as u64)
        as u32;
    let mut v336: u32 = (v335 as u64
        & 38569984 as u64 as u64) as u32;
    let mut v337: u32 = (v334 as u64)
        .wrapping_add(19352593 as u64 as u64) as u32;
    let mut v338: u32 = (v337 as u64).wrapping_sub(v336 as u64)
        as u32;
    let mut v339: u32 = (v338 as u64
        ^ 69552497 as u64 as u64) as u32;
    let mut v340: u32 = ((v339 as u64) << 1 as u64)
        as u32;
    let mut v341: u32 = (v340 as u64
        & 431121088 as u64 as u64) as u32;
    let mut v342: u32 = (v339 as u64)
        .wrapping_add(215560673 as u64 as u64) as u32;
    let mut v343: u32 = (v342 as u64).wrapping_sub(v341 as u64)
        as u32;
    let mut v344: u64 = v6
        .wrapping_add(18446744073709551328 as u64 as u64);
    let mut v345: u64 = temari_payload_read_sized::<8>(ctx, v344);
    let mut v346: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    let mut v347: u64 = temari_payload_read_sized::<4>(ctx, v346);
    let mut v348: u32 = (v305 as u64
        ^ 219835019 as u64 as u64) as u32;
    let mut v349: u32 = (v348 as u64)
        .wrapping_add(2365516487 as u64 as u64) as u32;
    let mut v350: u32 = (v349 as u64
        ^ 4294958581 as u64 as u64) as u32;
    let mut v351: u32 = ((v349 as u64) << 1 as u64)
        as u32;
    let mut v352: u32 = (v351 as u64
        & 4294949866 as u64 as u64) as u32;
    let mut v353: u32 = (v352 as u64).wrapping_add(v350 as u64)
        as u32;
    let mut v354: u32 = (v305 as u64 >> 1 as u64)
        as u32;
    let mut v355: u32 = (v354 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v356: u32 = (v355 as u64
        ^ 12871210 as u64 as u64) as u32;
    let mut v357: u32 = ((v356 as u64) << 1 as u64)
        as u32;
    let mut v358: u32 = (v357 as u64
        & 117484612 as u64 as u64) as u32;
    let mut v359: u32 = (v356 as u64)
        .wrapping_add(1133598247 as u64 as u64) as u32;
    let mut v360: u32 = (v359 as u64).wrapping_sub(v358 as u64)
        as u32;
    let mut v361: u32 = (v360 as u64
        ^ 26297381 as u64 as u64) as u32;
    let mut v362: u32 = ((v361 as u64) << 1 as u64)
        as u32;
    let mut v363: u32 = (v362 as u64
        & 801934716 as u64 as u64) as u32;
    let mut v364: u32 = (v361 as u64)
        .wrapping_add(402015934 as u64 as u64) as u32;
    let mut v365: u32 = (v364 as u64).wrapping_sub(v363 as u64)
        as u32;
    let mut v366: u32 = (v353 as u64)
        .wrapping_add(8715 as u64 as u64) as u32;
    let mut v367: u32 = (v366 as u64 >> 10 as u64)
        as u32;
    let mut v368: u32 = (v367 as u64
        ^ 4108320767 as u64 as u64) as u32;
    let mut v369: u32 = (v368 as u64).wrapping_add(v353 as u64)
        as u32;
    let mut v370: u32 = (v366 as u64 >> 9 as u64)
        as u32;
    let mut v371: u32 = (v370 as u64
        & 4194302 as u64 as u64) as u32;
    let mut v372: u32 = (v369 as u64).wrapping_add(v371 as u64)
        as u32;
    let mut v373: u32 = (v372 as u64)
        .wrapping_add(186655244 as u64 as u64) as u32;
    let mut v374: u32 = (v373 as u64 >> 1 as u64)
        as u32;
    let mut v375: u32 = (v374 as u64
        ^ 3488609658 as u64 as u64) as u32;
    let mut v376: u32 = (v373 as u64
        & 2682252020 as u64 as u64) as u32;
    let mut v377: u32 = (v376 as u64).wrapping_add(v372 as u64)
        as u32;
    let mut v378: u32 = (v377 as u64).wrapping_add(v375 as u64)
        as u32;
    let mut v379: u32 = ((v378 as u64) << 1 as u64)
        as u32;
    let mut v380: u32 = (v379 as u64)
        .wrapping_add(1986025764 as u64 as u64) as u32;
    let mut v381: u32 = (v380 as u64
        & 2459651798 as u64 as u64) as u32;
    let mut v382: u32 = (v378 as u64).wrapping_sub(v381 as u64)
        as u32;
    let mut v383: u32 = (v382 as u64)
        .wrapping_add(2222838781 as u64 as u64) as u32;
    let mut v384: u32 = (v383 as u64 >> 1 as u64)
        as u32;
    let mut v385: u32 = (v384 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v386: u32 = (v385 as u64
        ^ 809912130 as u64 as u64) as u32;
    let mut v387: u32 = ((v386 as u64) << 1 as u64)
        as u32;
    let mut v388: u32 = (v387 as u64
        & 13378752 as u64 as u64) as u32;
    let mut v389: u32 = (v386 as u64)
        .wrapping_add(8264437 as u64 as u64) as u32;
    let mut v390: u32 = (v389 as u64).wrapping_sub(v388 as u64)
        as u32;
    let mut v391: u32 = (v390 as u64
        ^ 4102676 as u64 as u64) as u32;
    let mut v392: u32 = ((v391 as u64) << 1 as u64)
        as u32;
    let mut v393: u32 = (v392 as u64
        & 3962327632 as u64 as u64) as u32;
    let mut v394: u32 = (v391 as u64)
        .wrapping_add(1981163816 as u64 as u64) as u32;
    let mut v395: u32 = (v394 as u64).wrapping_sub(v393 as u64)
        as u32;
    let mut v396: u32 = (v383 as u64
        ^ 1229825899 as u64 as u64) as u32;
    let mut v397: u32 = (v396 as u64)
        .wrapping_add(3194235058 as u64 as u64) as u32;
    let mut v398: u32 = (v397 as u64
        ^ 4248021495 as u64 as u64) as u32;
    let mut v399: u32 = ((v397 as u64) << 1 as u64)
        as u32;
    let mut v400: u32 = (v399 as u64
        & 4201075694 as u64 as u64) as u32;
    let mut v401: u32 = (v400 as u64).wrapping_add(v398 as u64)
        as u32;
    let mut v402: u32 = (v401 as u64)
        .wrapping_add(46945801 as u64 as u64) as u32;
    let mut v403: u32 = (v402 as u64 >> 10 as u64)
        as u32;
    let mut v404: u32 = (v403 as u64
        ^ 3757301759 as u64 as u64) as u32;
    let mut v405: u32 = (v404 as u64).wrapping_add(v401 as u64)
        as u32;
    let mut v406: u32 = (v402 as u64 >> 9 as u64)
        as u32;
    let mut v407: u32 = (v406 as u64
        & 6799358 as u64 as u64) as u32;
    let mut v408: u32 = (v405 as u64).wrapping_add(v407 as u64)
        as u32;
    let mut v409: u32 = (v408 as u64)
        .wrapping_add(584611338 as u64 as u64) as u32;
    let mut v410: u32 = (v409 as u64 >> 8 as u64)
        as u32;
    let mut v411: u32 = (v410 as u64
        ^ 1541373439 as u64 as u64) as u32;
    let mut v412: u32 = (v411 as u64).wrapping_add(v408 as u64)
        as u32;
    let mut v413: u32 = (v409 as u64 >> 7 as u64)
        as u32;
    let mut v414: u32 = (v413 as u64
        & 29293566 as u64 as u64) as u32;
    let mut v415: u32 = (v412 as u64).wrapping_add(v414 as u64)
        as u32;
    let mut v416: u32 = ((v415 as u64) << 1 as u64)
        as u32;
    let mut v417: u32 = (v416 as u64)
        .wrapping_add(233959446 as u64 as u64) as u32;
    let mut v418: u32 = (v417 as u64
        & 1898906470 as u64 as u64) as u32;
    let mut v419: u32 = (v415 as u64).wrapping_sub(v418 as u64)
        as u32;
    let mut v420: u32 = (v419 as u64)
        .wrapping_add(4287658430 as u64 as u64) as u32;
    let mut v421: u64 = v420 as u64;
    let mut v422: u32 = (v420 as u64
        ^ 949453235 as u64 as u64) as u32;
    let mut v423: u32 = (v422 as u64)
        .wrapping_add(2389116918 as u64 as u64) as u32;
    let mut v424: u32 = (v423 as u64
        ^ 4126140863 as u64 as u64) as u32;
    let mut v425: u32 = ((v423 as u64) << 1 as u64)
        as u32;
    let mut v426: u32 = (v425 as u64
        & 3957314430 as u64 as u64) as u32;
    let mut v427: u32 = (v426 as u64).wrapping_add(v424 as u64)
        as u32;
    let mut v428: u32 = (v427 as u64)
        .wrapping_add(168826433 as u64 as u64) as u32;
    let mut v429: u32 = (v428 as u64 >> 10 as u64)
        as u32;
    let mut v430: u32 = (v429 as u64
        ^ 3220174443 as u64 as u64) as u32;
    let mut v431: u32 = (v430 as u64).wrapping_add(v427 as u64)
        as u32;
    let mut v432: u32 = (v428 as u64 >> 9 as u64)
        as u32;
    let mut v433: u32 = (v432 as u64
        & 6286550 as u64 as u64) as u32;
    let mut v434: u32 = (v431 as u64).wrapping_add(v433 as u64)
        as u32;
    let mut v435: u64 = v6
        .wrapping_add(18446744073709551496 as u64 as u64);
    temari_payload_write_sized::<8>(ctx, v435, v421);
    let mut v437: u32 = (v420 as u64 >> 1 as u64)
        as u32;
    let mut v438: u32 = (v437 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v439: u32 = (v438 as u64
        ^ 42079264 as u64 as u64) as u32;
    let mut v440: u32 = ((v439 as u64) << 1 as u64)
        as u32;
    let mut v441: u32 = (v440 as u64
        & 609010768 as u64 as u64) as u32;
    let mut v442: u32 = (v439 as u64)
        .wrapping_add(2586272424 as u64 as u64) as u32;
    let mut v443: u32 = (v442 as u64).wrapping_sub(v441 as u64)
        as u32;
    let mut v444: u32 = (v434 as u64)
        .wrapping_add(1243619286 as u64 as u64) as u32;
    let mut v445: u32 = (v444 as u64 >> 2 as u64)
        as u32;
    let mut v446: u32 = (v445 as u64
        ^ 570433825 as u64 as u64) as u32;
    let mut v447: u32 = (v446 as u64).wrapping_add(v434 as u64)
        as u32;
    let mut v448: u32 = (v444 as u64 >> 1 as u64)
        as u32;
    let mut v449: u32 = (v448 as u64
        & 1006615996 as u64 as u64) as u32;
    let mut v450: u32 = (v447 as u64).wrapping_sub(v449 as u64)
        as u32;
    let mut v451: u32 = ((v450 as u64) << 1 as u64)
        as u32;
    let mut v452: u32 = (v451 as u64)
        .wrapping_add(1346370922 as u64 as u64) as u32;
    let mut v453: u32 = (v452 as u64
        & 3482426302 as u64 as u64) as u32;
    let mut v454: u32 = (v450 as u64)
        .wrapping_add(2414398612 as u64 as u64) as u32;
    let mut v455: u32 = (v454 as u64).wrapping_sub(v453 as u64)
        as u32;
    let mut v456: u64 = v455 as u64;
    let mut v457: u32 = (v455 as u64
        ^ 1741213151 as u64 as u64) as u32;
    let mut v458: u32 = (v457 as u64)
        .wrapping_add(4004812012 as u64 as u64) as u32;
    let mut v459: u64 = v6
        .wrapping_add(18446744073709551464 as u64 as u64);
    temari_payload_write_sized::<4>(ctx, v459, v456);
    let mut v461: u32 = (v455 as u64 >> 1 as u64)
        as u32;
    let mut v462: u32 = (v461 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v463: u32 = (v462 as u64
        ^ 41952618 as u64 as u64) as u32;
    let mut v464: u32 = ((v463 as u64) << 1 as u64)
        as u32;
    let mut v465: u32 = (v464 as u64
        & 566250192 as u64 as u64) as u32;
    let mut v466: u32 = (v463 as u64)
        .wrapping_add(417443309 as u64 as u64) as u32;
    let mut v467: u32 = (v466 as u64).wrapping_sub(v465 as u64)
        as u32;
    let mut v468: u32 = (v458 as u64
        ^ 3734290268 as u64 as u64) as u32;
    let mut v469: u32 = ((v458 as u64) << 1 as u64)
        as u32;
    let mut v470: u32 = (v469 as u64
        & 3173613240 as u64 as u64) as u32;
    let mut v471: u32 = (v470 as u64).wrapping_add(v468 as u64)
        as u32;
    let mut v472: u32 = (v471 as u64)
        .wrapping_add(560677028 as u64 as u64) as u32;
    let mut v473: u32 = (v472 as u64 >> 8 as u64)
        as u32;
    let mut v474: u32 = (v473 as u64
        ^ 3775415338 as u64 as u64) as u32;
    let mut v475: u32 = (v474 as u64).wrapping_add(v471 as u64)
        as u32;
    let mut v476: u32 = (v472 as u64 >> 7 as u64)
        as u32;
    let mut v477: u32 = (v476 as u64
        & 32470954 as u64 as u64) as u32;
    let mut v478: u32 = (v475 as u64).wrapping_sub(v477 as u64)
        as u32;
    let mut v479: u32 = (v478 as u64)
        .wrapping_add(1080228986 as u64 as u64) as u32;
    let mut v480: u32 = (v479 as u64 >> 4 as u64)
        as u32;
    let mut v481: u32 = (v480 as u64
        ^ 336594960 as u64 as u64) as u32;
    let mut v482: u32 = (v481 as u64).wrapping_add(v478 as u64)
        as u32;
    let mut v483: u32 = (v479 as u64 >> 3 as u64)
        as u32;
    let mut v484: u32 = (v483 as u64
        & 400551902 as u64 as u64) as u32;
    let mut v485: u32 = (v482 as u64).wrapping_sub(v484 as u64)
        as u32;
    let mut v486: u32 = ((v485 as u64) << 1 as u64)
        as u32;
    let mut v487: u32 = (v486 as u64)
        .wrapping_add(1487268052 as u64 as u64) as u32;
    let mut v488: u32 = (v487 as u64
        & 4240735268 as u64 as u64) as u32;
    let mut v489: u32 = (v485 as u64)
        .wrapping_add(2864001660 as u64 as u64) as u32;
    let mut v490: u32 = (v489 as u64).wrapping_sub(v488 as u64)
        as u32;
    let mut v491: u64 = v215 ^ v19;
    let mut v492: u64 = v491 ^ v197;
    let mut v493: u64 = v492 ^ v191;
    let mut v494: u64 = v493 ^ v212;
    let mut v495: u32 = v494 as u32;
    let mut v496: u32 = (v210 as u64 ^ v495 as u64) as u32;
    let mut v497: u32 = (v496 as u64 ^ v227 as u64) as u32;
    let mut v498: u32 = (v497 as u64 ^ v239 as u64) as u32;
    let mut v499: u32 = (v498 as u64 ^ v395 as u64) as u32;
    let mut v500: u32 = (v499 as u64 ^ v189 as u64) as u32;
    let mut v501: u32 = (v500 as u64 ^ v383 as u64) as u32;
    let mut v502: u32 = (v501 as u64 ^ v490 as u64) as u32;
    let mut v503: u64 = v502 as u64;
    temari_payload_write_sized::<4>(ctx, v214, v503);
    let mut v505: u32 = (v490 as u64 >> 1 as u64)
        as u32;
    let mut v506: u32 = (v505 as u64
        & 870741866 as u64 as u64) as u32;
    let mut v507: u32 = (v506 as u64
        ^ 274743370 as u64 as u64) as u32;
    let mut v508: u32 = ((v507 as u64) << 1 as u64)
        as u32;
    let mut v509: u32 = (v508 as u64
        & 1728358976 as u64 as u64) as u32;
    let mut v510: u32 = (v507 as u64)
        .wrapping_add(1938447792 as u64 as u64) as u32;
    let mut v511: u32 = (v510 as u64).wrapping_sub(v509 as u64)
        as u32;
    let mut v512: u64 = temari_payload_read_sized::<4>(ctx, v265);
    let mut v513: u32 = v512 as u32;
    let mut v514: u64 = v33 ^ v266;
    let mut v515: u64 = v514 ^ v23;
    let mut v516: u32 = v515 as u32;
    let mut v517: u32 = (v107 as u64 ^ v516 as u64) as u32;
    let mut v518: u32 = (v517 as u64 ^ v121 as u64) as u32;
    let mut v519: u32 = (v518 as u64 ^ v513 as u64) as u32;
    let mut v520: u32 = (v519 as u64 ^ v94 as u64) as u32;
    let mut v521: u32 = (v520 as u64 ^ v53 as u64) as u32;
    let mut v522: u32 = (v521 as u64 ^ v264 as u64) as u32;
    let mut v523: u64 = v522 as u64;
    temari_payload_write_sized::<4>(ctx, v32, v523);
    let mut v525: u64 = v345 ^ v347;
    let mut v526: u64 = v525 ^ v309;
    let mut v527: u32 = v526 as u32;
    let mut v528: u32 = (v343 as u64 ^ v527 as u64) as u32;
    let mut v529: u32 = (v528 as u64 ^ v331 as u64) as u32;
    let mut v530: u32 = (v529 as u64 ^ v164 as u64) as u32;
    let mut v531: u32 = (v530 as u64 ^ v365 as u64) as u32;
    let mut v532: u32 = (v531 as u64 ^ v305 as u64) as u32;
    let mut v533: u64 = v532 as u64;
    temari_payload_write_sized::<8>(ctx, v344, v533);
    let mut v535: u64 = v6
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v536: u64 = temari_payload_read_sized::<4>(ctx, v535);
    let mut v537: u32 = v536 as u32;
    let mut v538: u8 = ((v537 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    if v538 != 0 {
        v540 = 9223372036858781946 as u64 as u64;
    } else {
        let mut v542: u32 = (1051716143 as u64 as u64)
            .wrapping_rem(v537 as u64) as u32;
        let mut v543: u64 = v542 as u64;
        let mut v544: u64 = v6
            .wrapping_add(18446744073709546456 as u64 as u64);
        let mut v545: u64 = temari_payload_read_sized::<8>(ctx, v544);
        let mut v546: u64 = v543 << 3 as u64;
        let mut v547: u64 = v546.wrapping_add(v545);
        let mut v548: u64 = temari_payload_read_sized::<8>(ctx, v547);
        let mut v549: u64 = v6
            .wrapping_add(18446744073709550792 as u64 as u64);
        let mut v550: u64 = temari_payload_read_sized::<8>(ctx, v549);
        let mut v551: u8 = ((v550 == 0 as u64 as u64)
            as i32 as u8 as u64
            & 1 as u64) as u8;
        if v551 != 0 {
            v540 = 9223372036858782078 as u64 as u64;
        } else {
            let mut v553: u64 = v548 << 1 as u64;
            let mut v554: u64 = v548 << 2 as u64;
            let mut v555: u64 = v554
                & 228849786264089644 as u64 as u64;
            let mut v556: u64 = v553.wrapping_sub(v555);
            let mut v557: u64 = v556
                .wrapping_add(
                    1267346397738891798 as u64 as u64,
                );
            let mut v558: u64 = v557
                & 578721382704613384 as u64 as u64;
            let mut v559: u64 = v558
                ^ 9800697151077632007 as u64 as u64;
            let mut v560: u64 = v557 << 1 as u64;
            let mut v561: u64 = v560
                & 4521260802379792 as u64 as u64;
            let mut v562: u64 = v561
                ^ 18446744073708498943 as u64 as u64;
            let mut v563: u64 = v548
                .wrapping_add(
                    8935407614741470286 as u64 as u64,
                );
            let mut v564: u64 = v563.wrapping_add(v559);
            let mut v565: u64 = v564.wrapping_add(v562);
            let mut v566: u64 = v565.wrapping_rem(v550);
            let mut v567: u64 = v566 << 3 as u64;
            let mut v568: u64 = v567.wrapping_add(v545);
            let mut v569: u64 = temari_payload_read_sized::<8>(ctx, v568);
            let mut v570: u64 = v569
                ^ 289360691352306692 as u64 as u64;
            let mut v571: u64 = v570
                .wrapping_add(1503419435 as u64 as u64);
            let mut v572: u64 = v571
                ^ 8627202503724637180 as u64 as u64;
            let mut v573: u64 = v571 << 1 as u64;
            let mut v574: u64 = v573
                & 17254405007449274360 as u64 as u64;
            let mut v575: u64 = v572
                .wrapping_add(
                    9819541569984914436 as u64 as u64,
                );
            let mut v576: u64 = v575.wrapping_add(v574);
            let mut v577: u64 = v576.wrapping_rem(v550);
            let mut v578: u64 = v577 << 3 as u64;
            let mut v579: u64 = v578.wrapping_add(v545);
            let mut v580: u64 = temari_payload_read_sized::<8>(ctx, v579);
            let mut v581: u64 = v580
                ^ 289360691352306692 as u64 as u64;
            let mut v582: u64 = v581
                .wrapping_add(242570951 as u64 as u64);
            let mut v583: u64 = v582
                ^ 17293669152324311807 as u64 as u64;
            let mut v584: u64 = v582 << 1 as u64;
            let mut v585: u64 = v584
                & 16140594230939071998 as u64 as u64;
            let mut v586: u64 = v583
                .wrapping_add(
                    1153074921385239809 as u64 as u64,
                );
            let mut v587: u64 = v586.wrapping_add(v585);
            let mut v588: u64 = v587.wrapping_rem(v550);
            let mut v589: u64 = v6
                .wrapping_add(
                    18446744073709551504 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v589, v545);
            let mut v591: u64 = v588 << 3 as u64;
            let mut v592: u64 = v591.wrapping_add(v545);
            let mut v593: u64 = temari_payload_read_sized::<8>(ctx, v592);
            let mut v594: u64 = v6
                .wrapping_add(
                    18446744073709551536 as u64 as u64,
                );
            let mut v595: u64 = temari_payload_read_sized::<8>(ctx, v594);
            let mut v596: u64 = v595
                .wrapping_add(4294967291 as u64 as u64);
            let mut v597: u64 = v596
                & 4294967295 as u64 as u64;
            let mut v598: u64 = v6
                .wrapping_add(
                    18446744073709551528 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v598, v597);
            let mut v600: u32 = (v511 as u64
                ^ 2962955938 as u64 as u64) as u32;
            let mut v601: u64 = v600 as u64;
            let mut v602: u64 = v6
                .wrapping_add(
                    18446744073709551456 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v602, v601);
            let mut v604: u32 = ((v600 as u64)
                << 1 as u64) as u32;
            let mut v605: u32 = (v604 as u64
                & 2699018228 as u64 as u64) as u32;
            let mut v606: u64 = v605 as u64;
            let mut v607: u64 = v6
                .wrapping_add(
                    18446744073709550256 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v607, v606);
            let mut v609: u64 = v593
                ^ 289360691352306692 as u64 as u64;
            let mut v610: u64 = v609
                .wrapping_add(135332154 as u64 as u64);
            let mut v611: u64 = v610
                ^ 8493225931963754231 as u64 as u64;
            let mut v612: u64 = v610 << 1 as u64;
            let mut v613: u64 = v612
                & 16986451863927508462 as u64 as u64;
            let mut v614: u64 = v611
                .wrapping_add(
                    9953518141745797385 as u64 as u64,
                );
            let mut v615: u64 = v614.wrapping_add(v613);
            let mut v616: u32 = (v467 as u64
                ^ 161590888 as u64 as u64) as u32;
            let mut v617: u64 = v616 as u64;
            let mut v618: u32 = (v443 as u64
                ^ 1223631577 as u64 as u64) as u32;
            let mut v619: u64 = v618 as u64;
            let mut v620: u64 = v615.wrapping_rem(v550);
            let mut v621: u32 = v620 as u32;
            let mut v622: u32 = ((v621 as u64)
                << 1 as u64) as u32;
            let mut v623: u32 = (v622 as u64
                & 3056448796 as u64 as u64) as u32;
            let mut v624: u64 = v623 as u64;
            let mut v625: u32 = (v621 as u64).wrapping_sub(v623 as u64)
                as u32;
            let mut v626: u32 = (v625 as u64)
                .wrapping_add(1528224398 as u64 as u64)
                as u32;
            let mut v627: u32 = (v626 as u64
                ^ 2783522128 as u64 as u64) as u32;
            let mut v628: u32 = ((v626 as u64)
                << 1 as u64) as u32;
            let mut v629: u32 = (v628 as u64
                & 4261408700 as u64 as u64) as u32;
            let mut v630: u32 = (v629 as u64
                ^ 3022890268 as u64 as u64) as u32;
            let mut v631: u64 = v6
                .wrapping_add(
                    18446744073709551440 as u64 as u64,
                );
            let mut v632: u64 = temari_payload_read_sized::<4>(ctx, v631);
            let mut v633: u64 = v632
                & 4294967295 as u64 as u64;
            let mut v634: u64 = v633
                ^ 1324202176 as u64 as u64;
            let mut v635: u64 = v307
                & 4294967295 as u64 as u64;
            let mut v636: u64 = v635
                ^ 307719541 as u64 as u64;
            temari_payload_write_sized::<4>(ctx, v306, v636);
            let mut v638: u32 = (v627 as u64)
                .wrapping_add(2068129841 as u64 as u64)
                as u32;
            let mut v639: u32 = (v638 as u64).wrapping_add(v630 as u64)
                as u32;
            let mut v640: u64 = v639 as u64;
            temari_payload_write_sized::<4>(ctx, v265, v640);
            let mut v642: u64 = v595 << 32 as u64;
            let mut v643: u64 = (v642 as i64 >> 30 as u64)
                as u64;
            let mut v644: u64 = v643.wrapping_add(v13);
            let mut v645: u64 = temari_payload_read_sized::<4>(ctx, v644);
            let mut v646: u64 = v645 << 32 as u64;
            let mut v647: u64 = (v646 as i64 >> 32 as u64)
                as u64;
            let mut v648: u64 = p1
                .wrapping_add(4003910 as u64 as u64);
            let mut v649: u64 = v648.wrapping_add(v647);
            let mut v650: u64 = temari_payload_read_sized::<8>(ctx, v24);
            let mut v651: u32 = v650 as u32;
            let mut v652: u32 = (v651 as u64
                ^ 1049984292 as u64 as u64) as u32;
            let mut v653: u8 = ((v651
                == 1049984292 as u64 as u32)
                as i32 as u8 as u64
                & 1 as u64) as u8;
            let mut v654: u8 = v652 as u8;
            let mut v655: u8 = (v654 as u64 >> 4 as u64)
                as u8;
            let mut v656: u8 = (v655 as u64 ^ v654 as u64) as u8;
            let mut v657: u8 = (v656 as u64 >> 2 as u64)
                as u8;
            let mut v658: u8 = (v657 as u64 ^ v656 as u64) as u8;
            let mut v659: u8 = (v658 as u64 >> 1 as u64)
                as u8;
            let mut v660: u8 = (v659 as u64 ^ v658 as u64) as u8;
            let mut v661: u64 = v652 as u64;
            let mut v662: u64 = v6
                .wrapping_add(
                    18446744073709551400 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v662, v619);
            let mut v664: u32 = ((v618 as u64)
                << 1 as u64) as u32;
            let mut v665: u64 = v664 as u64;
            temari_payload_write_sized::<4>(ctx, v549, v665);
            let mut v667: u64 = v6
                .wrapping_add(
                    18446744073709551360 as u64 as u64,
                );
            temari_payload_write_sized::<8>(ctx, v667, v617);
            let mut v669: u32 = ((v616 as u64)
                << 1 as u64) as u32;
            let mut v670: u64 = v669 as u64;
            let mut v671: u64 = v6
                .wrapping_add(
                    18446744073709551064 as u64 as u64,
                );
            temari_payload_write_sized::<4>(ctx, v671, v670);
            let mut v673: u64 = v649.wrapping_sub(p1);
            *p0 = v649;
            *v0 = 289360691352306692 as u64 as u64;
            *v1 = v670;
            *v2 = v624;
            *v3 = v550;
            *v4 = 16707076285520348063 as u64 as u64;
            *v5 = v6;
            *v7 = v8;
            *v9 = 7555957576875233511 as u64 as u64;
            *v10 = v523;
            *v11 = v636;
            *v12 = v13;
            *v14 = v661;
            *v15 = 4294967296 as u64 as u64;
            *v16 = v634;
            *v18 = 1734542545 as u64 as u64;
            let mut v690: u8 = ((v660 as u64) << 2 as u64)
                as u8;
            let mut v691: u8 = (v690 as u64
                & 4 as u64 as u64) as u8;
            let mut v692: u8 = (v691 as u64
                ^ 4 as u64 as u64) as u8;
            let mut v693: u64 = v692 as u64;
            let mut v694: u64 = (if v653 as i32 != 0 {
                64 as u64
            } else {
                0 as u64
            }) as u64;
            let mut v695: u64 = v650 >> 24 as u64;
            let mut v696: u64 = v695 & 128 as u64 as u64;
            let mut v697: u64 = v694 | v696;
            let mut v698: u64 = v697 | v693;
            *v20 = v698;
            *v21 = 2245 as u64 as u64;
            v540 = v673;
        }
    }
    return v540;
}

