#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::memory::{calloc,free,memcpy,memset};
use super::core_tables::{ro_data,relocated_rw as rw_data};
use super::payload_kernel::*;

pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct payload_context {
    pub stack: [u8; 200704],
    pub rw: [u8; 170020],
    pub digest: [u8; 64],
    pub retained: [u8; 64],
    pub r1: [u8; 48],
    pub publication: [u8; 48],
    pub record_a: [u8; 4096],
    pub record_b: [u8; 4096],
    pub cipher: [u8; 16],
    pub exchange: [u8; 768],
    pub scratch: [u8; 262144],
    pub seedtable: [u8; 4],
    pub destination: [u8; 48],
    pub table0: [u8; 1028],
    pub table1: [u8; 1032],
    pub table2: [u8; 24],
    pub table3: [u8; 1032],
    pub table4: [u8; 1028],
    pub pc: u64,
    pub output_address: u64,
    pub output_count: u64,
    pub error: u32,
}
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
pub const CORE: u64 = 0x100000000 as u64;
static codec_bias: [u8; 16] = [
    63 as i32 as u8,
    39 as i32 as u8,
    208 as i32 as u8,
    207 as i32 as u8,
    104 as i32 as u8,
    192 as i32 as u8,
    138 as i32 as u8,
    6 as i32 as u8,
    79 as i32 as u8,
    182 as i32 as u8,
    252 as i32 as u8,
    120 as i32 as u8,
    39 as i32 as u8,
    126 as i32 as u8,
    248 as i32 as u8,
    159 as i32 as u8,
];

