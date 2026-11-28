#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::{temari_spc_key_setup_2ef0d8_chunk_0,temari_spc_key_setup_2ef0d8_chunk_1,temari_spc_key_setup_2ef0d8_state};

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
pub(crate) unsafe fn temari_spc_key_setup_2ef0d8(ctx: *mut super::prefix_context, 
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut s: temari_spc_key_setup_2ef0d8_state = temari_spc_key_setup_2ef0d8_state {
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
        v18: ::core::ptr::null_mut::<u64>(),
        v50: 0,
        v57: 0,
        v64: 0,
        v71: 0,
        v78: 0,
        v85: 0,
        v92: 0,
        v99: 0,
        v106: 0,
        v113: 0,
        v120: 0,
        v127: 0,
        v134: 0,
        v141: 0,
        v148: 0,
        v155: 0,
        v162: 0,
        v169: 0,
        v176: 0,
        v183: 0,
        v190: 0,
        v226: 0,
        v247: 0,
        v259: 0,
        v261: 0,
        v306: ::core::ptr::null_mut::<u64>(),
        v307: ::core::ptr::null_mut::<u64>(),
        v308: ::core::ptr::null_mut::<u64>(),
        v309: ::core::ptr::null_mut::<u64>(),
        v310: ::core::ptr::null_mut::<u64>(),
        v311: ::core::ptr::null_mut::<u64>(),
        v312: ::core::ptr::null_mut::<u64>(),
        v324: 0,
        v336: 0,
        v395: 0,
        v410: 0,
        v475: 0,
        v477: 0,
        v483: 0,
        v542: 0,
        v555: 0,
        v611: 0,
        v633: 0,
        v640: 0,
        v667: 0,
        v699: 0,
        v716: 0,
        v780: 0,
        v829: 0,
        v859: 0,
        v869: 0,
        v900: 0,
        v937: 0,
        v986: 0,
        v1011: 0,
        v1085: 0,
        v1161: 0,
        v1163: 0,
        v1226: 0,
        v1296: 0,
        v1301: 0,
        v1311: 0,
        v1341: 0,
        v1379: 0,
        v1388: 0,
        v1396: 0,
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
                pc = temari_spc_key_setup_2ef0d8_chunk_0(ctx, &raw mut s);
            }
            1 => {
                pc = temari_spc_key_setup_2ef0d8_chunk_1(ctx, &raw mut s);
            }
            _ => return 0 as u64,
        }
    }
    return s.result;
}
