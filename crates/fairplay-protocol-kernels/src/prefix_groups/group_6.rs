#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_prefix_material_2638e8_chunk_0,temari_spc_prefix_material_2638e8_chunk_1,temari_spc_prefix_material_2638e8_state};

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
pub(crate) unsafe fn temari_spc_prefix_material_2638e8(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_prefix_material_2638e8_state = temari_spc_prefix_material_2638e8_state {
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
        v3: ::core::ptr::null_mut::<u64>(),
        v5: ::core::ptr::null_mut::<u64>(),
        v6: ::core::ptr::null_mut::<u64>(),
        v7: ::core::ptr::null_mut::<u64>(),
        v8: 0,
        v9: ::core::ptr::null_mut::<u64>(),
        v10: 0,
        v11: ::core::ptr::null_mut::<u64>(),
        v13: ::core::ptr::null_mut::<u64>(),
        v15: ::core::ptr::null_mut::<u64>(),
        v16: ::core::ptr::null_mut::<u64>(),
        v18: ::core::ptr::null_mut::<u64>(),
        v19: ::core::ptr::null_mut::<u64>(),
        v21: ::core::ptr::null_mut::<u64>(),
        v22: ::core::ptr::null_mut::<u64>(),
        v24: ::core::ptr::null_mut::<u64>(),
        v25: ::core::ptr::null_mut::<u64>(),
        v55: 0,
        v57: 0,
        v80: 0,
        v112: 0,
        v113: 0,
        v115: 0,
        v116: 0,
        v125: 0,
        v126: 0,
        v127: 0,
        v128: 0,
        v1120: 0,
        v1134: 0,
        v1148: 0,
        v1210: 0,
        v1211: 0,
        v1248: 0,
        v1265: 0,
        v1266: 0,
        v1271: 0,
        v1297: 0,
        v1319: 0,
        v1321: 0,
        v1324: 0,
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
                pc = temari_spc_prefix_material_2638e8_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_prefix_material_2638e8_chunk_1(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