unsafe fn locate(ctx: *mut payload_context, mut address: u64) -> *mut u8 {
    let mut p: *mut payload_context = ctx;
    if address >= 90160221716480 as u64
        && address.wrapping_sub(90160221716480 as u64) < 200704 as u64
    {
        return (&raw mut (*p).stack as *mut u8)
            .offset(address.wrapping_sub(90160221716480 as u64) as isize)
            as *mut u8;
    }
    if address >= 4301705216 as u64
        && address.wrapping_sub(4301705216 as u64) < 170020 as u64
    {
        return (&raw mut (*p).rw as *mut u8)
            .offset(address.wrapping_sub(4301705216 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060710285328 as u64
        && address.wrapping_sub(89060710285328 as u64) < 64 as u64
    {
        return (&raw mut (*p).digest as *mut u8)
            .offset(address.wrapping_sub(89060710285328 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060710350976 as u64
        && address.wrapping_sub(89060710350976 as u64) < 64 as u64
    {
        return (&raw mut (*p).retained as *mut u8)
            .offset(address.wrapping_sub(89060710350976 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060978720768 as u64
        && address.wrapping_sub(89060978720768 as u64) < 48 as u64
    {
        return (&raw mut (*p).r1 as *mut u8)
            .offset(address.wrapping_sub(89060978720768 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060978786304 as u64
        && address.wrapping_sub(89060978786304 as u64) < 48 as u64
    {
        return (&raw mut (*p).publication as *mut u8)
            .offset(address.wrapping_sub(89060978786304 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060978851840 as u64
        && address.wrapping_sub(89060978851840 as u64) < 4096 as u64
    {
        return (&raw mut (*p).record_a as *mut u8)
            .offset(address.wrapping_sub(89060978851840 as u64) as isize)
            as *mut u8;
    }
    if address >= 89060978917376 as u64
        && address.wrapping_sub(89060978917376 as u64) < 4096 as u64
    {
        return (&raw mut (*p).record_b as *mut u8)
            .offset(address.wrapping_sub(89060978917376 as u64) as isize)
            as *mut u8;
    }
    if address >= 89061247156224 as u64
        && address.wrapping_sub(89061247156224 as u64) < 16 as u64
    {
        return (&raw mut (*p).cipher as *mut u8)
            .offset(address.wrapping_sub(89061247156224 as u64) as isize)
            as *mut u8;
    }
    if address >= 89061515591680 as u64
        && address.wrapping_sub(89061515591680 as u64) < 768 as u64
    {
        return (&raw mut (*p).exchange as *mut u8)
            .offset(address.wrapping_sub(89061515591680 as u64) as isize)
            as *mut u8;
    }
    if address >= 98956314935296 as u64
        && address.wrapping_sub(98956314935296 as u64) < 262144 as u64
    {
        return (&raw mut (*p).scratch as *mut u8)
            .offset(address.wrapping_sub(98956314935296 as u64) as isize)
            as *mut u8;
    }
    if address >= 92359245168640 as u64
        && address.wrapping_sub(92359245168640 as u64) < 4 as u64
    {
        return (&raw mut (*p).seedtable as *mut u8)
            .offset(address.wrapping_sub(92359245168640 as u64) as isize)
            as *mut u8;
    }
    if address >= 139638245163008 as u64
        && address.wrapping_sub(139638245163008 as u64) < 48 as u64
    {
        return (&raw mut (*p).destination as *mut u8)
            .offset(address.wrapping_sub(139638245163008 as u64) as isize)
            as *mut u8;
    }
    if address >= 87961198657536 as u64
        && address.wrapping_sub(87961198657536 as u64) < 1028 as u64
    {
        return (&raw mut (*p).table0 as *mut u8)
            .offset(address.wrapping_sub(87961198657536 as u64) as isize)
            as *mut u8;
    }
    if address >= 87961198723072 as u64
        && address.wrapping_sub(87961198723072 as u64) < 1032 as u64
    {
        return (&raw mut (*p).table1 as *mut u8)
            .offset(address.wrapping_sub(87961198723072 as u64) as isize)
            as *mut u8;
    }
    if address >= 87961198788608 as u64
        && address.wrapping_sub(87961198788608 as u64) < 24 as u64
    {
        return (&raw mut (*p).table2 as *mut u8)
            .offset(address.wrapping_sub(87961198788608 as u64) as isize)
            as *mut u8;
    }
    if address >= 87961198854144 as u64
        && address.wrapping_sub(87961198854144 as u64) < 1032 as u64
    {
        return (&raw mut (*p).table3 as *mut u8)
            .offset(address.wrapping_sub(87961198854144 as u64) as isize)
            as *mut u8;
    }
    if address >= 87961198919680 as u64
        && address.wrapping_sub(87961198919680 as u64) < 1028 as u64
    {
        return (&raw mut (*p).table4 as *mut u8)
            .offset(address.wrapping_sub(87961198919680 as u64) as isize)
            as *mut u8;
    }
    return ::core::ptr::null_mut::<u8>();
}
#[inline(always)]
pub unsafe fn temari_payload_read(ctx: *mut payload_context, 
    mut address: u64,
    mut size: u64,
) -> u64 {
    let mut value: u64 = 0 as u64;
    if size > 8 as u64 {
        (*ctx).error = 1 as u32;
        return 0 as u64;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut p: *mut u8 = locate(ctx, address.wrapping_add(i));
        let mut byte: u8 = 0 as u8;
        if !p.is_null() {
            byte = *p;
        } else if address.wrapping_add(i) >= 4294967296 as u64
            && address.wrapping_add(i).wrapping_sub(4294967296 as u64)
                < 900552 as u64
        {
            byte = ro_data[address.wrapping_add(i).wrapping_sub(4294967296 as u64)
                as usize];
        } else {
            (*ctx).error = 2 as u32;
        }
        value |= (byte as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return value;
}
#[inline(always)]
pub unsafe fn temari_payload_write(ctx: *mut payload_context, 
    mut address: u64,
    mut size: u64,
    mut value: u64,
) {
    if size > 8 as u64 {
        (*ctx).error = 3 as u32;
        return;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut p: *mut u8 = locate(ctx, address.wrapping_add(i));
        if p.is_null() {
            (*ctx).error = 4 as u32;
        } else {
            *p = (value >> (8 as u64).wrapping_mul(i)) as u8;
        }
        i = i.wrapping_add(1);
    }
    if (*ctx).pc == 4098446 as u64 {
        if size != 1 as u64 || (*ctx).output_count >= 16 as u64
            || (*ctx).output_count != 0
                && address
                    != (*ctx).output_address.wrapping_add((*ctx).output_count)
        {
            (*ctx).error = 5 as u32;
        } else {
            if (*ctx).output_count == 0 {
                (*ctx).output_address = address;
            }
            (*ctx).output_count = (*ctx).output_count.wrapping_add(1);
        }
    }
}
pub unsafe fn temari_ckc_payload_block16(
    mut digest: *const u8,
    mut retained: *const u8,
    mut iv: *const u8,
    mut cipher: *const u8,
    mut output: *mut u8,
) -> i32 {
    let mut current_block: u64;
    if digest.is_null() || retained.is_null() || iv.is_null() || cipher.is_null()
        || output.is_null()
    {
        return -(1 as i32);
    }
    let mut p: *mut payload_context = calloc(
        1 as usize,
        ::core::mem::size_of::<payload_context>() as usize,
    ) as *mut payload_context;
    if p.is_null() {
        return -(2 as i32);
    }
    memcpy(
        &raw mut (*p).rw as *mut u8 as *mut ::core::ffi::c_void,
        &raw const rw_data as *const u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[u8; 170020]>() as usize,
    );
    let mut i: u32 = 0 as u32;
    while i < 16 as u32 {
        (*p).digest[i as usize] = (*digest.offset(i as isize) as i32
            ^ codec_bias[i as usize] as i32) as u8;
        (*p).retained[i as usize] = *retained.offset(i as isize);
        i = i.wrapping_add(1);
    }
    memcpy(
        (&raw mut (*p).exchange as *mut u8)
            .offset(0x2ec as i32 as isize) as *mut ::core::ffi::c_void,
        iv as *const ::core::ffi::c_void,
        16 as usize,
    );
    memcpy(
        &raw mut (*p).cipher as *mut u8 as *mut ::core::ffi::c_void,
        cipher as *const ::core::ffi::c_void,
        16 as usize,
    );
    temari_payload_write_sized::<4>(p, 4301872560 as u64, 0 as u64);
    temari_payload_write_sized::<8>(p,
        4301872528 as u64,
        92359245168640 as u64);
    temari_payload_write_sized::<8>(p,
        90160221906312 as u64,
        4295295776 as u64);
    temari_payload_write_sized::<8>(p,
        90160221906320 as u64,
        4295474192 as u64);
    temari_payload_write_sized::<8>(p,
        90160221906400 as u64,
        4295731040 as u64);
    temari_payload_write_sized::<8>(p,
        90160221907328 as u64,
        4295449408 as u64);
    temari_payload_write_sized::<8>(p,
        90160221909208 as u64,
        6174015495 as u64);
    temari_payload_write_sized::<8>(p,
        90160221909216 as u64,
        4295182768 as u64);
    temari_payload_write_sized::<8>(p,
        90160221909224 as u64,
        4295385984 as u64);
    temari_payload_write_sized::<8>(p,
        90160221909232 as u64,
        4295716960 as u64);
    temari_payload_write_sized::<8>(p,
        90160221911344 as u64,
        4295870416 as u64);
    temari_payload_write_sized::<8>(p,
        90160221912792 as u64,
        4301872560 as u64);
    temari_payload_write_sized::<8>(p,
        90160221912816 as u64,
        4301872528 as u64);
    temari_payload_write_sized::<8>(p, 90160221912904 as u64, 8 as u64);
    temari_payload_write_sized::<8>(p,
        90160221897048 as u64,
        89060978720768 as u64);
    temari_payload_write_sized::<8>(p,
        90160221901352 as u64,
        89060710350976 as u64);
    temari_payload_write_sized::<8>(p,
        90160221907600 as u64,
        89060978786304 as u64);
    temari_payload_write_sized::<8>(p,
        90160221910112 as u64,
        89061247156224 as u64);
    temari_payload_write_sized::<8>(p,
        90160221910976 as u64,
        10414304287995475928 as u64);
    temari_payload_write_sized::<8>(p,
        90160221912944 as u64,
        89060710285328 as u64);
    temari_payload_write_sized::<8>(p, 90160221913024 as u64, 0 as u64);
    temari_payload_write_sized::<8>(p,
        90160221912376 as u64,
        4340968707926790149 as u64);
    temari_payload_write_sized::<8>(p,
        90160221909552 as u64,
        1756354525153523392 as u64);
    temari_payload_write_sized::<8>(p,
        90160221901032 as u64,
        103669286742772160 as u64);
    temari_payload_write_sized::<8>(p,
        89061515591928 as u64,
        7479095646504262822 as u64);
    let mut regs: [u64; 50] = [
        0 as i32 as u64,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    regs[6 as i32 as usize] = 90160221913088 as u64
        as u64;
    regs[7 as i32 as usize] = 90160221787568 as u64
        as u64;
    regs[8 as i32 as usize] = 89060710350976 as u64
        as u64;
    regs[14 as i32 as usize] = 89060710350976 as u64
        as u64;
    regs[4 as i32 as usize] = 10259 as u64
        as u64;
    regs[1 as i32 as usize] = 15 as u64 as u64;
    regs[15 as i32 as usize] = 4294996816 as u64
        as u64;
    regs[16 as i32 as usize] = 0x202 as u64;
    regs[17 as i32 as usize] = 0x8c5 as u64;
    let mut pc: u64 = 4181430 as u64;
    let mut steps: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    loop {
        if !(!(pc == 4098454 as u64 && (*p).output_count == 16 as u64)
            && (*p).error == 0
            && {
                let fresh0 = steps;
                steps = steps.wrapping_add(1);
                fresh0 < 20000 as u32
            })
        {
            current_block = 13114814261106982490;
            break;
        }
        (*p).pc = pc;
        match pc {
            903120 => {
                pc = temari_payload_block_dc7d0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            903192 => {
                pc = temari_payload_block_dc818(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            903217 => {
                pc = temari_payload_block_dc831(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            903251 => {
                pc = temari_payload_block_dc853(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            903333 => {
                pc = temari_payload_block_dc8a5(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1797225 => {
                pc = temari_payload_block_1b6c69(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1797294 => {
                pc = temari_payload_block_1b6cae(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1797360 => {
                pc = temari_payload_block_1b6cf0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1797476 => {
                pc = temari_payload_block_1b6d64(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1797505 => {
                pc = temari_payload_block_1b6d81(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            1799219 => {
                pc = temari_payload_block_1b7433(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934381 => {
                pc = temari_payload_block_3c08ad(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934594 => {
                pc = temari_payload_block_3c0982(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934660 => {
                pc = temari_payload_block_3c09c4(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934740 => {
                pc = temari_payload_block_3c0a14(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934832 => {
                pc = temari_payload_block_3c0a70(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3934970 => {
                pc = temari_payload_block_3c0afa(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935552 => {
                pc = temari_payload_block_3c0d40(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3937905 => {
                pc = temari_payload_block_3c1671(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3938004 => {
                pc = temari_payload_block_3c16d4(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3938098 => {
                pc = temari_payload_block_3c1732(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3938281 => {
                pc = temari_payload_block_3c17e9(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3938457 => {
                pc = temari_payload_block_3c1899(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3938514 => {
                pc = temari_payload_block_3c18d2(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939214 => {
                pc = temari_payload_block_3c1b8e(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939246 => {
                pc = temari_payload_block_3c1bae(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939321 => {
                pc = temari_payload_block_3c1bf9(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939432 => {
                pc = temari_payload_block_3c1c68(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939453 => {
                pc = temari_payload_block_3c1c7d(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939470 => {
                pc = temari_payload_block_3c1c8e(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939561 => {
                pc = temari_payload_block_3c1ce9(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3939856 => {
                pc = temari_payload_block_3c1e10(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3941672 => {
                pc = temari_payload_block_3c2528(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3941760 => {
                pc = temari_payload_block_3c2580(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3942788 => {
                pc = temari_payload_block_3c2984(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3943888 => {
                pc = temari_payload_block_3c2dd0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3944439 => {
                pc = temari_payload_block_3c2ff7(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3944512 => {
                pc = temari_payload_block_3c3040(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3945008 => {
                pc = temari_payload_block_3c3230(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3968800 => {
                pc = temari_payload_block_3c8f20(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3970136 => {
                pc = temari_payload_block_3c9458(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3970496 => {
                pc = temari_payload_block_3c95c0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3971828 => {
                pc = temari_payload_block_3c9af4(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3974288 => {
                pc = temari_payload_block_3ca490(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3975141 => {
                pc = temari_payload_block_3ca7e5(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3975200 => {
                pc = temari_payload_block_3ca820(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3975973 => {
                pc = temari_payload_block_3cab25(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3978752 => {
                pc = temari_payload_block_3cb600(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3980120 => {
                pc = temari_payload_block_3cbb58(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3980448 => {
                pc = temari_payload_block_3cbca0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3981768 => {
                pc = temari_payload_block_3cc1c8(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3984256 => {
                pc = temari_payload_block_3ccb80(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3985117 => {
                pc = temari_payload_block_3ccedd(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3985184 => {
                pc = temari_payload_block_3ccf20(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3986102 => {
                pc = temari_payload_block_3cd2b6(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3992128 => {
                pc = temari_payload_block_3cea40(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3994213 => {
                pc = temari_payload_block_3cf265(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3994944 => {
                pc = temari_payload_block_3cf540(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3997308 => {
                pc = temari_payload_block_3cfe7c(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4000688 => {
                pc = temari_payload_block_3d0bb0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4002255 => {
                pc = temari_payload_block_3d11cf(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4002304 => {
                pc = temari_payload_block_3d1200(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4003910 => {
                pc = temari_payload_block_3d1846(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4006704 => {
                pc = temari_payload_block_3d2330(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4008885 => {
                pc = temari_payload_block_3d2bb5(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4009120 => {
                pc = temari_payload_block_3d2ca0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4011413 => {
                pc = temari_payload_block_3d3595(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4014848 => {
                pc = temari_payload_block_3d4300(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4016313 => {
                pc = temari_payload_block_3d48b9(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4016384 => {
                pc = temari_payload_block_3d4900(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4017833 => {
                pc = temari_payload_block_3d4ea9(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4020048 => {
                pc = temari_payload_block_3d5750(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4020831 => {
                pc = temari_payload_block_3d5a5f(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4054384 => {
                pc = temari_payload_block_3ddd70(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098008 => {
                pc = temari_payload_block_3e87d8(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098048 => {
                pc = temari_payload_block_3e8800(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098061 => {
                pc = temari_payload_block_3e880d(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098070 => {
                pc = temari_payload_block_3e8816(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098144 => {
                pc = temari_payload_block_3e8860(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098232 => {
                pc = temari_payload_block_3e88b8(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098320 => {
                pc = temari_payload_block_3e8910(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098446 => {
                pc = temari_payload_block_3e898e(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4098454 => {
                pc = temari_payload_block_3e8996(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4137931 => {
                pc = temari_payload_block_3f23cb(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4138035 => {
                pc = temari_payload_block_3f2433(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4138120 => {
                pc = temari_payload_block_3f2488(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4138256 => {
                pc = temari_payload_block_3f2510(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4138385 => {
                pc = temari_payload_block_3f2591(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4139008 => {
                pc = temari_payload_block_3f2800(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4140915 => {
                pc = temari_payload_block_3f2f73(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4150456 => {
                pc = temari_payload_block_3f54b8(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4181430 => {
                pc = temari_payload_block_3fcdb6(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4181536 => {
                pc = temari_payload_block_3fce20(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4181550 => {
                pc = temari_payload_block_3fce2e(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4181574 => {
                pc = temari_payload_block_3fce46(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4181650 => {
                pc = temari_payload_block_3fce92(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4201600 => {
                pc = temari_payload_block_401c80(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4203079 => {
                pc = temari_payload_block_402247(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4204720 => {
                pc = temari_payload_block_4028b0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4206227 => {
                pc = temari_payload_block_402e93(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4210320 => {
                pc = temari_payload_block_403e90(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4211865 => {
                pc = temari_payload_block_404499(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4212160 => {
                pc = temari_payload_block_4045c0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4213471 => {
                pc = temari_payload_block_404adf(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4219808 => {
                pc = temari_payload_block_4063a0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4221988 => {
                pc = temari_payload_block_406c24(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4222768 => {
                pc = temari_payload_block_406f30(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4224863 => {
                pc = temari_payload_block_40775f(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4229216 => {
                pc = temari_payload_block_408860(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4231272 => {
                pc = temari_payload_block_409068(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4231488 => {
                pc = temari_payload_block_409140(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4233575 => {
                pc = temari_payload_block_409967(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4246272 => {
                pc = temari_payload_block_40cb00(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4246851 => {
                pc = temari_payload_block_40cd43(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4336591 => {
                pc = temari_payload_block_422bcf(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4336605 => {
                pc = temari_payload_block_422bdd(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4336614 => {
                pc = temari_payload_block_422be6(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4336660 => {
                pc = temari_payload_block_422c14(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337144 => {
                pc = temari_payload_block_422df8(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337248 => {
                pc = temari_payload_block_422e60(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337467 => {
                pc = temari_payload_block_422f3b(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337503 => {
                pc = temari_payload_block_422f5f(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337581 => {
                pc = temari_payload_block_422fad(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337664 => {
                pc = temari_payload_block_423000(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4337718 => {
                pc = temari_payload_block_423036(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4431244 => {
                pc = temari_payload_block_439d8c(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4435035 => {
                pc = temari_payload_block_43ac5b(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4435094 => {
                pc = temari_payload_block_43ac96(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4435163 => {
                pc = temari_payload_block_43acdb(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4435225 => {
                pc = temari_payload_block_43ad19(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4518011 => {
                pc = temari_payload_block_44f07b(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4541666 => {
                pc = temari_payload_block_454ce2(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4541693 => {
                pc = temari_payload_block_454cfd(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4541750 => {
                pc = temari_payload_block_454d36(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4541825 => {
                pc = temari_payload_block_454d81(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4541961 => {
                pc = temari_payload_block_454e09(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4542090 => {
                pc = temari_payload_block_454e8a(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            4735741 => {
                pc = temari_payload_block_4842fd(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935008 => {
                pc = temari_payload_block_3c0b20(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935090 => {
                pc = temari_payload_block_3c0b72(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935282 => {
                pc = temari_payload_block_3c0c32(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935324 => {
                pc = temari_payload_block_3c0c5c(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935408 => {
                pc = temari_payload_block_3c0cb0(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            3935519 => {
                pc = temari_payload_block_3c0d1f(p, 
                    &raw mut regs as *mut u64,
                    CORE as u64,
                    87961198657536 as u64,
                    87961198723072 as u64,
                    87961198788608 as u64,
                    87961198854144 as u64,
                    87961198919680 as u64,
                );
            }
            _ => {
                result = -(3 as i32);
                current_block = 1131722263116153860;
                break;
            }
        }
    }
    match current_block {
        13114814261106982490 => {
            if (*p).error != 0 {
                result = -(20 as i32) - (*p).error as i32;
            } else if (*p).output_count != 16 as u64 {
                result = -(4 as i32);
            }
        }
        _ => {}
    }
    let mut decoded: [u8; 16] = [0; 16];
    if result == 0 {
        let mut i_0: u32 = 0 as u32;
        while i_0 < 16 as u32 {
            let mut address: u64 = (*p)
                .output_address
                .wrapping_add(i_0 as u64);
            let mut x: u32 = (address & 0x7fffffff as u64)
                .wrapping_mul(0xa57ed9a7 as u64) as u32;
            let mut y: u32 = x ^ x >> 16 as i32;
            let mut h: u32 = y.wrapping_mul(0xa57ed9a7 as u32);
            let mut index: u64 = (h >> 20 as i32 & 0xff0 as u32)
                as u64 | address & 15 as u64;
            let mut mask: u8 = (temari_payload_read_sized::<1>(p,
                (CORE as u64).wrapping_add(0x75b40 as u64).wrapping_add(index)) as u8 as i32
                ^ (-(89 as i32) as u32).wrapping_mul(y) as u8
                    as i32) as u8;
            decoded[i_0 as usize] = (temari_payload_read_sized::<1>(p, address)
                as u8 as i32 ^ mask as i32
                ^ codec_bias[i_0 as usize] as i32) as u8;
            i_0 = i_0.wrapping_add(1);
        }
    }
    if (*p).error != 0 && result == 0 {
        result = -(20 as i32) - (*p).error as i32;
    }
    if result == 0 {
        memcpy(
            output as *mut ::core::ffi::c_void,
            &raw mut decoded as *mut u8 as *const ::core::ffi::c_void,
            16 as usize,
        );
    }
    memset(
        p as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<payload_context>() as usize,
    );
    free(p as *mut ::core::ffi::c_void);
    return result;
}

// Shared fixed-width accessors: optimize each width once, rather than at every
// generated call site. Dynamic accessors retain the original byte-wise guards.
#[inline(never)]
pub unsafe fn temari_payload_read_sized<const SIZE: u64>(ctx: *mut payload_context, address: u64) -> u64 {
    temari_payload_read(ctx, address, SIZE)
}
#[inline(never)]
pub unsafe fn temari_payload_write_sized<const SIZE: u64>(ctx: *mut payload_context, address: u64, value: u64) {
    temari_payload_write(ctx, address, SIZE, value)
}
