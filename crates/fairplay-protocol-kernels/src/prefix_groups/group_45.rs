#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_key_setup_2ecd05_chunk_0,temari_spc_key_setup_2ecd05_chunk_1,temari_spc_key_setup_2ecd05_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2ecd05(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_key_setup_2ecd05_state = temari_spc_key_setup_2ecd05_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v0: ::core::ptr::null_mut::<u64>(),
        v2: ::core::ptr::null_mut::<u64>(),
        v3: ::core::ptr::null_mut::<u64>(),
        v5: ::core::ptr::null_mut::<u64>(),
        v6: ::core::ptr::null_mut::<u64>(),
        v8: ::core::ptr::null_mut::<u64>(),
        v9: 0,
        v10: ::core::ptr::null_mut::<u64>(),
        v11: 0,
        v12: ::core::ptr::null_mut::<u64>(),
        v14: ::core::ptr::null_mut::<u64>(),
        v16: ::core::ptr::null_mut::<u64>(),
        v18: ::core::ptr::null_mut::<u64>(),
        v20: ::core::ptr::null_mut::<u64>(),
        v21: ::core::ptr::null_mut::<u64>(),
        v23: ::core::ptr::null_mut::<u64>(),
        v25: ::core::ptr::null_mut::<u64>(),
        v27: ::core::ptr::null_mut::<u64>(),
        v28: ::core::ptr::null_mut::<u64>(),
        v31: 0,
        v38: 0,
        v45: 0,
        v52: 0,
        v57: 0,
        v64: 0,
        v92: 0,
        v125: 0,
        v158: 0,
        v179: 0,
        v191: 0,
        v225: 0,
        v250: 0,
        v283: 0,
        v304: 0,
        v316: 0,
        v323: 0,
        v384: 0,
        v448: 0,
        v451: 0,
        v467: 0,
        v474: 0,
        v532: 0,
        v567: 0,
        v612: 0,
        v622: 0,
        v688: 0,
        v755: 0,
        v829: 0,
        v841: 0,
        v896: 0,
        v908: 0,
        v922: 0,
        v987: 0,
        v1016: 0,
        v1017: 0,
        v1063: 0,
        v1139: 0,
        v1150: 0,
        v1207: 0,
        v1276: 0,
        v1277: 0,
        v1304: 0,
        v1331: 0,
        v1341: 0,
        v1343: 0,
        v1380: 0,
        v1385: 0,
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
                pc = temari_spc_key_setup_2ecd05_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_key_setup_2ecd05_chunk_1(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
