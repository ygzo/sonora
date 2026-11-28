#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_key_setup_2cfa57_chunk_0,temari_spc_key_setup_2cfa57_chunk_1,temari_spc_key_setup_2cfa57_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2cfa57(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_key_setup_2cfa57_state = temari_spc_key_setup_2cfa57_state {
        p0: ::core::ptr::null_mut::<u64>(),
        p1: 0,
        p2: 0,
        p3: 0,
        p4: 0,
        p5: 0,
        p6: 0,
        result: 0,
        v1: ::core::ptr::null_mut::<u64>(),
        v2: ::core::ptr::null_mut::<u64>(),
        v3: ::core::ptr::null_mut::<u64>(),
        v4: ::core::ptr::null_mut::<u64>(),
        v6: ::core::ptr::null_mut::<u64>(),
        v7: ::core::ptr::null_mut::<u64>(),
        v8: 0,
        v9: ::core::ptr::null_mut::<u64>(),
        v10: 0,
        v11: ::core::ptr::null_mut::<u64>(),
        v13: ::core::ptr::null_mut::<u64>(),
        v15: ::core::ptr::null_mut::<u64>(),
        v17: ::core::ptr::null_mut::<u64>(),
        v19: ::core::ptr::null_mut::<u64>(),
        v20: ::core::ptr::null_mut::<u64>(),
        v22: ::core::ptr::null_mut::<u64>(),
        v24: ::core::ptr::null_mut::<u64>(),
        v26: ::core::ptr::null_mut::<u64>(),
        v27: ::core::ptr::null_mut::<u64>(),
        v30: 0,
        v37: 0,
        v44: 0,
        v51: 0,
        v58: 0,
        v65: 0,
        v70: 0,
        v105: 0,
        v112: 0,
        v133: 0,
        v145: 0,
        v214: 0,
        v235: 0,
        v247: 0,
        v249: 0,
        v284: 0,
        v296: 0,
        v298: 0,
        v312: 0,
        v331: 0,
        v359: 0,
        v391: 0,
        v447: 0,
        v461: 0,
        v490: 0,
        v533: 0,
        v593: 0,
        v621: 0,
        v762: 0,
        v777: 0,
        v802: 0,
        v1003: 0,
        v1008: 0,
        v1010: 0,
        v1024: 0,
        v1055: 0,
        v1104: 0,
        v1168: 0,
        v1169: 0,
        v1242: 0,
        v1254: 0,
        v1331: 0,
        v1355: 0,
        v1368: 0,
        v1369: 0,
        v1384: 0,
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
                pc = temari_spc_key_setup_2cfa57_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_key_setup_2cfa57_chunk_1(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
