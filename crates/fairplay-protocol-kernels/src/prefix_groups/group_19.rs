#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_prefix_continuation_2bdf2a_chunk_0,temari_spc_prefix_continuation_2bdf2a_chunk_1,temari_spc_prefix_continuation_2bdf2a_chunk_2,temari_spc_prefix_continuation_2bdf2a_chunk_3,temari_spc_prefix_continuation_2bdf2a_state};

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
pub(crate) unsafe fn temari_spc_prefix_continuation_2bdf2a(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_prefix_continuation_2bdf2a_state = temari_spc_prefix_continuation_2bdf2a_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v0: ::core::ptr::null_mut::<u64>(),
        v1: ::core::ptr::null_mut::<u64>(),
        v2: ::core::ptr::null_mut::<u64>(),
        v3: ::core::ptr::null_mut::<u64>(),
        v4: ::core::ptr::null_mut::<u64>(),
        v5: ::core::ptr::null_mut::<u64>(),
        v6: 0,
        v7: ::core::ptr::null_mut::<u64>(),
        v8: 0,
        v9: ::core::ptr::null_mut::<u64>(),
        v10: ::core::ptr::null_mut::<u64>(),
        v11: ::core::ptr::null_mut::<u64>(),
        v12: ::core::ptr::null_mut::<u64>(),
        v13: ::core::ptr::null_mut::<u64>(),
        v14: ::core::ptr::null_mut::<u64>(),
        v15: 0,
        v16: ::core::ptr::null_mut::<u64>(),
        v17: ::core::ptr::null_mut::<u64>(),
        v18: ::core::ptr::null_mut::<u64>(),
        v19: ::core::ptr::null_mut::<u64>(),
        v20: 0,
        v30: 0,
        v36: 0,
        v41: 0,
        v65: 0,
        v114: 0,
        v116: 0,
        v123: 0,
        v179: 0,
        v194: 0,
        v201: 0,
        v206: 0,
        v254: 0,
        v259: 0,
        v264: 0,
        v339: 0,
        v350: 0,
        v406: 0,
        v425: 0,
        v433: 0,
        v465: 0,
        v507: 0,
        v584: 0,
        v633: 0,
        v657: 0,
        v690: 0,
        v717: 0,
        v765: 0,
        v979: 0,
        v1012: 0,
        v1026: 0,
        v1039: 0,
        v1089: 0,
        v1091: 0,
        v1202: 0,
        v1419: 0,
        v1437: 0,
        v1470: 0,
        v1471: 0,
        v1479: 0,
        v1481: 0,
        v1483: 0,
        v1489: 0,
        v1492: 0,
        v1494: 0,
        v2263: 0,
        v2383: 0,
        v2843: 0,
        v2907: 0,
        v2917: 0,
        v2921: 0,
        v2933: 0,
        v2940: 0,
        v2958: 0,
        v2960: 0,
        v3559: 0,
        v3566: 0,
        v3571: 0,
        v4312: 0,
        v4361: 0,
        v4375: 0,
        v4381: 0,
        v4385: 0,
        v4407: 0,
        v4413: 0,
        v4419: 0,
    };
    s.p0 = p0;
    s.p1 = p1;
    s.p2 = p2;
    s.p3 = p3;
    s.p4 = p4;
    s.p5 = p5;
    s.p6 = p6;
    let mut pc: u32 = 0 as u32;
    while pc != 0xffffffff as u32 {
        match pc {
            0 => {
                pc = temari_spc_prefix_continuation_2bdf2a_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_prefix_continuation_2bdf2a_chunk_1(ctx, &raw mut s);
            }
            2 => {
                pc = temari_spc_prefix_continuation_2bdf2a_chunk_2(ctx, &raw mut s);
            }
            3 => {
                pc = temari_spc_prefix_continuation_2bdf2a_chunk_3(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
