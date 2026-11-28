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
use super::outer_kernel::*;
use super::core_tables::ro_data;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct outer_context {
    pub stack: [u8; 200704],
    pub stack_initialized: [u8; 200704],
    pub rw: [u8; 170020],
    pub rw_initialized: [u8; 170020],
    pub pool: [u8; 479],
    pub pool_initialized: [u8; 479],
    pub seed: [u8; 4],
    pub seed_initialized: [u8; 4],
    pub heap: [u8; 65536],
    pub heap_initialized: [u8; 65536],
    pub error: u32,
    pub allocated: u32,
    pub freed: u32,
    pub output_count: u32,
    pub allocation_live: [u8; 8],
    pub allocation_size: [u64; 8],
    pub pc: u64,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub const CORE: u64 = 0x100000000 as u64;
static lane_bias: [u8; 16] = [
    10 as i32 as u8,
    228 as i32 as u8,
    58 as i32 as u8,
    20 as i32 as u8,
    254 as i32 as u8,
    231 as i32 as u8,
    7 as i32 as u8,
    110 as i32 as u8,
    3 as i32 as u8,
    180 as i32 as u8,
    67 as i32 as u8,
    48 as i32 as u8,
    35 as i32 as u8,
    188 as i32 as u8,
    85 as i32 as u8,
    43 as i32 as u8,
];

unsafe fn locate(ctx: *mut outer_context, 
    mut address: u64,
    mut initialized: *mut *mut u8,
) -> *mut u8 {
    let mut p: *mut outer_context = ctx;
    if address >= 90159954329600 as u64
        && address.wrapping_sub(90159954329600 as u64) < 200704 as u64
    {
        *initialized = (&raw mut (*p).stack_initialized as *mut u8)
            .offset(address.wrapping_sub(90159954329600 as u64) as isize)
            as *mut u8;
        return (&raw mut (*p).stack as *mut u8)
            .offset(address.wrapping_sub(90159954329600 as u64) as isize)
            as *mut u8;
    }
    if address >= 4301705216 as u64
        && address.wrapping_sub(4301705216 as u64) < 170020 as u64
    {
        *initialized = (&raw mut (*p).rw_initialized as *mut u8)
            .offset(address.wrapping_sub(4301705216 as u64) as isize)
            as *mut u8;
        return (&raw mut (*p).rw as *mut u8)
            .offset(address.wrapping_sub(4301705216 as u64) as isize)
            as *mut u8;
    }
    if address >= 101155606626304 as u64
        && address.wrapping_sub(101155606626304 as u64) < 479 as u64
    {
        *initialized = (&raw mut (*p).pool_initialized as *mut u8)
            .offset(address.wrapping_sub(101155606626304 as u64) as isize)
            as *mut u8;
        return (&raw mut (*p).pool as *mut u8)
            .offset(address.wrapping_sub(101155606626304 as u64) as isize)
            as *mut u8;
    }
    if address >= 102255118254080 as u64
        && address.wrapping_sub(102255118254080 as u64) < 4 as u64
    {
        *initialized = (&raw mut (*p).seed_initialized as *mut u8)
            .offset(address.wrapping_sub(102255118254080 as u64) as isize)
            as *mut u8;
        return (&raw mut (*p).seed as *mut u8)
            .offset(address.wrapping_sub(102255118254080 as u64) as isize)
            as *mut u8;
    }
    if address >= 100055826563072 as u64
        && address.wrapping_sub(100055826563072 as u64) < 65536 as u64
    {
        *initialized = (&raw mut (*p).heap_initialized as *mut u8)
            .offset(address.wrapping_sub(100055826563072 as u64) as isize)
            as *mut u8;
        return (&raw mut (*p).heap as *mut u8)
            .offset(address.wrapping_sub(100055826563072 as u64) as isize)
            as *mut u8;
    }
    return ::core::ptr::null_mut::<u8>();
}
#[inline(always)]
pub unsafe fn temari_spc_outer_read(ctx: *mut outer_context, 
    mut address: u64,
    mut size: u64,
) -> u64 {
    let mut result: u64 = 0 as u64;
    if size > 8 as u64 {
        (*ctx).error = 1 as u32;
        return 0 as u64;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut initialized: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut p: *mut u8 = locate(ctx, address.wrapping_add(i), &raw mut initialized);
        let mut value: u8 = 0 as u8;
        if !p.is_null() {
            if *initialized == 0 {
                (*ctx).error = 2 as u32;
            } else {
                value = *p;
            }
        } else if address.wrapping_add(i) >= CORE as u64
            && address.wrapping_add(i).wrapping_sub(CORE as u64) < 900552 as u64
        {
            value = ro_data[address.wrapping_add(i).wrapping_sub(CORE as u64) as usize];
        } else {
            (*ctx).error = 3 as u32;
        }
        result |= (value as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return result;
}
#[inline(always)]
pub unsafe fn temari_spc_outer_write(ctx: *mut outer_context, 
    mut address: u64,
    mut size: u64,
    mut value: u64,
) {
    if size > 8 as u64 {
        (*ctx).error = 4 as u32;
        return;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut initialized: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut p: *mut u8 = locate(ctx, address.wrapping_add(i), &raw mut initialized);
        if p.is_null() {
            (*ctx).error = 5 as u32;
        } else {
            *p = (value >> (8 as u64).wrapping_mul(i)) as u8;
            *initialized = 1 as u8;
        }
        i = i.wrapping_add(1);
    }
    track_output(ctx, address, size);
}

pub unsafe fn temari_spc_outer_allocate(ctx: *mut outer_context, mut size: u64) -> u64 {
    static sizes: [u32; 8] = [
        1032 as i32 as u32,
        1028 as i32 as u32,
        1032 as i32 as u32,
        1028 as i32 as u32,
        1032 as i32 as u32,
        1028 as i32 as u32,
        1032 as i32 as u32,
        1028 as i32 as u32,
    ];
    let mut p: *mut outer_context = ctx;
    let mut i: u32 = (*p).allocated;
    if i >= 8 as u32 || size != sizes[i as usize] as u64 {
        (*p).error = 7 as u32;
        return 0 as u64;
    }
    (*p).allocated = (*p).allocated.wrapping_add(1);
    (*p).allocation_live[i as usize] = 1 as u8;
    (*p).allocation_size[i as usize] = size;
    return (100055826563072 as u64)
        .wrapping_add((i as u64).wrapping_mul(0x2000 as u64));
}
pub unsafe fn temari_spc_outer_deallocate(ctx: *mut outer_context, mut pointer: u64) {
    let mut p: *mut outer_context = ctx;
    if pointer < 100055826563072 as u64
        || pointer.wrapping_sub(100055826563072 as u64) >= 0x10000 as u64
        || pointer
            .wrapping_sub(100055826563072 as u64)
            .wrapping_rem(0x2000 as u64)
            != 0
    {
        (*p).error = 8 as u32;
        return;
    }
    let mut i: u32 = pointer
        .wrapping_sub(100055826563072 as u64)
        .wrapping_div(0x2000 as u64)
        as u32;
    if (*p).allocation_live[i as usize] == 0 {
        (*p).error = 9 as u32;
        return;
    }
    (*p).allocation_live[i as usize] = 0 as u8;
    (*p).freed = (*p).freed.wrapping_add(1);
    memset(
        (&raw mut (*p).heap_initialized as *mut u8)
            .offset(i.wrapping_mul(0x2000 as u32) as isize)
            as *mut ::core::ffi::c_void,
        0 as i32,
        0x2000 as usize,
    );
}
pub unsafe fn temari_spc_outer_key16(
    mut input: *const u8,
    mut output: *mut u8,
) -> i32 {
    let mut current_block: u64;
    if input.is_null() || output.is_null() {
        return -(1 as i32);
    }
    let mut p: *mut outer_context = calloc(
        1 as usize,
        ::core::mem::size_of::<outer_context>() as usize,
    ) as *mut outer_context;
    if p.is_null() {
        return -(2 as i32);
    }
    let mut result: i32 = 0 as i32;
    initialize_loader(&mut (*p).rw, &mut (*p).rw_initialized);
    temari_spc_outer_write_sized::<8>(p,
        90159954522320 as u64,
        4295231568 as u64);
    temari_spc_outer_write_sized::<8>(p,
        90159954525912 as u64,
        4301872560 as u64);
    temari_spc_outer_write_sized::<8>(p,
        90159954525936 as u64,
        4301872528 as u64);
    temari_spc_outer_write_sized::<8>(p,
        90159954506240 as u64,
        90159954400752 as u64);
    temari_spc_outer_write_sized::<4>(p, 90159954520504 as u64, 0 as u64);
    temari_spc_outer_write_sized::<8>(p, 90159954522328 as u64, 0 as u64);
    temari_spc_outer_write_sized::<8>(p, 90159954524072 as u64, 0 as u64);
    temari_spc_outer_write_sized::<8>(p, 90159954524400 as u64, 0 as u64);
    temari_spc_outer_write_sized::<4>(p, 4301872560 as u64, 0 as u64);
    temari_spc_outer_write_sized::<8>(p,
        4301872528 as u64,
        102255118254080 as u64);
    temari_spc_outer_write_sized::<4>(p, 102255118254080 as u64, 0 as u64);
    memset(
        &raw mut (*p).pool as *mut u8 as *mut ::core::ffi::c_void,
        0x5b as i32,
        ::core::mem::size_of::<[u8; 479]>() as usize,
    );
    memset(
        &raw mut (*p).pool_initialized as *mut u8 as *mut ::core::ffi::c_void,
        1 as i32,
        ::core::mem::size_of::<[u8; 479]>() as usize,
    );
    (*p).pool[392 as i32 as usize] = 1 as u8;
    memcpy(
        (&raw mut (*p).pool as *mut u8).offset(4 as i32 as isize)
            as *mut ::core::ffi::c_void,
        input as *const ::core::ffi::c_void,
        16 as usize,
    );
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
    regs[6 as i32 as usize] = 90159954526208 as u64 as u64;
    regs[7 as i32 as usize] = 90159954400688 as u64 as u64;
    regs[0 as i32 as usize] = 9754 as u64 as u64;
    regs[8 as i32 as usize] = 9751 as u64 as u64;
    regs[9 as i32 as usize] =
        101155606626304 as u64 as u64;
    regs[4 as i32 as usize] =
        4340959911833639365 as u64 as u64;
    let mut pc: u64 = 0x1fb2e3 as u64;
    let mut phase: u32 = 0 as u32;
    let mut steps: u32 = 0 as u32;
    loop {
        if !((*p).error == 0 && {
            let fresh0 = steps;
            steps = steps.wrapping_add(1);
            fresh0 < 20000 as u32
        }) {
            current_block = 16580259026179177070;
            break;
        }
        if phase == 0 && pc == 0x208fde as u64 {
            phase = 1 as u32;
        }
        if phase != 0
            && pc == 0x213b7f as u64
            && (*p).output_count == 16 as u32
        {
            current_block = 16580259026179177070;
            break;
        }
        (*p).pc = pc;
        if phase == 0 {
            match pc {
                2077411 => {
                    pc = temari_spc_outer_prelude_1fb2e3(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2077550 => {
                    pc = temari_spc_outer_prelude_1fb36e(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2077756 => {
                    pc = temari_spc_outer_prelude_1fb43c(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2131120 => {
                    pc = temari_spc_outer_prelude_2084b0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2131150 => {
                    pc = temari_spc_outer_prelude_2084ce(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2131215 => {
                    pc = temari_spc_outer_prelude_20850f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2133968 => {
                    pc = temari_spc_outer_prelude_208fd0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                _ => {
                    result = -(3 as i32);
                    current_block = 9872982588115335912;
                    break;
                }
            }
        } else {
            match pc {
                2133968 => {
                    pc = temari_spc_outer_block_208fd0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2133982 => {
                    pc = temari_spc_outer_block_208fde(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2134728 => {
                    pc = temari_spc_outer_block_2092c8(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2134983 => {
                    pc = temari_spc_outer_block_2093c7(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2135152 => {
                    pc = temari_spc_outer_block_209470(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2135371 => {
                    pc = temari_spc_outer_block_20954b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2135472 => {
                    pc = temari_spc_outer_block_2095b0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2136093 => {
                    pc = temari_spc_outer_block_20981d(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2136144 => {
                    pc = temari_spc_outer_block_209850(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2136314 => {
                    pc = temari_spc_outer_block_2098fa(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2137100 => {
                    pc = temari_spc_outer_block_209c0c(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2137875 => {
                    pc = temari_spc_outer_block_209f13(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2138644 => {
                    pc = temari_spc_outer_block_20a214(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2139396 => {
                    pc = temari_spc_outer_block_20a504(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2140180 => {
                    pc = temari_spc_outer_block_20a814(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2140959 => {
                    pc = temari_spc_outer_block_20ab1f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2141715 => {
                    pc = temari_spc_outer_block_20ae13(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2142511 => {
                    pc = temari_spc_outer_block_20b12f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2143285 => {
                    pc = temari_spc_outer_block_20b435(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2144063 => {
                    pc = temari_spc_outer_block_20b73f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2144838 => {
                    pc = temari_spc_outer_block_20ba46(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2145587 => {
                    pc = temari_spc_outer_block_20bd33(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2146377 => {
                    pc = temari_spc_outer_block_20c049(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2146530 => {
                    pc = temari_spc_outer_block_20c0e2(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2154979 => {
                    pc = temari_spc_outer_block_20e1e3(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2155767 => {
                    pc = temari_spc_outer_block_20e4f7(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2156542 => {
                    pc = temari_spc_outer_block_20e7fe(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2157354 => {
                    pc = temari_spc_outer_block_20eb2a(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2157598 => {
                    pc = temari_spc_outer_block_20ec1e(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2157617 => {
                    pc = temari_spc_outer_block_20ec31(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2157689 => {
                    pc = temari_spc_outer_block_20ec79(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2158065 => {
                    pc = temari_spc_outer_block_20edf1(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2158617 => {
                    pc = temari_spc_outer_block_20f019(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2158628 => {
                    pc = temari_spc_outer_block_20f024(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2158686 => {
                    pc = temari_spc_outer_block_20f05e(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2158943 => {
                    pc = temari_spc_outer_block_20f15f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2159137 => {
                    pc = temari_spc_outer_block_20f221(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2159155 => {
                    pc = temari_spc_outer_block_20f233(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2159233 => {
                    pc = temari_spc_outer_block_20f281(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2159568 => {
                    pc = temari_spc_outer_block_20f3d0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2160253 => {
                    pc = temari_spc_outer_block_20f67d(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2160264 => {
                    pc = temari_spc_outer_block_20f688(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2160325 => {
                    pc = temari_spc_outer_block_20f6c5(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2160639 => {
                    pc = temari_spc_outer_block_20f7ff(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2161092 => {
                    pc = temari_spc_outer_block_20f9c4(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2161103 => {
                    pc = temari_spc_outer_block_20f9cf(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2161158 => {
                    pc = temari_spc_outer_block_20fa06(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2161546 => {
                    pc = temari_spc_outer_block_20fb8a(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162021 => {
                    pc = temari_spc_outer_block_20fd65(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162064 => {
                    pc = temari_spc_outer_block_20fd90(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162192 => {
                    pc = temari_spc_outer_block_20fe10(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162203 => {
                    pc = temari_spc_outer_block_20fe1b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162266 => {
                    pc = temari_spc_outer_block_20fe5a(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2162872 => {
                    pc = temari_spc_outer_block_2100b8(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2163627 => {
                    pc = temari_spc_outer_block_2103ab(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2163638 => {
                    pc = temari_spc_outer_block_2103b6(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2163691 => {
                    pc = temari_spc_outer_block_2103eb(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2164069 => {
                    pc = temari_spc_outer_block_210565(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2164872 => {
                    pc = temari_spc_outer_block_210888(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2165504 => {
                    pc = temari_spc_outer_block_210b00(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2166166 => {
                    pc = temari_spc_outer_block_210d96(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2166876 => {
                    pc = temari_spc_outer_block_21105c(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2167611 => {
                    pc = temari_spc_outer_block_21133b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2168371 => {
                    pc = temari_spc_outer_block_211633(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2169123 => {
                    pc = temari_spc_outer_block_211923(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2169885 => {
                    pc = temari_spc_outer_block_211c1d(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2170667 => {
                    pc = temari_spc_outer_block_211f2b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2171460 => {
                    pc = temari_spc_outer_block_212244(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2172253 => {
                    pc = temari_spc_outer_block_21255d(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2173007 => {
                    pc = temari_spc_outer_block_21284f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2173789 => {
                    pc = temari_spc_outer_block_212b5d(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2174602 => {
                    pc = temari_spc_outer_block_212e8a(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2175408 => {
                    pc = temari_spc_outer_block_2131b0(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2176139 => {
                    pc = temari_spc_outer_block_21348b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2176800 => {
                    pc = temari_spc_outer_block_213720(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177518 => {
                    pc = temari_spc_outer_block_2139ee(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177591 => {
                    pc = temari_spc_outer_block_213a37(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177612 => {
                    pc = temari_spc_outer_block_213a4c(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177621 => {
                    pc = temari_spc_outer_block_213a55(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177630 => {
                    pc = temari_spc_outer_block_213a5e(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177639 => {
                    pc = temari_spc_outer_block_213a67(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177648 => {
                    pc = temari_spc_outer_block_213a70(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177657 => {
                    pc = temari_spc_outer_block_213a79(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177666 => {
                    pc = temari_spc_outer_block_213a82(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177675 => {
                    pc = temari_spc_outer_block_213a8b(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177731 => {
                    pc = temari_spc_outer_block_213ac3(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177824 => {
                    pc = temari_spc_outer_block_213b20(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                2177919 => {
                    pc = temari_spc_outer_block_213b7f(p, 
                        &raw mut regs as *mut u64,
                        CORE as u64);
                }
                _ => {
                    result = -(3 as i32);
                    current_block = 9872982588115335912;
                    break;
                }
            }
        }
    }
    match current_block {
        16580259026179177070 => {
            if (*p).error != 0 {
                result = -(20 as i32) - (*p).error as i32;
            } else if (*p).output_count != 16 as u32
                || (*p).allocated != 8 as u32
                || (*p).freed != 8 as u32
            {
                result = -(4 as i32);
            }
        }
        _ => {}
    }
    let mut decoded: [u8; 16] = [0; 16];
    if result == 0 {
        let mut i_0: u32 = 0 as u32;
        while i_0 < 16 as u32 {
            let mut address: u64 = (90159954400752 as u64).wrapping_add(i_0 as u64);
            let mut x: u32 =
                (address & 0x7fffffff as u64).wrapping_mul(0xa57ed9a7 as u64) as u32;
            let mut y: u32 = x ^ x >> 16 as i32;
            let mut h: u32 = y.wrapping_mul(0xa57ed9a7 as u32);
            let mut mask: u8 = (ro_data[(0x40850 as u32)
                .wrapping_add(h >> 20 as i32 & 0xff0 as u32)
                .wrapping_add(i_0 as u32)
                as usize] as i32
                ^ (-(89 as i32) as u32).wrapping_mul(y) as u8
                    as i32) as u8;
            decoded[i_0 as usize] =
                (temari_spc_outer_read_sized::<1>(p, address) as u8 as i32
                    ^ mask as i32
                    ^ lane_bias[i_0 as usize] as i32) as u8;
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
        &raw mut decoded as *mut u8 as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<[u8; 16]>() as usize,
    );
    memset(
        p as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<outer_context>() as usize,
    );
    free(p as *mut ::core::ffi::c_void);
    return result;
}

#[inline]
pub(super) fn initialize_loader(rw:&mut[u8;170020], known:&mut[u8;170020]) {
    static loader_bindings: [[u64;2];1466] = unsafe {::core::mem::transmute(*include_bytes!("data/outer-bindings.bin"))};
    // These fixed loader writes affect RW only. Keep all other initialization
    // bits clear so unknown bytes remain holes, exactly as in the byte writer.
    {
        for &[address,value] in &loader_bindings {
            let offset=(address-4301705216) as usize;
            rw[offset..offset+8].copy_from_slice(&value.to_le_bytes());
            known[offset..offset+8].fill(1);
        }
    }

}

// A fast span must fit wholly inside the first matching region. Unknown bytes,
// boundaries and wrapped addresses retain the original byte-wise behavior.
#[inline(always)]
unsafe fn whole_region(ctx: *mut outer_context, address: u64, size: u64) -> Option<(*mut u8, *mut u8)> {
    address.checked_add(size.checked_sub(1)?)?;
    macro_rules! region {
        ($base:expr, $data:ident, $known:ident) => {
            if let Some(offset) = address.checked_sub($base) {
                let length = (*ctx).$data.len() as u64;
                if offset < length {
                    if size <= length - offset {
                        return Some(((&raw mut (*ctx).$data).cast::<u8>().add(offset as usize),
                                     (&raw mut (*ctx).$known).cast::<u8>().add(offset as usize)));
                    }
                    return None;
                }
            }
        };
    }
    region!(90159954329600, stack, stack_initialized);
    region!(4301705216, rw, rw_initialized);
    region!(101155606626304, pool, pool_initialized);
    region!(102255118254080, seed, seed_initialized);
    region!(100055826563072, heap, heap_initialized);
    None
}

#[inline(always)]
unsafe fn track_output(ctx: *mut outer_context, address: u64, size: u64) {
    if (*ctx).pc == 0x213b20 as u64
        && address >= 90159954400752 as u64
        && address.wrapping_sub(90159954400752 as u64) < 16 as u64
    {
        if size != 1 as u64
            || address
                != (90159954400752 as u64).wrapping_add((*ctx).output_count as u64)
        {
            (*ctx).error = 6 as u32;
        } else {
            (*ctx).output_count = (*ctx).output_count.wrapping_add(1);
        }
    }
}

// Optimize each width once instead of duplicating the accessors at every call.
#[inline(never)]
pub unsafe fn temari_spc_outer_read_sized<const SIZE: u64>(ctx: *mut outer_context, address: u64) -> u64 {
    if SIZE > 0 && SIZE <= 8 {
        if let Some((data, known)) = whole_region(ctx, address, SIZE) {
            let n = SIZE as usize;
            if !std::slice::from_raw_parts(known, n).contains(&0) {
                let mut bytes = [0; 8];
                bytes[..n].copy_from_slice(std::slice::from_raw_parts(data, n));
                return u64::from_le_bytes(bytes);
            }
        }
    }
    temari_spc_outer_read(ctx, address, SIZE)
}
#[inline(never)]
pub unsafe fn temari_spc_outer_write_sized<const SIZE: u64>(ctx: *mut outer_context, address: u64, value: u64) {
    if SIZE > 0 && SIZE <= 8 {
        if let Some((data, known)) = whole_region(ctx, address, SIZE) {
            let n = SIZE as usize;
            std::slice::from_raw_parts_mut(data, n).copy_from_slice(&value.to_le_bytes()[..n]);
            std::slice::from_raw_parts_mut(known, n).fill(1);
            track_output(ctx, address, SIZE);
            return;
        }
    }
    temari_spc_outer_write(ctx, address, SIZE, value)
}

#[cfg(test)]
#[path = "outer_access_tests.rs"]
mod access_tests;
