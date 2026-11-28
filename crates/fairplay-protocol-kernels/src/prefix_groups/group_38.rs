#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_key_setup_2e0ac7_chunk_0,temari_spc_key_setup_2e0ac7_chunk_1,temari_spc_key_setup_2e0ac7_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2e0ac7(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_key_setup_2e0ac7_state = temari_spc_key_setup_2e0ac7_state {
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
        v4: ::core::ptr::null_mut::<u64>(),
        v5: 0,
        v6: ::core::ptr::null_mut::<u64>(),
        v7: 0,
        v8: ::core::ptr::null_mut::<u64>(),
        v10: ::core::ptr::null_mut::<u64>(),
        v12: ::core::ptr::null_mut::<u64>(),
        v14: ::core::ptr::null_mut::<u64>(),
        v16: ::core::ptr::null_mut::<u64>(),
        v74: 0,
        v81: 0,
        v109: 0,
        v130: 0,
        v142: 0,
        v219: 0,
        v247: 0,
        v272: 0,
        v274: 0,
        v276: 0,
        v278: 0,
        v318: ::core::ptr::null_mut::<u64>(),
        v319: ::core::ptr::null_mut::<u64>(),
        v320: ::core::ptr::null_mut::<u64>(),
        v321: ::core::ptr::null_mut::<u64>(),
        v322: ::core::ptr::null_mut::<u64>(),
        v323: ::core::ptr::null_mut::<u64>(),
        v324: ::core::ptr::null_mut::<u64>(),
        v325: ::core::ptr::null_mut::<u64>(),
        v335: 0,
        v349: 0,
        v351: 0,
        v358: 0,
        v386: 0,
        v407: 0,
        v419: 0,
        v421: 0,
        v428: 0,
        v468: 0,
        v480: 0,
        v482: 0,
        v511: 0,
        v542: 0,
        v624: 0,
        v643: 0,
        v706: 0,
        v782: 0,
        v793: 0,
        v803: 0,
        v860: 0,
        v952: 0,
        v1030: 0,
        v1101: 0,
        v1102: 0,
        v1175: 0,
        v1176: 0,
        v1186: 0,
        v1232: 0,
        v1241: 0,
        v1324: 0,
        v1325: 0,
        v1336: 0,
        v1383: 0,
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
                pc = temari_spc_key_setup_2e0ac7_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_key_setup_2e0ac7_chunk_1(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
