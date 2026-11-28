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
use super::retained_kernel::*;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct retained_context {
    pub stack: [u8; 266240],
    pub rw: [u8; 170020],
    pub record: [u8; 40],
    pub input: [u8; 16],
    pub constant: [u8; 16],
    pub output: [u8; 16],
    pub heap: [u8; 1048576],
    pub heap_used: u64,
    pub allocations: [u64; 32],
    pub allocation_sizes: [u64; 32],
    pub allocation_count: u32,
    pub error: u32,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub const CORE: u64 = 0x100000000 as u64;
pub const HEAP: u64 = 0x590010000000 as u64;
pub const HEAP_SIZE: i32 = 1024 as i32 * 1024 as i32;
use super::core_tables::ro_data;
use super::core_tables::relocated_rw;
unsafe fn locate(ctx: *mut retained_context, mut a: u64) -> *mut u8 {
    let mut p: *mut retained_context = ctx;
    if a >= 90160758521864 as u64
        && a.wrapping_sub(90160758521864 as u64) < 266240 as u64
    {
        return (&raw mut (*p).stack as *mut u8)
            .offset(a.wrapping_sub(90160758521864 as u64) as isize)
            as *mut u8;
    }
    if a >= 4301705216 as u64 && a.wrapping_sub(4301705216 as u64) < 170020 as u64 {
        return (&raw mut (*p).rw as *mut u8)
            .offset(a.wrapping_sub(4301705216 as u64) as isize)
            as *mut u8;
    }
    if a >= 93458756796416 as u64
        && a.wrapping_sub(93458756796416 as u64) < 40 as u64
    {
        return (&raw mut (*p).record as *mut u8)
            .offset(a.wrapping_sub(93458756796416 as u64) as isize)
            as *mut u8;
    }
    if a >= 94558268424192 as u64
        && a.wrapping_sub(94558268424192 as u64) < 16 as u64
    {
        return (&raw mut (*p).input as *mut u8)
            .offset(a.wrapping_sub(94558268424192 as u64) as isize)
            as *mut u8;
    }
    if a >= 94558268489728 as u64
        && a.wrapping_sub(94558268489728 as u64) < 16 as u64
    {
        return (&raw mut (*p).constant as *mut u8)
            .offset(a.wrapping_sub(94558268489728 as u64) as isize)
            as *mut u8;
    }
    if a >= 94558268555264 as u64
        && a.wrapping_sub(94558268555264 as u64) < 16 as u64
    {
        return (&raw mut (*p).output as *mut u8)
            .offset(a.wrapping_sub(94558268555264 as u64) as isize)
            as *mut u8;
    }
    let mut i: u32 = 0 as u32;
    while i < (*p).allocation_count {
        if (*p).allocation_sizes[i as usize] != 0
            && a >= (*p).allocations[i as usize]
            && a.wrapping_sub((*p).allocations[i as usize]) < (*p).allocation_sizes[i as usize]
        {
            return (&raw mut (*p).heap as *mut u8)
                .offset(a.wrapping_sub(HEAP as u64) as isize)
                as *mut u8;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<u8>();
}

// Resolve once only when the entire access stays in the first matching region.
// Boundaries, wrapped addresses and unusual allocation metadata keep byte-wise
// behavior. Fast heap accesses cannot touch allocation/error bookkeeping.
#[inline(always)]
pub(super) unsafe fn whole_region(ctx: *mut retained_context, address: u64, size: u64) -> Option<*mut u8> {
    address.checked_add(size.checked_sub(1)?)?;
    macro_rules! region {
        ($base:expr, $field:ident) => {
            if let Some(offset) = address.checked_sub($base) {
                let length = (*ctx).$field.len() as u64;
                if offset < length {
                    if size <= length - offset {
                        return Some((&raw mut (*ctx).$field).cast::<u8>().add(offset as usize));
                    }
                    return None;
                }
            }
        };
    }
    region!(90160758521864, stack);
    region!(4301705216, rw);
    region!(93458756796416, record);
    region!(94558268424192, input);
    region!(94558268489728, constant);
    region!(94558268555264, output);
    let mut index = 0;
    while index < (*ctx).allocation_count {
        let length = (*ctx).allocation_sizes[index as usize];
        if length != 0 {
            if let Some(offset) = address.checked_sub((*ctx).allocations[index as usize]) {
                if offset < length {
                    if size <= length - offset {
                        if let Some(heap_offset) = address.checked_sub(HEAP) {
                            let heap_length = (*ctx).heap.len() as u64;
                            if heap_offset < heap_length && size <= heap_length - heap_offset {
                                return Some((&raw mut (*ctx).heap).cast::<u8>().add(heap_offset as usize));
                            }
                        }
                    }
                    return None;
                }
            }
        }
        index += 1;
    }
    None
}

#[inline(never)]
pub unsafe fn temari_retained_read(ctx: *mut retained_context, address: u64, size: u64) -> u64 {
    if size > 0 && size <= 8 {
        if let Some(data) = whole_region(ctx, address, size) {
            return super::memory::read_word(data, size as usize);
        }
        if let Some(offset) = address.checked_sub(CORE) {
            if offset < ro_data.len() as u64 && size <= ro_data.len() as u64 - offset {
                return super::memory::read_word(ro_data.as_ptr().add(offset as usize), size as usize);
            }
        }
    }
    read_slow(ctx, address, size)
}

#[inline(never)]
pub unsafe fn temari_retained_write(ctx: *mut retained_context, address: u64, size: u64, value: u64) {
    if size > 0 && size <= 8 {
        if let Some(data) = whole_region(ctx, address, size) {
            super::memory::write_word(data, size as usize, value);
            return;
        }
    }
    write_slow(ctx, address, size, value)
}

#[inline(never)]
pub(super) unsafe fn read_slow(ctx: *mut retained_context, mut a: u64, mut n: u64) -> u64 {
    let mut result: u64 = 0 as u64;
    if n > 8 as u64 {
        (*ctx).error = 1 as u32;
        return 0 as u64;
    }
    let mut i: u64 = 0 as u64;
    while i < n {
        let mut p: *mut u8 = locate(ctx, a.wrapping_add(i));
        let mut value: u8 = 0 as u8;
        if !p.is_null() {
            value = *p;
        } else if a.wrapping_add(i) >= 4294967296 as u64
            && a.wrapping_add(i).wrapping_sub(4294967296 as u64) < 900552 as u64
        {
            value = ro_data[a.wrapping_add(i).wrapping_sub(4294967296 as u64) as usize];
        } else {
            (*ctx).error = 2 as u32;
        }
        result |= (value as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return result;
}
#[inline(never)]
pub(super) unsafe fn write_slow(ctx: *mut retained_context,
    mut a: u64,
    mut n: u64,
    mut value: u64,
) {
    if n > 8 as u64 {
        (*ctx).error = 3 as u32;
        return;
    }
    let mut i: u64 = 0 as u64;
    while i < n {
        let mut p: *mut u8 = locate(ctx, a.wrapping_add(i));
        if p.is_null() {
            (*ctx).error = 4 as u32;
        } else {
            *p = (value >> (8 as u64).wrapping_mul(i)) as u8;
        }
        i = i.wrapping_add(1);
    }
}
pub unsafe fn temari_ckc_retained16(
    mut input: *const u8,
    mut constant: *const u8,
    mut output: *mut u8,
) -> i32 {
    let mut current_block: u64;
    if input.is_null() || constant.is_null() || output.is_null() {
        return -(1 as i32);
    }
    let mut p: *mut retained_context = calloc(
        1 as usize,
        ::core::mem::size_of::<retained_context>() as usize,
    ) as *mut retained_context;
    if p.is_null() {
        return -(2 as i32);
    }
    memcpy(
        &raw mut (*p).rw as *mut u8 as *mut ::core::ffi::c_void,
        &raw const relocated_rw as *const u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[u8; 170020]>() as usize,
    );
    memcpy(
        &raw mut (*p).input as *mut u8 as *mut ::core::ffi::c_void,
        input as *const ::core::ffi::c_void,
        16 as usize,
    );
    memcpy(
        &raw mut (*p).constant as *mut u8 as *mut ::core::ffi::c_void,
        constant as *const ::core::ffi::c_void,
        16 as usize,
    );

    temari_retained_write(p,
        93458756796416 as u64,
        8 as u64,
        4652828713783014632 as u64,
    );
    temari_retained_write(p,
        93458756796424 as u64,
        8 as u64,
        2342621834635637400 as u64,
    );
    temari_retained_write(p,
        93458756796432 as u64,
        4 as u64,
        925935549 as u64,
    );
    temari_retained_write(p,
        93458756796440 as u64,
        8 as u64,
        2014233045415052941 as u64,
    );
    temari_retained_write(p,
        93458756796448 as u64,
        4 as u64,
        3598088511 as u64,
    );
    temari_retained_write(p,
        90160758784008 as u64,
        8 as u64,
        6442450943 as u64,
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
    regs[7 as i32 as usize] = 90160758784008 as u64 as u64;
    regs[5 as i32 as usize] = 93458756796416 as u64 as u64;
    regs[16 as i32 as usize] = 0x202 as u64;
    regs[17 as i32 as usize] = 0x8c5 as u64;
    let mut pc: u64 = 0x530970 as u64;
    let mut steps: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    loop {
        if !(pc != 2147483647 as u64 && (*p).error == 0 && {
            let fresh0 = steps;
            steps = steps.wrapping_add(1);
            fresh0 < 100000 as i32 as u32
        }) {
            current_block = 14877545850175287810;
            break;
        }
        if pc == 1879048203 as u64 {
            let mut size: u64 = regs[5 as i32 as usize];
            let mut aligned: u64 = (if size != 0 { size } else { 1 as u64 })
                .wrapping_add(31 as u64)
                .wrapping_div(16 as u64)
                .wrapping_mul(16 as u64);
            if (*p).allocation_count >= 32 as u32
                || size > HEAP_SIZE as u64
                || aligned > (HEAP_SIZE as u64).wrapping_sub((*p).heap_used)
            {
                result = -(3 as i32);
                current_block = 14877545850175287810;
                break;
            } else {
                let fresh1 = (*p).allocation_count;
                (*p).allocation_count = (*p).allocation_count.wrapping_add(1);
                let mut index: u32 = fresh1;
                let mut pointer: u64 = (HEAP as u64).wrapping_add((*p).heap_used);
                (*p).heap_used = (*p).heap_used.wrapping_add(aligned);
                (*p).allocations[index as usize] = pointer;
                (*p).allocation_sizes[index as usize] =
                    if size != 0 { size } else { 1 as u64 };
                regs[0 as i32 as usize] = pointer;
            }
        } else if pc == 1879048199 as u64 {
            let mut pointer_0: u64 = regs[5 as i32 as usize];
            let mut found: i32 = (pointer_0 == 0 as u64) as i32;
            let mut i: u32 = 0 as u32;
            while i < (*p).allocation_count {
                if (*p).allocations[i as usize] == pointer_0
                    && (*p).allocation_sizes[i as usize] != 0
                {
                    (*p).allocation_sizes[i as usize] = 0 as u64;
                    found = 1 as i32;
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            if found == 0 {
                result = -(4 as i32);
                current_block = 14877545850175287810;
                break;
            } else {
                regs[0 as i32 as usize] = 0 as u64;
            }
        } else {
            match pc {
                5441904 => {
                    pc = ckc_block_530970(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5442038 => {
                    pc = ckc_block_5309f6(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5442425 => {
                    pc = ckc_block_530b79(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5442474 => {
                    pc = ckc_block_530baa(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5442572 => {
                    pc = ckc_block_530c0c(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5444472 => {
                    pc = ckc_block_531378(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5445408 => {
                    pc = ckc_block_531720(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5446015 => {
                    pc = ckc_block_53197f(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5446160 => {
                    pc = ckc_block_531a10(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5446360 => {
                    pc = ckc_block_531ad8(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5446448 => {
                    pc = ckc_block_531b30(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5447097 => {
                    pc = ckc_block_531db9(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5447056 => {
                    pc = ckc_block_531d90(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5447222 => {
                    pc = ckc_block_531e36(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5449558 => {
                    pc = ckc_block_532756(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5451889 => {
                    pc = ckc_block_533071(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5454183 => {
                    pc = ckc_block_533967(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5456479 => {
                    pc = ckc_block_53425f(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5458799 => {
                    pc = ckc_block_534b6f(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5459007 => {
                    pc = ckc_block_534c3f(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5459121 => {
                    pc = ckc_block_534cb1(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5461264 => {
                    pc = ckc_block_535510(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5462329 => {
                    pc = ckc_block_535939(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5462340 => {
                    pc = ckc_block_535944(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5462432 => {
                    pc = ckc_block_5359a0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5462944 => {
                    pc = ckc_block_535ba0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5463746 => {
                    pc = ckc_block_535ec2(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5463764 => {
                    pc = ckc_block_535ed4(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5463855 => {
                    pc = ckc_block_535f2f(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5464176 => {
                    pc = ckc_block_536070(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5465006 => {
                    pc = ckc_block_5363ae(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5465029 => {
                    pc = ckc_block_5363c5(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5465118 => {
                    pc = ckc_block_53641e(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5465728 => {
                    pc = ckc_block_536680(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466291 => {
                    pc = ckc_block_5368b3(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466309 => {
                    pc = ckc_block_5368c5(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466389 => {
                    pc = ckc_block_536915(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466596 => {
                    pc = ckc_block_5369e4(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466799 => {
                    pc = ckc_block_536aaf(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466817 => {
                    pc = ckc_block_536ac1(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5466892 => {
                    pc = ckc_block_536b0c(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5467198 => {
                    pc = ckc_block_536c3e(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5467591 => {
                    pc = ckc_block_536dc7(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5467602 => {
                    pc = ckc_block_536dd2(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5467668 => {
                    pc = ckc_block_536e14(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5467985 => {
                    pc = ckc_block_536f51(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468458 => {
                    pc = ckc_block_53712a(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468469 => {
                    pc = ckc_block_537135(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468710 => {
                    pc = ckc_block_537226(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468940 => {
                    pc = ckc_block_53730c(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5469136 => {
                    pc = ckc_block_5373d0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5469301 => {
                    pc = ckc_block_537475(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5471082 => {
                    pc = ckc_block_537b6a(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5472880 => {
                    pc = ckc_block_538270(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5474871 => {
                    pc = ckc_block_538a37(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5476882 => {
                    pc = ckc_block_539212(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5478955 => {
                    pc = ckc_block_539a2b(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5481049 => {
                    pc = ckc_block_53a259(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468534 => {
                    pc = ckc_block_537176(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468569 => {
                    pc = ckc_block_537199(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468578 => {
                    pc = ckc_block_5371a2(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468583 => {
                    pc = ckc_block_5371a7(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468588 => {
                    pc = ckc_block_5371ac(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468597 => {
                    pc = ckc_block_5371b5(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468606 => {
                    pc = ckc_block_5371be(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468612 => {
                    pc = ckc_block_5371c4(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468621 => {
                    pc = ckc_block_5371cd(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5468664 => {
                    pc = ckc_block_5371f8(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                _ => {
                    result = -(5 as i32);
                    current_block = 7725252406699231240;
                    break;
                }
            }
        }
        pc = temari_retained_read(p, regs[7 as i32 as usize], 8 as u64)
            .wrapping_sub(CORE as u64);
        regs[7 as i32 as usize] =
            regs[7 as i32 as usize].wrapping_add(8 as u64);
        regs[17 as i32 as usize] = 0 as u64;
        regs[16 as i32 as usize] = regs[17 as i32 as usize];
    }
    match current_block {
        14877545850175287810 => {
            if (*p).error != 0 {
                result = -(20 as i32) - (*p).error as i32;
            } else if pc != 2147483647 as u64 {
                result = -(6 as i32);
            } else if regs[0 as i32 as usize] as u32 != 0x7ab5543b as u32 {
                result = -(7 as i32);
            }
        }
        _ => {}
    }
    if result == 0 {
        memcpy(
            output as *mut ::core::ffi::c_void,
            &raw mut (*p).output as *mut u8 as *const ::core::ffi::c_void,
            16 as usize,
        );
    }
    memset(
        p as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<retained_context>() as usize,
    );
    free(p as *mut ::core::ffi::c_void);
    return result;
}
