#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::prefix_context;
use super::super::memory::{memset};

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
#[inline]
unsafe fn _OSSwapInt16(mut _data: __uint16_t) -> __uint16_t {
    return ((_data as i32) << 8 as i32
        | _data as i32 >> 8 as i32) as __uint16_t;
}
#[inline]
unsafe fn _OSSwapInt32(mut _data: __uint32_t) -> __uint32_t {
    _data = _data.swap_bytes() as __uint32_t;
    return _data;
}
#[inline]
unsafe fn _OSSwapInt64(mut _data: __uint64_t) -> __uint64_t {
    return _data.swap_bytes();
}
pub(crate) unsafe fn prefix_locate(ctx: *mut super::prefix_context, 
    mut address: u64,
    mut known: *mut *mut u8,
) -> *mut u8 {
    let mut p: *mut prefix_context = ctx;
    let mut start: u64 = (*p).frame.wrapping_sub(0x22000 as u64);
    if address >= start
        && address.wrapping_sub(start)
            < ::core::mem::size_of::<[u8; 139520]>() as u64
    {
        *known = (&raw mut (*p).frame_known as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
        return (&raw mut (*p).frame_bytes as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
    }
    start = (*p).module.wrapping_add(0x66d000 as u64);
    if address >= start
        && address.wrapping_sub(start)
            < ::core::mem::size_of::<[u8; 170020]>() as u64
    {
        *known = (&raw mut (*p).rw_known as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
        return (&raw mut (*p).rw_bytes as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
    }
    start = (*p).heap;
    if address >= start
        && address.wrapping_sub(start)
            < ::core::mem::size_of::<[u8; 1048576]>() as u64
    {
        *known = (&raw mut (*p).heap_known as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
        return (&raw mut (*p).heap_bytes as *mut u8)
            .offset(address.wrapping_sub(start) as isize) as *mut u8;
    }
    return ::core::ptr::null_mut::<u8>();
}
pub(crate) unsafe fn prefix_rom_byte(ctx: *mut super::prefix_context, mut rva: u64) -> u8 {
    match super::lookup_rom(rva){Some(byte)=>byte,None=>{(*ctx).error=1;0}}
}
#[inline(never)]
pub(crate) unsafe fn prefix_read_sized<const SIZE: u64>(ctx: *mut super::prefix_context,
    mut address: u64,
) -> u64 {
    let size = SIZE;
    if size != 1 as u64 && size != 2 as u64 && size != 4 as u64
        && size != 8 as u64
    {
        (*ctx).error = 2 as u32;
        return 0 as u64;
    }
    let mut result: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut known: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut value: *mut u8 = prefix_locate(ctx, 
            address.wrapping_add(i),
            &raw mut known,
        );
        let mut byte: u8 = 0;
        if !value.is_null() {
            if *known == 0 {
                (*ctx).error = 3 as u32;
                return 0 as u64;
            }
            byte = *value;
        } else {
            if address.wrapping_add(i) < (*ctx).module {
                (*ctx).error = 4 as u32;
                return 0 as u64;
            }
            byte = prefix_rom_byte(ctx, 
                address.wrapping_add(i).wrapping_sub((*ctx).module),
            );
        }
        result |= (byte as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return result;
}
#[inline(never)]
pub(crate) unsafe fn prefix_write_sized<const SIZE: u64>(ctx: *mut super::prefix_context,
    mut address: u64,
    mut value: u64,
) {
    let size = SIZE;
    if size != 1 as u64 && size != 2 as u64 && size != 4 as u64
        && size != 8 as u64
    {
        (*ctx).error = 5 as u32;
        return;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut known: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut target: *mut u8 = prefix_locate(ctx, 
            address.wrapping_add(i),
            &raw mut known,
        );
        if target.is_null() {
            (*ctx).error = 6 as u32;
            return;
        }
        *target = (value >> (8 as u64).wrapping_mul(i)) as u8;
        *known = 1 as u8;
        let mut output: u64 = (*ctx)
            .heap
            .wrapping_add(0x20000 as u64);
        if address.wrapping_add(i) >= output
            && address.wrapping_add(i).wrapping_sub(output) < 128 as u64
        {
            (*ctx)
                .output_written[address.wrapping_add(i).wrapping_sub(output) as usize] = 1
                as u8;
        }
        i = i.wrapping_add(1);
    }
}
pub(crate) unsafe fn prefix_allocate(ctx: *mut super::prefix_context, mut size: u64) -> u64 {
    static mut sizes: [u64; 6] = [
        96 as i32 as u64,
        16 as i32 as u64,
        128 as i32 as u64,
        20 as i32 as u64,
        48 as i32 as u64,
        56 as i32 as u64,
    ];
    let mut p: *mut prefix_context = ctx;
    if (*p).allocated >= 6 as u32
        || size != sizes[(*p).allocated as usize]
    {
        (*p).error = 7 as u32;
        return 0 as u64;
    }
    let fresh0 = (*p).allocated;
    (*p).allocated = (*p).allocated.wrapping_add(1);
    return (*p)
        .heap
        .wrapping_add((0x10000 as u64).wrapping_mul(fresh0 as u64));
}
pub(crate) unsafe fn prefix_copy(ctx: *mut super::prefix_context, 
    mut address: u64,
    mut source: *const u8,
    mut length: usize,
) {
    let mut i: usize = 0 as usize;
    while i < length {
        prefix_write_sized::<1>(ctx,
            address.wrapping_add(i as u64),
            *source.offset(i as isize) as u64);
        i = i.wrapping_add(1);
    }
}
pub(crate) unsafe fn prefix_zero(ctx: *mut super::prefix_context, mut address: u64, mut length: usize) {
    let mut i: usize = 0 as usize;
    while i < length {
        prefix_write_sized::<1>(ctx, address.wrapping_add(i as u64), 0 as u64);
        i = i.wrapping_add(1);
    }
}
pub(crate) unsafe fn prefix_clear(ctx: *mut super::prefix_context, 
    mut memory: *mut ::core::ffi::c_void,
    mut length: usize,
) {
    let mut p: *mut u8 = memory as *mut u8;
    loop {
        let fresh1 = length;
        length = length.wrapping_sub(1);
        if !(fresh1 != 0) {
            break;
        }
        let fresh2 = p;
        p = p.offset(1);
        ::core::ptr::write_volatile(fresh2, 0 as u8);
    };
}
pub(crate) unsafe fn prefix_cursor(ctx: *mut super::prefix_context, mut frame: u64) -> u64 {
    let mut value: u64 = (0xf0073106a3f98f45 as u64)
        .wrapping_add(frame)
        .wrapping_sub(0x1ea50 as u64);
    let mut quotient: u64 = ((value as u128)
        .wrapping_mul(0xcccccccccccccccd as u128) >> 64 as i32)
        as u64 >> 2 as i32;
    value = value.wrapping_sub(quotient.wrapping_mul(5 as u64));
    value = value.wrapping_sub(value.wrapping_mul(2 as u64) & 4 as u64);
    value = (value.wrapping_add(0x56de1b43e16b958a as u64)
        ^ 0x56de1b43e16b958a as u64) << 4 as i32;
    let mut token: u64 = (0x7e3f3acfd95f57f7 as u64 ^ value)
        .wrapping_add((2 as u64).wrapping_mul(value & 0x7f0 as u64))
        .wrapping_add(0xbdfef53a7faebdbe as u64);
    return token.wrapping_add(0xc3c1cff5a6f1ea4b as u64);
}
pub(crate) unsafe fn prefix_encode(ctx: *mut super::prefix_context, 
    mut address: u64,
    mut input: *const u8,
    mut length: usize,
    mut seed: u32,
    mut tables: *const u64,
    mut coefficient: i32,
    mut delta: u64,
) {
    let mut i: usize = 0 as usize;
    while i < length {
        let mut coordinate: u32 = address
            .wrapping_add(i as u64)
            .wrapping_add(delta) as u32;
        let mut x: u32 = ((coordinate ^ seed) & 0x7fffffff as u32)
            .wrapping_mul(0xa57ed9a7 as u32);
        let mut h: u32 = (x ^ x >> 16 as i32)
            .wrapping_mul(0xa57ed9a7 as u32);
        let mut index: u32 = h >> 24 as i32;
        let mut mask: u8 = (h ^ (coefficient as u32).wrapping_mul(index))
            as u8;
        let mut j: u32 = 0 as u32;
        while j < 3 as u32 {
            mask = (mask as i32
                ^ prefix_rom_byte(ctx, 
                    (*tables.offset(j as isize)).wrapping_add(index as u64),
                ) as i32) as u8;
            j = j.wrapping_add(1);
        }
        prefix_write_sized::<1>(ctx,
            address.wrapping_add(i as u64),
            (*input.offset(i as isize) as i32
                ^ mask as i32) as u64);
        i = i.wrapping_add(1);
    }
}
pub(crate) unsafe fn temari_spc_prefix_caller_25e888(ctx: *mut super::prefix_context, 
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
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v25: u64 = v8
        .wrapping_add(18446744073709540296 as u64 as u64);
    let mut v26: u64 = prefix_read_sized::<8>(ctx, v25);
    let mut v27: u64 = v8
        .wrapping_add(18446744073709551440 as u64 as u64);
    prefix_write_sized::<8>(ctx, v27, v26);
    let mut v29: u64 = v6
        .wrapping_add(8201948135413577044 as u64 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u64 = v8
        .wrapping_add(18446744073709551088 as u64 as u64);
    prefix_write_sized::<4>(ctx, v32, v31);
    let mut v34: u64 = v8
        .wrapping_add(18446744073709542400 as u64 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35
        .wrapping_add(6944854348521585917 as u64 as u64);
    let mut v37: u64 = v8
        .wrapping_add(18446744073709549144 as u64 as u64);
    prefix_write_sized::<8>(ctx, v37, v36);
    let mut v39: u64 = v8
        .wrapping_add(18446744073709539592 as u64 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u64 = v8
        .wrapping_add(18446744073709535064 as u64 as u64);
    prefix_write_sized::<8>(ctx, v41, v40);
    let mut v43: u64 = v4
        .wrapping_add(8032528847229667660 as u64 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 & 4294967295 as u64 as u64;
    let mut v46: u64 = v8
        .wrapping_add(18446744073709551000 as u64 as u64);
    prefix_write_sized::<8>(ctx, v46, v45);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709539320 as u64 as u64);
    let mut v49: u64 = prefix_read_sized::<8>(ctx, v48);
    let mut v50: u64 = v8
        .wrapping_add(18446744073709547912 as u64 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u64 = v4
        .wrapping_add(8032528847229667616 as u64 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v8
        .wrapping_add(18446744073709548712 as u64 as u64);
    prefix_write_sized::<8>(ctx, v54, v53);
    let mut v56: u64 = v4
        .wrapping_add(8032528847229667624 as u64 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u64 = v57 & 4294967295 as u64 as u64;
    let mut v59: u64 = v4
        .wrapping_add(8032528847229667664 as u64 as u64);
    let mut v60: u64 = v8
        .wrapping_add(18446744073709547616 as u64 as u64);
    prefix_write_sized::<8>(ctx, v60, v59);
    let mut v62: u64 = v8
        .wrapping_add(18446744073709550968 as u64 as u64);
    prefix_write_sized::<8>(ctx, v62, v4);
    let mut v64: u64 = v4
        .wrapping_add(8032528847229667680 as u64 as u64);
    let mut v65: u64 = prefix_read_sized::<4>(ctx, v64);
    let mut v66: u64 = v65 & 4294967295 as u64 as u64;
    let mut v67: u64 = v8
        .wrapping_add(18446744073709551544 as u64 as u64);
    prefix_write_sized::<8>(ctx, v67, v66);
    let mut v69: u64 = v8
        .wrapping_add(18446744073709550904 as u64 as u64);
    let mut v70: u64 = prefix_read_sized::<8>(ctx, v69);
    let mut v71: u64 = v70
        .wrapping_add(14105784161875913291 as u64 as u64);
    let mut v72: u64 = v71.wrapping_add(v8);
    let mut v73: u64 = v72
        .wrapping_add(18446744073709426096 as u64 as u64);
    let mut v74: u64 = v8
        .wrapping_add(18446744073709534184 as u64 as u64);
    prefix_write_sized::<8>(ctx, v74, v73);
    let mut v76: u64 = v8
        .wrapping_add(18446744073709551096 as u64 as u64);
    prefix_write_sized::<8>(ctx, v76, v73);
    let mut v78: u64 = v8
        .wrapping_add(18446744073709551528 as u64 as u64);
    prefix_write_sized::<8>(ctx, v78, v70);
    let mut v80: u64 = v70
        .wrapping_add(41440 as u64 as u64);
    prefix_write_sized::<8>(ctx, v69, v80);
    let mut v82: u64 = v14 << 32 as u64;
    let mut v83: u64 = v82
        .wrapping_add(18446730883864985600 as u64 as u64);
    let mut v84: u64 = (v83 as i64 >> 32 as u64)
        as u64;
    let mut v85: u64 = v8
        .wrapping_add(18446744073709551064 as u64 as u64);
    prefix_write_sized::<8>(ctx, v85, v6);
    let mut v87: u64 = p1
        .wrapping_add(6880032 as u64 as u64);
    let mut v88: u64 = (v83 as i64 >> 29 as u64)
        as u64;
    let mut v89: u64 = v88.wrapping_add(v87);
    let mut v90: u64 = prefix_read_sized::<8>(ctx, v89);
    let mut v91: u64 = v90
        .wrapping_add(18446744073287051153 as u64 as u64);
    let mut v92: u64 = v72
        .wrapping_add(18446744073709461168 as u64 as u64);
    let mut v93: u8 = ((v72 > 90447 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v94: u64 = (90447 as u64 as u64)
        .wrapping_sub(v72);
    let mut v95: u64 = v94 & v72;
    let mut v96: u8 = ((v92 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v97: u8 = v92 as u8;
    let mut v98: u8 = (v97 as u64 >> 4 as u64) as u8;
    let mut v99: u8 = (v98 as u64 ^ v97 as u64) as u8;
    let mut v100: u8 = (v99 as u64 >> 2 as u64)
        as u8;
    let mut v101: u8 = (v100 as u64 ^ v99 as u64) as u8;
    let mut v102: u8 = (v101 as u64 >> 1 as u64)
        as u8;
    let mut v103: u8 = (v102 as u64 ^ v101 as u64) as u8;
    let mut v104: u64 = v8
        .wrapping_add(18446744073709551304 as u64 as u64);
    prefix_write_sized::<8>(ctx, v104, v92);
    let mut v106: u64 = v72
        .wrapping_add(18446744073709467328 as u64 as u64);
    let mut v107: u64 = v8
        .wrapping_add(18446744073709551008 as u64 as u64);
    prefix_write_sized::<8>(ctx, v107, v106);
    let mut v109: u64 = v8
        .wrapping_add(18446744073709530920 as u64 as u64);
    prefix_write_sized::<8>(ctx, v109, v106);
    let mut v111: u64 = v8
        .wrapping_add(18446744073709540472 as u64 as u64);
    let mut v112: u64 = prefix_read_sized::<8>(ctx, v111);
    let mut v113: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    prefix_write_sized::<8>(ctx, v113, v14);
    let mut v115: u64 = v10
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v116: u64 = p1
        .wrapping_add(2484706 as u64 as u64);
    prefix_write_sized::<8>(ctx, v115, v116);
    let mut v118: u64 = v112.wrapping_sub(p1);
    *p0 = v106;
    *v0 = v112;
    *v1 = v84;
    *v2 = 35072 as u64 as u64;
    *v3 = v73;
    *v5 = v91;
    *v7 = v8;
    *v9 = v115;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v58;
    *v20 = v66;
    *v21 = v92;
    *v22 = v87;
    let mut v135: u8 = ((v103 as u64) << 2 as u64)
        as u8;
    let mut v136: u8 = (v135 as u64
        & 4 as u64 as u64) as u8;
    let mut v137: u8 = v93;
    let mut v138: u8 = (v136 as u64 | v137 as u64) as u8;
    let mut v139: u8 = (v138 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v140: u64 = v139 as u64;
    let mut v141: u64 = (if v96 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v142: u64 = v92 >> 56 as u64;
    let mut v143: u64 = v142 & 128 as u64 as u64;
    let mut v144: u64 = v95 >> 52 as u64;
    let mut v145: u64 = v144 & 2048 as u64 as u64;
    let mut v146: u64 = v143 | v141;
    let mut v147: u64 = v146 | v145;
    let mut v148: u64 = v147 | v140;
    *v23 = v148;
    *v24 = 2245 as u64 as u64;
    return v118;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25e9e2(ctx: *mut super::prefix_context, 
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
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30 << 32 as u64;
    let mut v32: u64 = v31
        .wrapping_add(18446730939699560448 as u64 as u64);
    let mut v33: u64 = (v32 as i64 >> 32 as u64)
        as u64;
    let mut v34: u64 = (v32 as i64 >> 29 as u64)
        as u64;
    let mut v35: u64 = v34.wrapping_add(v26);
    let mut v36: u64 = prefix_read_sized::<8>(ctx, v35);
    let mut v37: u64 = v36
        .wrapping_add(18446744071951240518 as u64 as u64);
    let mut v38: u8 = ((v36 > 1758311097 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u64 = (1758311097 as u64 as u64)
        .wrapping_sub(v36);
    let mut v40: u64 = v39 & v36;
    let mut v41: u8 = ((v37 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u8 = v37 as u8;
    let mut v43: u8 = (v42 as u64 >> 4 as u64) as u8;
    let mut v44: u8 = (v43 as u64 ^ v42 as u64) as u8;
    let mut v45: u8 = (v44 as u64 >> 2 as u64) as u8;
    let mut v46: u8 = (v45 as u64 ^ v44 as u64) as u8;
    let mut v47: u8 = (v46 as u64 >> 1 as u64) as u8;
    let mut v48: u8 = (v47 as u64 ^ v46 as u64) as u8;
    let mut v49: u64 = v10
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v50: u64 = p1
        .wrapping_add(2484741 as u64 as u64);
    prefix_write_sized::<8>(ctx, v49, v50);
    let mut v52: u64 = v1.wrapping_sub(p1);
    *p0 = v33;
    *v0 = v1;
    *v2 = v3;
    *v4 = 6152 as u64 as u64;
    *v5 = v24;
    *v6 = v37;
    *v7 = v8;
    *v9 = v49;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v69: u8 = ((v48 as u64) << 2 as u64)
        as u8;
    let mut v70: u8 = (v69 as u64 & 4 as u64 as u64)
        as u8;
    let mut v71: u8 = v38;
    let mut v72: u8 = (v70 as u64 | v71 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v41 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v37 >> 56 as u64;
    let mut v77: u64 = v76 & 128 as u64 as u64;
    let mut v78: u64 = v40 >> 52 as u64;
    let mut v79: u64 = v78 & 2048 as u64 as u64;
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v27 = v82;
    *v28 = 2245 as u64 as u64;
    return v52;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25ea05(ctx: *mut super::prefix_context, 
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
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v8
        .wrapping_add(18446744073709548528 as u64 as u64);
    prefix_write_sized::<8>(ctx, v27, 0 as u64);
    let mut v29: u64 = v8
        .wrapping_add(18446744073709548600 as u64 as u64);
    prefix_write_sized::<8>(ctx, v29, 0 as u64);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709549568 as u64 as u64);
    prefix_write_sized::<8>(ctx, v31, 0 as u64);
    let mut v33: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    prefix_write_sized::<8>(ctx, v33, v20);
    let mut v35: u64 = v22.wrapping_add(v20);
    let mut v36: u64 = v35
        .wrapping_add(3436593427 as u64 as u64);
    let mut v37: u64 = v36 & 4294967295 as u64 as u64;
    let mut v38: u64 = v8
        .wrapping_add(18446744073709551520 as u64 as u64);
    prefix_write_sized::<8>(ctx, v38, v37);
    let mut v40: u64 = v8
        .wrapping_add(18446744073709545984 as u64 as u64);
    prefix_write_sized::<4>(ctx, v40, v37);
    let mut v42: u64 = v35
        .wrapping_add(2597749657 as u64 as u64);
    let mut v43: u64 = v42 & 4294967295 as u64 as u64;
    let mut v44: u64 = v8
        .wrapping_add(18446744073709549776 as u64 as u64);
    prefix_write_sized::<4>(ctx, v44, 2619 as u64);
    let mut v46: u64 = v8
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v46, v43);
    let mut v48: u64 = v8
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v49: u64 = v48 ^ 1848994689 as u64 as u64;
    let mut v50: u64 = v49
        .wrapping_mul(2401311879 as u64 as u64);
    let mut v51: u64 = v50 & 4294967295 as u64 as u64;
    let mut v52: u64 = v8
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v53: u64 = prefix_read_sized::<8>(ctx, v52);
    let mut v54: u64 = v53.wrapping_add(v50);
    let mut v55: u32 = v54 as u32;
    let mut v56: u32 = (v55 as u64)
        .wrapping_add(4294963296 as u64 as u64) as u32;
    let mut v57: u8 = ((v55 > 3999 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v58: u64 = (3999 as u64 as u64)
        .wrapping_sub(v54);
    let mut v59: u64 = v58 & v54;
    let mut v60: u8 = ((v56 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v61: u8 = v56 as u8;
    let mut v62: u8 = (v61 as u64 >> 4 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 2 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u8 = (v65 as u64 >> 1 as u64) as u8;
    let mut v67: u8 = (v66 as u64 ^ v65 as u64) as u8;
    let mut v68: u64 = v56 as u64;
    prefix_write_sized::<4>(ctx, v48, v68);
    let mut v70: u64 = v8
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v70, v44);
    let mut v72: u64 = v8
        .wrapping_add(18446744073709549872 as u64 as u64);
    let mut v73: u64 = prefix_read_sized::<8>(ctx, v72);
    let mut v74: u64 = v10
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v75: u64 = p1
        .wrapping_add(2484924 as u64 as u64);
    prefix_write_sized::<8>(ctx, v74, v75);
    let mut v77: u64 = v73.wrapping_sub(p1);
    *p0 = v51;
    *v0 = v73;
    *v1 = v53;
    *v2 = v3;
    *v4 = v5;
    *v6 = v48;
    *v7 = v8;
    *v9 = v74;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = 2619 as u64 as u64;
    *v21 = v48;
    *v23 = v44;
    *v24 = v68;
    let mut v94: u8 = ((v67 as u64) << 2 as u64)
        as u8;
    let mut v95: u8 = (v94 as u64 & 4 as u64 as u64)
        as u8;
    let mut v96: u8 = v57;
    let mut v97: u8 = (v95 as u64 | v96 as u64) as u8;
    let mut v98: u8 = (v97 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v99: u64 = v98 as u64;
    let mut v100: u64 = (if v60 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v101: u32 = (v56 as u64 >> 24 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64
        & 128 as u64 as u64) as u32;
    let mut v103: u64 = v102 as u64;
    let mut v104: u64 = v59 >> 20 as u64;
    let mut v105: u64 = v104 & 2048 as u64 as u64;
    let mut v106: u64 = v105 | v100;
    let mut v107: u64 = v106 | v103;
    let mut v108: u64 = v107 | v99;
    *v25 = v108;
    *v26 = 2245 as u64 as u64;
    return v77;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eabc(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v31
        .wrapping_add(6944854348521585917 as u64 as u64);
    let mut v33: u8 = ((v31
        > 11501889725187965698 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v34: u64 = v31
        ^ 18446744073709551615 as u64 as u64;
    let mut v35: u64 = v32 & v34;
    let mut v36: u8 = ((v32 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u8 = v32 as u8;
    let mut v38: u8 = (v37 as u64 >> 4 as u64) as u8;
    let mut v39: u8 = (v38 as u64 ^ v37 as u64) as u8;
    let mut v40: u8 = (v39 as u64 >> 2 as u64) as u8;
    let mut v41: u8 = (v40 as u64 ^ v39 as u64) as u8;
    let mut v42: u8 = (v41 as u64 >> 1 as u64) as u8;
    let mut v43: u8 = (v42 as u64 ^ v41 as u64) as u8;
    let mut v44: u64 = v9
        .wrapping_add(18446744073709549256 as u64 as u64);
    prefix_write_sized::<8>(ctx, v44, v32);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709549776 as u64 as u64);
    let mut v47: u64 = v21 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v46, v47);
    let mut v49: u64 = v9
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v49, 16 as u64);
    let mut v51: u64 = v9
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v52: u64 = v27 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v51, v52);
    let mut v54: u64 = v9
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v54, v25);
    let mut v56: u64 = v11
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v57: u64 = p1
        .wrapping_add(2484988 as u64 as u64);
    prefix_write_sized::<8>(ctx, v56, v57);
    let mut v59: u64 = v1.wrapping_sub(p1);
    *p0 = v32;
    *v0 = v1;
    *v2 = 6944854348521585917 as u64 as u64;
    *v3 = v4;
    *v5 = v6;
    *v7 = v23;
    *v8 = v9;
    *v10 = v56;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v76: u8 = ((v43 as u64) << 2 as u64)
        as u8;
    let mut v77: u8 = (v76 as u64 & 4 as u64 as u64)
        as u8;
    let mut v78: u8 = v33;
    let mut v79: u8 = (v77 as u64 | v78 as u64) as u8;
    let mut v80: u8 = (v79 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v36 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v32 >> 56 as u64;
    let mut v84: u64 = v83 & 128 as u64 as u64;
    let mut v85: u64 = v35 >> 52 as u64;
    let mut v86: u64 = v85 & 2048 as u64 as u64;
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v28 = v89;
    *v29 = 2245 as u64 as u64;
    return v59;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eafc(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: u64 = v9
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709548528 as u64 as u64);
    prefix_write_sized::<8>(ctx, v34, v33);
    let mut v36: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v37: u64 = prefix_read_sized::<8>(ctx, v36);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v37
        .wrapping_add(2597749689 as u64 as u64);
    let mut v41: u64 = v40.wrapping_add(v39);
    let mut v42: u64 = v41 & 4294967295 as u64 as u64;
    let mut v43: u64 = v9
        .wrapping_add(18446744073709549776 as u64 as u64);
    let mut v44: u64 = v21 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v43, v44);
    let mut v46: u64 = v9
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v46, v42);
    let mut v48: u64 = v9
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v48, v25);
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v51: u64 = v27 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v50, v51);
    let mut v53: u64 = v11
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v54: u64 = p1
        .wrapping_add(2485050 as u64 as u64);
    prefix_write_sized::<8>(ctx, v53, v54);
    let mut v56: u64 = v1.wrapping_sub(p1);
    *p0 = v42;
    *v0 = v1;
    *v2 = v39;
    *v3 = v4;
    *v5 = v6;
    *v7 = v23;
    *v8 = v9;
    *v10 = v53;
    *v12 = v13;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v73: u64 = v29 & 2245 as u64 as u64;
    let mut v74: u64 = v31 & 2245 as u64 as u64;
    *v28 = v73;
    *v30 = v74;
    return v56;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eb3a(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709551536 as u64 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709543872 as u64 as u64);
    prefix_write_sized::<8>(ctx, v37, v34);
    let mut v39: u64 = v10
        .wrapping_add(18446744073709549776 as u64 as u64);
    let mut v40: u64 = v22 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v39, v40);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v42, 20 as u64);
    let mut v44: u64 = v10
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v44, v26);
    let mut v46: u64 = v10
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v47: u64 = v28 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v46, v47);
    let mut v49: u64 = v12
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v50: u64 = p1
        .wrapping_add(2485105 as u64 as u64);
    prefix_write_sized::<8>(ctx, v49, v50);
    let mut v52: u64 = v1.wrapping_sub(p1);
    *p0 = v34;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v24;
    *v9 = v10;
    *v11 = v49;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v69: u64 = v30 & 2245 as u64 as u64;
    let mut v70: u64 = v32 & 2245 as u64 as u64;
    *v29 = v69;
    *v31 = v70;
    return v52;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eb71(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709548600 as u64 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709549776 as u64 as u64);
    let mut v38: u64 = v22 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v37, v38);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v40, 48 as u64);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v43: u64 = v28 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v42, v43);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v45, v26);
    let mut v47: u64 = v12
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v48: u64 = p1
        .wrapping_add(2485156 as u64 as u64);
    prefix_write_sized::<8>(ctx, v47, v48);
    let mut v50: u64 = v1.wrapping_sub(p1);
    *p0 = v34;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v24;
    *v9 = v10;
    *v11 = v47;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v67: u64 = v30 & 2245 as u64 as u64;
    let mut v68: u64 = v32 & 2245 as u64 as u64;
    *v29 = v67;
    *v31 = v68;
    return v50;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eba4(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = *v29;
    let mut v31: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v32: u64 = *v31;
    let mut v33: u64 = v10
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v34: u64 = prefix_read_sized::<8>(ctx, v33);
    let mut v35: u64 = v10
        .wrapping_add(18446744073709549568 as u64 as u64);
    prefix_write_sized::<8>(ctx, v35, v34);
    let mut v37: u64 = v10
        .wrapping_add(18446744073709549776 as u64 as u64);
    let mut v38: u64 = v22 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v37, v38);
    let mut v40: u64 = v10
        .wrapping_add(18446744073709549784 as u64 as u64);
    prefix_write_sized::<8>(ctx, v40, 56 as u64);
    let mut v42: u64 = v10
        .wrapping_add(18446744073709551112 as u64 as u64);
    let mut v43: u64 = v28 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v42, v43);
    let mut v45: u64 = v10
        .wrapping_add(18446744073709551120 as u64 as u64);
    prefix_write_sized::<8>(ctx, v45, v26);
    let mut v47: u64 = v12
        .wrapping_add(18446744073709551608 as u64 as u64);
    let mut v48: u64 = p1
        .wrapping_add(2485207 as u64 as u64);
    prefix_write_sized::<8>(ctx, v47, v48);
    let mut v50: u64 = v1.wrapping_sub(p1);
    *p0 = v34;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = v7;
    *v8 = v24;
    *v9 = v10;
    *v11 = v47;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v67: u64 = v30 & 2245 as u64 as u64;
    let mut v68: u64 = v32 & 2245 as u64 as u64;
    *v29 = v67;
    *v31 = v68;
    return v50;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25ebd7(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v28: u64 = prefix_read_sized::<8>(ctx, v27);
    let mut v29: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v30: u64 = v9
        .wrapping_add(18446744073709549256 as u64 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v9
        .wrapping_add(18446744073709548528 as u64 as u64);
    let mut v33: u64 = prefix_read_sized::<8>(ctx, v32);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551128 as u64 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u8 = ((v33 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u8 = ((v31
        == 6944854348521585917 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u8 = ((v37 as u64 | v36 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v40: u64 = prefix_read_sized::<8>(ctx, v39);
    let mut v41: u8 = ((v40 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v42: u64 = v5
        & 18446744073709551360 as u64 as u64;
    let mut v43: u64 = v41 as u64;
    let mut v44: u64 = v42 | v43;
    let mut v45: u64 = v9
        .wrapping_add(18446744073709548600 as u64 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u8 = ((v46 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = ((v38 as u64 | v47 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v49: u8 = ((v41 as u64 | v48 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v50: u64 = v9
        .wrapping_add(18446744073709549568 as u64 as u64);
    let mut v51: u64 = prefix_read_sized::<8>(ctx, v50);
    let mut v52: u64 = v9
        .wrapping_add(18446744073709531936 as u64 as u64);
    prefix_write_sized::<8>(ctx, v52, v35);
    let mut v54: u8 = ((v35 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v55: u8 = ((v51 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = ((v54 as u64 | v55 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u8 = ((v56 as u64 | v49 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v58: u64 = v57 as u64;
    let mut v59: u8 = ((v57 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v60: u32 = -(v59 as i32) as u32;
    let mut v61: u32 = (if v57 as i32 != 0 {
        131 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v62: u64 = v61 as u64;
    let mut v63: u32 = v28 as u32;
    let mut v64: u64 = v28.wrapping_add(v58);
    let mut v65: u32 = (v60 as u64).wrapping_add(v63 as u64) as u32;
    let mut v66: u32 = (v65 as u64).wrapping_add(v61 as u64) as u32;
    let mut v67: u64 = v66 as u64;
    let mut v68: u64 = v64 << 32 as u64;
    let mut v69: u64 = (v68 as i64 >> 30 as u64)
        as u64;
    let mut v70: u64 = v69.wrapping_add(v29);
    let mut v71: u64 = prefix_read_sized::<4>(ctx, v70);
    let mut v72: u64 = v71 << 32 as u64;
    let mut v73: u64 = (v72 as i64 >> 32 as u64)
        as u64;
    let mut v74: u64 = p1
        .wrapping_add(2484360 as u64 as u64);
    let mut v75: u64 = v73.wrapping_add(v74);
    let mut v76: u8 = ((v75 < v74) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v77: u64 = (18446744073707067255 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v78: u64 = v77 ^ v73;
    let mut v79: u64 = v75 ^ v74;
    let mut v80: u64 = v79 & v78;
    let mut v81: u8 = ((v75 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v82: u8 = v75 as u8;
    let mut v83: u8 = (v82 as u64 >> 4 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ v82 as u64) as u8;
    let mut v85: u8 = (v84 as u64 >> 2 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ v84 as u64) as u8;
    let mut v87: u8 = (v86 as u64 >> 1 as u64) as u8;
    let mut v88: u8 = (v87 as u64 ^ v86 as u64) as u8;
    let mut v89: u64 = v73
        & 18446744073709551360 as u64 as u64;
    let mut v90: u64 = v89 | 1 as u64 as u64;
    *p0 = v90;
    *v0 = v1;
    *v2 = v75;
    *v3 = v62;
    *v4 = v44;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v67;
    *v15 = v16;
    *v17 = v29;
    *v18 = 244853271 as u64 as u64;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v107: u8 = ((v88 as u64) << 2 as u64)
        as u8;
    let mut v108: u8 = (v107 as u64
        & 4 as u64 as u64) as u8;
    let mut v109: u8 = v76;
    let mut v110: u8 = (v108 as u64 | v109 as u64) as u8;
    let mut v111: u8 = (v110 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v112: u64 = v111 as u64;
    let mut v113: u64 = (if v81 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v114: u64 = v75 >> 56 as u64;
    let mut v115: u64 = v114 & 128 as u64 as u64;
    let mut v116: u64 = v80 >> 52 as u64;
    let mut v117: u64 = v116 & 2048 as u64 as u64;
    let mut v118: u64 = v115 | v113;
    let mut v119: u64 = v118 | v117;
    let mut v120: u64 = v119 | v112;
    *v25 = v120;
    *v26 = 2245 as u64 as u64;
    let mut v123: u64 = v75.wrapping_sub(p1);
    return v123;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25ec7a(ctx: *mut super::prefix_context, 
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
    let mut v14: u64 = *v13;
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
    let mut v19: u64 = *v18;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = v7
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v25: u64 = prefix_read_sized::<8>(ctx, v24);
    let mut v26: u64 = v25
        .wrapping_add(8201948135413576984 as u64 as u64);
    prefix_write_sized::<8>(ctx, v24, v26);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709551552 as u64 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v31: u64 = prefix_read_sized::<8>(ctx, v30);
    let mut v32: u64 = v12
        .wrapping_add(4294963304 as u64 as u64);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = v7
        .wrapping_add(18446744073709549144 as u64 as u64);
    let mut v35: u64 = prefix_read_sized::<8>(ctx, v34);
    let mut v36: u64 = v35
        .wrapping_add(11501889725187965699 as u64 as u64);
    let mut v37: u64 = prefix_read_sized::<1>(ctx, v36);
    let mut v38: u64 = v7
        .wrapping_add(18446744073709551008 as u64 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v37 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v39, v40);
    let mut v42: u64 = v35
        .wrapping_add(11501889725187965700 as u64 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v39.wrapping_add(1 as u64 as u64);
    let mut v45: u64 = v43 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v44, v45);
    let mut v47: u64 = v35
        .wrapping_add(11501889725187965701 as u64 as u64);
    let mut v48: u64 = prefix_read_sized::<1>(ctx, v47);
    let mut v49: u64 = v39.wrapping_add(2 as u64 as u64);
    let mut v50: u64 = v48 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v49, v50);
    let mut v52: u64 = v35
        .wrapping_add(11501889725187965702 as u64 as u64);
    let mut v53: u64 = prefix_read_sized::<1>(ctx, v52);
    let mut v54: u64 = v39.wrapping_add(3 as u64 as u64);
    let mut v55: u64 = v53 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v54, v55);
    let mut v57: u64 = v35
        .wrapping_add(11501889725187965703 as u64 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v39.wrapping_add(4 as u64 as u64);
    let mut v60: u64 = v58 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v59, v60);
    let mut v62: u64 = v35
        .wrapping_add(11501889725187965704 as u64 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v39.wrapping_add(5 as u64 as u64);
    let mut v65: u64 = v63 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v64, v65);
    let mut v67: u64 = v35
        .wrapping_add(11501889725187965705 as u64 as u64);
    let mut v68: u64 = prefix_read_sized::<1>(ctx, v67);
    let mut v69: u64 = v39.wrapping_add(6 as u64 as u64);
    let mut v70: u64 = v68 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v69, v70);
    let mut v72: u64 = v35
        .wrapping_add(11501889725187965706 as u64 as u64);
    let mut v73: u64 = prefix_read_sized::<1>(ctx, v72);
    let mut v74: u64 = v39.wrapping_add(7 as u64 as u64);
    let mut v75: u64 = v73 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v74, v75);
    let mut v77: u64 = v35
        .wrapping_add(11501889725187965707 as u64 as u64);
    let mut v78: u64 = prefix_read_sized::<1>(ctx, v77);
    let mut v79: u64 = v39.wrapping_add(8 as u64 as u64);
    let mut v80: u64 = v78 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v79, v80);
    let mut v82: u64 = v35
        .wrapping_add(11501889725187965708 as u64 as u64);
    let mut v83: u64 = prefix_read_sized::<1>(ctx, v82);
    let mut v84: u64 = v39.wrapping_add(9 as u64 as u64);
    let mut v85: u64 = v83 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v84, v85);
    let mut v87: u64 = v35
        .wrapping_add(11501889725187965709 as u64 as u64);
    let mut v88: u64 = prefix_read_sized::<1>(ctx, v87);
    let mut v89: u64 = v39.wrapping_add(10 as u64 as u64);
    let mut v90: u64 = v88 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v89, v90);
    let mut v92: u64 = v35
        .wrapping_add(11501889725187965710 as u64 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u64 = v39.wrapping_add(11 as u64 as u64);
    let mut v95: u64 = v93 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v94, v95);
    let mut v97: u64 = v35
        .wrapping_add(11501889725187965711 as u64 as u64);
    let mut v98: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v99: u64 = v39.wrapping_add(12 as u64 as u64);
    let mut v100: u64 = v98 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v99, v100);
    let mut v102: u64 = v35
        .wrapping_add(11501889725187965712 as u64 as u64);
    let mut v103: u64 = prefix_read_sized::<1>(ctx, v102);
    let mut v104: u64 = v39
        .wrapping_add(13 as u64 as u64);
    let mut v105: u64 = v103 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v104, v105);
    let mut v107: u64 = v35
        .wrapping_add(11501889725187965713 as u64 as u64);
    let mut v108: u64 = prefix_read_sized::<1>(ctx, v107);
    let mut v109: u64 = v39
        .wrapping_add(14 as u64 as u64);
    let mut v110: u64 = v108 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v109, v110);
    let mut v112: u64 = v35
        .wrapping_add(11501889725187965714 as u64 as u64);
    let mut v113: u64 = prefix_read_sized::<1>(ctx, v112);
    let mut v114: u64 = v39
        .wrapping_add(15 as u64 as u64);
    let mut v115: u64 = v113 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v114, v115);
    let mut v117: u64 = v39
        .wrapping_add(16 as u64 as u64);
    let mut v118: u64 = v7
        .wrapping_add(18446744073709551520 as u64 as u64);
    let mut v119: u64 = prefix_read_sized::<8>(ctx, v118);
    let mut v120: u64 = v7
        .wrapping_add(18446744073709537944 as u64 as u64);
    let mut v121: u64 = v119 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v120, v121);
    let mut v123: u64 = v119 << 1 as u64;
    let mut v124: u64 = v123
        .wrapping_add(2617279820 as u64 as u64);
    let mut v125: u64 = v124 & 2780576976 as u64 as u64;
    let mut v126: u64 = v29
        .wrapping_add(3988038177 as u64 as u64);
    let mut v127: u64 = v126.wrapping_add(v31);
    let mut v128: u64 = v127.wrapping_sub(v125);
    let mut v129: u64 = v128 & 4294967295 as u64 as u64;
    let mut v130: u64 = v7
        .wrapping_add(18446744073709543228 as u64 as u64);
    prefix_write_sized::<4>(ctx, v130, v129);
    let mut v132: u64 = p1
        .wrapping_add(2336 as u64 as u64);
    let mut v133: u64 = prefix_read_sized::<8>(ctx, v132);
    let mut v134: u64 = p1
        .wrapping_add(2344 as u64 as u64);
    let mut v135: u64 = prefix_read_sized::<8>(ctx, v134);
    prefix_write_sized::<8>(ctx, v117, v133);
    let mut v137: u64 = v39
        .wrapping_add(24 as u64 as u64);
    prefix_write_sized::<8>(ctx, v137, v135);
    let mut v139: u64 = v39
        .wrapping_add(32 as u64 as u64);
    prefix_write_sized::<8>(ctx, v139, 9111210192106784101 as u64);
    let mut v141: u64 = v7
        .wrapping_add(18446744073709543320 as u64 as u64);
    let mut v142: u64 = prefix_read_sized::<4>(ctx, v141);
    let mut v143: u64 = v142 & 4294967295 as u64 as u64;
    let mut v144: u64 = v39
        .wrapping_add(40 as u64 as u64);
    let mut v145: u64 = v7
        .wrapping_add(18446744073709551104 as u64 as u64);
    prefix_write_sized::<8>(ctx, v145, v144);
    let mut v147: u64 = v7
        .wrapping_add(18446744073709534096 as u64 as u64);
    let mut v148: u64 = prefix_read_sized::<8>(ctx, v147);
    let mut v149: u64 = v7
        .wrapping_add(18446744073709551264 as u64 as u64);
    prefix_write_sized::<8>(ctx, v149, v148);
    let mut v151: u64 = v7
        .wrapping_add(18446744073709538152 as u64 as u64);
    let mut v152: u64 = prefix_read_sized::<4>(ctx, v151);
    let mut v153: u64 = v152 & 4294967295 as u64 as u64;
    let mut v154: u64 = v7
        .wrapping_add(18446744073709551184 as u64 as u64);
    prefix_write_sized::<8>(ctx, v154, v153);
    let mut v156: u64 = v7
        .wrapping_add(18446744073709533960 as u64 as u64);
    let mut v157: u64 = prefix_read_sized::<8>(ctx, v156);
    let mut v158: u64 = v7
        .wrapping_add(18446744073709550960 as u64 as u64);
    prefix_write_sized::<8>(ctx, v158, v157);
    let mut v160: u64 = v7
        .wrapping_add(18446744073709538316 as u64 as u64);
    let mut v161: u64 = prefix_read_sized::<4>(ctx, v160);
    let mut v162: u64 = v161 & 4294967295 as u64 as u64;
    let mut v163: u64 = v7
        .wrapping_add(18446744073709550576 as u64 as u64);
    prefix_write_sized::<8>(ctx, v163, v162);
    let mut v165: u64 = v7
        .wrapping_add(18446744073709531768 as u64 as u64);
    let mut v166: u64 = prefix_read_sized::<8>(ctx, v165);
    let mut v167: u64 = v7
        .wrapping_add(18446744073709551016 as u64 as u64);
    prefix_write_sized::<8>(ctx, v167, v166);
    let mut v169: u64 = v12 << 32 as u64;
    let mut v170: u64 = (v169 as i64 >> 30 as u64)
        as u64;
    let mut v171: u64 = v16.wrapping_add(v170);
    let mut v172: u64 = prefix_read_sized::<4>(ctx, v171);
    let mut v173: u64 = v172 << 32 as u64;
    let mut v174: u64 = (v173 as i64 >> 32 as u64)
        as u64;
    let mut v175: u64 = p1
        .wrapping_add(2485370 as u64 as u64);
    let mut v176: u64 = v175.wrapping_add(v174);
    let mut v177: u64 = v7
        .wrapping_add(18446744073709426096 as u64 as u64);
    let mut v178: u64 = v7
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v179: u64 = prefix_read_sized::<8>(ctx, v178);
    let mut v180: u64 = v179.wrapping_add(v177);
    let mut v181: u64 = v180
        .wrapping_add(14105784161875954563 as u64 as u64);
    let mut v182: u8 = ((v180
        > 4340959911833597052 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v183: u64 = (4340959911833597052 as u64
        as u64)
        .wrapping_sub(v180);
    let mut v184: u64 = v183 & v180;
    let mut v185: u8 = ((v181 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v186: u8 = v181 as u8;
    let mut v187: u8 = (v186 as u64 >> 4 as u64)
        as u8;
    let mut v188: u8 = (v187 as u64 ^ v186 as u64) as u8;
    let mut v189: u8 = (v188 as u64 >> 2 as u64)
        as u8;
    let mut v190: u8 = (v189 as u64 ^ v188 as u64) as u8;
    let mut v191: u8 = (v190 as u64 >> 1 as u64)
        as u8;
    let mut v192: u8 = (v191 as u64 ^ v190 as u64) as u8;
    let mut v193: u64 = v7
        .wrapping_add(18446744073709551080 as u64 as u64);
    prefix_write_sized::<8>(ctx, v193, v181);
    let mut v195: u64 = v7
        .wrapping_add(18446744073709535696 as u64 as u64);
    let mut v196: u64 = prefix_read_sized::<8>(ctx, v195);
    prefix_write_sized::<8>(ctx, v28, v196);
    let mut v198: u64 = v7
        .wrapping_add(18446744073709533800 as u64 as u64);
    let mut v199: u64 = prefix_read_sized::<8>(ctx, v198);
    let mut v200: u64 = v7
        .wrapping_add(18446744073709551024 as u64 as u64);
    prefix_write_sized::<8>(ctx, v200, v199);
    let mut v202: u64 = v7
        .wrapping_add(18446744073709531952 as u64 as u64);
    let mut v203: u64 = prefix_read_sized::<8>(ctx, v202);
    let mut v204: u64 = v7
        .wrapping_add(18446744073709551056 as u64 as u64);
    prefix_write_sized::<8>(ctx, v204, v203);
    let mut v206: u64 = v7
        .wrapping_add(18446744073709533248 as u64 as u64);
    let mut v207: u64 = prefix_read_sized::<8>(ctx, v206);
    let mut v208: u64 = v7
        .wrapping_add(18446744073709551208 as u64 as u64);
    prefix_write_sized::<8>(ctx, v208, v207);
    let mut v210: u64 = p1
        .wrapping_add(2486016 as u64 as u64);
    let mut v211: u64 = v7
        .wrapping_add(18446744073709551432 as u64 as u64);
    let mut v212: u64 = prefix_read_sized::<8>(ctx, v211);
    let mut v213: u64 = v7
        .wrapping_add(18446744073709550920 as u64 as u64);
    prefix_write_sized::<8>(ctx, v213, v117);
    let mut v215: u64 = v176.wrapping_sub(p1);
    *p0 = v207;
    *v0 = v1;
    *v2 = v143;
    *v3 = v176;
    *v4 = v177;
    *v5 = v180;
    *v6 = v7;
    *v8 = v9;
    *v10 = v33;
    *v11 = v210;
    *v13 = v14;
    *v15 = v16;
    *v17 = v39;
    *v18 = v19;
    *v20 = v212;
    *v21 = v117;
    let mut v232: *mut u64 = (p0 as *mut u8)
        .offset((144 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v233: u8 = ((v192 as u64) << 2 as u64)
        as u8;
    let mut v234: u8 = (v233 as u64
        & 4 as u64 as u64) as u8;
    let mut v235: u8 = v182;
    let mut v236: u8 = (v234 as u64 | v235 as u64) as u8;
    let mut v237: u8 = (v236 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v238: u64 = v237 as u64;
    let mut v239: u64 = (if v185 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v240: u64 = v181 >> 56 as u64;
    let mut v241: u64 = v240 & 128 as u64 as u64;
    let mut v242: u64 = v184 >> 52 as u64;
    let mut v243: u64 = v242 & 2048 as u64 as u64;
    let mut v244: u64 = v241 | v239;
    let mut v245: u64 = v244 | v243;
    let mut v246: u64 = v245 | v238;
    memset(
        v232 as *mut ::core::ffi::c_void,
        0 as u64 as i32,
        16 as u64 as usize,
    );
    *v22 = v246;
    *v23 = 2245 as u64 as u64;
    return v215;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25ef00(ctx: *mut super::prefix_context, 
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
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: u64 = v2 & 4294967295 as u64 as u64;
    let mut v27: u64 = v18.wrapping_add(32 as u64 as u64);
    let mut v28: u64 = prefix_read_sized::<4>(ctx, v27);
    let mut v29: u64 = v28 & 4294967295 as u64 as u64;
    let mut v30: u64 = v2 << 3 as u64;
    let mut v31: u64 = v30 & 4294967288 as u64 as u64;
    let mut v32: u64 = v31 ^ 3967811295 as u64 as u64;
    let mut v33: u64 = v7
        .wrapping_add(18446744073709550944 as u64 as u64);
    prefix_write_sized::<8>(ctx, v33, v26);
    let mut v35: u64 = v2 << 4 as u64;
    let mut v36: u64 = v35 & 3640655280 as u64 as u64;
    let mut v37: u64 = v28.wrapping_add(v36);
    let mut v38: u64 = v37 & 4294967295 as u64 as u64;
    let mut v39: u64 = v37.wrapping_add(v32);
    let mut v40: u32 = v39 as u32;
    let mut v41: u32 = (v40 as u64)
        .wrapping_add(3580774971 as u64 as u64) as u32;
    let mut v42: u64 = v41 as u64;
    let mut v43: u32 = v28 as u32;
    let mut v44: u32 = (v43 as u64)
        .wrapping_add(3253618970 as u64 as u64) as u32;
    let mut v45: u64 = v44 as u64;
    let mut v46: u8 = ((v44 < 1080020607 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v7
        .wrapping_add(18446744073709551048 as u64 as u64);
    prefix_write_sized::<8>(ctx, v47, v13);
    let mut v49: u64 = v39
        .wrapping_add(327156001 as u64 as u64);
    let mut v50: u64 = v49 & 4294967295 as u64 as u64;
    let mut v51: u8 = ((v41 > 1080020606 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v52: u8 = ((v46 as u64 ^ v51 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v53: u8 = ((v41 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u8 = ((if v52 as i32 != 0 {
        v53 as i32
    } else {
        v46 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    prefix_write_sized::<4>(ctx, v27, v50);
    let mut v56: u64 = v54 as u64;
    let mut v57: u64 = (if v54 as i32 != 0 {
        4113 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v58: u64 = v11.wrapping_add(v56);
    let mut v59: u32 = v58 as u32;
    let mut v60: u32 = (v59 as u64)
        .wrapping_add(3988 as u64 as u64) as u32;
    let mut v61: u64 = v60 as u64;
    let mut v62: u64 = (if v54 as i32 != 0 {
        0 as u64
    } else {
        3995 as u64
    }) as u64;
    let mut v63: u64 = v62.wrapping_add(v11);
    let mut v64: u64 = v63.wrapping_add(v57);
    let mut v65: u64 = v64 & 4294967295 as u64 as u64;
    let mut v66: u64 = v60 as i32 as u64;
    let mut v67: u64 = v66 << 2 as u64;
    let mut v68: u64 = v67.wrapping_add(v16);
    let mut v69: u64 = prefix_read_sized::<4>(ctx, v68);
    let mut v70: u64 = v69 << 32 as u64;
    let mut v71: u64 = (v70 as i64 >> 32 as u64)
        as u64;
    let mut v72: u64 = p1
        .wrapping_add(2486016 as u64 as u64);
    let mut v73: u64 = v71.wrapping_add(v72);
    let mut v74: u8 = ((v73 < v71) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v75: u64 = (18446744073707065599 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v76: u64 = v75 ^ v71;
    let mut v77: u64 = v73 ^ v71;
    let mut v78: u64 = v77 & v76;
    let mut v79: u8 = ((v73 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v80: u8 = v73 as u8;
    let mut v81: u8 = (v80 as u64 >> 4 as u64) as u8;
    let mut v82: u8 = (v81 as u64 ^ v80 as u64) as u8;
    let mut v83: u8 = (v82 as u64 >> 2 as u64) as u8;
    let mut v84: u8 = (v83 as u64 ^ v82 as u64) as u8;
    let mut v85: u8 = (v84 as u64 >> 1 as u64) as u8;
    let mut v86: u8 = (v85 as u64 ^ v84 as u64) as u8;
    *p0 = v73;
    *v0 = v45;
    *v1 = v72;
    *v3 = v61;
    *v4 = v65;
    *v5 = v38;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v42;
    *v15 = v29;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v16;
    let mut v103: u8 = ((v86 as u64) << 2 as u64)
        as u8;
    let mut v104: u8 = (v103 as u64
        & 4 as u64 as u64) as u8;
    let mut v105: u8 = v74;
    let mut v106: u8 = (v104 as u64 | v105 as u64) as u8;
    let mut v107: u8 = (v106 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v108: u64 = v107 as u64;
    let mut v109: u64 = (if v79 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v110: u64 = v73 >> 56 as u64;
    let mut v111: u64 = v110 & 128 as u64 as u64;
    let mut v112: u64 = v78 >> 52 as u64;
    let mut v113: u64 = v112 & 2048 as u64 as u64;
    let mut v114: u64 = v111 | v109;
    let mut v115: u64 = v114 | v113;
    let mut v116: u64 = v115 | v108;
    *v24 = v116;
    *v25 = 2245 as u64 as u64;
    let mut v119: u64 = v73.wrapping_sub(p1);
    return v119;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25eff0(ctx: *mut super::prefix_context, 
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
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v28: u64 = v20.wrapping_add(36 as u64 as u64);
    let mut v29: u64 = prefix_read_sized::<4>(ctx, v28);
    let mut v30: u64 = v29 & 4294967295 as u64 as u64;
    let mut v31: u64 = v5 << 32 as u64;
    let mut v32: u64 = v5
        .wrapping_add(4294967291 as u64 as u64);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v35: u64 = v25.wrapping_add(v34);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 32 as u64)
        as u64;
    let mut v39: u64 = p1
        .wrapping_add(2486256 as u64 as u64);
    let mut v40: u64 = v38.wrapping_add(v39);
    let mut v41: u8 = ((v40 < v38) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v42: u64 = (18446744073707065359 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v43: u64 = v42 ^ v38;
    let mut v44: u64 = v40 ^ v38;
    let mut v45: u64 = v44 & v43;
    let mut v46: u8 = ((v40 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u8 = v40 as u8;
    let mut v48: u8 = (v47 as u64 >> 4 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 2 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u8 = (v51 as u64 >> 1 as u64) as u8;
    let mut v53: u8 = (v52 as u64 ^ v51 as u64) as u8;
    let mut v54: u64 = v9
        .wrapping_add(18446744073709551264 as u64 as u64);
    let mut v55: u64 = prefix_read_sized::<8>(ctx, v54);
    let mut v56: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v57: u64 = prefix_read_sized::<8>(ctx, v56);
    let mut v58: u64 = v40.wrapping_sub(p1);
    *p0 = v30;
    *v0 = v1;
    *v2 = v40;
    *v3 = v39;
    *v4 = v33;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v55;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v57;
    *v22 = v23;
    *v24 = v25;
    let mut v75: u8 = ((v53 as u64) << 2 as u64)
        as u8;
    let mut v76: u8 = (v75 as u64 & 4 as u64 as u64)
        as u8;
    let mut v77: u8 = v41;
    let mut v78: u8 = (v76 as u64 | v77 as u64) as u8;
    let mut v79: u8 = (v78 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v80: u64 = v79 as u64;
    let mut v81: u64 = (if v46 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v82: u64 = v40 >> 56 as u64;
    let mut v83: u64 = v82 & 128 as u64 as u64;
    let mut v84: u64 = v45 >> 52 as u64;
    let mut v85: u64 = v84 & 2048 as u64 as u64;
    let mut v86: u64 = v83 | v81;
    let mut v87: u64 = v86 | v85;
    let mut v88: u64 = v87 | v80;
    *v26 = v88;
    *v27 = 2245 as u64 as u64;
    return v58;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25f01c(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709550944 as u64 as u64);
    let mut v30: u64 = prefix_read_sized::<8>(ctx, v29);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u64 = v31 >> 29 as u64;
    let mut v33: u64 = v32 ^ 797966333 as u64 as u64;
    let mut v34: u64 = v30 >> 28 as u64;
    let mut v35: u64 = v34 & 10 as u64 as u64;
    let mut v36: u64 = v0
        .wrapping_add(3497000963 as u64 as u64);
    let mut v37: u64 = v36.wrapping_add(v35);
    let mut v38: u64 = v37.wrapping_add(v33);
    let mut v39: u64 = v38 & 4294967295 as u64 as u64;
    let mut v40: u64 = v20.wrapping_add(36 as u64 as u64);
    prefix_write_sized::<4>(ctx, v40, v39);
    let mut v42: u32 = v18 as u32;
    let mut v43: u32 = (v42 as u64)
        .wrapping_add(2173598363 as u64 as u64) as u32;
    let mut v44: u32 = (v43 as u64 >> 3 as u64)
        as u32;
    let mut v45: u32 = (v43 as u64 >> 2 as u64)
        as u32;
    let mut v46: u32 = (v45 as u64
        & 50 as u64 as u64) as u32;
    let mut v47: u32 = (v44 as u64)
        .wrapping_add(25 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_sub(v46 as u64) as u32;
    let mut v49: u32 = (v48 as u64
        & 63 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64
        ^ 796784102 as u64 as u64) as u32;
    let mut v51: u32 = ((v49 as u64) << 1 as u64)
        as u32;
    let mut v52: u32 = (v51 as u64
        ^ 50 as u64 as u64) as u32;
    let mut v53: u32 = (v52 as u64).wrapping_add(v50 as u64) as u32;
    let mut v54: u64 = v53 as u64;
    let mut v55: u8 = ((v53 == 796784127 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = ((v55 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v57: u64 = v56 as u64;
    let mut v58: u64 = v55 as u64;
    let mut v59: u64 = (if v55 as i32 != 0 {
        119 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v60: u64 = (if v55 as i32 != 0 {
        0 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v61: u64 = v60 | v57;
    let mut v62: u64 = v61 << 1 as u64;
    let mut v63: u64 = v59.wrapping_add(v5);
    let mut v64: u64 = v63.wrapping_add(v62);
    let mut v65: u64 = v64 & 4294967295 as u64 as u64;
    let mut v66: u64 = v5.wrapping_add(v58);
    let mut v67: u64 = v66 << 32 as u64;
    let mut v68: u64 = (v67 as i64 >> 30 as u64)
        as u64;
    let mut v69: u64 = v68.wrapping_add(v26);
    let mut v70: u64 = prefix_read_sized::<4>(ctx, v69);
    let mut v71: u64 = v70 << 32 as u64;
    let mut v72: u64 = (v71 as i64 >> 32 as u64)
        as u64;
    let mut v73: u64 = p1
        .wrapping_add(2486300 as u64 as u64);
    let mut v74: u64 = v72.wrapping_add(v73);
    let mut v75: u8 = ((v74 < v72) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v76: u64 = (18446744073707065315 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v77: u64 = v76 ^ v72;
    let mut v78: u64 = v74 ^ v72;
    let mut v79: u64 = v78 & v77;
    let mut v80: u8 = ((v74 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v81: u8 = v74 as u8;
    let mut v82: u8 = (v81 as u64 >> 4 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ v81 as u64) as u8;
    let mut v84: u8 = (v83 as u64 >> 2 as u64) as u8;
    let mut v85: u8 = (v84 as u64 ^ v83 as u64) as u8;
    let mut v86: u8 = (v85 as u64 >> 1 as u64) as u8;
    let mut v87: u8 = (v86 as u64 ^ v85 as u64) as u8;
    let mut v88: u64 = v8
        .wrapping_add(18446744073709550920 as u64 as u64);
    let mut v89: u64 = prefix_read_sized::<8>(ctx, v88);
    *p0 = v65;
    *v1 = v30;
    *v2 = v54;
    *v3 = v31;
    *v4 = v74;
    *v6 = v59;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v26;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v89;
    let mut v106: u8 = ((v87 as u64) << 2 as u64)
        as u8;
    let mut v107: u8 = (v106 as u64
        & 4 as u64 as u64) as u8;
    let mut v108: u8 = v75;
    let mut v109: u8 = (v107 as u64 | v108 as u64) as u8;
    let mut v110: u8 = (v109 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = (if v80 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v113: u64 = v74 >> 56 as u64;
    let mut v114: u64 = v113 & 128 as u64 as u64;
    let mut v115: u64 = v79 >> 52 as u64;
    let mut v116: u64 = v115 & 2048 as u64 as u64;
    let mut v117: u64 = v114 | v112;
    let mut v118: u64 = v117 | v116;
    let mut v119: u64 = v118 | v111;
    *v27 = v119;
    *v28 = 2245 as u64 as u64;
    let mut v122: u64 = v74.wrapping_sub(p1);
    return v122;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25f520(ctx: *mut super::prefix_context, 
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
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: u64 = *v14;
    let mut v16: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v17: u64 = *v16;
    let mut v18: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v19: u64 = *v18;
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
    let mut v26: u64 = v7
        .wrapping_add(18446744073709550880 as u64 as u64);
    prefix_write_sized::<8>(ctx, v26, v19);
    let mut v28: u64 = v7
        .wrapping_add(18446744073709548528 as u64 as u64);
    let mut v29: u64 = prefix_read_sized::<8>(ctx, v28);
    let mut v30: u64 = v7
        .wrapping_add(18446744073709551016 as u64 as u64);
    prefix_write_sized::<8>(ctx, v30, v29);
    let mut v32: u64 = v17.wrapping_add(32 as u64 as u64);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u32 = v33 as u32;
    let mut v35: u32 = (v34 as u64)
        .wrapping_add(2173598363 as u64 as u64) as u32;
    let mut v36: u32 = (v35 as u64 >> 3 as u64)
        as u32;
    let mut v37: u32 = (v35 as u64 >> 2 as u64)
        as u32;
    let mut v38: u32 = (v37 as u64
        & 58 as u64 as u64) as u32;
    let mut v39: u32 = (v36 as u64)
        .wrapping_add(29 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64).wrapping_sub(v38 as u64) as u32;
    let mut v41: u32 = (v40 as u64
        & 63 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64
        ^ 12 as u64 as u64) as u32;
    let mut v43: u32 = ((v42 as u64) << 1 as u64)
        as u32;
    let mut v44: u32 = (v43 as u64
        & 30 as u64 as u64) as u32;
    let mut v45: u32 = (v42 as u64)
        .wrapping_add(437265167 as u64 as u64) as u32;
    let mut v46: u32 = (v45 as u64).wrapping_sub(v44 as u64) as u32;
    let mut v47: u32 = (v46 as u64
        ^ 215515743 as u64 as u64) as u32;
    let mut v48: u64 = v47 as u64;
    let mut v49: u32 = ((v47 as u64) << 1 as u64)
        as u32;
    let mut v50: u32 = (v49 as u64
        & 688980862 as u64 as u64) as u32;
    let mut v51: u32 = (v47 as u64).wrapping_sub(v50 as u64) as u32;
    let mut v52: u32 = (v51 as u64)
        .wrapping_add(346723263 as u64 as u64) as u32;
    let mut v53: u64 = v52 as u64;
    let mut v54: u64 = v53 ^ 39990014 as u64 as u64;
    let mut v55: u64 = v23.wrapping_add(25 as u64 as u64);
    let mut v56: u64 = v55.wrapping_add(v54);
    let mut v57: u64 = v17.wrapping_add(40 as u64 as u64);
    let mut v58: u64 = v57.wrapping_add(v54);
    prefix_write_sized::<1>(ctx, v58, 128 as u64);
    let mut v60: u32 = (v52 as u64
        ^ 39989952 as u64 as u64) as u32;
    let mut v61: u8 = ((v60 < 8 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = ((v60 > 6 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v63: u8 = ((v52 != 39989959 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v64: u8 = ((v63 as u64 & v62 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v65: u64 = v64 as u64;
    let mut v66: u64 = v61 as u64;
    let mut v67: u32 = (if v61 as i32 != 0 {
        4060 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v68: u64 = v67 as u64;
    let mut v69: u32 = (if v64 as i32 != 0 {
        4065 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v70: u32 = v21 as u32;
    let mut v71: u32 = (v67 as u64).wrapping_add(v70 as u64) as u32;
    let mut v72: u32 = (v71 as u64).wrapping_add(v69 as u64) as u32;
    let mut v73: u64 = v72 as u64;
    let mut v74: u64 = v21.wrapping_add(v66);
    let mut v75: u64 = v74 << 32 as u64;
    let mut v76: u64 = v75
        .wrapping_add(17450452123648 as u64 as u64);
    let mut v77: u64 = (v76 as i64 >> 30 as u64)
        as u64;
    let mut v78: u64 = v77.wrapping_add(v15);
    let mut v79: u64 = prefix_read_sized::<4>(ctx, v78);
    let mut v80: u64 = v79 << 32 as u64;
    let mut v81: u64 = (v80 as i64 >> 32 as u64)
        as u64;
    let mut v82: u64 = v81.wrapping_add(v3);
    let mut v83: u8 = ((v82 < v81) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v84: u64 = v3 ^ v81;
    let mut v85: u64 = v84
        ^ 18446744073709551615 as u64 as u64;
    let mut v86: u64 = v82 ^ v81;
    let mut v87: u64 = v86 & v85;
    let mut v88: u8 = ((v82 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v89: u8 = v82 as u8;
    let mut v90: u8 = (v89 as u64 >> 4 as u64) as u8;
    let mut v91: u8 = (v90 as u64 ^ v89 as u64) as u8;
    let mut v92: u8 = (v91 as u64 >> 2 as u64) as u8;
    let mut v93: u8 = (v92 as u64 ^ v91 as u64) as u8;
    let mut v94: u8 = (v93 as u64 >> 1 as u64) as u8;
    let mut v95: u8 = (v94 as u64 ^ v93 as u64) as u8;
    *p0 = v48;
    *v0 = v68;
    *v1 = v82;
    *v2 = v3;
    *v4 = v73;
    *v5 = v65;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v56;
    *v13 = v53;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    let mut v112: u8 = ((v95 as u64) << 2 as u64)
        as u8;
    let mut v113: u8 = (v112 as u64
        & 4 as u64 as u64) as u8;
    let mut v114: u8 = v83;
    let mut v115: u8 = (v113 as u64 | v114 as u64) as u8;
    let mut v116: u8 = (v115 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v117: u64 = v116 as u64;
    let mut v118: u64 = (if v88 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v119: u64 = v82 >> 56 as u64;
    let mut v120: u64 = v119 & 128 as u64 as u64;
    let mut v121: u64 = v87 >> 52 as u64;
    let mut v122: u64 = v121 & 2048 as u64 as u64;
    let mut v123: u64 = v120 | v118;
    let mut v124: u64 = v123 | v122;
    let mut v125: u64 = v124 | v117;
    *v24 = v125;
    *v25 = 2245 as u64 as u64;
    let mut v128: u64 = v82.wrapping_sub(p1);
    return v128;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25fc50(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v15 as u32;
    let mut v29: u32 = (v28 as u64
        ^ 4254977281 as u64 as u64) as u32;
    let mut v30: u32 = (v29 as u64)
        .wrapping_add(56 as u64 as u64) as u32;
    let mut v31: u32 = (v30 as u64
        ^ 803209199 as u64 as u64) as u32;
    let mut v32: u32 = (v30 as u64
        & 803209199 as u64 as u64) as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u32 = ((v32 as u64) << 1 as u64)
        as u32;
    let mut v35: u32 = (v34 as u64).wrapping_add(v31 as u64) as u32;
    let mut v36: u32 = (v35 as u64)
        .wrapping_add(4024431305 as u64 as u64) as u32;
    let mut v37: u64 = v36 as u64;
    let mut v38: u8 = ((v35 == 803209199 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v39: u8 = ((v38 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v40: u64 = v38 as u64;
    let mut v41: u32 = v39 as u32;
    let mut v42: u32 = v38 as u32;
    let mut v43: u32 = (v41 as u64).wrapping_add(v42 as u64) as u32;
    let mut v44: u32 = (v43 as u64)
        .wrapping_mul(4294963231 as u64 as u64) as u32;
    let mut v45: u32 = v4 as u32;
    let mut v46: u32 = (v44 as u64).wrapping_add(v45 as u64) as u32;
    let mut v47: u64 = v46 as u64;
    let mut v48: u32 = (v42 as u64).wrapping_add(v45 as u64) as u32;
    let mut v49: u64 = v48 as i32 as u64;
    let mut v50: u64 = v49 << 2 as u64;
    let mut v51: u64 = v50.wrapping_add(v17);
    let mut v52: u64 = prefix_read_sized::<4>(ctx, v51);
    let mut v53: u64 = v52 << 32 as u64;
    let mut v54: u64 = (v53 as i64 >> 32 as u64)
        as u64;
    let mut v55: u64 = p1
        .wrapping_add(2489424 as u64 as u64);
    let mut v56: u64 = v54.wrapping_add(v55);
    let mut v57: u8 = ((v56 < v54) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v58: u64 = (18446744073707062191 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v59: u64 = v58 ^ v54;
    let mut v60: u64 = v56 ^ v54;
    let mut v61: u64 = v60 & v59;
    let mut v62: u8 = ((v56 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v63: u8 = v56 as u8;
    let mut v64: u8 = (v63 as u64 >> 4 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u8 = (v65 as u64 >> 2 as u64) as u8;
    let mut v67: u8 = (v66 as u64 ^ v65 as u64) as u8;
    let mut v68: u8 = (v67 as u64 >> 1 as u64) as u8;
    let mut v69: u8 = (v68 as u64 ^ v67 as u64) as u8;
    *p0 = v55;
    *v0 = v25;
    *v1 = v37;
    *v2 = v47;
    *v3 = v56;
    *v5 = v40;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v33;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    let mut v86: u8 = ((v69 as u64) << 2 as u64)
        as u8;
    let mut v87: u8 = (v86 as u64 & 4 as u64 as u64)
        as u8;
    let mut v88: u8 = v57;
    let mut v89: u8 = (v87 as u64 | v88 as u64) as u8;
    let mut v90: u8 = (v89 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v62 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v56 >> 56 as u64;
    let mut v94: u64 = v93 & 128 as u64 as u64;
    let mut v95: u64 = v61 >> 52 as u64;
    let mut v96: u64 = v95 & 2048 as u64 as u64;
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v26 = v99;
    *v27 = 2245 as u64 as u64;
    let mut v102: u64 = v56.wrapping_sub(p1);
    return v102;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25fca9(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v5 << 32 as u64;
    let mut v30: u64 = v29
        .wrapping_add(17424682319872 as u64 as u64);
    let mut v31: u64 = (v30 as i64 >> 30 as u64)
        as u64;
    let mut v32: u64 = v18.wrapping_add(v31);
    let mut v33: u64 = prefix_read_sized::<4>(ctx, v32);
    let mut v34: u64 = v33 << 32 as u64;
    let mut v35: u64 = (v34 as i64 >> 32 as u64)
        as u64;
    let mut v36: u64 = p1
        .wrapping_add(2489513 as u64 as u64);
    let mut v37: u64 = v35.wrapping_add(v36);
    let mut v38: u8 = ((v37 < v35) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u64 = (18446744073707062102 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v40: u64 = v39 ^ v35;
    let mut v41: u64 = v37 ^ v35;
    let mut v42: u64 = v41 & v40;
    let mut v43: u8 = ((v37 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v44: u8 = v37 as u8;
    let mut v45: u8 = (v44 as u64 >> 4 as u64) as u8;
    let mut v46: u8 = (v45 as u64 ^ v44 as u64) as u8;
    let mut v47: u8 = (v46 as u64 >> 2 as u64) as u8;
    let mut v48: u8 = (v47 as u64 ^ v46 as u64) as u8;
    let mut v49: u8 = (v48 as u64 >> 1 as u64) as u8;
    let mut v50: u8 = (v49 as u64 ^ v48 as u64) as u8;
    let mut v51: u64 = p1
        .wrapping_add(2489552 as u64 as u64);
    let mut v52: u64 = v37.wrapping_sub(p1);
    *p0 = v36;
    *v0 = v1;
    *v2 = v3;
    *v4 = v5;
    *v6 = 532673209 as u64 as u64;
    *v7 = v37;
    *v8 = v9;
    *v10 = v11;
    *v12 = v51;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v69: u8 = ((v50 as u64) << 2 as u64)
        as u8;
    let mut v70: u8 = (v69 as u64 & 4 as u64 as u64)
        as u8;
    let mut v71: u8 = v38;
    let mut v72: u8 = (v70 as u64 | v71 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v43 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v37 >> 56 as u64;
    let mut v77: u64 = v76 & 128 as u64 as u64;
    let mut v78: u64 = v42 >> 52 as u64;
    let mut v79: u64 = v78 & 2048 as u64 as u64;
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v27 = v82;
    *v28 = 2245 as u64 as u64;
    return v52;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25fcd0(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u32 = v2 as u32;
    let mut v30: u8 = ((v29 < 532673208 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v31: u64 = *v5;
    let mut v32: u64 = v31
        .wrapping_add(3762294087 as u64 as u64);
    let mut v33: u64 = v32 & 4294967295 as u64 as u64;
    let mut v34: u64 = v33.wrapping_add(v14);
    prefix_write_sized::<1>(ctx, v34, 0 as u64);
    let mut v36: u32 = v31 as u32;
    let mut v37: u8 = ((v36 < 532673208 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u64 = v32 & 4294967040 as u64 as u64;
    let mut v39: u8 = ((v30 as u64 ^ v37 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = v39 as u64;
    let mut v41: u64 = v38 | v40;
    let mut v42: u8 = ((v36 < v29) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u8 = ((if v39 as i32 != 0 {
        v30 as i32
    } else {
        v42 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v44: u64 = v43 as u64;
    let mut v45: u64 = v4.wrapping_add(v44);
    let mut v46: u64 = v45 << 32 as u64;
    let mut v47: u64 = v46
        .wrapping_add(17428977287168 as u64 as u64);
    let mut v48: u64 = (v47 as i64 >> 30 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v18);
    let mut v50: u64 = prefix_read_sized::<4>(ctx, v49);
    let mut v51: u64 = v50 << 32 as u64;
    let mut v52: u64 = (v51 as i64 >> 32 as u64)
        as u64;
    let mut v53: u64 = v52.wrapping_add(v12);
    let mut v54: u32 = (v36 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v55: u8 = ((v36 == 4294967295 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u32 = (v36 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v57: u32 = (v54 as u64 & v56 as u64) as u32;
    let mut v58: u8 = ((v54 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v54 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u64 = v54 as u64;
    *p0 = v53;
    *v0 = v41;
    *v1 = v2;
    *v3 = v4;
    *v5 = v66;
    *v6 = v44;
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
    let mut v83: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v84: u8 = (v83 as u64 & 4 as u64 as u64)
        as u8;
    let mut v85: u8 = v55;
    let mut v86: u8 = (v84 as u64 | v85 as u64) as u8;
    let mut v87: u8 = (v86 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v88: u64 = v87 as u64;
    let mut v89: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v90: u32 = (v54 as u64 >> 24 as u64)
        as u32;
    let mut v91: u32 = (v90 as u64
        & 128 as u64 as u64) as u32;
    let mut v92: u64 = v91 as u64;
    let mut v93: u32 = (v57 as u64 >> 20 as u64)
        as u32;
    let mut v94: u32 = (v93 as u64
        & 2048 as u64 as u64) as u32;
    let mut v95: u64 = v94 as u64;
    let mut v96: u64 = v89 | v92;
    let mut v97: u64 = v96 | v95;
    let mut v98: u64 = v97 | v88;
    *v27 = v98;
    *v28 = 2245 as u64 as u64;
    let mut v101: u64 = v53.wrapping_sub(p1);
    return v101;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25fd1b(ctx: *mut super::prefix_context, 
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
    let mut v30: u64 = v3 << 32 as u64;
    let mut v31: u64 = v30
        .wrapping_add(17446157156352 as u64 as u64);
    let mut v32: u64 = (v31 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v19.wrapping_add(v32);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(2489627 as u64 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v36) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073707061988 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v36;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = (v46 as u64 ^ v45 as u64) as u8;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u64 = v38.wrapping_sub(p1);
    *p0 = v38;
    *v0 = v27;
    *v1 = v37;
    *v2 = v3;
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
    let mut v69: u8 = ((v51 as u64) << 2 as u64)
        as u8;
    let mut v70: u8 = (v69 as u64 & 4 as u64 as u64)
        as u8;
    let mut v71: u8 = v39;
    let mut v72: u8 = (v70 as u64 | v71 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v76: u64 = v38 >> 56 as u64;
    let mut v77: u64 = v76 & 128 as u64 as u64;
    let mut v78: u64 = v43 >> 52 as u64;
    let mut v79: u64 = v78 & 2048 as u64 as u64;
    let mut v80: u64 = v77 | v75;
    let mut v81: u64 = v80 | v79;
    let mut v82: u64 = v81 | v74;
    *v28 = v82;
    *v29 = 2245 as u64 as u64;
    return v52;
}
pub(crate) unsafe fn temari_spc_prefix_caller_25fdbe(ctx: *mut super::prefix_context, 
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
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = v1.wrapping_add(24 as u64 as u64);
    let mut v28: u64 = prefix_read_sized::<1>(ctx, v27);
    let mut v29: u64 = v1.wrapping_add(27 as u64 as u64);
    let mut v30: u64 = prefix_read_sized::<1>(ctx, v29);
    let mut v31: u64 = v30 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v27, v31);
    let mut v33: u64 = v28 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v29, v33);
    let mut v35: u64 = v1.wrapping_add(25 as u64 as u64);
    let mut v36: u64 = prefix_read_sized::<2>(ctx, v35);
    let mut v37: u16 = v36 as u16;
    let mut v38: u16 = v37.swap_bytes() as u16;
    let mut v39: u64 = v38 as u64;
    prefix_write_sized::<2>(ctx, v35, v39);
    let mut v41: u64 = v1.wrapping_add(28 as u64 as u64);
    let mut v42: u64 = prefix_read_sized::<1>(ctx, v41);
    let mut v43: u64 = v1.wrapping_add(31 as u64 as u64);
    let mut v44: u64 = prefix_read_sized::<1>(ctx, v43);
    let mut v45: u64 = v44 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v41, v45);
    let mut v47: u64 = v42 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v43, v47);
    let mut v49: u64 = v1.wrapping_add(29 as u64 as u64);
    let mut v50: u64 = prefix_read_sized::<2>(ctx, v49);
    let mut v51: u16 = v50 as u16;
    let mut v52: u16 = v51.swap_bytes() as u16;
    let mut v53: u64 = v52 as u64;
    prefix_write_sized::<2>(ctx, v49, v53);
    let mut v55: u64 = v1.wrapping_add(32 as u64 as u64);
    let mut v56: u64 = prefix_read_sized::<1>(ctx, v55);
    let mut v57: u64 = v1.wrapping_add(35 as u64 as u64);
    let mut v58: u64 = prefix_read_sized::<1>(ctx, v57);
    let mut v59: u64 = v58 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v55, v59);
    let mut v61: u64 = v56 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v57, v61);
    let mut v63: u64 = v1.wrapping_add(33 as u64 as u64);
    let mut v64: u64 = prefix_read_sized::<2>(ctx, v63);
    let mut v65: u16 = v64 as u16;
    let mut v66: u16 = v65.swap_bytes() as u16;
    let mut v67: u64 = v66 as u64;
    prefix_write_sized::<2>(ctx, v63, v67);
    let mut v69: u64 = v1.wrapping_add(36 as u64 as u64);
    let mut v70: u64 = prefix_read_sized::<1>(ctx, v69);
    let mut v71: u64 = v1.wrapping_add(39 as u64 as u64);
    let mut v72: u64 = prefix_read_sized::<1>(ctx, v71);
    let mut v73: u64 = v72 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v69, v73);
    let mut v75: u64 = v70 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v71, v75);
    let mut v77: u64 = v1.wrapping_add(37 as u64 as u64);
    let mut v78: u64 = prefix_read_sized::<2>(ctx, v77);
    let mut v79: u16 = v78 as u16;
    let mut v80: u16 = v79.swap_bytes() as u16;
    let mut v81: u64 = v80 as u64;
    prefix_write_sized::<2>(ctx, v77, v81);
    let mut v83: u64 = v1.wrapping_add(40 as u64 as u64);
    let mut v84: u64 = prefix_read_sized::<1>(ctx, v83);
    let mut v85: u64 = v1.wrapping_add(43 as u64 as u64);
    let mut v86: u64 = prefix_read_sized::<1>(ctx, v85);
    let mut v87: u64 = v86 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v83, v87);
    let mut v89: u64 = v84 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v85, v89);
    let mut v91: u64 = v1.wrapping_add(41 as u64 as u64);
    let mut v92: u64 = prefix_read_sized::<2>(ctx, v91);
    let mut v93: u16 = v92 as u16;
    let mut v94: u16 = v93.swap_bytes() as u16;
    let mut v95: u64 = v94 as u64;
    prefix_write_sized::<2>(ctx, v91, v95);
    let mut v97: u64 = v1.wrapping_add(44 as u64 as u64);
    let mut v98: u64 = prefix_read_sized::<1>(ctx, v97);
    let mut v99: u64 = v1.wrapping_add(47 as u64 as u64);
    let mut v100: u64 = prefix_read_sized::<1>(ctx, v99);
    let mut v101: u64 = v100 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v97, v101);
    let mut v103: u64 = v98 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v99, v103);
    let mut v105: u64 = v1.wrapping_add(45 as u64 as u64);
    let mut v106: u64 = prefix_read_sized::<2>(ctx, v105);
    let mut v107: u16 = v106 as u16;
    let mut v108: u16 = v107.swap_bytes() as u16;
    let mut v109: u64 = v108 as u64;
    prefix_write_sized::<2>(ctx, v105, v109);
    let mut v111: u64 = v1.wrapping_add(48 as u64 as u64);
    let mut v112: u64 = prefix_read_sized::<1>(ctx, v111);
    let mut v113: u64 = v1.wrapping_add(51 as u64 as u64);
    let mut v114: u64 = prefix_read_sized::<1>(ctx, v113);
    let mut v115: u64 = v114 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v111, v115);
    let mut v117: u64 = v112 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v113, v117);
    let mut v119: u64 = v1.wrapping_add(49 as u64 as u64);
    let mut v120: u64 = prefix_read_sized::<2>(ctx, v119);
    let mut v121: u16 = v120 as u16;
    let mut v122: u16 = v121.swap_bytes() as u16;
    let mut v123: u64 = v122 as u64;
    prefix_write_sized::<2>(ctx, v119, v123);
    let mut v125: u64 = v1.wrapping_add(52 as u64 as u64);
    let mut v126: u64 = prefix_read_sized::<1>(ctx, v125);
    let mut v127: u64 = v1.wrapping_add(55 as u64 as u64);
    let mut v128: u64 = prefix_read_sized::<1>(ctx, v127);
    let mut v129: u64 = v128 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v125, v129);
    let mut v131: u64 = v126 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v127, v131);
    let mut v133: u64 = v1.wrapping_add(53 as u64 as u64);
    let mut v134: u64 = prefix_read_sized::<2>(ctx, v133);
    let mut v135: u16 = v134 as u16;
    let mut v136: u16 = v135.swap_bytes() as u16;
    let mut v137: u64 = v136 as u64;
    prefix_write_sized::<2>(ctx, v133, v137);
    let mut v139: u64 = v1.wrapping_add(56 as u64 as u64);
    let mut v140: u64 = prefix_read_sized::<1>(ctx, v139);
    let mut v141: u64 = v1.wrapping_add(59 as u64 as u64);
    let mut v142: u64 = prefix_read_sized::<1>(ctx, v141);
    let mut v143: u64 = v142 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v139, v143);
    let mut v145: u64 = v140 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v141, v145);
    let mut v147: u64 = v1.wrapping_add(57 as u64 as u64);
    let mut v148: u64 = prefix_read_sized::<2>(ctx, v147);
    let mut v149: u16 = v148 as u16;
    let mut v150: u16 = v149.swap_bytes() as u16;
    let mut v151: u64 = v150 as u64;
    prefix_write_sized::<2>(ctx, v147, v151);
    let mut v153: u64 = v1.wrapping_add(60 as u64 as u64);
    let mut v154: u64 = prefix_read_sized::<1>(ctx, v153);
    let mut v155: u64 = v1.wrapping_add(63 as u64 as u64);
    let mut v156: u64 = prefix_read_sized::<1>(ctx, v155);
    let mut v157: u64 = v156 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v153, v157);
    let mut v159: u64 = v154 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v155, v159);
    let mut v161: u64 = v1.wrapping_add(61 as u64 as u64);
    let mut v162: u64 = prefix_read_sized::<2>(ctx, v161);
    let mut v163: u16 = v162 as u16;
    let mut v164: u16 = v163.swap_bytes() as u16;
    let mut v165: u64 = v164 as u64;
    prefix_write_sized::<2>(ctx, v161, v165);
    let mut v167: u64 = v1.wrapping_add(64 as u64 as u64);
    let mut v168: u64 = prefix_read_sized::<1>(ctx, v167);
    let mut v169: u64 = v1.wrapping_add(67 as u64 as u64);
    let mut v170: u64 = prefix_read_sized::<1>(ctx, v169);
    let mut v171: u64 = v170 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v167, v171);
    let mut v173: u64 = v168 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v169, v173);
    let mut v175: u64 = v1.wrapping_add(65 as u64 as u64);
    let mut v176: u64 = prefix_read_sized::<2>(ctx, v175);
    let mut v177: u16 = v176 as u16;
    let mut v178: u16 = v177.swap_bytes() as u16;
    let mut v179: u64 = v178 as u64;
    prefix_write_sized::<2>(ctx, v175, v179);
    let mut v181: u64 = v1.wrapping_add(68 as u64 as u64);
    let mut v182: u64 = prefix_read_sized::<1>(ctx, v181);
    let mut v183: u64 = v1.wrapping_add(71 as u64 as u64);
    let mut v184: u64 = prefix_read_sized::<1>(ctx, v183);
    let mut v185: u64 = v184 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v181, v185);
    let mut v187: u64 = v182 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v183, v187);
    let mut v189: u64 = v1.wrapping_add(69 as u64 as u64);
    let mut v190: u64 = prefix_read_sized::<2>(ctx, v189);
    let mut v191: u16 = v190 as u16;
    let mut v192: u16 = v191.swap_bytes() as u16;
    let mut v193: u64 = v192 as u64;
    prefix_write_sized::<2>(ctx, v189, v193);
    let mut v195: u64 = v1.wrapping_add(72 as u64 as u64);
    let mut v196: u64 = prefix_read_sized::<1>(ctx, v195);
    let mut v197: u64 = v1.wrapping_add(75 as u64 as u64);
    let mut v198: u64 = prefix_read_sized::<1>(ctx, v197);
    let mut v199: u64 = v198 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v195, v199);
    let mut v201: u64 = v196 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v197, v201);
    let mut v203: u64 = v1.wrapping_add(73 as u64 as u64);
    let mut v204: u64 = prefix_read_sized::<2>(ctx, v203);
    let mut v205: u16 = v204 as u16;
    let mut v206: u16 = v205.swap_bytes() as u16;
    let mut v207: u64 = v206 as u64;
    prefix_write_sized::<2>(ctx, v203, v207);
    let mut v209: u64 = v4
        .wrapping_add(4005 as u64 as u64);
    let mut v210: u64 = v209 & 4294967295 as u64 as u64;
    let mut v211: u64 = v8
        .wrapping_add(18446744073709551536 as u64 as u64);
    prefix_write_sized::<4>(ctx, v211, v210);
    let mut v213: u64 = v1.wrapping_add(76 as u64 as u64);
    let mut v214: u64 = prefix_read_sized::<1>(ctx, v213);
    let mut v215: u64 = v1.wrapping_add(79 as u64 as u64);
    let mut v216: u64 = prefix_read_sized::<1>(ctx, v215);
    let mut v217: u64 = v216 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v213, v217);
    let mut v219: u64 = v214 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v215, v219);
    let mut v221: u64 = v1.wrapping_add(77 as u64 as u64);
    let mut v222: u64 = prefix_read_sized::<2>(ctx, v221);
    let mut v223: u16 = v222 as u16;
    let mut v224: u16 = v223.swap_bytes() as u16;
    let mut v225: u64 = v224 as u64;
    prefix_write_sized::<2>(ctx, v221, v225);
    let mut v227: u32 = v4 as u32;
    let mut v228: u32 = (v227 as u64)
        .wrapping_add(4054 as u64 as u64) as u32;
    let mut v229: u64 = v228 as u64;
    let mut v230: u64 = v1.wrapping_add(80 as u64 as u64);
    let mut v231: u64 = v8
        .wrapping_add(18446744073709551208 as u64 as u64);
    prefix_write_sized::<8>(ctx, v231, v230);
    let mut v233: u64 = v1.wrapping_add(16 as u64 as u64);
    let mut v234: u64 = prefix_read_sized::<4>(ctx, v233);
    let mut v235: u64 = v234
        .wrapping_add(2173598363 as u64 as u64);
    let mut v236: u64 = v235 >> 24 as u64;
    let mut v237: u64 = v235 >> 23 as u64;
    let mut v238: u64 = v237 & 184 as u64 as u64;
    let mut v239: u64 = v236
        .wrapping_add(220 as u64 as u64);
    let mut v240: u64 = v239.wrapping_sub(v238);
    let mut v241: u64 = v240 & 255 as u64 as u64;
    let mut v242: u64 = v241 ^ 220 as u64 as u64;
    prefix_write_sized::<1>(ctx, v230, v242);
    let mut v244: u64 = v234
        .wrapping_add(9337499 as u64 as u64);
    let mut v245: u64 = v244 >> 16 as u64;
    let mut v246: u64 = v1.wrapping_add(81 as u64 as u64);
    let mut v247: u64 = v245 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v246, v247);
    let mut v249: u32 = v235 as u32;
    let mut v250: u32 = (v249 as u64 >> 8 as u64)
        as u32;
    let mut v251: u32 = (v249 as u64 >> 7 as u64)
        as u32;
    let mut v252: u32 = (v251 as u64
        & 28 as u64 as u64) as u32;
    let mut v253: u64 = v1.wrapping_add(82 as u64 as u64);
    let mut v254: u32 = (v250 as u64)
        .wrapping_add(142 as u64 as u64) as u32;
    let mut v255: u32 = (v254 as u64).wrapping_sub(v252 as u64)
        as u32;
    let mut v256: u32 = (v255 as u64
        & 255 as u64 as u64) as u32;
    let mut v257: u32 = (v256 as u64
        ^ 142 as u64 as u64) as u32;
    let mut v258: u64 = v257 as u64;
    prefix_write_sized::<1>(ctx, v253, v258);
    let mut v260: u64 = v234 << 1 as u64;
    let mut v261: u64 = v260 | 253 as u64 as u64;
    let mut v262: u64 = v234
        .wrapping_add(157 as u64 as u64);
    let mut v263: u64 = v262.wrapping_add(v261);
    let mut v264: u64 = v1.wrapping_add(83 as u64 as u64);
    let mut v265: u64 = v263 & 255 as u64 as u64;
    let mut v266: u64 = v265 ^ 1 as u64 as u64;
    prefix_write_sized::<1>(ctx, v264, v266);
    let mut v268: u64 = v1.wrapping_add(20 as u64 as u64);
    let mut v269: u64 = prefix_read_sized::<4>(ctx, v268);
    let mut v270: u32 = v269 as u32;
    let mut v271: u32 = (v270 as u64)
        .wrapping_add(2173598363 as u64 as u64) as u32;
    let mut v272: u32 = (v271 as u64 >> 24 as u64)
        as u32;
    let mut v273: u32 = (v271 as u64 >> 23 as u64)
        as u32;
    let mut v274: u32 = (v273 as u64
        & 24 as u64 as u64) as u32;
    let mut v275: u64 = v274 as u64;
    let mut v276: u64 = v1.wrapping_add(84 as u64 as u64);
    let mut v277: u32 = (v272 as u64)
        .wrapping_add(140 as u64 as u64) as u32;
    let mut v278: u32 = (v277 as u64).wrapping_sub(v274 as u64)
        as u32;
    let mut v279: u32 = (v278 as u64
        & 255 as u64 as u64) as u32;
    let mut v280: u32 = (v279 as u64
        ^ 140 as u64 as u64) as u32;
    let mut v281: u64 = v280 as u64;
    prefix_write_sized::<1>(ctx, v276, v281);
    let mut v283: u32 = (v271 as u64 >> 16 as u64)
        as u32;
    let mut v284: u32 = (v271 as u64 >> 15 as u64)
        as u32;
    let mut v285: u32 = (v284 as u64
        & 152 as u64 as u64) as u32;
    let mut v286: u32 = (v283 as u64).wrapping_sub(v285 as u64)
        as u32;
    let mut v287: u32 = (v286 as u64
        & 4294967040 as u64 as u64) as u32;
    let mut v288: u32 = (v286 as u64)
        .wrapping_add(204 as u64 as u64) as u32;
    let mut v289: u32 = (v288 as u64
        & 255 as u64 as u64) as u32;
    let mut v290: u32 = (v289 as u64 | v287 as u64) as u32;
    let mut v291: u32 = (v290 as u64
        ^ 204 as u64 as u64) as u32;
    let mut v292: u64 = v291 as u64;
    let mut v293: u64 = v1.wrapping_add(85 as u64 as u64);
    let mut v294: u32 = (v289 as u64
        ^ 204 as u64 as u64) as u32;
    let mut v295: u64 = v294 as u64;
    prefix_write_sized::<1>(ctx, v293, v295);
    let mut v297: u64 = v269
        .wrapping_add(31387 as u64 as u64);
    let mut v298: u64 = v297 >> 8 as u64;
    let mut v299: u64 = v1.wrapping_add(86 as u64 as u64);
    let mut v300: u64 = v298 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v299, v300);
    let mut v302: u64 = v269 << 1 as u64;
    let mut v303: u64 = v302
        .wrapping_add(54 as u64 as u64);
    let mut v304: u64 = v303 & 212 as u64 as u64;
    let mut v305: u64 = v269
        .wrapping_add(5 as u64 as u64);
    let mut v306: u64 = v305.wrapping_sub(v304);
    let mut v307: u64 = v1.wrapping_add(87 as u64 as u64);
    let mut v308: u64 = v306 & 255 as u64 as u64;
    let mut v309: u64 = v308 ^ 106 as u64 as u64;
    prefix_write_sized::<1>(ctx, v307, v309);
    let mut v311: u64 = v228 as i32 as u64;
    let mut v312: u64 = v311 << 2 as u64;
    let mut v313: u64 = v17.wrapping_add(v312);
    let mut v314: u64 = prefix_read_sized::<4>(ctx, v313);
    let mut v315: u64 = v314 << 32 as u64;
    let mut v316: u64 = (v315 as i64 >> 32 as u64)
        as u64;
    let mut v317: u64 = p1
        .wrapping_add(2489790 as u64 as u64);
    let mut v318: u64 = v316.wrapping_add(v317);
    let mut v319: u8 = ((v318 < v316) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v320: u64 = (18446744073707061825 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v321: u64 = v320 ^ v316;
    let mut v322: u64 = v318 ^ v316;
    let mut v323: u64 = v322 & v321;
    let mut v324: u8 = ((v318 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v325: u8 = v318 as u8;
    let mut v326: u8 = (v325 as u64 >> 4 as u64)
        as u8;
    let mut v327: u8 = (v326 as u64 ^ v325 as u64) as u8;
    let mut v328: u8 = (v327 as u64 >> 2 as u64)
        as u8;
    let mut v329: u8 = (v328 as u64 ^ v327 as u64) as u8;
    let mut v330: u8 = (v329 as u64 >> 1 as u64)
        as u8;
    let mut v331: u8 = (v330 as u64 ^ v329 as u64) as u8;
    let mut v332: u64 = p1
        .wrapping_add(2514139 as u64 as u64);
    let mut v333: u64 = v8
        .wrapping_add(18446744073709551232 as u64 as u64);
    prefix_write_sized::<8>(ctx, v333, v332);
    let mut v335: u64 = v8
        .wrapping_add(18446744073709551552 as u64 as u64);
    prefix_write_sized::<8>(ctx, v335, v1);
    let mut v337: u64 = v318.wrapping_sub(p1);
    *p0 = v318;
    *v0 = v1;
    *v2 = v332;
    *v3 = v229;
    *v5 = v292;
    *v6 = v275;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v27;
    *v14 = v15;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v1;
    let mut v354: u8 = ((v331 as u64) << 2 as u64)
        as u8;
    let mut v355: u8 = (v354 as u64
        & 4 as u64 as u64) as u8;
    let mut v356: u8 = v319;
    let mut v357: u8 = (v355 as u64 | v356 as u64) as u8;
    let mut v358: u8 = (v357 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v359: u64 = v358 as u64;
    let mut v360: u64 = (if v324 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v361: u64 = v318 >> 56 as u64;
    let mut v362: u64 = v361 & 128 as u64 as u64;
    let mut v363: u64 = v323 >> 52 as u64;
    let mut v364: u64 = v363 & 2048 as u64 as u64;
    let mut v365: u64 = v362 | v360;
    let mut v366: u64 = v365 | v364;
    let mut v367: u64 = v366 | v359;
    *v25 = v367;
    *v26 = 2245 as u64 as u64;
    return v337;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260004(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v0 << 32 as u64;
    let mut v30: u64 = v0
        .wrapping_add(4294967242 as u64 as u64);
    let mut v31: u64 = v30 & 4294967295 as u64 as u64;
    let mut v32: u64 = (v29 as i64 >> 30 as u64)
        as u64;
    let mut v33: u64 = v18.wrapping_add(v32);
    let mut v34: u64 = prefix_read_sized::<4>(ctx, v33);
    let mut v35: u64 = v34 << 32 as u64;
    let mut v36: u64 = (v35 as i64 >> 32 as u64)
        as u64;
    let mut v37: u64 = p1
        .wrapping_add(2490372 as u64 as u64);
    let mut v38: u64 = v36.wrapping_add(v37);
    let mut v39: u8 = ((v38 < v36) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v40: u64 = (18446744073707061243 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v41: u64 = v40 ^ v36;
    let mut v42: u64 = v38 ^ v36;
    let mut v43: u64 = v42 & v41;
    let mut v44: u8 = ((v38 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v45: u8 = v38 as u8;
    let mut v46: u8 = (v45 as u64 >> 4 as u64) as u8;
    let mut v47: u8 = (v46 as u64 ^ v45 as u64) as u8;
    let mut v48: u8 = (v47 as u64 >> 2 as u64) as u8;
    let mut v49: u8 = (v48 as u64 ^ v47 as u64) as u8;
    let mut v50: u8 = (v49 as u64 >> 1 as u64) as u8;
    let mut v51: u8 = (v50 as u64 ^ v49 as u64) as u8;
    let mut v52: u64 = v5 & 4294967295 as u64 as u64;
    let mut v53: u64 = p1
        .wrapping_add(2490407 as u64 as u64);
    let mut v54: u64 = v38.wrapping_sub(p1);
    *p0 = v31;
    *v1 = v2;
    *v3 = v38;
    *v4 = v5;
    *v6 = v37;
    *v7 = v53;
    *v8 = v9;
    *v10 = v11;
    *v12 = v52;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v71: u8 = ((v51 as u64) << 2 as u64)
        as u8;
    let mut v72: u8 = (v71 as u64 & 4 as u64 as u64)
        as u8;
    let mut v73: u8 = v39;
    let mut v74: u8 = (v72 as u64 | v73 as u64) as u8;
    let mut v75: u8 = (v74 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v76: u64 = v75 as u64;
    let mut v77: u64 = (if v44 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v78: u64 = v38 >> 56 as u64;
    let mut v79: u64 = v78 & 128 as u64 as u64;
    let mut v80: u64 = v43 >> 52 as u64;
    let mut v81: u64 = v80 & 2048 as u64 as u64;
    let mut v82: u64 = v79 | v77;
    let mut v83: u64 = v82 | v81;
    let mut v84: u64 = v83 | v76;
    *v27 = v84;
    *v28 = 2245 as u64 as u64;
    return v54;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260027(ctx: *mut super::prefix_context, 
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
    let mut v30: u32 = v13 as u32;
    let mut v31: u8 = ((v30 < 64 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u8 = ((v30 > 63 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u32 = v32 as u32;
    let mut v34: u32 = (if v32 as i32 != 0 {
        4294963241 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v35: u64 = v34 as u64;
    let mut v36: u32 = (if v31 as i32 != 0 {
        4294967292 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v37: u32 = v0 as u32;
    let mut v38: u32 = (v33 as u64).wrapping_add(v37 as u64) as u32;
    let mut v39: u64 = v38 as u64;
    let mut v40: u32 = (v36 as u64).wrapping_add(v37 as u64) as u32;
    let mut v41: u32 = (v40 as u64).wrapping_add(v34 as u64) as u32;
    let mut v42: u64 = v41 as u64;
    let mut v43: u64 = v38 as i32 as u64;
    let mut v44: u64 = v43 << 2 as u64;
    let mut v45: u64 = v44.wrapping_add(v19);
    let mut v46: u64 = prefix_read_sized::<4>(ctx, v45);
    let mut v47: u64 = v46 << 32 as u64;
    let mut v48: u64 = (v47 as i64 >> 32 as u64)
        as u64;
    let mut v49: u64 = v48.wrapping_add(v7);
    let mut v50: u8 = ((v49 < v48) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v51: u64 = v7 ^ v48;
    let mut v52: u64 = v51
        ^ 18446744073709551615 as u64 as u64;
    let mut v53: u64 = v49 ^ v48;
    let mut v54: u64 = v53 & v52;
    let mut v55: u8 = ((v49 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v56: u8 = v49 as u8;
    let mut v57: u8 = (v56 as u64 >> 4 as u64) as u8;
    let mut v58: u8 = (v57 as u64 ^ v56 as u64) as u8;
    let mut v59: u8 = (v58 as u64 >> 2 as u64) as u8;
    let mut v60: u8 = (v59 as u64 ^ v58 as u64) as u8;
    let mut v61: u8 = (v60 as u64 >> 1 as u64) as u8;
    let mut v62: u8 = (v61 as u64 ^ v60 as u64) as u8;
    *p0 = v42;
    *v1 = v2;
    *v3 = v49;
    *v4 = v39;
    *v5 = v35;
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
    let mut v79: u8 = ((v62 as u64) << 2 as u64)
        as u8;
    let mut v80: u8 = (v79 as u64 & 4 as u64 as u64)
        as u8;
    let mut v81: u8 = v50;
    let mut v82: u8 = (v80 as u64 | v81 as u64) as u8;
    let mut v83: u8 = (v82 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v84: u64 = v83 as u64;
    let mut v85: u64 = (if v55 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v86: u64 = v49 >> 56 as u64;
    let mut v87: u64 = v86 & 128 as u64 as u64;
    let mut v88: u64 = v54 >> 52 as u64;
    let mut v89: u64 = v88 & 2048 as u64 as u64;
    let mut v90: u64 = v87 | v85;
    let mut v91: u64 = v90 | v89;
    let mut v92: u64 = v91 | v84;
    *v28 = v92;
    *v29 = 2245 as u64 as u64;
    let mut v95: u64 = v49.wrapping_sub(p1);
    return v95;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260057(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = v8
        .wrapping_add(18446744073709550576 as u64 as u64);
    prefix_write_sized::<8>(ctx, v29, v12);
    let mut v31: u64 = v8
        .wrapping_add(18446744073709551264 as u64 as u64);
    prefix_write_sized::<8>(ctx, v31, v14);
    let mut v33: u64 = v0 << 32 as u64;
    let mut v34: u64 = v33
        .wrapping_add(17596481011712 as u64 as u64);
    let mut v35: u64 = (v34 as i64 >> 30 as u64)
        as u64;
    let mut v36: u64 = v18.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(2490455 as u64 as u64);
    let mut v41: u64 = v40.wrapping_add(v39);
    let mut v42: u64 = v8
        .wrapping_add(18446744073709551080 as u64 as u64);
    let mut v43: u64 = prefix_read_sized::<8>(ctx, v42);
    let mut v44: u64 = p1
        .wrapping_add(2490512 as u64 as u64);
    let mut v45: u64 = v41.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v44;
    *v2 = 0 as u64 as u64;
    *v3 = v41;
    *v4 = v5;
    *v6 = v43;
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
    *v27 = 68 as u64 as u64;
    *v28 = 2245 as u64 as u64;
    return v45;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260090(ctx: *mut super::prefix_context, 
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
    let mut v27: u64 = v22.wrapping_add(v4);
    let mut v28: u64 = prefix_read_sized::<1>(ctx, v27);
    let mut v29: u64 = v6.wrapping_add(v4);
    let mut v30: u64 = v28 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v29, v30);
    let mut v32: u64 = v27.wrapping_add(1 as u64 as u64);
    let mut v33: u64 = prefix_read_sized::<1>(ctx, v32);
    let mut v34: u64 = v29.wrapping_add(1 as u64 as u64);
    let mut v35: u64 = v33 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v34, v35);
    let mut v37: u64 = v27.wrapping_add(2 as u64 as u64);
    let mut v38: u64 = prefix_read_sized::<1>(ctx, v37);
    let mut v39: u64 = v29.wrapping_add(2 as u64 as u64);
    let mut v40: u64 = v38 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v39, v40);
    let mut v42: u64 = v27.wrapping_add(3 as u64 as u64);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v29.wrapping_add(3 as u64 as u64);
    let mut v45: u64 = v43 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v44, v45);
    let mut v47: u8 = ((v4 == 60 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v49: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v50: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v51: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v52: u64 = v47 as u64;
    let mut v53: u64 = (if v47 as i32 != 0 {
        4106 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v54: u64 = v53.wrapping_add(v0);
    let mut v55: u64 = v54 & 4294967295 as u64 as u64;
    let mut v56: u64 = v0.wrapping_add(v52);
    let mut v57: u64 = v56 << 32 as u64;
    let mut v58: u64 = v57
        .wrapping_add(17613660880896 as u64 as u64);
    let mut v59: u64 = (v58 as i64 >> 30 as u64)
        as u64;
    let mut v60: u64 = v18.wrapping_add(v59);
    let mut v61: u64 = prefix_read_sized::<4>(ctx, v60);
    let mut v62: u64 = v61 << 32 as u64;
    let mut v63: u64 = (v62 as i64 >> 32 as u64)
        as u64;
    let mut v64: u64 = v63.wrapping_add(v2);
    let mut v65: u64 = v4.wrapping_add(4 as u64 as u64);
    let mut v66: u8 = ((v4
        > 18446744073709551611 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v67: u64 = v4
        ^ 18446744073709551615 as u64 as u64;
    let mut v68: u64 = v65 & v67;
    let mut v69: u8 = ((v65 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v70: u8 = v65 as u8;
    let mut v71: u8 = (v70 as u64 >> 4 as u64) as u8;
    let mut v72: u8 = (v71 as u64 ^ v70 as u64) as u8;
    let mut v73: u8 = (v72 as u64 >> 2 as u64) as u8;
    let mut v74: u8 = (v73 as u64 ^ v72 as u64) as u8;
    let mut v75: u8 = (v74 as u64 >> 1 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ v74 as u64) as u8;
    *p0 = v55;
    *v1 = v2;
    *v3 = v65;
    *v51 = v64;
    *v50 = v52;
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
    let mut v93: u8 = ((v76 as u64) << 2 as u64)
        as u8;
    let mut v94: u8 = (v93 as u64 & 4 as u64 as u64)
        as u8;
    let mut v95: u8 = v66;
    let mut v96: u8 = (v94 as u64 | v95 as u64) as u8;
    let mut v97: u8 = (v96 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = (if v69 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v100: u64 = v65 >> 56 as u64;
    let mut v101: u64 = v100 & 128 as u64 as u64;
    let mut v102: u64 = v68 >> 52 as u64;
    let mut v103: u64 = v102 & 2048 as u64 as u64;
    let mut v104: u64 = v101 | v99;
    let mut v105: u64 = v104 | v103;
    let mut v106: u64 = v105 | v98;
    *v49 = v106;
    *v48 = 2245 as u64 as u64;
    let mut v109: u64 = v64.wrapping_sub(p1);
    return v109;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2600e5(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709550880 as u64 as u64);
    prefix_write_sized::<8>(ctx, v31, v24);
    let mut v33: u64 = v22.wrapping_add(40 as u64 as u64);
    let mut v34: u64 = prefix_read_sized::<1>(ctx, v33);
    let mut v35: u64 = v22.wrapping_add(43 as u64 as u64);
    let mut v36: u64 = prefix_read_sized::<1>(ctx, v35);
    let mut v37: u64 = v5
        & 18446744073709551360 as u64 as u64;
    let mut v38: u64 = v36 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v33, v38);
    let mut v40: u64 = v34 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v35, v40);
    let mut v42: u64 = v22.wrapping_add(41 as u64 as u64);
    let mut v43: u64 = prefix_read_sized::<2>(ctx, v42);
    let mut v44: u16 = v43 as u16;
    let mut v45: u16 = v44.swap_bytes() as u16;
    let mut v46: u64 = v45 as u64;
    prefix_write_sized::<2>(ctx, v42, v46);
    let mut v48: u64 = v22.wrapping_add(44 as u64 as u64);
    let mut v49: u64 = prefix_read_sized::<1>(ctx, v48);
    let mut v50: u64 = v22.wrapping_add(47 as u64 as u64);
    let mut v51: u64 = prefix_read_sized::<1>(ctx, v50);
    let mut v52: u64 = v51 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v48, v52);
    let mut v54: u64 = v49 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v50, v54);
    let mut v56: u64 = v22.wrapping_add(45 as u64 as u64);
    let mut v57: u64 = prefix_read_sized::<2>(ctx, v56);
    let mut v58: u16 = v57 as u16;
    let mut v59: u16 = v58.swap_bytes() as u16;
    let mut v60: u64 = v59 as u64;
    prefix_write_sized::<2>(ctx, v56, v60);
    let mut v62: u64 = v22.wrapping_add(48 as u64 as u64);
    let mut v63: u64 = prefix_read_sized::<1>(ctx, v62);
    let mut v64: u64 = v22.wrapping_add(51 as u64 as u64);
    let mut v65: u64 = prefix_read_sized::<1>(ctx, v64);
    let mut v66: u64 = v65 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v62, v66);
    let mut v68: u64 = v63 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v64, v68);
    let mut v70: u64 = v22.wrapping_add(49 as u64 as u64);
    let mut v71: u64 = prefix_read_sized::<2>(ctx, v70);
    let mut v72: u16 = v71 as u16;
    let mut v73: u16 = v72.swap_bytes() as u16;
    let mut v74: u64 = v73 as u64;
    prefix_write_sized::<2>(ctx, v70, v74);
    let mut v76: u64 = v22.wrapping_add(52 as u64 as u64);
    let mut v77: u64 = prefix_read_sized::<1>(ctx, v76);
    let mut v78: u64 = v22.wrapping_add(55 as u64 as u64);
    let mut v79: u64 = prefix_read_sized::<1>(ctx, v78);
    let mut v80: u64 = v79 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v76, v80);
    let mut v82: u64 = v77 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v78, v82);
    let mut v84: u64 = v22.wrapping_add(53 as u64 as u64);
    let mut v85: u64 = prefix_read_sized::<2>(ctx, v84);
    let mut v86: u16 = v85 as u16;
    let mut v87: u16 = v86.swap_bytes() as u16;
    let mut v88: u64 = v87 as u64;
    prefix_write_sized::<2>(ctx, v84, v88);
    let mut v90: u64 = v22.wrapping_add(56 as u64 as u64);
    let mut v91: u64 = prefix_read_sized::<1>(ctx, v90);
    let mut v92: u64 = v22.wrapping_add(59 as u64 as u64);
    let mut v93: u64 = prefix_read_sized::<1>(ctx, v92);
    let mut v94: u64 = v93 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v90, v94);
    let mut v96: u64 = v91 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v92, v96);
    let mut v98: u64 = v22.wrapping_add(57 as u64 as u64);
    let mut v99: u64 = prefix_read_sized::<2>(ctx, v98);
    let mut v100: u16 = v99 as u16;
    let mut v101: u16 = v100.swap_bytes() as u16;
    let mut v102: u64 = v101 as u64;
    prefix_write_sized::<2>(ctx, v98, v102);
    let mut v104: u64 = v22
        .wrapping_add(60 as u64 as u64);
    let mut v105: u64 = prefix_read_sized::<1>(ctx, v104);
    let mut v106: u64 = v22
        .wrapping_add(63 as u64 as u64);
    let mut v107: u64 = prefix_read_sized::<1>(ctx, v106);
    let mut v108: u64 = v107 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v104, v108);
    let mut v110: u64 = v105 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v106, v110);
    let mut v112: u64 = v22
        .wrapping_add(61 as u64 as u64);
    let mut v113: u64 = prefix_read_sized::<2>(ctx, v112);
    let mut v114: u16 = v113 as u16;
    let mut v115: u16 = v114.swap_bytes() as u16;
    let mut v116: u64 = v115 as u64;
    prefix_write_sized::<2>(ctx, v112, v116);
    let mut v118: u64 = v22
        .wrapping_add(64 as u64 as u64);
    let mut v119: u64 = prefix_read_sized::<1>(ctx, v118);
    let mut v120: u64 = v22
        .wrapping_add(67 as u64 as u64);
    let mut v121: u64 = prefix_read_sized::<1>(ctx, v120);
    let mut v122: u64 = v121 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v118, v122);
    let mut v124: u64 = v119 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v120, v124);
    let mut v126: u64 = v22
        .wrapping_add(65 as u64 as u64);
    let mut v127: u64 = prefix_read_sized::<2>(ctx, v126);
    let mut v128: u16 = v127 as u16;
    let mut v129: u16 = v128.swap_bytes() as u16;
    let mut v130: u64 = v129 as u64;
    prefix_write_sized::<2>(ctx, v126, v130);
    let mut v132: u64 = v22
        .wrapping_add(68 as u64 as u64);
    let mut v133: u64 = prefix_read_sized::<1>(ctx, v132);
    let mut v134: u64 = v22
        .wrapping_add(71 as u64 as u64);
    let mut v135: u64 = prefix_read_sized::<1>(ctx, v134);
    let mut v136: u64 = v135 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v132, v136);
    let mut v138: u64 = v133 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v134, v138);
    let mut v140: u64 = v22
        .wrapping_add(69 as u64 as u64);
    let mut v141: u64 = prefix_read_sized::<2>(ctx, v140);
    let mut v142: u16 = v141 as u16;
    let mut v143: u16 = v142.swap_bytes() as u16;
    let mut v144: u64 = v143 as u64;
    prefix_write_sized::<2>(ctx, v140, v144);
    let mut v146: u64 = v22
        .wrapping_add(72 as u64 as u64);
    let mut v147: u64 = prefix_read_sized::<1>(ctx, v146);
    let mut v148: u64 = v22
        .wrapping_add(75 as u64 as u64);
    let mut v149: u64 = prefix_read_sized::<1>(ctx, v148);
    let mut v150: u64 = v149 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v146, v150);
    let mut v152: u64 = v147 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v148, v152);
    let mut v154: u64 = v22
        .wrapping_add(73 as u64 as u64);
    let mut v155: u64 = prefix_read_sized::<2>(ctx, v154);
    let mut v156: u16 = v155 as u16;
    let mut v157: u16 = v156.swap_bytes() as u16;
    let mut v158: u64 = v157 as u64;
    prefix_write_sized::<2>(ctx, v154, v158);
    let mut v160: u64 = v22
        .wrapping_add(76 as u64 as u64);
    let mut v161: u64 = prefix_read_sized::<1>(ctx, v160);
    let mut v162: u64 = v22
        .wrapping_add(79 as u64 as u64);
    let mut v163: u64 = prefix_read_sized::<1>(ctx, v162);
    let mut v164: u64 = v163 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v160, v164);
    let mut v166: u64 = v161 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v162, v166);
    let mut v168: u64 = v22
        .wrapping_add(77 as u64 as u64);
    let mut v169: u64 = prefix_read_sized::<2>(ctx, v168);
    let mut v170: u16 = v169 as u16;
    let mut v171: u16 = v170.swap_bytes() as u16;
    let mut v172: u64 = v171 as u64;
    prefix_write_sized::<2>(ctx, v168, v172);
    let mut v174: u64 = v22
        .wrapping_add(80 as u64 as u64);
    let mut v175: u64 = prefix_read_sized::<1>(ctx, v174);
    let mut v176: u64 = v22
        .wrapping_add(83 as u64 as u64);
    let mut v177: u64 = prefix_read_sized::<1>(ctx, v176);
    let mut v178: u64 = v177 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v174, v178);
    let mut v180: u64 = v175 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v176, v180);
    let mut v182: u64 = v22
        .wrapping_add(81 as u64 as u64);
    let mut v183: u64 = prefix_read_sized::<2>(ctx, v182);
    let mut v184: u16 = v183 as u16;
    let mut v185: u16 = v184.swap_bytes() as u16;
    let mut v186: u64 = v185 as u64;
    prefix_write_sized::<2>(ctx, v182, v186);
    let mut v188: u64 = v22
        .wrapping_add(84 as u64 as u64);
    let mut v189: u64 = prefix_read_sized::<1>(ctx, v188);
    let mut v190: u64 = v22
        .wrapping_add(87 as u64 as u64);
    let mut v191: u64 = prefix_read_sized::<1>(ctx, v190);
    let mut v192: u64 = v191 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v188, v192);
    let mut v194: u64 = v189 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v190, v194);
    let mut v196: u64 = v22
        .wrapping_add(85 as u64 as u64);
    let mut v197: u64 = prefix_read_sized::<2>(ctx, v196);
    let mut v198: u16 = v197 as u16;
    let mut v199: u16 = v198.swap_bytes() as u16;
    let mut v200: u64 = v199 as u64;
    prefix_write_sized::<2>(ctx, v196, v200);
    let mut v202: u64 = v22
        .wrapping_add(88 as u64 as u64);
    let mut v203: u64 = prefix_read_sized::<1>(ctx, v202);
    let mut v204: u64 = v22
        .wrapping_add(91 as u64 as u64);
    let mut v205: u64 = prefix_read_sized::<1>(ctx, v204);
    let mut v206: u64 = v205 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v202, v206);
    let mut v208: u64 = v203 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v204, v208);
    let mut v210: u64 = v22
        .wrapping_add(89 as u64 as u64);
    let mut v211: u64 = prefix_read_sized::<2>(ctx, v210);
    let mut v212: u16 = v211 as u16;
    let mut v213: u16 = v212.swap_bytes() as u16;
    let mut v214: u64 = v213 as u64;
    prefix_write_sized::<2>(ctx, v210, v214);
    let mut v216: u64 = v22
        .wrapping_add(92 as u64 as u64);
    let mut v217: u64 = prefix_read_sized::<1>(ctx, v216);
    let mut v218: u64 = v22
        .wrapping_add(95 as u64 as u64);
    let mut v219: u64 = prefix_read_sized::<1>(ctx, v218);
    let mut v220: u64 = v219 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v216, v220);
    let mut v222: u64 = v217 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v218, v222);
    let mut v224: u64 = v22
        .wrapping_add(93 as u64 as u64);
    let mut v225: u64 = prefix_read_sized::<2>(ctx, v224);
    let mut v226: u16 = v225 as u16;
    let mut v227: u16 = v226.swap_bytes() as u16;
    let mut v228: u64 = v227 as u64;
    prefix_write_sized::<2>(ctx, v224, v228);
    let mut v230: u64 = v22
        .wrapping_add(96 as u64 as u64);
    let mut v231: u64 = prefix_read_sized::<1>(ctx, v230);
    let mut v232: u64 = v22
        .wrapping_add(99 as u64 as u64);
    let mut v233: u64 = prefix_read_sized::<1>(ctx, v232);
    let mut v234: u64 = v233 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v230, v234);
    let mut v236: u64 = v231 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v232, v236);
    let mut v238: u64 = v22
        .wrapping_add(97 as u64 as u64);
    let mut v239: u64 = prefix_read_sized::<2>(ctx, v238);
    let mut v240: u16 = v239 as u16;
    let mut v241: u16 = v240.swap_bytes() as u16;
    let mut v242: u64 = v241 as u64;
    prefix_write_sized::<2>(ctx, v238, v242);
    let mut v244: u64 = v0
        .wrapping_add(4294967195 as u64 as u64);
    let mut v245: u64 = v244 & 4294967295 as u64 as u64;
    let mut v246: u64 = v11
        .wrapping_add(18446744073709551536 as u64 as u64);
    prefix_write_sized::<4>(ctx, v246, v245);
    let mut v248: u64 = v22
        .wrapping_add(100 as u64 as u64);
    let mut v249: u64 = prefix_read_sized::<1>(ctx, v248);
    let mut v250: u64 = v22
        .wrapping_add(103 as u64 as u64);
    let mut v251: u64 = prefix_read_sized::<1>(ctx, v250);
    let mut v252: u64 = v251 & 255 as u64 as u64;
    let mut v253: u64 = v252 | v37;
    prefix_write_sized::<1>(ctx, v248, v252);
    let mut v255: u64 = v249 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v250, v255);
    let mut v257: u64 = v22
        .wrapping_add(101 as u64 as u64);
    let mut v258: u64 = prefix_read_sized::<2>(ctx, v257);
    let mut v259: u16 = v258 as u16;
    let mut v260: u16 = v259.swap_bytes() as u16;
    let mut v261: u64 = v260 as u64;
    prefix_write_sized::<2>(ctx, v257, v261);
    let mut v263: u64 = v22
        .wrapping_add(104 as u64 as u64);
    let mut v264: u64 = v11
        .wrapping_add(18446744073709551056 as u64 as u64);
    prefix_write_sized::<8>(ctx, v264, v263);
    let mut v266: u64 = v0 << 32 as u64;
    let mut v267: u64 = (v266 as i64 >> 30 as u64)
        as u64;
    let mut v268: u64 = v20.wrapping_add(v267);
    let mut v269: u64 = prefix_read_sized::<4>(ctx, v268);
    let mut v270: u64 = v269 << 32 as u64;
    let mut v271: u64 = (v270 as i64 >> 32 as u64)
        as u64;
    let mut v272: u64 = p1
        .wrapping_add(2490597 as u64 as u64);
    let mut v273: u64 = v271.wrapping_add(v272);
    let mut v274: u8 = ((v273 < v271) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v275: u64 = (18446744073707061018 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v276: u64 = v275 ^ v271;
    let mut v277: u64 = v273 ^ v271;
    let mut v278: u64 = v277 & v276;
    let mut v279: u8 = ((v273 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v280: u8 = v273 as u8;
    let mut v281: u8 = (v280 as u64 >> 4 as u64)
        as u8;
    let mut v282: u8 = (v281 as u64 ^ v280 as u64) as u8;
    let mut v283: u8 = (v282 as u64 >> 2 as u64)
        as u8;
    let mut v284: u8 = (v283 as u64 ^ v282 as u64) as u8;
    let mut v285: u8 = (v284 as u64 >> 1 as u64)
        as u8;
    let mut v286: u8 = (v285 as u64 ^ v284 as u64) as u8;
    let mut v287: u64 = p1
        .wrapping_add(2513529 as u64 as u64);
    let mut v288: u64 = v11
        .wrapping_add(18446744073709551232 as u64 as u64);
    prefix_write_sized::<8>(ctx, v288, v287);
    let mut v290: u64 = v11
        .wrapping_add(18446744073709551104 as u64 as u64);
    let mut v291: u64 = prefix_read_sized::<8>(ctx, v290);
    let mut v292: u64 = v273.wrapping_sub(p1);
    *p0 = v273;
    *v1 = v2;
    *v3 = v287;
    *v4 = v253;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v291;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    let mut v309: u8 = ((v286 as u64) << 2 as u64)
        as u8;
    let mut v310: u8 = (v309 as u64
        & 4 as u64 as u64) as u8;
    let mut v311: u8 = v274;
    let mut v312: u8 = (v310 as u64 | v311 as u64) as u8;
    let mut v313: u8 = (v312 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v314: u64 = v313 as u64;
    let mut v315: u64 = (if v279 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v316: u64 = v273 >> 56 as u64;
    let mut v317: u64 = v316 & 128 as u64 as u64;
    let mut v318: u64 = v278 >> 52 as u64;
    let mut v319: u64 = v318 & 2048 as u64 as u64;
    let mut v320: u64 = v317 | v315;
    let mut v321: u64 = v320 | v319;
    let mut v322: u64 = v321 | v314;
    *v29 = v322;
    *v30 = 2245 as u64 as u64;
    return v292;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2602d8(ctx: *mut super::prefix_context, 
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
    let mut v16: u64 = *v15;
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
    let mut v22: u64 = prefix_read_sized::<4>(ctx, v19);
    let mut v23: u32 = v22 as u32;
    let mut v24: u64 = v22 & 4294967295 as u64 as u64;
    let mut v25: u64 = v19.wrapping_add(4 as u64 as u64);
    let mut v26: u64 = prefix_read_sized::<4>(ctx, v25);
    let mut v27: u32 = v26 as u32;
    let mut v28: u64 = v26 & 4294967295 as u64 as u64;
    let mut v29: u64 = v19.wrapping_add(8 as u64 as u64);
    let mut v30: u64 = prefix_read_sized::<4>(ctx, v29);
    let mut v31: u32 = v30 as u32;
    let mut v32: u64 = v30 & 4294967295 as u64 as u64;
    let mut v33: u64 = v6
        .wrapping_add(18446744073709551336 as u64 as u64);
    prefix_write_sized::<8>(ctx, v33, v19);
    let mut v35: u64 = v19.wrapping_add(12 as u64 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u64 = v36 & 4294967295 as u64 as u64;
    let mut v39: u64 = v11.wrapping_add(32 as u64 as u64);
    let mut v40: u64 = prefix_read_sized::<4>(ctx, v39);
    let mut v41: u32 = v40 as u32;
    let mut v42: u64 = v40 & 4294967295 as u64 as u64;
    let mut v43: u64 = v11.wrapping_add(48 as u64 as u64);
    let mut v44: u64 = prefix_read_sized::<4>(ctx, v43);
    let mut v45: u64 = v44 & 4294967295 as u64 as u64;
    let mut v46: u32 = ((v37 as u64) << 1 as u64)
        as u32;
    let mut v47: u32 = (v46 as u64)
        .wrapping_add(4294967294 as u64 as u64) as u32;
    let mut v48: u32 = (v47 as u64
        & 2937916318 as u64 as u64) as u32;
    let mut v49: u32 = (v37 as u64)
        .wrapping_add(1468958158 as u64 as u64) as u32;
    let mut v50: u32 = (v49 as u64).wrapping_sub(v48 as u64) as u32;
    let mut v51: u32 = (v27 as u64 ^ v31 as u64) as u32;
    let mut v52: u32 = (v51 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v53: u32 = (v37 as u64).wrapping_add(v52 as u64) as u32;
    let mut v54: u32 = ((v53 as u64) << 1 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        & 1215403940 as u64 as u64) as u32;
    let mut v56: u32 = (v53 as u64)
        .wrapping_add(607701970 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64).wrapping_sub(v55 as u64) as u32;
    let mut v58: u32 = (v57 as u64 ^ v27 as u64) as u32;
    let mut v59: u32 = (v58 as u64
        ^ 607701970 as u64 as u64) as u32;
    let mut v60: u32 = (v59 as u64).wrapping_add(v41 as u64) as u32;
    let mut v61: u64 = v6
        .wrapping_add(18446744073709551472 as u64 as u64);
    prefix_write_sized::<8>(ctx, v61, v42);
    let mut v63: u32 = (v60 as u64
        ^ 2144118842 as u64 as u64) as u32;
    let mut v64: u32 = (v37 as u64 ^ v31 as u64) as u32;
    let mut v65: u64 = v6
        .wrapping_add(18446744073709551352 as u64 as u64);
    prefix_write_sized::<4>(ctx, v65, v24);
    let mut v67: u32 = ((v60 as u64) << 1 as u64)
        as u32;
    let mut v68: u32 = (v67 as u64
        & 4288237684 as u64 as u64) as u32;
    let mut v69: u32 = (v23 as u64)
        .wrapping_add(2369886620 as u64 as u64) as u32;
    let mut v70: u32 = (v69 as u64).wrapping_add(v63 as u64) as u32;
    let mut v71: u32 = (v70 as u64).wrapping_add(v68 as u64) as u32;
    let mut v72: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v71 as u64
    } else {
        (v71 as u64)
            << (30 as u64 & 31 as u64)
            | v71 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v73: u32 = (v64 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v74: u32 = (v73 as u64
        ^ 1207811935 as u64 as u64) as u32;
    let mut v75: u32 = (v72 as u64).wrapping_add(v27 as u64) as u32;
    let mut v76: u32 = ((v73 as u64) << 1 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64
        & 2415623870 as u64 as u64) as u32;
    let mut v78: u32 = (v50 as u64 ^ v75 as u64) as u32;
    let mut v79: u32 = (v78 as u64
        ^ 1468958159 as u64 as u64) as u32;
    let mut v80: u32 = ((v79 as u64) << 1 as u64)
        as u32;
    let mut v81: u32 = (v80 as u64
        & 2824325126 as u64 as u64) as u32;
    let mut v82: u32 = (v79 as u64)
        .wrapping_add(1412162563 as u64 as u64) as u32;
    let mut v83: u32 = (v82 as u64).wrapping_sub(v81 as u64) as u32;
    let mut v84: u64 = v6
        .wrapping_add(18446744073709551216 as u64 as u64);
    prefix_write_sized::<8>(ctx, v84, v28);
    let mut v86: u64 = v30.wrapping_add(v26);
    let mut v87: u64 = v6
        .wrapping_add(18446744073709551512 as u64 as u64);
    prefix_write_sized::<4>(ctx, v87, v45);
    let mut v89: u64 = v86.wrapping_add(v44);
    let mut v90: u32 = v89 as u32;
    let mut v91: u32 = (v74 as u64)
        .wrapping_add(1116705422 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v90 as u64) as u32;
    let mut v93: u32 = (v92 as u64).wrapping_add(v77 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_add(v75 as u64) as u32;
    let mut v95: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v94 as u64
    } else {
        (v94 as u64)
            << (14 as u64 & 31 as u64)
            | v94 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v96: u32 = (v95 as u64).wrapping_add(v31 as u64) as u32;
    let mut v97: u32 = (v83 as u64
        ^ 2882804732 as u64 as u64) as u32;
    let mut v98: u32 = (v96 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v99: u32 = (v98 as u64).wrapping_add(v97 as u64) as u32;
    let mut v100: u32 = ((v75 as u64) << 1 as u64)
        as u32;
    let mut v101: u32 = (v100 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v102: u32 = (v101 as u64
        & 2568503024 as u64 as u64) as u32;
    let mut v103: u32 = (v99 as u64
        ^ 3149921279 as u64 as u64) as u32;
    let mut v104: u64 = v6
        .wrapping_add(18446744073709551240 as u64 as u64);
    prefix_write_sized::<8>(ctx, v104, v32);
    let mut v106: u64 = v11
        .wrapping_add(56 as u64 as u64);
    let mut v107: u64 = prefix_read_sized::<4>(ctx, v106);
    let mut v108: u32 = v107 as u32;
    let mut v109: u64 = v107 & 4294967295 as u64 as u64;
    let mut v110: u32 = ((v99 as u64) << 1 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        & 2004875262 as u64 as u64) as u32;
    let mut v112: u32 = (v31 as u64)
        .wrapping_add(4270925769 as u64 as u64) as u32;
    let mut v113: u32 = (v112 as u64).wrapping_sub(v37 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64).wrapping_add(v108 as u64)
        as u32;
    let mut v115: u32 = (v114 as u64).wrapping_add(v103 as u64)
        as u32;
    let mut v116: u32 = (v115 as u64).wrapping_add(v111 as u64)
        as u32;
    let mut v117: u32 = ((v96 as u64) << 1 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v119: u32 = (v118 as u64
        & 4697560 as u64 as u64) as u32;
    let mut v120: u32 = (v75 as u64)
        .wrapping_add(1284251513 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64).wrapping_sub(v102 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64 ^ v96 as u64) as u32;
    let mut v123: u32 = (v122 as u64
        ^ 1284251512 as u64 as u64) as u32;
    let mut v124: u32 = ((v123 as u64) << 1 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 831741162 as u64 as u64) as u32;
    let mut v126: u32 = (v123 as u64)
        .wrapping_add(415870581 as u64 as u64) as u32;
    let mut v127: u32 = (v126 as u64).wrapping_sub(v125 as u64)
        as u32;
    let mut v128: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v116 as u64
    } else {
        (v116 as u64)
            << (31 as u64 & 31 as u64)
            | v116 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v129: u32 = (v128 as u64).wrapping_add(v37 as u64)
        as u32;
    let mut v130: u64 = v129 as u64;
    let mut v131: u32 = (v127 as u64
        ^ 3879096714 as u64 as u64) as u32;
    let mut v132: u32 = (v131 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64).wrapping_add(v129 as u64)
        as u32;
    let mut v134: u32 = (v133 as u64
        ^ 670402334 as u64 as u64) as u32;
    let mut v135: u64 = v11
        .wrapping_add(40 as u64 as u64);
    let mut v136: u64 = prefix_read_sized::<4>(ctx, v135);
    let mut v137: u32 = v136 as u32;
    let mut v138: u64 = v136 & 4294967295 as u64 as u64;
    let mut v139: u64 = v6
        .wrapping_add(18446744073709551368 as u64 as u64);
    prefix_write_sized::<8>(ctx, v139, v38);
    let mut v141: u64 = v6
        .wrapping_add(18446744073709551416 as u64 as u64);
    prefix_write_sized::<8>(ctx, v141, v138);
    let mut v143: u32 = ((v133 as u64) << 1 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64
        & 1340804668 as u64 as u64) as u32;
    let mut v145: u32 = (v37 as u64)
        .wrapping_add(2719327854 as u64 as u64) as u32;
    let mut v146: u32 = (v145 as u64).wrapping_add(v137 as u64)
        as u32;
    let mut v147: u32 = (v146 as u64).wrapping_sub(v75 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64).wrapping_add(v144 as u64)
        as u32;
    let mut v150: u32 = (v96 as u64)
        .wrapping_add(2348781 as u64 as u64) as u32;
    let mut v151: u32 = (v150 as u64).wrapping_sub(v119 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64 ^ v129 as u64) as u32;
    let mut v153: u32 = (v152 as u64
        ^ 2348780 as u64 as u64) as u32;
    let mut v154: u32 = ((v153 as u64) << 1 as u64)
        as u32;
    let mut v155: u32 = (v154 as u64
        & 2440421998 as u64 as u64) as u32;
    let mut v156: u32 = (v153 as u64)
        .wrapping_add(1220210999 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64).wrapping_sub(v155 as u64)
        as u32;
    let mut v158: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v149 as u64
    } else {
        (v149 as u64)
            << (16 as u64 & 31 as u64)
            | v149 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v159: u32 = (v158 as u64).wrapping_add(v75 as u64)
        as u32;
    let mut v160: u64 = v159 as u64;
    let mut v161: u32 = (v157 as u64 ^ v159 as u64) as u32;
    let mut v162: u32 = (v161 as u64
        ^ 1220210999 as u64 as u64) as u32;
    let mut v163: u32 = ((v162 as u64) << 1 as u64)
        as u32;
    let mut v164: u32 = (v163 as u64
        & 957643576 as u64 as u64) as u32;
    let mut v165: u32 = (v162 as u64)
        .wrapping_add(478821788 as u64 as u64) as u32;
    let mut v166: u32 = (v165 as u64).wrapping_sub(v164 as u64)
        as u32;
    let mut v167: u32 = (v166 as u64
        ^ 478821788 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64).wrapping_add(v96 as u64)
        as u32;
    let mut v169: u32 = (v168 as u64
        ^ 3484628991 as u64 as u64) as u32;
    let mut v170: u64 = v11.wrapping_add(4 as u64 as u64);
    let mut v171: u64 = prefix_read_sized::<4>(ctx, v170);
    let mut v172: u32 = v171 as u32;
    let mut v173: u64 = v171 & 4294967295 as u64 as u64;
    let mut v174: u32 = ((v168 as u64) << 1 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64
        & 2674290686 as u64 as u64) as u32;
    let mut v176: u32 = (v172 as u64)
        .wrapping_add(3740613443 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64).wrapping_add(v75 as u64)
        as u32;
    let mut v178: u32 = (v177 as u64).wrapping_add(v169 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64).wrapping_add(v175 as u64)
        as u32;
    let mut v180: u32 = (v159 as u64 ^ v129 as u64) as u32;
    let mut v181: u32 = ((v180 as u64) << 1 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64
        & 3039451340 as u64 as u64) as u32;
    let mut v183: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v179 as u64
    } else {
        (v179 as u64)
            << (30 as u64 & 31 as u64)
            | v179 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v184: u32 = (v180 as u64)
        .wrapping_add(1519725670 as u64 as u64) as u32;
    let mut v185: u32 = (v184 as u64).wrapping_sub(v182 as u64)
        as u32;
    let mut v186: u32 = (v183 as u64).wrapping_add(v96 as u64)
        as u32;
    let mut v187: u32 = ((v186 as u64) << 1 as u64)
        as u32;
    let mut v188: u32 = (v187 as u64
        & 1684780966 as u64 as u64) as u32;
    let mut v189: u32 = (v186 as u64).wrapping_sub(v188 as u64)
        as u32;
    let mut v190: u32 = ((v159 as u64) << 1 as u64)
        as u32;
    let mut v191: u32 = (v190 as u64)
        .wrapping_add(4294967294 as u64 as u64) as u32;
    let mut v192: u32 = (v191 as u64
        & 2640093684 as u64 as u64) as u32;
    let mut v193: u32 = (v189 as u64)
        .wrapping_add(842390483 as u64 as u64) as u32;
    let mut v194: u64 = v193 as u64;
    let mut v195: u32 = (v185 as u64 ^ v193 as u64) as u32;
    let mut v196: u32 = (v195 as u64
        ^ 2539587658 as u64 as u64) as u32;
    let mut v197: u64 = v6
        .wrapping_add(18446744073709551528 as u64 as u64);
    prefix_write_sized::<4>(ctx, v197, v109);
    let mut v199: u32 = (v108 as u64)
        .wrapping_add(1783405178 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_add(v96 as u64)
        as u32;
    let mut v201: u32 = (v200 as u64).wrapping_sub(v129 as u64)
        as u32;
    let mut v202: u32 = (v201 as u64).wrapping_add(v196 as u64)
        as u32;
    let mut v203: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v202 as u64
    } else {
        (v202 as u64)
            << (14 as u64 & 31 as u64)
            | v202 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_add(v129 as u64)
        as u32;
    let mut v205: u64 = v204 as u64;
    let mut v206: u32 = ((v204 as u64) << 2 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64
        & 2028564220 as u64 as u64) as u32;
    let mut v208: u32 = ((v204 as u64) << 1 as u64)
        as u32;
    let mut v209: u32 = (v208 as u64)
        .wrapping_add(506132664 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64).wrapping_sub(v207 as u64)
        as u32;
    let mut v211: u32 = (v159 as u64)
        .wrapping_add(1320046841 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v192 as u64)
        as u32;
    let mut v213: u32 = (v212 as u64 ^ v193 as u64) as u32;
    let mut v214: u32 = (v213 as u64
        ^ 2204398806 as u64 as u64) as u32;
    let mut v215: u32 = (v214 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64).wrapping_add(v204 as u64)
        as u32;
    let mut v217: u64 = v216 as u64;
    let mut v218: u32 = (v210 as u64)
        .wrapping_add(508149447 as u64 as u64) as u32;
    let mut v219: u32 = (v218 as u64
        & 3020858704 as u64 as u64) as u32;
    let mut v220: u32 = (v219 as u64
        ^ 3703266991 as u64 as u64) as u32;
    let mut v221: u32 = ((v210 as u64) << 1 as u64)
        as u32;
    let mut v222: u32 = (v221 as u64)
        .wrapping_add(1016298894 as u64 as u64) as u32;
    let mut v223: u32 = (v222 as u64
        & 1075659424 as u64 as u64) as u32;
    let mut v224: u32 = (v223 as u64
        ^ 1074348704 as u64 as u64) as u32;
    let mut v225: u32 = (v204 as u64)
        .wrapping_add(253066332 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64).wrapping_add(v220 as u64)
        as u32;
    let mut v227: u32 = (v226 as u64).wrapping_add(v224 as u64)
        as u32;
    let mut v228: u64 = v227 as u64;
    let mut v229: u32 = (v227 as u64)
        .wrapping_add(1840497999 as u64 as u64) as u32;
    let mut v230: u64 = v229 as u64;
    let mut v231: u32 = (v193 as u64
        ^ 842390483 as u64 as u64) as u32;
    let mut v232: u8 = ((v186 == v188) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v233: u8 = v231 as u8;
    let mut v234: u8 = (v233 as u64 >> 4 as u64)
        as u8;
    let mut v235: u8 = (v234 as u64 ^ v233 as u64) as u8;
    let mut v236: u8 = (v235 as u64 >> 2 as u64)
        as u8;
    let mut v237: u8 = (v236 as u64 ^ v235 as u64) as u8;
    let mut v238: u8 = (v237 as u64 >> 1 as u64)
        as u8;
    let mut v239: u8 = (v238 as u64 ^ v237 as u64) as u8;
    let mut v240: u64 = v231 as u64;
    let mut v241: u32 = (v231 as u64)
        .wrapping_add(4294967295 as u64 as u64) as u32;
    let mut v242: u64 = v241 as u64;
    *p0 = v230;
    *v0 = v240;
    *v1 = v217;
    *v2 = v194;
    *v3 = v242;
    *v4 = v205;
    *v5 = v6;
    *v7 = v8;
    *v9 = v173;
    *v10 = v130;
    *v12 = v160;
    *v13 = v11;
    *v14 = v42;
    *v15 = v16;
    *v17 = v228;
    *v18 = v109;
    let mut v259: u8 = ((v239 as u64) << 2 as u64)
        as u8;
    let mut v260: u8 = (v259 as u64
        & 4 as u64 as u64) as u8;
    let mut v261: u8 = (v260 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v262: u64 = v261 as u64;
    let mut v263: u64 = (if v232 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v264: u32 = (v193 as u64 >> 24 as u64)
        as u32;
    let mut v265: u32 = (v264 as u64
        & 128 as u64 as u64) as u32;
    let mut v266: u64 = v265 as u64;
    let mut v267: u64 = v263 | v266;
    let mut v268: u64 = v267 | v262;
    *v20 = v268;
    *v21 = 2245 as u64 as u64;
    return 2491841 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2605c1(ctx: *mut super::prefix_context, 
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
    let mut v32: u64 = v8 ^ 3221208958 as u64 as u64;
    let mut v33: u64 = v8 << 1 as u64;
    let mut v34: u64 = v33 & 2147450620 as u64 as u64;
    let mut v35: u64 = v34.wrapping_add(v32);
    let mut v36: u32 = v35 as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_add(1073758338 as u64 as u64) as u32;
    let mut v38: u64 = v4 ^ 3749636071 as u64 as u64;
    let mut v39: u32 = v19 as u32;
    let mut v40: u64 = v4 << 1 as u64;
    let mut v41: u64 = v40 & 3204304846 as u64 as u64;
    let mut v42: u64 = v41.wrapping_add(v38);
    let mut v43: u64 = v42.wrapping_add(v17);
    let mut v44: u64 = v43.wrapping_add(v19);
    let mut v45: u64 = v44.wrapping_add(v29);
    let mut v46: u32 = v45 as u32;
    let mut v47: u32 = (v46 as u64)
        .wrapping_add(1496437652 as u64 as u64) as u32;
    let mut v48: u32 = v0 as u32;
    let mut v49: u32 = (v37 as u64 & v48 as u64) as u32;
    let mut v50: u32 = (v37 as u64 | v48 as u64) as u32;
    let mut v51: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v52: u32 = (v51 as u64
        & 4062314502 as u64 as u64) as u32;
    let mut v53: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v47 as u64
    } else {
        (v47 as u64)
            << (31 as u64 & 31 as u64)
            | v47 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v54: u32 = (v50 as u64)
        .wrapping_add(2031157251 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64).wrapping_sub(v52 as u64) as u32;
    let mut v56: u32 = (v53 as u64).wrapping_add(v39 as u64) as u32;
    let mut v57: u32 = ((v56 as u64) << 1 as u64)
        as u32;
    let mut v58: u32 = (v57 as u64
        & 1898685912 as u64 as u64) as u32;
    let mut v59: u32 = (v56 as u64).wrapping_sub(v58 as u64) as u32;
    let mut v60: u32 = v6 as u32;
    let mut v61: u32 = (v59 as u64)
        .wrapping_add(949342956 as u64 as u64) as u32;
    let mut v62: u32 = (v49 as u64 ^ v60 as u64) as u32;
    let mut v63: u32 = (v62 as u64 ^ v55 as u64) as u32;
    let mut v64: u32 = (v63 as u64 ^ v61 as u64) as u32;
    let mut v65: u32 = (v64 as u64
        ^ 1940982076 as u64 as u64) as u32;
    let mut v66: u64 = v21.wrapping_add(16 as u64 as u64);
    let mut v67: u64 = prefix_read_sized::<4>(ctx, v66);
    let mut v68: u32 = v67 as u32;
    let mut v69: u64 = v67 & 4294967295 as u64 as u64;
    let mut v70: u64 = v11
        .wrapping_add(18446744073709551440 as u64 as u64);
    prefix_write_sized::<4>(ctx, v70, v69);
    let mut v72: u32 = (v65 as u64).wrapping_add(v68 as u64) as u32;
    let mut v73: u32 = ((v72 as u64) << 1 as u64)
        as u32;
    let mut v74: u32 = (v73 as u64
        & 365998250 as u64 as u64) as u32;
    let mut v75: u32 = (v72 as u64).wrapping_sub(v74 as u64) as u32;
    let mut v76: u32 = ((v75 as u64) << 1 as u64)
        as u32;
    let mut v77: u32 = (v76 as u64)
        .wrapping_add(365998250 as u64 as u64) as u32;
    let mut v78: u32 = (v77 as u64
        ^ 365998250 as u64 as u64) as u32;
    let mut v79: u32 = ((v78 as u64) << 1 as u64)
        as u32;
    let mut v80: u32 = (v79 as u64
        & 66172272 as u64 as u64) as u32;
    let mut v81: u32 = (v78 as u64).wrapping_sub(v80 as u64) as u32;
    let mut v82: u32 = (v81 as u64)
        .wrapping_add(301521593 as u64 as u64) as u32;
    let mut v83: u32 = (v75 as u64)
        .wrapping_add(182999125 as u64 as u64) as u32;
    let mut v84: u32 = (v82 as u64
        & 326232176 as u64 as u64) as u32;
    let mut v85: u32 = (v84 as u64
        ^ 1305427544 as u64 as u64) as u32;
    let mut v86: u32 = (v83 as u64
        ^ 2203102317 as u64 as u64) as u32;
    let mut v87: u32 = ((v81 as u64) << 1 as u64)
        as u32;
    let mut v88: u32 = (v87 as u64)
        .wrapping_add(603043186 as u64 as u64) as u32;
    let mut v89: u32 = (v88 as u64
        & 543408320 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64
        ^ 543260736 as u64 as u64) as u32;
    let mut v91: u32 = (v86 as u64)
        .wrapping_add(2738882968 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v85 as u64) as u32;
    let mut v93: u32 = (v92 as u64).wrapping_add(v90 as u64) as u32;
    let mut v94: u32 = v27 as u32;
    let mut v95: u32 = ((v94 as u64) << 1 as u64)
        as u32;
    let mut v96: u32 = (v95 as u64)
        .wrapping_add(3680996000 as u64 as u64) as u32;
    let mut v97: u32 = (v96 as u64
        & 2976999464 as u64 as u64) as u32;
    let mut v98: u32 = (v93 as u64
        ^ 4208970606 as u64 as u64) as u32;
    let mut v99: u32 = ((v93 as u64) << 1 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64
        & 4122973916 as u64 as u64) as u32;
    let mut v101: u32 = (v39 as u64)
        .wrapping_add(85996690 as u64 as u64) as u32;
    let mut v102: u32 = (v101 as u64).wrapping_add(v98 as u64)
        as u32;
    let mut v103: u32 = (v102 as u64).wrapping_add(v100 as u64)
        as u32;
    let mut v104: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v103 as u64
    } else {
        (v103 as u64)
            << (16 as u64 & 31 as u64)
            | v103 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v105: u32 = v2 as u32;
    let mut v106: u32 = (v104 as u64).wrapping_add(v105 as u64)
        as u32;
    let mut v107: u32 = ((v106 as u64) << 1 as u64)
        as u32;
    let mut v108: u32 = (v107 as u64
        & 1743871276 as u64 as u64) as u32;
    let mut v109: u32 = (v106 as u64).wrapping_sub(v108 as u64)
        as u32;
    let mut v110: u32 = (v94 as u64)
        .wrapping_add(3328997732 as u64 as u64) as u32;
    let mut v111: u32 = (v110 as u64).wrapping_sub(v97 as u64)
        as u32;
    let mut v112: u32 = (v109 as u64)
        .wrapping_add(871935638 as u64 as u64) as u32;
    let mut v113: u32 = (v111 as u64 ^ v61 as u64) as u32;
    let mut v114: u32 = (v113 as u64
        ^ 1613588216 as u64 as u64) as u32;
    let mut v115: u32 = (v112 as u64
        ^ 871935638 as u64 as u64) as u32;
    let mut v116: u64 = v115 as u64;
    let mut v117: u32 = (v115 as u64).wrapping_add(v114 as u64)
        as u32;
    let mut v118: u32 = (v117 as u64
        ^ 3185573884 as u64 as u64) as u32;
    let mut v119: u32 = v15 as u32;
    let mut v120: u64 = v15 & 4294967295 as u64 as u64;
    let mut v121: u32 = ((v117 as u64) << 1 as u64)
        as u32;
    let mut v122: u32 = (v121 as u64
        & 2076180472 as u64 as u64) as u32;
    let mut v123: u32 = (v105 as u64)
        .wrapping_add(3698357753 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64).wrapping_add(v119 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64).wrapping_sub(v94 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64).wrapping_add(v118 as u64)
        as u32;
    let mut v127: u32 = (v126 as u64).wrapping_add(v122 as u64)
        as u32;
    let mut v128: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v127 as u64
    } else {
        (v127 as u64)
            << (30 as u64 & 31 as u64)
            | v127 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v129: u32 = (v94 as u64)
        .wrapping_add(1840497999 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64).wrapping_add(v128 as u64)
        as u32;
    let mut v131: u32 = ((v130 as u64) << 1 as u64)
        as u32;
    let mut v132: u32 = (v131 as u64
        & 2651321594 as u64 as u64) as u32;
    let mut v133: u32 = (v130 as u64).wrapping_sub(v132 as u64)
        as u32;
    let mut v134: u32 = (v61 as u64
        ^ 949342956 as u64 as u64) as u32;
    let mut v135: u32 = ((v134 as u64) << 1 as u64)
        as u32;
    let mut v136: u32 = (v135 as u64)
        .wrapping_add(134217726 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64
        & 91824486 as u64 as u64) as u32;
    let mut v138: u32 = (v134 as u64)
        .wrapping_add(45912242 as u64 as u64) as u32;
    let mut v139: u32 = (v138 as u64).wrapping_sub(v137 as u64)
        as u32;
    let mut v140: u32 = (v133 as u64)
        .wrapping_add(1325660797 as u64 as u64) as u32;
    let mut v141: u32 = (v139 as u64 ^ v112 as u64) as u32;
    let mut v142: u32 = (v141 as u64
        ^ 826555941 as u64 as u64) as u32;
    let mut v143: u32 = (v140 as u64
        ^ 1325660797 as u64 as u64) as u32;
    let mut v144: u64 = v143 as u64;
    let mut v145: u32 = (v143 as u64).wrapping_add(v142 as u64)
        as u32;
    let mut v146: u32 = (v145 as u64
        ^ 3220998525 as u64 as u64) as u32;
    let mut v147: u32 = (v61 as u64
        ^ 3345624339 as u64 as u64) as u32;
    let mut v148: u32 = ((v145 as u64) << 1 as u64)
        as u32;
    let mut v149: u32 = (v148 as u64
        & 2147029754 as u64 as u64) as u32;
    let mut v150: u32 = (v147 as u64)
        .wrapping_add(1073968772 as u64 as u64) as u32;
    let mut v151: u32 = (v150 as u64).wrapping_add(v146 as u64)
        as u32;
    let mut v152: u32 = (v151 as u64).wrapping_add(v149 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64
        ^ 3488525553 as u64 as u64) as u32;
    let mut v154: u32 = v23 as u32;
    let mut v155: u32 = ((v152 as u64) << 1 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64
        & 2682083810 as u64 as u64) as u32;
    let mut v157: u32 = (v154 as u64)
        .wrapping_add(4003320851 as u64 as u64) as u32;
    let mut v158: u32 = (v157 as u64).wrapping_add(v94 as u64)
        as u32;
    let mut v159: u32 = (v158 as u64).wrapping_add(v153 as u64)
        as u32;
    let mut v160: u32 = (v159 as u64).wrapping_add(v156 as u64)
        as u32;
    let mut v161: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v160 as u64
    } else {
        (v160 as u64)
            << (14 as u64 & 31 as u64)
            | v160 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v162: u32 = (v161 as u64).wrapping_add(v134 as u64)
        as u32;
    let mut v163: u32 = (v162 as u64
        ^ 1720825727 as u64 as u64) as u32;
    let mut v164: u64 = v163 as u64;
    let mut v165: u32 = ((v162 as u64) << 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 3441651454 as u64 as u64) as u32;
    let mut v167: u32 = (v166 as u64).wrapping_add(v163 as u64)
        as u32;
    let mut v168: u64 = v167 as u64;
    let mut v169: u32 = ((v167 as u64) << 1 as u64)
        as u32;
    let mut v170: u32 = (v169 as u64)
        .wrapping_add(853315840 as u64 as u64) as u32;
    let mut v171: u32 = (v170 as u64
        & 2338505372 as u64 as u64) as u32;
    let mut v172: u32 = (v167 as u64).wrapping_sub(v171 as u64)
        as u32;
    let mut v173: u64 = v172 as u64;
    let mut v174: u32 = (v112 as u64 ^ v140 as u64) as u32;
    let mut v175: u32 = (v174 as u64
        ^ 2096846059 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        ^ 2413804959 as u64 as u64) as u32;
    let mut v178: u32 = ((v176 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 532642622 as u64 as u64) as u32;
    let mut v180: u32 = (v179 as u64).wrapping_add(v177 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64).wrapping_add(v167 as u64)
        as u32;
    let mut v182: u32 = ((v181 as u64) << 1 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64)
        .wrapping_add(320673220 as u64 as u64) as u32;
    let mut v184: u32 = (v183 as u64
        & 3083419174 as u64 as u64) as u32;
    let mut v185: u32 = (v181 as u64)
        .wrapping_add(1702046197 as u64 as u64) as u32;
    let mut v186: u32 = (v185 as u64).wrapping_sub(v184 as u64)
        as u32;
    let mut v187: u32 = (v112 as u64 ^ v186 as u64) as u32;
    let mut v188: u32 = (v187 as u64
        ^ 1746678149 as u64 as u64) as u32;
    let mut v189: u64 = v21
        .wrapping_add(44 as u64 as u64);
    let mut v190: u64 = prefix_read_sized::<4>(ctx, v189);
    let mut v191: u32 = v190 as u32;
    let mut v192: u64 = v190 & 4294967295 as u64 as u64;
    let mut v193: u64 = v11
        .wrapping_add(18446744073709550624 as u64 as u64);
    prefix_write_sized::<8>(ctx, v193, v192);
    let mut v195: u32 = (v188 as u64).wrapping_add(v191 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64
        ^ 4160618490 as u64 as u64) as u32;
    let mut v197: u32 = ((v195 as u64) << 1 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64
        & 4026269684 as u64 as u64) as u32;
    let mut v199: u32 = (v134 as u64)
        .wrapping_add(176695216 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_add(v196 as u64)
        as u32;
    let mut v201: u32 = (v200 as u64).wrapping_add(v198 as u64)
        as u32;
    let mut v202: u32 = (v167 as u64)
        .wrapping_add(2574141569 as u64 as u64) as u32;
    let mut v203: u64 = v202 as u64;
    let mut v204: u32 = (v202 as u64 ^ v143 as u64) as u32;
    let mut v205: u32 = ((v204 as u64) << 1 as u64)
        as u32;
    let mut v206: u32 = (v205 as u64
        & 3006731458 as u64 as u64) as u32;
    let mut v207: u32 = (v204 as u64)
        .wrapping_add(1503365729 as u64 as u64) as u32;
    let mut v208: u32 = (v207 as u64).wrapping_sub(v206 as u64)
        as u32;
    let mut v209: u32 = (if 31 as u64
        & 31 as u64 == 0 as u64
    {
        v201 as u64
    } else {
        (v201 as u64)
            << (31 as u64 & 31 as u64)
            | v201 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        31 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v210: u32 = (v209 as u64).wrapping_add(v115 as u64)
        as u32;
    let mut v211: u32 = ((v210 as u64) << 1 as u64)
        as u32;
    let mut v212: u32 = (v211 as u64
        & 1032412632 as u64 as u64) as u32;
    let mut v213: u32 = (v210 as u64).wrapping_sub(v212 as u64)
        as u32;
    let mut v214: u32 = (v208 as u64
        ^ 1503365729 as u64 as u64) as u32;
    let mut v215: u32 = (v214 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v216: u32 = (v215 as u64
        ^ 935051743 as u64 as u64) as u32;
    let mut v217: u32 = ((v215 as u64) << 1 as u64)
        as u32;
    let mut v218: u32 = (v217 as u64
        & 1870103486 as u64 as u64) as u32;
    let mut v219: u32 = (v213 as u64)
        .wrapping_add(516206316 as u64 as u64) as u32;
    let mut v220: u64 = v219 as u64;
    let mut v221: u32 = (v219 as u64
        ^ 516206316 as u64 as u64) as u32;
    let mut v222: u64 = v221 as u64;
    let mut v223: u32 = (v216 as u64)
        .wrapping_add(3359915553 as u64 as u64) as u32;
    let mut v224: u32 = (v223 as u64).wrapping_add(v218 as u64)
        as u32;
    let mut v225: u32 = (v224 as u64).wrapping_add(v221 as u64)
        as u32;
    let mut v226: u32 = (v225 as u64
        ^ 4251975651 as u64 as u64) as u32;
    let mut v227: u32 = (v225 as u64
        & 4251975651 as u64 as u64) as u32;
    let mut v228: u64 = v227 as u64;
    let mut v229: u32 = (v226 as u64).wrapping_add(v143 as u64)
        as u32;
    let mut v230: u8 = ((v229 < v226) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v231: u32 = (2969306498 as u64 as u64)
        .wrapping_sub(v133 as u64) as u32;
    let mut v232: u32 = (v231 as u64 ^ v226 as u64) as u32;
    let mut v233: u32 = (v229 as u64 ^ v226 as u64) as u32;
    let mut v234: u32 = (v233 as u64 & v232 as u64) as u32;
    let mut v235: u8 = ((v229 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v236: u8 = v229 as u8;
    let mut v237: u8 = (v236 as u64 >> 4 as u64)
        as u8;
    let mut v238: u8 = (v237 as u64 ^ v236 as u64) as u8;
    let mut v239: u8 = (v238 as u64 >> 2 as u64)
        as u8;
    let mut v240: u8 = (v239 as u64 ^ v238 as u64) as u8;
    let mut v241: u8 = (v240 as u64 >> 1 as u64)
        as u8;
    let mut v242: u8 = (v241 as u64 ^ v240 as u64) as u8;
    let mut v243: u64 = v229 as u64;
    *p0 = v116;
    *v1 = v243;
    *v3 = v220;
    *v5 = v222;
    *v7 = v228;
    *v9 = v173;
    *v10 = v11;
    *v12 = v13;
    *v14 = v15;
    *v16 = v120;
    *v18 = v203;
    *v20 = v21;
    *v22 = v164;
    *v24 = v25;
    *v26 = v168;
    *v28 = v144;
    let mut v260: u8 = ((v242 as u64) << 2 as u64)
        as u8;
    let mut v261: u8 = (v260 as u64
        & 4 as u64 as u64) as u8;
    let mut v262: u8 = v230;
    let mut v263: u8 = (v261 as u64 | v262 as u64) as u8;
    let mut v264: u8 = (v263 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v265: u64 = v264 as u64;
    let mut v266: u64 = (if v235 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v267: u32 = (v229 as u64 >> 24 as u64)
        as u32;
    let mut v268: u32 = (v267 as u64
        & 128 as u64 as u64) as u32;
    let mut v269: u64 = v268 as u64;
    let mut v270: u32 = (v234 as u64 >> 20 as u64)
        as u32;
    let mut v271: u32 = (v270 as u64
        & 2048 as u64 as u64) as u32;
    let mut v272: u64 = v271 as u64;
    let mut v273: u64 = v266 | v269;
    let mut v274: u64 = v273 | v272;
    let mut v275: u64 = v274 | v265;
    *v30 = v275;
    *v31 = 2245 as u64 as u64;
    return 2492598 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2608b6(ctx: *mut super::prefix_context, 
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
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: u64 = v8 << 1 as u64;
    let mut v26: u64 = v25.wrapping_add(v2);
    let mut v27: u32 = v26 as u32;
    let mut v28: u32 = (v27 as u64)
        .wrapping_add(42991645 as u64 as u64) as u32;
    let mut v29: u32 = (v28 as u64
        ^ 1031781863 as u64 as u64) as u32;
    let mut v30: u64 = v20.wrapping_add(28 as u64 as u64);
    let mut v31: u64 = prefix_read_sized::<4>(ctx, v30);
    let mut v32: u32 = v31 as u32;
    let mut v33: u32 = v0 as u32;
    let mut v34: u32 = ((v28 as u64) << 1 as u64)
        as u32;
    let mut v35: u32 = (v34 as u64
        & 2063563726 as u64 as u64) as u32;
    let mut v36: u32 = (v33 as u64)
        .wrapping_add(547724508 as u64 as u64) as u32;
    let mut v37: u32 = (v36 as u64).wrapping_add(v29 as u64) as u32;
    let mut v38: u32 = (v37 as u64).wrapping_add(v35 as u64) as u32;
    let mut v39: u32 = (v38 as u64).wrapping_add(v32 as u64) as u32;
    let mut v40: u32 = (if 16 as u64
        & 31 as u64 == 0 as u64
    {
        v39 as u64
    } else {
        (v39 as u64)
            << (16 as u64 & 31 as u64)
            | v39 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        16 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v41: u32 = v24 as u32;
    let mut v42: u32 = (v40 as u64).wrapping_add(v41 as u64) as u32;
    let mut v43: u32 = ((v42 as u64) << 1 as u64)
        as u32;
    let mut v44: u32 = (v43 as u64
        & 1484297632 as u64 as u64) as u32;
    let mut v45: u32 = (v42 as u64).wrapping_sub(v44 as u64) as u32;
    let mut v46: u32 = v10 as u32;
    let mut v47: u32 = (v46 as u64)
        .wrapping_add(3743394254 as u64 as u64) as u32;
    let mut v48: u32 = (v45 as u64)
        .wrapping_add(742148816 as u64 as u64) as u32;
    let mut v49: u32 = v4 as u32;
    let mut v50: u32 = (v47 as u64 ^ v49 as u64) as u32;
    let mut v51: u32 = (v50 as u64
        ^ 1534447522 as u64 as u64) as u32;
    let mut v52: u32 = v6 as u32;
    let mut v53: u32 = ((v52 as u64) << 1 as u64)
        as u32;
    let mut v54: u32 = (v53 as u64)
        .wrapping_add(4294967294 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64
        & 3385107868 as u64 as u64) as u32;
    let mut v56: u32 = (v52 as u64)
        .wrapping_add(1692553933 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64).wrapping_sub(v55 as u64) as u32;
    let mut v58: u32 = (v48 as u64
        ^ 742148816 as u64 as u64) as u32;
    let mut v59: u32 = (v58 as u64).wrapping_add(v51 as u64) as u32;
    let mut v60: u32 = (v59 as u64
        ^ 3153952767 as u64 as u64) as u32;
    let mut v61: u32 = v22 as u32;
    let mut v62: u32 = ((v59 as u64) << 1 as u64)
        as u32;
    let mut v63: u32 = (v62 as u64
        & 2012938238 as u64 as u64) as u32;
    let mut v64: u32 = (v61 as u64)
        .wrapping_add(1266587156 as u64 as u64) as u32;
    let mut v65: u32 = (v64 as u64).wrapping_add(v60 as u64) as u32;
    let mut v66: u32 = (v65 as u64).wrapping_add(v63 as u64) as u32;
    let mut v67: u64 = v20.wrapping_add(8 as u64 as u64);
    let mut v68: u64 = prefix_read_sized::<4>(ctx, v67);
    let mut v69: u32 = v68 as u32;
    let mut v70: u32 = ((v66 as u64) << 1 as u64)
        as u32;
    let mut v71: u32 = (v70 as u64)
        .wrapping_add(602170588 as u64 as u64) as u32;
    let mut v72: u32 = (v71 as u64
        ^ 1039138803 as u64 as u64) as u32;
    let mut v73: u32 = ((v71 as u64) << 1 as u64)
        as u32;
    let mut v74: u32 = (v73 as u64
        & 2078277604 as u64 as u64) as u32;
    let mut v75: u32 = (v41 as u64)
        .wrapping_add(1704952320 as u64 as u64) as u32;
    let mut v76: u32 = (v75 as u64).wrapping_add(v69 as u64) as u32;
    let mut v77: u32 = (v76 as u64).wrapping_sub(v66 as u64) as u32;
    let mut v78: u32 = (v77 as u64).wrapping_add(v72 as u64) as u32;
    let mut v79: u32 = (v78 as u64).wrapping_add(v74 as u64) as u32;
    let mut v80: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v79 as u64
    } else {
        (v79 as u64)
            << (30 as u64 & 31 as u64)
            | v79 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v81: u32 = (v80 as u64).wrapping_add(v61 as u64) as u32;
    let mut v82: u32 = (v81 as u64)
        .wrapping_add(3108100026 as u64 as u64) as u32;
    let mut v83: u64 = v82 as u64;
    let mut v84: u64 = v81 as u64;
    let mut v85: u32 = (v57 as u64 ^ v48 as u64) as u32;
    let mut v86: u32 = (v85 as u64
        ^ 1222514718 as u64 as u64) as u32;
    let mut v87: u64 = v12
        .wrapping_add(18446744073709551224 as u64 as u64);
    prefix_write_sized::<8>(ctx, v87, v84);
    let mut v89: u32 = (v81 as u64)
        .wrapping_add(2574141569 as u64 as u64) as u32;
    let mut v90: u32 = (v89 as u64).wrapping_add(v86 as u64) as u32;
    let mut v91: u32 = ((v90 as u64) << 1 as u64)
        as u32;
    let mut v92: u32 = (v91 as u64
        & 61529726 as u64 as u64) as u32;
    let mut v93: u32 = (v90 as u64)
        .wrapping_add(30764863 as u64 as u64) as u32;
    let mut v94: u32 = (v93 as u64).wrapping_sub(v92 as u64) as u32;
    let mut v95: u32 = (v94 as u64 ^ v49 as u64) as u32;
    let mut v96: u32 = (v95 as u64
        ^ 521257427 as u64 as u64) as u32;
    let mut v97: u64 = prefix_read_sized::<4>(ctx, v20);
    let mut v98: u32 = v97 as u32;
    let mut v99: u32 = (v96 as u64).wrapping_add(v98 as u64) as u32;
    let mut v100: u32 = (v99 as u64
        ^ 4252925932 as u64 as u64) as u32;
    let mut v101: u32 = ((v99 as u64) << 1 as u64)
        as u32;
    let mut v102: u32 = (v101 as u64
        & 4210884568 as u64 as u64) as u32;
    let mut v103: u32 = v18 as u32;
    let mut v104: u32 = (v103 as u64)
        .wrapping_add(1071290499 as u64 as u64) as u32;
    let mut v105: u32 = (v104 as u64).wrapping_add(v100 as u64)
        as u32;
    let mut v106: u32 = (v105 as u64).wrapping_add(v102 as u64)
        as u32;
    let mut v107: u64 = v12
        .wrapping_add(18446744073709551312 as u64 as u64);
    prefix_write_sized::<8>(ctx, v107, v83);
    let mut v109: u32 = (if 14 as u64
        & 31 as u64 == 0 as u64
    {
        v106 as u64
    } else {
        (v106 as u64)
            << (14 as u64 & 31 as u64)
            | v106 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        14 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v110: u32 = (v109 as u64).wrapping_add(v52 as u64)
        as u32;
    let mut v111: u32 = (v110 as u64
        ^ 1463152639 as u64 as u64) as u32;
    let mut v112: u32 = ((v110 as u64) << 1 as u64)
        as u32;
    let mut v113: u32 = (v112 as u64
        & 2926305278 as u64 as u64) as u32;
    let mut v114: u32 = (v113 as u64).wrapping_add(v111 as u64)
        as u32;
    let mut v115: u64 = v114 as u64;
    let mut v116: u64 = v12
        .wrapping_add(18446744073709551424 as u64 as u64);
    prefix_write_sized::<8>(ctx, v116, v115);
    let mut v118: u64 = v12
        .wrapping_add(18446744073709551528 as u64 as u64);
    let mut v119: u64 = prefix_read_sized::<4>(ctx, v118);
    let mut v120: u32 = ((v58 as u64) << 1 as u64)
        as u32;
    let mut v121: u32 = (v120 as u64)
        .wrapping_add(2147483646 as u64 as u64) as u32;
    let mut v122: u32 = (v121 as u64
        & 1140348644 as u64 as u64) as u32;
    let mut v123: u32 = (v58 as u64)
        .wrapping_add(570174321 as u64 as u64) as u32;
    let mut v124: u32 = (v123 as u64).wrapping_sub(v122 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64 ^ v89 as u64) as u32;
    let mut v126: u32 = (v125 as u64
        ^ 570174322 as u64 as u64) as u32;
    let mut v127: u32 = ((v126 as u64) << 1 as u64)
        as u32;
    let mut v128: u32 = (v127 as u64
        & 2874900040 as u64 as u64) as u32;
    let mut v129: u32 = (v126 as u64)
        .wrapping_add(1437450020 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64).wrapping_sub(v128 as u64)
        as u32;
    let mut v131: u32 = (v130 as u64
        ^ 2857517275 as u64 as u64) as u32;
    let mut v132: u32 = (v131 as u64)
        .wrapping_add(2831814658 as u64 as u64) as u32;
    let mut v133: u32 = (v132 as u64).wrapping_add(v114 as u64)
        as u32;
    let mut v134: u32 = (v133 as u64 ^ v58 as u64) as u32;
    let mut v135: u32 = v119 as u32;
    let mut v136: u32 = (v134 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v137: u32 = ((v136 as u64) << 1 as u64)
        as u32;
    let mut v138: u32 = (v137 as u64
        & 4126112630 as u64 as u64) as u32;
    let mut v139: u32 = (v136 as u64
        ^ 2063056315 as u64 as u64) as u32;
    let mut v140: u32 = (v52 as u64)
        .wrapping_add(1648592749 as u64 as u64) as u32;
    let mut v141: u32 = (v140 as u64).wrapping_add(v139 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64).wrapping_add(v138 as u64)
        as u32;
    let mut v143: u32 = ((v142 as u64) << 1 as u64)
        as u32;
    let mut v144: u32 = (v143 as u64
        & 3712083998 as u64 as u64) as u32;
    let mut v145: u32 = (v142 as u64).wrapping_sub(v144 as u64)
        as u32;
    let mut v146: u32 = (v145 as u64)
        .wrapping_add(1856041999 as u64 as u64) as u32;
    let mut v147: u32 = (v146 as u64 >> 22 as u64)
        as u32;
    let mut v148: u32 = (v147 as u64
        ^ 442 as u64 as u64) as u32;
    let mut v149: u64 = v148 as u64;
    let mut v150: u32 = ((v146 as u64) << 10 as u64)
        as u32;
    let mut v151: u32 = (v150 as u64
        ^ 2211462144 as u64 as u64) as u32;
    let mut v152: u32 = ((v151 as u64) << 1 as u64)
        as u32;
    let mut v153: u32 = (v152 as u64
        & 1140404224 as u64 as u64) as u32;
    let mut v154: u32 = (v151 as u64)
        .wrapping_add(570202201 as u64 as u64) as u32;
    let mut v155: u32 = (v154 as u64).wrapping_sub(v153 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64
        & 4294965248 as u64 as u64) as u32;
    let mut v157: u32 = (v156 as u64
        ^ 2572308480 as u64 as u64) as u32;
    let mut v158: u32 = ((v157 as u64) << 1 as u64)
        as u32;
    let mut v159: u32 = (v158 as u64
        & 2044313600 as u64 as u64) as u32;
    let mut v160: u32 = (v157 as u64)
        .wrapping_add(1022157303 as u64 as u64) as u32;
    let mut v161: u32 = (v160 as u64).wrapping_sub(v159 as u64)
        as u32;
    let mut v162: u32 = (v161 as u64
        ^ 80097271 as u64 as u64) as u32;
    let mut v163: u32 = ((v162 as u64) << 1 as u64)
        as u32;
    let mut v164: u32 = (v163 as u64
        & 1780170752 as u64 as u64) as u32;
    let mut v165: u32 = (v162 as u64)
        .wrapping_add(890085499 as u64 as u64) as u32;
    let mut v166: u32 = (v165 as u64).wrapping_sub(v164 as u64)
        as u32;
    let mut v167: u32 = (v166 as u64
        ^ 3045697024 as u64 as u64) as u32;
    let mut v168: u32 = (v167 as u64 | v147 as u64) as u32;
    let mut v169: u64 = v168 as u64;
    let mut v170: u32 = (v114 as u64)
        .wrapping_add(2831814657 as u64 as u64) as u32;
    let mut v171: u32 = ((v82 as u64) << 1 as u64)
        as u32;
    let mut v172: u32 = (v171 as u64)
        .wrapping_add(1079566732 as u64 as u64) as u32;
    let mut v173: u32 = (v172 as u64
        & 1431643392 as u64 as u64) as u32;
    let mut v174: u32 = (v82 as u64).wrapping_sub(v173 as u64)
        as u32;
    let mut v175: u32 = (v174 as u64)
        .wrapping_add(181863238 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64 ^ v170 as u64) as u32;
    let mut v177: u32 = (v176 as u64
        ^ 715821696 as u64 as u64) as u32;
    let mut v178: u32 = ((v177 as u64) << 1 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64
        & 3266451098 as u64 as u64) as u32;
    let mut v180: u32 = (0 as u64 as u64)
        .wrapping_sub(v179 as u64) as u32;
    let mut v181: u32 = (v177 as u64)
        .wrapping_add(1633225549 as u64 as u64) as u32;
    let mut v182: u32 = (v181 as u64).wrapping_sub(v179 as u64)
        as u32;
    let mut v183: u64 = v180 as u64;
    let mut v184: u64 = v175 as u64;
    let mut v185: u64 = v58 as u64;
    let mut v186: u64 = v97 & 4294967295 as u64 as u64;
    let mut v187: u64 = v89 as u64;
    let mut v188: u64 = v68 & 4294967295 as u64 as u64;
    let mut v189: u64 = v31 & 4294967295 as u64 as u64;
    let mut v190: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v191: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v192: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v193: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v194: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v195: u64 = v149 << 55 as u64;
    let mut v196: u64 = v169 << 23 as u64;
    let mut v197: u64 = v196 | v195;
    let mut v198: u64 = v197 >> 32 as u64;
    let mut v199: u32 = v198 as u32;
    let mut v200: u32 = ((v141 as u64) << 31 as u64)
        as u32;
    let mut v201: u32 = (if 30 as u64
        & 31 as u64 == 0 as u64
    {
        v199 as u64
    } else {
        (v199 as u64)
            << (30 as u64 & 31 as u64)
            | v199 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        30 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v202: u32 = (v201 as u64 | v200 as u64) as u32;
    let mut v203: u32 = (v202 as u64
        ^ 3731746815 as u64 as u64) as u32;
    let mut v204: u32 = ((v201 as u64) << 1 as u64)
        as u32;
    let mut v205: u32 = (v204 as u64
        & 3168526334 as u64 as u64) as u32;
    let mut v206: u32 = (v205 as u64).wrapping_add(v58 as u64)
        as u32;
    let mut v207: u32 = (v206 as u64).wrapping_add(v203 as u64)
        as u32;
    let mut v208: u32 = ((v207 as u64) << 1 as u64)
        as u32;
    let mut v209: u32 = (v208 as u64)
        .wrapping_add(1126440962 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64
        & 2575285854 as u64 as u64) as u32;
    let mut v211: u32 = (v207 as u64)
        .wrapping_add(1850863408 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v210 as u64)
        as u32;
    let mut v213: u64 = v212 as u64;
    let mut v214: u64 = v12
        .wrapping_add(18446744073709551360 as u64 as u64);
    prefix_write_sized::<8>(ctx, v214, v213);
    let mut v216: u32 = (v212 as u64
        ^ 1287642927 as u64 as u64) as u32;
    let mut v217: u64 = v216 as u64;
    let mut v218: u32 = (v182 as u64
        ^ 1633225549 as u64 as u64) as u32;
    let mut v219: u64 = v12
        .wrapping_add(18446744073709551408 as u64 as u64);
    prefix_write_sized::<8>(ctx, v219, v217);
    let mut v221: u32 = (v216 as u64).wrapping_add(v218 as u64)
        as u32;
    let mut v222: u32 = ((v221 as u64) << 1 as u64)
        as u32;
    let mut v223: u32 = (v222 as u64
        & 707661388 as u64 as u64) as u32;
    let mut v224: u32 = (v221 as u64)
        .wrapping_add(353830694 as u64 as u64) as u32;
    let mut v225: u32 = (v224 as u64).wrapping_sub(v223 as u64)
        as u32;
    let mut v226: u32 = (v89 as u64 ^ v225 as u64) as u32;
    let mut v227: u32 = (v226 as u64
        ^ 353830694 as u64 as u64) as u32;
    let mut v228: u32 = ((v227 as u64) << 1 as u64)
        as u32;
    let mut v229: u32 = (v228 as u64
        & 3374756654 as u64 as u64) as u32;
    let mut v230: u32 = (v227 as u64)
        .wrapping_add(1687378327 as u64 as u64) as u32;
    let mut v231: u32 = (v230 as u64).wrapping_sub(v229 as u64)
        as u32;
    let mut v232: u64 = v231 as u64;
    let mut v233: u32 = ((v98 as u64) << 1 as u64)
        as u32;
    let mut v234: u64 = v233 as u64;
    let mut v235: u32 = (v233 as u64
        & 1358956502 as u64 as u64) as u32;
    let mut v236: u32 = v16 as u32;
    let mut v237: u32 = (v235 as u64).wrapping_add(v236 as u64)
        as u32;
    let mut v238: u64 = v237 as u64;
    let mut v239: u32 = (v98 as u64
        & 4240966635 as u64 as u64) as u32;
    let mut v240: u32 = (v239 as u64
        ^ 2862861295 as u64 as u64) as u32;
    let mut v241: u8 = ((v98 as i32
        > 4294967295 as u64 as i32) as i32
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v242: u8 = v240 as u8;
    let mut v243: u8 = (v242 as u64 >> 4 as u64)
        as u8;
    let mut v244: u8 = (v243 as u64 ^ v242 as u64) as u8;
    let mut v245: u8 = (v244 as u64 >> 2 as u64)
        as u8;
    let mut v246: u8 = (v245 as u64 ^ v244 as u64) as u8;
    let mut v247: u8 = (v246 as u64 >> 1 as u64)
        as u8;
    let mut v248: u8 = (v247 as u64 ^ v246 as u64) as u8;
    let mut v249: u64 = v240 as u64;
    let mut v250: u32 = (v237 as u64).wrapping_add(v240 as u64)
        as u32;
    let mut v251: u64 = v250 as u64;
    *p0 = v185;
    *v1 = v183;
    *v3 = v232;
    *v5 = v238;
    *v7 = v249;
    *v9 = v234;
    *v11 = v12;
    *v13 = v14;
    *v194 = v188;
    *v15 = v16;
    *v17 = v251;
    *v19 = v20;
    *v193 = v189;
    *v192 = v186;
    *v21 = v184;
    *v23 = v187;
    let mut v268: u8 = ((v248 as u64) << 2 as u64)
        as u8;
    let mut v269: u8 = (v268 as u64
        & 4 as u64 as u64) as u8;
    let mut v270: u8 = (v269 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v271: u64 = v270 as u64;
    let mut v272: u64 = (if v241 as i32 != 0 {
        128 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v273: u64 = v272 | v271;
    *v191 = v273;
    *v190 = 2245 as u64 as u64;
    return 2493379 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260bc3(ctx: *mut super::prefix_context, 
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
    let mut v28: u32 = v16 as u32;
    let mut v29: u32 = (v28 as u64)
        .wrapping_add(1432106001 as u64 as u64) as u32;
    let mut v30: u32 = ((v29 as u64) << 1 as u64)
        as u32;
    let mut v31: u32 = (v30 as u64
        & 4168819188 as u64 as u64) as u32;
    let mut v32: u32 = (v29 as u64).wrapping_sub(v31 as u64) as u32;
    let mut v33: u32 = v3 as u32;
    let mut v34: u32 = (v33 as u64
        ^ 1687378327 as u64 as u64) as u32;
    let mut v35: u64 = v18.wrapping_add(36 as u64 as u64);
    let mut v36: u64 = prefix_read_sized::<4>(ctx, v35);
    let mut v37: u32 = v36 as u32;
    let mut v38: u64 = v36 & 4294967295 as u64 as u64;
    let mut v39: u64 = v9
        .wrapping_add(18446744073709551072 as u64 as u64);
    prefix_write_sized::<8>(ctx, v39, v38);
    let mut v41: u32 = (v34 as u64).wrapping_add(v37 as u64) as u32;
    let mut v42: u32 = (v41 as u64
        ^ 3749608815 as u64 as u64) as u32;
    let mut v43: u32 = v0 as u32;
    let mut v44: u32 = ((v41 as u64) << 1 as u64)
        as u32;
    let mut v45: u32 = (v44 as u64
        & 3204250334 as u64 as u64) as u32;
    let mut v46: u32 = (v43 as u64)
        .wrapping_add(3194719327 as u64 as u64) as u32;
    let mut v47: u32 = (v46 as u64).wrapping_add(v42 as u64) as u32;
    let mut v48: u32 = (v47 as u64).wrapping_add(v45 as u64) as u32;
    let mut v49: u64 = v48 as u64;
    let mut v50: u64 = v9
        .wrapping_add(18446744073709551376 as u64 as u64);
    prefix_write_sized::<8>(ctx, v50, v49);
    let mut v52: u32 = v22 as u32;
    let mut v53: u32 = (v52 as u64
        ^ 4228715066 as u64 as u64) as u32;
    let mut v54: u32 = (v53 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v55: u32 = (v54 as u64
        ^ 4151786999 as u64 as u64) as u32;
    let mut v56: u64 = v18.wrapping_add(12 as u64 as u64);
    let mut v57: u64 = prefix_read_sized::<4>(ctx, v56);
    let mut v58: u32 = v57 as u32;
    let mut v59: u32 = ((v54 as u64) << 1 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        & 4008606702 as u64 as u64) as u32;
    let mut v61: u32 = (v60 as u64).wrapping_add(v55 as u64) as u32;
    let mut v62: u32 = (v61 as u64).wrapping_add(v58 as u64) as u32;
    let mut v63: u32 = ((v62 as u64) << 1 as u64)
        as u32;
    let mut v64: u32 = (v63 as u64)
        .wrapping_add(17925138 as u64 as u64) as u32;
    let mut v65: u32 = (v64 as u64
        & 73838762 as u64 as u64) as u32;
    let mut v66: u32 = (v52 as u64
        & 1844566509 as u64 as u64) as u32;
    let mut v67: u32 = (v66 as u64
        ^ 3372685697 as u64 as u64) as u32;
    let mut v68: u64 = v9
        .wrapping_add(18446744073709551256 as u64 as u64);
    prefix_write_sized::<8>(ctx, v68, v7);
    let mut v70: u32 = v7 as u32;
    let mut v71: u32 = (v70 as u64
        & 1239515352 as u64 as u64) as u32;
    let mut v72: u32 = (v67 as u64).wrapping_sub(v71 as u64) as u32;
    let mut v73: u32 = (v32 as u64)
        .wrapping_add(3122938755 as u64 as u64) as u32;
    let mut v74: u64 = v73 as u64;
    let mut v75: u64 = v9
        .wrapping_add(18446744073709551384 as u64 as u64);
    prefix_write_sized::<4>(ctx, v75, v74);
    let mut v77: u32 = (v32 as u64)
        .wrapping_add(2084409594 as u64 as u64) as u32;
    let mut v78: u64 = v77 as u64;
    let mut v79: u32 = (v77 as u64
        ^ 309122240 as u64 as u64) as u32;
    let mut v80: u32 = (v79 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v81: u32 = (v80 as u64
        ^ 2011134942 as u64 as u64) as u32;
    let mut v82: u64 = v22 ^ v13;
    let mut v83: u32 = v82 as u32;
    let mut v84: u32 = (v83 as u64
        ^ 3398388863 as u64 as u64) as u32;
    let mut v85: u32 = ((v80 as u64) << 1 as u64)
        as u32;
    let mut v86: u32 = (v85 as u64
        & 4022269884 as u64 as u64) as u32;
    let mut v87: u32 = (v84 as u64)
        .wrapping_add(2283832354 as u64 as u64) as u32;
    let mut v88: u32 = (v87 as u64).wrapping_add(v81 as u64) as u32;
    let mut v89: u32 = (v88 as u64).wrapping_add(v86 as u64) as u32;
    let mut v90: u32 = ((v89 as u64) << 1 as u64)
        as u32;
    let mut v91: u32 = (v90 as u64
        & 3631850344 as u64 as u64) as u32;
    let mut v92: u32 = (v89 as u64).wrapping_sub(v91 as u64) as u32;
    let mut v93: u64 = v18.wrapping_add(20 as u64 as u64);
    let mut v94: u64 = prefix_read_sized::<4>(ctx, v93);
    let mut v95: u32 = v94 as u32;
    let mut v96: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    prefix_write_sized::<8>(ctx, v96, v18);
    let mut v98: u32 = (v72 as u64).wrapping_add(v95 as u64) as u32;
    let mut v99: u32 = ((v98 as u64) << 1 as u64)
        as u32;
    let mut v100: u32 = (v99 as u64)
        .wrapping_add(233950462 as u64 as u64) as u32;
    let mut v101: u32 = (v100 as u64
        & 160517038 as u64 as u64) as u32;
    let mut v102: u32 = (v52 as u64
        ^ 3266696430 as u64 as u64) as u32;
    let mut v103: u32 = (v102 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v104: u32 = (v103 as u64
        ^ 1870617588 as u64 as u64) as u32;
    let mut v105: u32 = ((v103 as u64) << 1 as u64)
        as u32;
    let mut v106: u32 = (v105 as u64
        & 3741235176 as u64 as u64) as u32;
    let mut v107: u64 = v18
        .wrapping_add(24 as u64 as u64);
    let mut v108: u64 = prefix_read_sized::<4>(ctx, v107);
    let mut v109: u32 = v108 as u32;
    let mut v110: u32 = (v104 as u64)
        .wrapping_add(2424349708 as u64 as u64) as u32;
    let mut v111: u32 = (v110 as u64).wrapping_add(v106 as u64)
        as u32;
    let mut v112: u32 = (v111 as u64).wrapping_add(v109 as u64)
        as u32;
    let mut v113: u32 = ((v112 as u64) << 1 as u64)
        as u32;
    let mut v114: u32 = (v113 as u64
        & 1103615116 as u64 as u64) as u32;
    let mut v115: u32 = (v62 as u64)
        .wrapping_add(180099678 as u64 as u64) as u32;
    let mut v116: u32 = (v115 as u64).wrapping_sub(v65 as u64)
        as u32;
    let mut v117: u32 = (v92 as u64)
        .wrapping_add(1815925172 as u64 as u64) as u32;
    let mut v118: u64 = v117 as u64;
    let mut v119: u32 = (v117 as u64
        ^ 1823110598 as u64 as u64) as u32;
    let mut v120: u32 = (v77 as u64 ^ v116 as u64) as u32;
    let mut v121: u32 = (v120 as u64
        ^ 2986934124 as u64 as u64) as u32;
    let mut v122: u32 = (v119 as u64).wrapping_add(v121 as u64)
        as u32;
    let mut v123: u32 = (v122 as u64
        ^ 4114522103 as u64 as u64) as u32;
    let mut v124: u32 = ((v122 as u64) << 1 as u64)
        as u32;
    let mut v125: u32 = (v124 as u64
        & 3934076910 as u64 as u64) as u32;
    let mut v126: u32 = (v125 as u64).wrapping_add(v123 as u64)
        as u32;
    let mut v127: u64 = v126 as u64;
    let mut v128: u32 = ((v126 as u64) << 1 as u64)
        as u32;
    let mut v129: u32 = (v128 as u64)
        .wrapping_add(360890388 as u64 as u64) as u32;
    let mut v130: u32 = (v129 as u64
        & 2286455216 as u64 as u64) as u32;
    let mut v131: u64 = v9
        .wrapping_add(18446744073709551248 as u64 as u64);
    prefix_write_sized::<8>(ctx, v131, v127);
    let mut v133: u32 = (v126 as u64).wrapping_sub(v130 as u64)
        as u32;
    let mut v134: u32 = (v98 as u64)
        .wrapping_add(1002540118 as u64 as u64) as u32;
    let mut v135: u32 = (v134 as u64).wrapping_sub(v101 as u64)
        as u32;
    let mut v136: u32 = (v117 as u64
        ^ 3142184173 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v138: u32 = (v137 as u64
        ^ 3598512639 as u64 as u64) as u32;
    let mut v139: u32 = (v77 as u64 ^ v135 as u64) as u32;
    let mut v140: u32 = (v139 as u64
        ^ 1480908454 as u64 as u64) as u32;
    let mut v141: u32 = ((v137 as u64) << 1 as u64)
        as u32;
    let mut v142: u32 = (v141 as u64
        & 2902057982 as u64 as u64) as u32;
    let mut v143: u32 = (v140 as u64)
        .wrapping_add(696454657 as u64 as u64) as u32;
    let mut v144: u32 = (v143 as u64).wrapping_add(v138 as u64)
        as u32;
    let mut v145: u32 = (v144 as u64).wrapping_add(v142 as u64)
        as u32;
    let mut v146: u32 = (v133 as u64)
        .wrapping_add(1323672802 as u64 as u64) as u32;
    let mut v147: u64 = v146 as u64;
    let mut v148: u32 = (v146 as u64
        & 1718191666 as u64 as u64) as u32;
    let mut v149: u32 = (v148 as u64
        ^ 74024450 as u64 as u64) as u32;
    let mut v150: u32 = ((v149 as u64) << 1 as u64)
        as u32;
    let mut v151: u32 = (v150 as u64
        & 3355576320 as u64 as u64) as u32;
    let mut v152: u32 = (v149 as u64)
        .wrapping_add(1971664001 as u64 as u64) as u32;
    let mut v153: u32 = (v152 as u64).wrapping_sub(v151 as u64)
        as u32;
    let mut v154: u32 = (v153 as u64
        ^ 890090899 as u64 as u64) as u32;
    let mut v155: u32 = ((v154 as u64) << 1 as u64)
        as u32;
    let mut v156: u32 = (v155 as u64
        & 344132644 as u64 as u64) as u32;
    let mut v157: u32 = (v154 as u64)
        .wrapping_add(189892250 as u64 as u64) as u32;
    let mut v158: u32 = (v157 as u64).wrapping_sub(v156 as u64)
        as u32;
    let mut v159: u64 = v158 as u64;
    let mut v160: u64 = v9
        .wrapping_add(18446744073709551192 as u64 as u64);
    prefix_write_sized::<4>(ctx, v160, v159);
    let mut v162: u32 = (v52 as u64
        ^ 2804277386 as u64 as u64) as u32;
    let mut v163: u32 = (v162 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v164: u32 = (v163 as u64
        ^ 4020207614 as u64 as u64) as u32;
    let mut v165: u32 = ((v163 as u64) << 1 as u64)
        as u32;
    let mut v166: u32 = (v165 as u64
        & 3745447932 as u64 as u64) as u32;
    let mut v167: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    let mut v168: u64 = prefix_read_sized::<4>(ctx, v167);
    let mut v169: u32 = v168 as u32;
    let mut v170: u32 = (v77 as u64
        ^ 331576551 as u64 as u64) as u32;
    let mut v171: u32 = (v117 as u64
        & 12454358 as u64 as u64) as u32;
    let mut v172: u32 = (v171 as u64
        ^ 1669458993 as u64 as u64) as u32;
    let mut v173: u32 = ((v117 as u64) << 1 as u64)
        as u32;
    let mut v174: u64 = v173 as u64;
    let mut v175: u32 = (v173 as u64
        & 24646408 as u64 as u64) as u32;
    let mut v176: u32 = (v175 as u64
        ^ 7865096 as u64 as u64) as u32;
    let mut v177: u32 = (v146 as u64
        ^ 1875168010 as u64 as u64) as u32;
    let mut v178: u32 = (v164 as u64).wrapping_add(v170 as u64)
        as u32;
    let mut v179: u32 = (v178 as u64)
        .wrapping_add(2896335454 as u64 as u64) as u32;
    let mut v180: u32 = (v179 as u64).wrapping_add(v166 as u64)
        as u32;
    let mut v181: u32 = (v180 as u64).wrapping_add(v169 as u64)
        as u32;
    let mut v182: u32 = (v181 as u64).wrapping_add(v172 as u64)
        as u32;
    let mut v183: u32 = (v182 as u64).wrapping_add(v176 as u64)
        as u32;
    let mut v184: u32 = (v183 as u64).wrapping_add(v177 as u64)
        as u32;
    let mut v185: u32 = ((v184 as u64) << 1 as u64)
        as u32;
    let mut v186: u32 = (v185 as u64
        & 1747778042 as u64 as u64) as u32;
    let mut v187: u32 = (v184 as u64).wrapping_sub(v186 as u64)
        as u32;
    let mut v188: u32 = (v187 as u64)
        .wrapping_add(873889021 as u64 as u64) as u32;
    let mut v189: u64 = v188 as u64;
    let mut v190: u32 = (v188 as u64
        & 2047318654 as u64 as u64) as u32;
    let mut v191: u32 = (v190 as u64
        ^ 839258738 as u64 as u64) as u32;
    let mut v192: u32 = ((v191 as u64) << 1 as u64)
        as u32;
    let mut v193: u32 = (v192 as u64
        & 335945944 as u64 as u64) as u32;
    let mut v194: u32 = (v191 as u64)
        .wrapping_add(2342736365 as u64 as u64) as u32;
    let mut v195: u32 = (v194 as u64).wrapping_sub(v193 as u64)
        as u32;
    let mut v196: u32 = (v195 as u64
        ^ 138106855 as u64 as u64) as u32;
    let mut v197: u32 = ((v196 as u64) << 1 as u64)
        as u32;
    let mut v198: u32 = (v197 as u64
        & 372965708 as u64 as u64) as u32;
    let mut v199: u32 = (v196 as u64)
        .wrapping_add(186482855 as u64 as u64) as u32;
    let mut v200: u32 = (v199 as u64).wrapping_sub(v198 as u64)
        as u32;
    let mut v201: u32 = (v145 as u64
        ^ 992128723 as u64 as u64) as u32;
    let mut v202: u32 = ((v145 as u64) << 1 as u64)
        as u32;
    let mut v203: u32 = (v202 as u64
        & 1984257446 as u64 as u64) as u32;
    let mut v204: u32 = (v203 as u64).wrapping_add(v201 as u64)
        as u32;
    let mut v205: u32 = (v146 as u64
        ^ 2751075506 as u64 as u64) as u32;
    let mut v206: u64 = v205 as u64;
    let mut v207: u32 = (v204 as u64).wrapping_add(v205 as u64)
        as u32;
    let mut v208: u32 = ((v207 as u64) << 1 as u64)
        as u32;
    let mut v209: u32 = (v208 as u64)
        .wrapping_add(2310709850 as u64 as u64) as u32;
    let mut v210: u32 = (v209 as u64
        & 4027657424 as u64 as u64) as u32;
    let mut v211: u32 = (v207 as u64)
        .wrapping_add(1021699989 as u64 as u64) as u32;
    let mut v212: u32 = (v211 as u64).wrapping_sub(v210 as u64)
        as u32;
    let mut v213: u32 = (v200 as u64 ^ v212 as u64) as u32;
    let mut v214: u64 = v213 as u64;
    let mut v215: u32 = (v146 as u64
        ^ 1143227608 as u64 as u64) as u32;
    let mut v216: u64 = v215 as u64;
    let mut v217: u64 = v9
        .wrapping_add(18446744073709551200 as u64 as u64);
    prefix_write_sized::<8>(ctx, v217, v216);
    let mut v219: u64 = v9
        .wrapping_add(18446744073709551400 as u64 as u64);
    prefix_write_sized::<8>(ctx, v219, v147);
    let mut v221: u32 = (v146 as u64
        ^ 1014695652 as u64 as u64) as u32;
    let mut v222: u64 = v221 as u64;
    let mut v223: u32 = (v112 as u64)
        .wrapping_add(551807558 as u64 as u64) as u32;
    let mut v224: u32 = (v223 as u64).wrapping_sub(v114 as u64)
        as u32;
    let mut v225: u32 = (v117 as u64
        & 2073703348 as u64 as u64) as u32;
    let mut v226: u32 = (v225 as u64
        ^ 837205099 as u64 as u64) as u32;
    let mut v227: u64 = v226 as u64;
    let mut v228: u32 = (v224 as u64 ^ v77 as u64) as u32;
    let mut v229: u32 = (v228 as u64
        ^ 3800041631 as u64 as u64) as u32;
    let mut v230: u32 = (v229 as u64).wrapping_add(v226 as u64)
        as u32;
    let mut v231: u8 = ((v230 < v229) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v232: u32 = (v230 as u64 & v228 as u64) as u32;
    let mut v233: u8 = ((v230 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v234: u8 = v230 as u8;
    let mut v235: u8 = (v234 as u64 >> 4 as u64)
        as u8;
    let mut v236: u8 = (v235 as u64 ^ v234 as u64) as u8;
    let mut v237: u8 = (v236 as u64 >> 2 as u64)
        as u8;
    let mut v238: u8 = (v237 as u64 ^ v236 as u64) as u8;
    let mut v239: u8 = (v238 as u64 >> 1 as u64)
        as u8;
    let mut v240: u8 = (v239 as u64 ^ v238 as u64) as u8;
    let mut v241: u64 = v230 as u64;
    *p0 = v241;
    *v1 = v147;
    *v2 = v227;
    *v4 = v222;
    *v5 = v206;
    *v6 = v118;
    *v8 = v9;
    *v10 = v11;
    *v12 = v214;
    *v14 = v174;
    *v15 = v78;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v189;
    let mut v258: u8 = ((v240 as u64) << 2 as u64)
        as u8;
    let mut v259: u8 = (v258 as u64
        & 4 as u64 as u64) as u8;
    let mut v260: u8 = v231;
    let mut v261: u8 = (v259 as u64 | v260 as u64) as u8;
    let mut v262: u8 = (v261 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v263: u64 = v262 as u64;
    let mut v264: u64 = (if v233 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v265: u32 = (v230 as u64 >> 24 as u64)
        as u32;
    let mut v266: u32 = (v265 as u64
        & 128 as u64 as u64) as u32;
    let mut v267: u64 = v266 as u64;
    let mut v268: u32 = (v232 as u64 >> 20 as u64)
        as u32;
    let mut v269: u32 = (v268 as u64
        & 2048 as u64 as u64) as u32;
    let mut v270: u64 = v269 as u64;
    let mut v271: u64 = v264 | v267;
    let mut v272: u64 = v271 | v270;
    let mut v273: u64 = v272 | v263;
    *v26 = v273;
    *v27 = 2245 as u64 as u64;
    return 2494203 as u64;
}
pub(crate) unsafe fn temari_spc_prefix_caller_260efb(ctx: *mut super::prefix_context, 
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
    let mut v28: u64 = v9
        .wrapping_add(18446744073709551392 as u64 as u64);
    prefix_write_sized::<8>(ctx, v28, v15);
    let mut v30: u32 = v15 as u32;
    let mut v31: u32 = (v30 as u64
        & 3006546728 as u64 as u64) as u32;
    let mut v32: u32 = (v31 as u64
        ^ 2419065640 as u64 as u64) as u32;
    let mut v33: u32 = v0 as u32;
    let mut v34: u32 = (v33 as u64)
        .wrapping_add(2785104417 as u64 as u64) as u32;
    let mut v35: u32 = (v34 as u64).wrapping_add(v32 as u64) as u32;
    let mut v36: u32 = ((v35 as u64) << 1 as u64)
        as u32;
    let mut v37: u32 = (v36 as u64
        & 432351048 as u64 as u64) as u32;
    let mut v38: u32 = (v35 as u64)
        .wrapping_add(216175524 as u64 as u64) as u32;
    let mut v39: u32 = (v38 as u64).wrapping_sub(v37 as u64) as u32;
    let mut v40: u32 = v4 as u32;
    let mut v41: u32 = (v39 as u64 ^ v40 as u64) as u32;
    let mut v42: u32 = v22 as u32;
    let mut v43: u64 = v22 ^ v20;
    let mut v44: u32 = v43 as u32;
    let mut v45: u32 = (v44 as u64
        ^ 865748677 as u64 as u64) as u32;
    let mut v46: u64 = v9
        .wrapping_add(18446744073709551464 as u64 as u64);
    prefix_write_sized::<8>(ctx, v46, v17);
    let mut v48: u32 = v17 as u32;
    let mut v49: u32 = (v48 as u64
        ^ 3818472656 as u64 as u64) as u32;
    let mut v50: u32 = (v45 as u64).wrapping_add(v49 as u64) as u32;
    let mut v51: u32 = v25 as u32;
    let mut v52: u32 = (v51 as u64
        & 4294966271 as u64 as u64) as u32;
    let mut v53: u32 = (v52 as u64
        ^ 2589006057 as u64 as u64) as u32;
    let mut v54: u32 = ((v53 as u64) << 1 as u64)
        as u32;
    let mut v55: u32 = (v54 as u64
        & 795767382 as u64 as u64) as u32;
    let mut v56: u32 = (v53 as u64)
        .wrapping_add(397883691 as u64 as u64) as u32;
    let mut v57: u32 = (v56 as u64).wrapping_sub(v55 as u64) as u32;
    let mut v58: u32 = (v57 as u64
        ^ 129476397 as u64 as u64) as u32;
    let mut v59: u32 = ((v58 as u64) << 1 as u64)
        as u32;
    let mut v60: u32 = (v59 as u64
        & 1278996098 as u64 as u64) as u32;
    let mut v61: u32 = (v58 as u64)
        .wrapping_add(2786981697 as u64 as u64) as u32;
    let mut v62: u32 = (v61 as u64).wrapping_sub(v60 as u64) as u32;
    let mut v63: u64 = v62 as u64;
    let mut v64: u32 = (v50 as u64
        ^ 4294835407 as u64 as u64) as u32;
    let mut v65: u32 = ((v50 as u64) << 1 as u64)
        as u32;
    let mut v66: u32 = (v65 as u64
        & 4294703518 as u64 as u64) as u32;
    let mut v67: u64 = v9
        .wrapping_add(18446744073709551496 as u64 as u64);
    prefix_write_sized::<8>(ctx, v67, v7);
    let mut v69: u32 = v7 as u32;
    let mut v70: u32 = (v69 as u64
        ^ 3288884942 as u64 as u64) as u32;
    let mut v71: u32 = (v64 as u64).wrapping_add(v70 as u64) as u32;
    let mut v72: u32 = (v71 as u64).wrapping_add(v66 as u64) as u32;
    let mut v73: u32 = ((v72 as u64) << 1 as u64)
        as u32;
    let mut v74: u32 = (v73 as u64)
        .wrapping_add(263778 as u64 as u64) as u32;
    let mut v75: u32 = (v74 as u64
        & 2210677160 as u64 as u64) as u32;
    let mut v76: u64 = v9
        .wrapping_add(18446744073709551456 as u64 as u64);
    prefix_write_sized::<8>(ctx, v76, v22);
    let mut v78: u32 = (v42 as u64
        ^ 4056129691 as u64 as u64) as u32;
    let mut v79: u64 = v9
        .wrapping_add(18446744073709551472 as u64 as u64);
    let mut v80: u64 = prefix_read_sized::<8>(ctx, v79);
    let mut v81: u32 = v80 as u32;
    let mut v82: u32 = (v78 as u64).wrapping_add(v81 as u64) as u32;
    let mut v83: u32 = (v78 as u64 & v81 as u64) as u32;
    let mut v84: u32 = (v83 as u64
        ^ 21054090 as u64 as u64) as u32;
    let mut v85: u32 = ((v84 as u64) << 1 as u64)
        as u32;
    let mut v86: u32 = (v85 as u64
        & 533786426 as u64 as u64) as u32;
    let mut v87: u32 = (v84 as u64).wrapping_sub(v86 as u64) as u32;
    let mut v88: u32 = (v41 as u64
        ^ 2069757309 as u64 as u64) as u32;
    let mut v89: u32 = ((v41 as u64) << 1 as u64)
        as u32;
    let mut v90: u32 = (v89 as u64
        & 4018068914 as u64 as u64) as u32;
    let mut v91: u32 = (v90 as u64
        ^ 155452672 as u64 as u64) as u32;
    let mut v92: u32 = (v91 as u64).wrapping_add(v88 as u64) as u32;
    let mut v93: u64 = v92 as u64;
    let mut v94: u32 = (v92 as u64)
        .wrapping_add(295 as u64 as u64) as u32;
    let mut v95: u32 = v13 as u32;
    let mut v96: u64 = v13 & 4294967295 as u64 as u64;
    let mut v97: u64 = v96 ^ 3284803266 as u64 as u64;
    let mut v98: u64 = v9
        .wrapping_add(18446744073709551328 as u64 as u64);
    prefix_write_sized::<4>(ctx, v98, v97);
    let mut v100: u64 = v9
        .wrapping_add(18446744073709551280 as u64 as u64);
    prefix_write_sized::<8>(ctx, v100, v13);
    let mut v102: u32 = (v95 as u64
        ^ 2002648169 as u64 as u64) as u32;
    let mut v103: u64 = v9
        .wrapping_add(18446744073709551504 as u64 as u64);
    prefix_write_sized::<8>(ctx, v103, v25);
    let mut v105: u32 = (v51 as u64
        & 1024 as u64 as u64) as u32;
    let mut v106: u64 = v25 & 1024 as u64 as u64;
    let mut v107: u32 = (if 24 as u64
        & 31 as u64 == 0 as u64
    {
        v102 as u64
    } else {
        (v102 as u64)
            << (24 as u64 & 31 as u64)
            | v102 as u64
                >> (32 as u64)
                    .wrapping_sub(
                        24 as u64 & 31 as u64,
                    )
    }) as u32;
    let mut v108: u64 = v107 as u64;
    let mut v109: u32 = (v72 as u64)
        .wrapping_add(1105470469 as u64 as u64) as u32;
    let mut v110: u32 = (v109 as u64).wrapping_sub(v75 as u64)
        as u32;
    let mut v111: u64 = v110 as u64;
    let mut v112: u64 = v9
        .wrapping_add(18446744073709551520 as u64 as u64);
    prefix_write_sized::<8>(ctx, v112, v111);
    let mut v114: u32 = (v82 as u64
        ^ 4294319909 as u64 as u64) as u32;
    let mut v115: u64 = v114 as u64;
    let mut v116: u32 = ((v82 as u64) << 1 as u64)
        as u32;
    let mut v117: u32 = (v116 as u64
        & 4293672522 as u64 as u64) as u32;
    let mut v118: u64 = v117 as u64;
    let mut v119: u32 = ((v87 as u64) << 1 as u64)
        as u32;
    let mut v120: u32 = (v119 as u64)
        .wrapping_add(533786426 as u64 as u64) as u32;
    let mut v121: u32 = (v120 as u64
        ^ 3803026896 as u64 as u64) as u32;
    let mut v122: u32 = (v121 as u64)
        .wrapping_add(2 as u64 as u64) as u32;
    let mut v123: u32 = (v122 as u64
        ^ 2079839989 as u64 as u64) as u32;
    let mut v124: u64 = v123 as u64;
    let mut v125: u32 = ((v121 as u64) << 1 as u64)
        as u32;
    let mut v126: u32 = (v125 as u64)
        .wrapping_add(4 as u64 as u64) as u32;
    let mut v127: u32 = (v126 as u64
        & 4159679976 as u64 as u64) as u32;
    let mut v128: u64 = v127 as u64;
    let mut v129: u32 = (v105 as u64 & v94 as u64) as u32;
    let mut v130: u8 = ((v129 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v131: u32 = (v129 as u64 >> 10 as u64)
        as u32;
    let mut v132: u32 = (if v130 as i32 != 0 {
        0 as u64
    } else {
        8 as u64
    }) as u32;
    let mut v133: u64 = v9
        .wrapping_add(18446744073709551536 as u64 as u64);
    let mut v134: u64 = prefix_read_sized::<4>(ctx, v133);
    let mut v135: u32 = v134 as u32;
    let mut v136: u32 = (v131 as u64
        ^ 1 as u64 as u64) as u32;
    let mut v137: u32 = (v136 as u64)
        .wrapping_mul(102 as u64 as u64) as u32;
    let mut v138: u32 = (v131 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v139: u32 = (v138 as u64).wrapping_add(v132 as u64)
        as u32;
    let mut v140: u32 = (v139 as u64).wrapping_add(v137 as u64)
        as u32;
    let mut v141: u64 = v140 as u64;
    let mut v142: u32 = (v136 as u64).wrapping_add(v135 as u64)
        as u32;
    let mut v143: u64 = v142 as u64;
    let mut v144: u64 = v9
        .wrapping_add(18446744073709551544 as u64 as u64);
    let mut v145: u64 = prefix_read_sized::<8>(ctx, v144);
    let mut v146: u64 = v145
        .wrapping_add(52 as u64 as u64);
    let mut v147: u64 = prefix_read_sized::<4>(ctx, v146);
    let mut v148: u64 = v147 & 4294967295 as u64 as u64;
    let mut v149: u64 = v9
        .wrapping_add(18446744073709551272 as u64 as u64);
    prefix_write_sized::<8>(ctx, v149, v148);
    let mut v151: u64 = v145
        .wrapping_add(60 as u64 as u64);
    let mut v152: u64 = prefix_read_sized::<4>(ctx, v151);
    let mut v153: u64 = v152 & 4294967295 as u64 as u64;
    let mut v154: u64 = v142 as i32 as u64;
    let mut v155: u64 = p1
        .wrapping_add(29520 as u64 as u64);
    let mut v156: u64 = v154 << 2 as u64;
    let mut v157: u64 = v156.wrapping_add(v155);
    let mut v158: u64 = prefix_read_sized::<4>(ctx, v157);
    let mut v159: u64 = v158 << 32 as u64;
    let mut v160: u64 = (v159 as i64 >> 32 as u64)
        as u64;
    let mut v161: u64 = p1
        .wrapping_add(2491096 as u64 as u64);
    let mut v162: u64 = v160.wrapping_add(v161);
    let mut v163: u8 = ((v162 < v160) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v164: u64 = (18446744073707060519 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v165: u64 = v164 ^ v160;
    let mut v166: u64 = v162 ^ v160;
    let mut v167: u64 = v166 & v165;
    let mut v168: u8 = ((v162 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v169: u8 = v162 as u8;
    let mut v170: u8 = (v169 as u64 >> 4 as u64)
        as u8;
    let mut v171: u8 = (v170 as u64 ^ v169 as u64) as u8;
    let mut v172: u8 = (v171 as u64 >> 2 as u64)
        as u8;
    let mut v173: u8 = (v172 as u64 ^ v171 as u64) as u8;
    let mut v174: u8 = (v173 as u64 >> 1 as u64)
        as u8;
    let mut v175: u8 = (v174 as u64 ^ v173 as u64) as u8;
    *p0 = v155;
    *v1 = v155;
    *v2 = v106;
    *v3 = v153;
    *v5 = v162;
    *v6 = v93;
    *v8 = v9;
    *v10 = v11;
    *v12 = v115;
    *v14 = v124;
    *v16 = v63;
    *v18 = v118;
    *v19 = v128;
    *v21 = v141;
    *v23 = v108;
    *v24 = v143;
    let mut v192: u8 = ((v175 as u64) << 2 as u64)
        as u8;
    let mut v193: u8 = (v192 as u64
        & 4 as u64 as u64) as u8;
    let mut v194: u8 = v163;
    let mut v195: u8 = (v193 as u64 | v194 as u64) as u8;
    let mut v196: u8 = (v195 as u64
        ^ 4 as u64 as u64) as u8;
    let mut v197: u64 = v196 as u64;
    let mut v198: u64 = (if v168 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v199: u64 = v162 >> 56 as u64;
    let mut v200: u64 = v199 & 128 as u64 as u64;
    let mut v201: u64 = v167 >> 52 as u64;
    let mut v202: u64 = v201 & 2048 as u64 as u64;
    let mut v203: u64 = v200 | v198;
    let mut v204: u64 = v203 | v202;
    let mut v205: u64 = v204 | v197;
    *v26 = v205;
    *v27 = 2245 as u64 as u64;
    let mut v208: u64 = v162.wrapping_sub(p1);
    return v208;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2610d6(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551040 as u64 as u64);
    let mut v33: u64 = v6 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v32, v33);
    let mut v35: u32 = v9 as u32;
    let mut v36: u32 = v4 as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_add(2285932839 as u64 as u64) as u32;
    let mut v38: u32 = (v37 as u64).wrapping_add(v35 as u64) as u32;
    let mut v39: u32 = ((v38 as u64) << 1 as u64)
        as u32;
    let mut v40: u32 = (v39 as u64
        & 2198679888 as u64 as u64) as u32;
    let mut v41: u32 = (v38 as u64)
        .wrapping_add(1099339944 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64).wrapping_sub(v40 as u64) as u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v25 << 32 as u64;
    let mut v45: u64 = v25
        .wrapping_add(4294967200 as u64 as u64);
    let mut v46: u64 = v45 & 4294967295 as u64 as u64;
    let mut v47: u64 = v11
        .wrapping_add(18446744073709551032 as u64 as u64);
    prefix_write_sized::<4>(ctx, v47, v46);
    let mut v49: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v2);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(2494678 as u64 as u64);
    let mut v55: u64 = v53.wrapping_add(v54);
    let mut v56: u8 = ((v55 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u64 = (18446744073707056937 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u64 = v55 ^ v53;
    let mut v60: u64 = v59 & v58;
    let mut v61: u8 = ((v55 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = v55 as u8;
    let mut v63: u8 = (v62 as u64 >> 4 as u64) as u8;
    let mut v64: u8 = (v63 as u64 ^ v62 as u64) as u8;
    let mut v65: u8 = (v64 as u64 >> 2 as u64) as u8;
    let mut v66: u8 = (v65 as u64 ^ v64 as u64) as u8;
    let mut v67: u8 = (v66 as u64 >> 1 as u64) as u8;
    let mut v68: u8 = (v67 as u64 ^ v66 as u64) as u8;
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
    let mut v86: u8 = ((v68 as u64) << 2 as u64)
        as u8;
    let mut v87: u8 = (v86 as u64 & 4 as u64 as u64)
        as u8;
    let mut v88: u8 = v56;
    let mut v89: u8 = (v87 as u64 | v88 as u64) as u8;
    let mut v90: u8 = (v89 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v61 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v55 >> 56 as u64;
    let mut v94: u64 = v93 & 128 as u64 as u64;
    let mut v95: u64 = v60 >> 52 as u64;
    let mut v96: u64 = v95 & 2048 as u64 as u64;
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v30 = v99;
    *v31 = 2245 as u64 as u64;
    return v69;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261120(ctx: *mut super::prefix_context, 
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
    let mut v27: u32 = v11 as u32;
    let mut v28: u32 = (v27 as u64)
        .wrapping_add(611590213 as u64 as u64) as u32;
    let mut v29: u64 = v28 as u64;
    let mut v30: u64 = *v14;
    let mut v31: u64 = v30
        & 18446744073709551360 as u64 as u64;
    let mut v32: u8 = ((v28 < 611590214 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v31 | v33;
    let mut v35: u32 = (v27 as u64)
        .wrapping_add(4294967295 as u64 as u64) as u32;
    let mut v36: u8 = ((v35 < 3683377082 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v37: u64 = v36 as u64;
    let mut v38: u64 = v0.wrapping_add(v37);
    let mut v39: u64 = v38 << 32 as u64;
    let mut v40: u64 = (v39 as i64 >> 30 as u64)
        as u64;
    let mut v41: u64 = v40.wrapping_add(v16);
    let mut v42: u64 = prefix_read_sized::<4>(ctx, v41);
    let mut v43: u64 = v42 << 32 as u64;
    let mut v44: u64 = (v43 as i64 >> 32 as u64)
        as u64;
    let mut v45: u64 = p1
        .wrapping_add(2494752 as u64 as u64);
    let mut v46: u64 = v44.wrapping_add(v45);
    let mut v47: u8 = ((v46 < v44) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v48: u64 = (18446744073707056863 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v49: u64 = v48 ^ v44;
    let mut v50: u64 = v46 ^ v44;
    let mut v51: u64 = v50 & v49;
    let mut v52: u8 = ((v46 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v53: u8 = v46 as u8;
    let mut v54: u8 = (v53 as u64 >> 4 as u64) as u8;
    let mut v55: u8 = (v54 as u64 ^ v53 as u64) as u8;
    let mut v56: u8 = (v55 as u64 >> 2 as u64) as u8;
    let mut v57: u8 = (v56 as u64 ^ v55 as u64) as u8;
    let mut v58: u8 = (v57 as u64 >> 1 as u64) as u8;
    let mut v59: u8 = (v58 as u64 ^ v57 as u64) as u8;
    *p0 = v0;
    *v1 = v45;
    *v2 = v29;
    *v3 = 0 as u64 as u64;
    *v4 = v37;
    *v5 = v46;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v13;
    *v14 = v34;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    let mut v76: u8 = ((v59 as u64) << 2 as u64)
        as u8;
    let mut v77: u8 = (v76 as u64 & 4 as u64 as u64)
        as u8;
    let mut v78: u8 = v47;
    let mut v79: u8 = (v77 as u64 | v78 as u64) as u8;
    let mut v80: u8 = (v79 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v81: u64 = v80 as u64;
    let mut v82: u64 = (if v52 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v83: u64 = v46 >> 56 as u64;
    let mut v84: u64 = v83 & 128 as u64 as u64;
    let mut v85: u64 = v51 >> 52 as u64;
    let mut v86: u64 = v85 & 2048 as u64 as u64;
    let mut v87: u64 = v84 | v82;
    let mut v88: u64 = v87 | v86;
    let mut v89: u64 = v88 | v81;
    *v25 = v89;
    *v26 = 2245 as u64 as u64;
    let mut v92: u64 = v46.wrapping_sub(p1);
    return v92;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261157(ctx: *mut super::prefix_context, 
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
    let mut v33: u64 = v6 & 4294967040 as u64 as u64;
    let mut v34: u64 = v20 & 255 as u64 as u64;
    let mut v35: u64 = v34 | v33;
    let mut v36: u32 = v8 as u32;
    let mut v37: u32 = (v36 as u64)
        .wrapping_mul(49 as u64 as u64) as u32;
    let mut v38: u32 = v35 as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_mul(4294963245 as u64 as u64) as u32;
    let mut v40: u32 = v0 as u32;
    let mut v41: u32 = (v37 as u64).wrapping_add(v40 as u64) as u32;
    let mut v42: u32 = (v41 as u64).wrapping_add(v39 as u64) as u32;
    let mut v43: u64 = v42 as i32 as u64;
    let mut v44: u32 = (v42 as u64)
        .wrapping_add(4294967291 as u64 as u64) as u32;
    let mut v45: u64 = v44 as u64;
    let mut v46: u64 = v43 << 2 as u64;
    let mut v47: u64 = v46.wrapping_add(v22);
    let mut v48: u64 = prefix_read_sized::<4>(ctx, v47);
    let mut v49: u64 = v48 << 32 as u64;
    let mut v50: u64 = (v49 as i64 >> 32 as u64)
        as u64;
    let mut v51: u64 = p1
        .wrapping_add(2494807 as u64 as u64);
    let mut v52: u64 = v50.wrapping_add(v51);
    let mut v53: u8 = ((v52 < v50) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v54: u64 = (18446744073707056808 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v55: u64 = v54 ^ v50;
    let mut v56: u64 = v52 ^ v50;
    let mut v57: u64 = v56 & v55;
    let mut v58: u8 = ((v52 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v59: u8 = v52 as u8;
    let mut v60: u8 = (v59 as u64 >> 4 as u64) as u8;
    let mut v61: u8 = (v60 as u64 ^ v59 as u64) as u8;
    let mut v62: u8 = (v61 as u64 >> 2 as u64) as u8;
    let mut v63: u8 = (v62 as u64 ^ v61 as u64) as u8;
    let mut v64: u8 = (v63 as u64 >> 1 as u64) as u8;
    let mut v65: u8 = (v64 as u64 ^ v63 as u64) as u8;
    let mut v66: u64 = p1
        .wrapping_add(2494864 as u64 as u64);
    let mut v67: u64 = v52.wrapping_sub(p1);
    *p0 = 611590214 as u64 as u64;
    *v1 = v2;
    *v3 = v4;
    *v5 = v45;
    *v7 = v52;
    *v9 = v10;
    *v11 = v12;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v66;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    *v27 = v28;
    *v29 = v30;
    let mut v84: u8 = ((v65 as u64) << 2 as u64)
        as u8;
    let mut v85: u8 = (v84 as u64 & 4 as u64 as u64)
        as u8;
    let mut v86: u8 = v53;
    let mut v87: u8 = (v85 as u64 | v86 as u64) as u8;
    let mut v88: u8 = (v87 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v89: u64 = v88 as u64;
    let mut v90: u64 = (if v58 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v91: u64 = v52 >> 56 as u64;
    let mut v92: u64 = v91 & 128 as u64 as u64;
    let mut v93: u64 = v57 >> 52 as u64;
    let mut v94: u64 = v93 & 2048 as u64 as u64;
    let mut v95: u64 = v92 | v90;
    let mut v96: u64 = v95 | v94;
    let mut v97: u64 = v96 | v89;
    *v31 = v97;
    *v32 = 2245 as u64 as u64;
    return v67;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261190(ctx: *mut super::prefix_context, 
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
    let mut v27: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v4;
    let mut v30: u32 = v12 as u32;
    let mut v31: u8 = ((v30 > 3683377082 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u32 = v29 as u32;
    let mut v33: u64 = v29 & 4294967295 as u64 as u64;
    let mut v34: u32 = v0 as u32;
    let mut v35: u64 = v0
        .wrapping_add(3683377082 as u64 as u64);
    let mut v36: u64 = v35 & 4294967295 as u64 as u64;
    let mut v37: u8 = ((v34 > 611590212 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v38: u8 = ((v37 as u64 ^ v31 as u64) as u8
        as u64 & 1 as u64) as u8;
    let mut v39: u32 = v3 as u32;
    let mut v40: u8 = ((v34 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v41: u8 = ((if v38 as i32 != 0 {
        v40 as i32
    } else {
        v31 as i32
    }) as u8 as u64 & 1 as u64)
        as u8;
    let mut v42: u64 = v22.wrapping_add(v36);
    let mut v43: u64 = prefix_read_sized::<1>(ctx, v42);
    let mut v44: u64 = v36.wrapping_add(24 as u64 as u64);
    let mut v45: u64 = v44.wrapping_add(v26);
    let mut v46: u64 = v43 & 255 as u64 as u64;
    prefix_write_sized::<1>(ctx, v45, v46);
    let mut v48: u32 = v41 as u32;
    let mut v49: u8 = ((v41 as u64 ^ 1 as u64 as u64)
        as u8 as u64 & 1 as u64)
        as u8;
    let mut v50: u64 = v49 as u64;
    let mut v51: u64 = (if v41 as i32 != 0 {
        0 as u64
    } else {
        4294963200 as u64
    }) as u64;
    let mut v52: u64 = v51 | v50;
    let mut v53: u64 = v52.wrapping_add(v29);
    let mut v54: u64 = v53 & 4294967295 as u64 as u64;
    let mut v55: u32 = (v32 as u64).wrapping_add(v48 as u64) as u32;
    let mut v56: u64 = v55 as u64;
    let mut v57: u64 = v55 as i32 as u64;
    let mut v58: u64 = v57 << 2 as u64;
    let mut v59: u64 = v58.wrapping_add(v18);
    let mut v60: u64 = prefix_read_sized::<4>(ctx, v59);
    let mut v61: u64 = v60 << 32 as u64;
    let mut v62: u64 = (v61 as i64 >> 32 as u64)
        as u64;
    let mut v63: u64 = v62.wrapping_add(v16);
    let mut v64: u32 = (v34 as u64)
        .wrapping_add(1 as u64 as u64) as u32;
    let mut v65: u8 = ((v34 == 4294967295 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v66: u32 = (v34 as u64
        ^ 4294967295 as u64 as u64) as u32;
    let mut v67: u32 = (v64 as u64 & v66 as u64) as u32;
    let mut v68: u8 = ((v64 == 0 as u64 as u32)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v69: u8 = v64 as u8;
    let mut v70: u8 = (v69 as u64 >> 4 as u64) as u8;
    let mut v71: u8 = (v70 as u64 ^ v69 as u64) as u8;
    let mut v72: u8 = (v71 as u64 >> 2 as u64) as u8;
    let mut v73: u8 = (v72 as u64 ^ v71 as u64) as u8;
    let mut v74: u8 = (v73 as u64 >> 1 as u64) as u8;
    let mut v75: u8 = (v74 as u64 ^ v73 as u64) as u8;
    let mut v76: u64 = v64 as u64;
    *p0 = v76;
    *v1 = v56;
    *v2 = v3;
    *v4 = v54;
    *v5 = v63;
    *v6 = v33;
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
    let mut v93: u8 = ((v75 as u64) << 2 as u64)
        as u8;
    let mut v94: u8 = (v93 as u64 & 4 as u64 as u64)
        as u8;
    let mut v95: u8 = v65;
    let mut v96: u8 = (v94 as u64 | v95 as u64) as u8;
    let mut v97: u8 = (v96 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v98: u64 = v97 as u64;
    let mut v99: u64 = (if v68 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v100: u32 = (v64 as u64 >> 24 as u64)
        as u32;
    let mut v101: u32 = (v100 as u64
        & 128 as u64 as u64) as u32;
    let mut v102: u64 = v101 as u64;
    let mut v103: u32 = (v67 as u64 >> 20 as u64)
        as u32;
    let mut v104: u32 = (v103 as u64
        & 2048 as u64 as u64) as u32;
    let mut v105: u64 = v104 as u64;
    let mut v106: u64 = v99 | v102;
    let mut v107: u64 = v106 | v105;
    let mut v108: u64 = v107 | v98;
    *v27 = v108;
    *v28 = 2245 as u64 as u64;
    let mut v111: u64 = v63.wrapping_sub(p1);
    return v111;
}
pub(crate) unsafe fn temari_spc_prefix_caller_2611f0(ctx: *mut super::prefix_context, 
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
    let mut v31: u32 = v4 as u32;
    let mut v32: u32 = (v31 as u64)
        .wrapping_add(4099 as u64 as u64) as u32;
    let mut v33: u64 = v32 as u64;
    let mut v34: u64 = v32 as i32 as u64;
    let mut v35: u64 = v34 << 2 as u64;
    let mut v36: u64 = v20.wrapping_add(v35);
    let mut v37: u64 = prefix_read_sized::<4>(ctx, v36);
    let mut v38: u64 = v37 << 32 as u64;
    let mut v39: u64 = (v38 as i64 >> 32 as u64)
        as u64;
    let mut v40: u64 = p1
        .wrapping_add(2494960 as u64 as u64);
    let mut v41: u64 = v39.wrapping_add(v40);
    let mut v42: u8 = ((v41 < v39) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v43: u64 = (18446744073707056655 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v44: u64 = v43 ^ v39;
    let mut v45: u64 = v41 ^ v39;
    let mut v46: u64 = v45 & v44;
    let mut v47: u8 = ((v41 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v48: u8 = v41 as u8;
    let mut v49: u8 = (v48 as u64 >> 4 as u64) as u8;
    let mut v50: u8 = (v49 as u64 ^ v48 as u64) as u8;
    let mut v51: u8 = (v50 as u64 >> 2 as u64) as u8;
    let mut v52: u8 = (v51 as u64 ^ v50 as u64) as u8;
    let mut v53: u8 = (v52 as u64 >> 1 as u64) as u8;
    let mut v54: u8 = (v53 as u64 ^ v52 as u64) as u8;
    let mut v55: u64 = v41.wrapping_sub(p1);
    *p0 = v41;
    *v0 = v1;
    *v2 = v40;
    *v3 = v33;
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
    let mut v72: u8 = ((v54 as u64) << 2 as u64)
        as u8;
    let mut v73: u8 = (v72 as u64 & 4 as u64 as u64)
        as u8;
    let mut v74: u8 = v42;
    let mut v75: u8 = (v73 as u64 | v74 as u64) as u8;
    let mut v76: u8 = (v75 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v77: u64 = v76 as u64;
    let mut v78: u64 = (if v47 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v79: u64 = v41 >> 56 as u64;
    let mut v80: u64 = v79 & 128 as u64 as u64;
    let mut v81: u64 = v46 >> 52 as u64;
    let mut v82: u64 = v81 & 2048 as u64 as u64;
    let mut v83: u64 = v80 | v78;
    let mut v84: u64 = v83 | v82;
    let mut v85: u64 = v84 | v77;
    *v29 = v85;
    *v30 = 2245 as u64 as u64;
    return v55;
}
pub(crate) unsafe fn temari_spc_prefix_caller_26120a(ctx: *mut super::prefix_context, 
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
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: u64 = v9
        .wrapping_add(18446744073709550576 as u64 as u64);
    prefix_write_sized::<8>(ctx, v32, v13);
    let mut v34: u64 = v9
        .wrapping_add(18446744073709551264 as u64 as u64);
    prefix_write_sized::<8>(ctx, v34, v15);
    let mut v36: u64 = v25 & 4294967295 as u64 as u64;
    let mut v37: u64 = p1
        .wrapping_add(2487584 as u64 as u64);
    let mut v38: u64 = v9
        .wrapping_add(18446744073709551064 as u64 as u64);
    let mut v39: u64 = prefix_read_sized::<8>(ctx, v38);
    let mut v40: u64 = v9
        .wrapping_add(18446744073709551440 as u64 as u64);
    prefix_write_sized::<8>(ctx, v40, v39);
    let mut v42: u64 = v9
        .wrapping_add(18446744073709551088 as u64 as u64);
    let mut v43: u64 = prefix_read_sized::<4>(ctx, v42);
    let mut v44: u64 = v43 & 4294967295 as u64 as u64;
    let mut v45: u64 = v9
        .wrapping_add(18446744073709551048 as u64 as u64);
    let mut v46: u64 = prefix_read_sized::<8>(ctx, v45);
    let mut v47: u64 = v46.wrapping_sub(p1);
    *p0 = v39;
    *v0 = v1;
    *v2 = v44;
    *v3 = v37;
    *v4 = v5;
    *v6 = v7;
    *v8 = v9;
    *v10 = v11;
    *v12 = v36;
    *v14 = v37;
    *v16 = v17;
    *v18 = v19;
    *v20 = v21;
    *v22 = v23;
    *v24 = v25;
    *v26 = v27;
    let mut v64: u64 = v29 & 2245 as u64 as u64;
    let mut v65: u64 = v31 & 2245 as u64 as u64;
    *v28 = v64;
    *v30 = v65;
    return v47;
}
pub(crate) unsafe fn temari_spc_prefix_caller_261250(ctx: *mut super::prefix_context, 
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
        .wrapping_add(18446744073709551040 as u64 as u64);
    let mut v33: u64 = v6 & 4294967295 as u64 as u64;
    prefix_write_sized::<4>(ctx, v32, v33);
    let mut v35: u32 = v9 as u32;
    let mut v36: u32 = v4 as u32;
    let mut v37: u32 = (v35 as u64).wrapping_sub(v36 as u64) as u32;
    let mut v38: u32 = ((v37 as u64) << 1 as u64)
        as u32;
    let mut v39: u32 = (v38 as u64)
        .wrapping_add(276898382 as u64 as u64) as u32;
    let mut v40: u32 = (v39 as u64
        & 2198679888 as u64 as u64) as u32;
    let mut v41: u32 = (v37 as u64)
        .wrapping_add(3385272783 as u64 as u64) as u32;
    let mut v42: u32 = (v41 as u64).wrapping_sub(v40 as u64) as u32;
    let mut v43: u64 = v42 as u64;
    let mut v44: u64 = v25 << 32 as u64;
    let mut v45: u64 = v25
        .wrapping_add(4294967293 as u64 as u64);
    let mut v46: u64 = v45 & 4294967295 as u64 as u64;
    let mut v47: u64 = v11
        .wrapping_add(18446744073709551032 as u64 as u64);
    prefix_write_sized::<4>(ctx, v47, v46);
    let mut v49: u64 = (v44 as i64 >> 30 as u64)
        as u64;
    let mut v50: u64 = v49.wrapping_add(v2);
    let mut v51: u64 = prefix_read_sized::<4>(ctx, v50);
    let mut v52: u64 = v51 << 32 as u64;
    let mut v53: u64 = (v52 as i64 >> 32 as u64)
        as u64;
    let mut v54: u64 = p1
        .wrapping_add(2495056 as u64 as u64);
    let mut v55: u64 = v53.wrapping_add(v54);
    let mut v56: u8 = ((v55 < v53) as i32 as u8
        as u64 & 1 as u64) as u8;
    let mut v57: u64 = (18446744073707056559 as u64
        as u64)
        .wrapping_sub(p1);
    let mut v58: u64 = v57 ^ v53;
    let mut v59: u64 = v55 ^ v53;
    let mut v60: u64 = v59 & v58;
    let mut v61: u8 = ((v55 == 0 as u64 as u64)
        as i32 as u8 as u64
        & 1 as u64) as u8;
    let mut v62: u8 = v55 as u8;
    let mut v63: u8 = (v62 as u64 >> 4 as u64) as u8;
    let mut v64: u8 = (v63 as u64 ^ v62 as u64) as u8;
    let mut v65: u8 = (v64 as u64 >> 2 as u64) as u8;
    let mut v66: u8 = (v65 as u64 ^ v64 as u64) as u8;
    let mut v67: u8 = (v66 as u64 >> 1 as u64) as u8;
    let mut v68: u8 = (v67 as u64 ^ v66 as u64) as u8;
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
    let mut v86: u8 = ((v68 as u64) << 2 as u64)
        as u8;
    let mut v87: u8 = (v86 as u64 & 4 as u64 as u64)
        as u8;
    let mut v88: u8 = v56;
    let mut v89: u8 = (v87 as u64 | v88 as u64) as u8;
    let mut v90: u8 = (v89 as u64 ^ 4 as u64 as u64)
        as u8;
    let mut v91: u64 = v90 as u64;
    let mut v92: u64 = (if v61 as i32 != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v93: u64 = v55 >> 56 as u64;
    let mut v94: u64 = v93 & 128 as u64 as u64;
    let mut v95: u64 = v60 >> 52 as u64;
    let mut v96: u64 = v95 & 2048 as u64 as u64;
    let mut v97: u64 = v94 | v92;
    let mut v98: u64 = v97 | v96;
    let mut v99: u64 = v98 | v91;
    *v30 = v99;
    *v31 = 2245 as u64 as u64;
    return v69;
}

// Dynamic-width entry points preserve the original validation behavior. Generated
// callers select a fixed-width specialization, shared across all call sites.
pub(crate) unsafe fn prefix_read(ctx: *mut prefix_context, address: u64, size: u64) -> u64 {
    match size {
        1 => prefix_read_sized::<1>(ctx, address),
        2 => prefix_read_sized::<2>(ctx, address),
        4 => prefix_read_sized::<4>(ctx, address),
        8 => prefix_read_sized::<8>(ctx, address),
        _ => { (*ctx).error = 2; 0 }
    }
}
pub(crate) unsafe fn prefix_write(ctx: *mut prefix_context, address: u64, size: u64, value: u64) {
    match size {
        1 => prefix_write_sized::<1>(ctx, address, value),
        2 => prefix_write_sized::<2>(ctx, address, value),
        4 => prefix_write_sized::<4>(ctx, address, value),
        8 => prefix_write_sized::<8>(ctx, address, value),
        _ => { (*ctx).error = 5; }
    }
}
#[cfg(test)]
#[path = "group_0_tests.rs"]
mod tests;
