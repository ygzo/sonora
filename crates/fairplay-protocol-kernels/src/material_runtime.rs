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
use super::material_kernel::*;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct material_context {
    pub stack: [u8; 266240],
    pub rw: [u8; 170020],
    pub record: [u8; 40],
    pub input: [u8; 48],
    pub parameter: [u8; 16],
    pub output: [u8; 48],
    pub heap: [u8; 1048576],
    pub output_writes: [u8; 48],
    pub heap_used: u64,
    pub allocations: [u64; 32],
    pub sizes: [u64; 32],
    pub allocated: u32,
    pub freed: u32,
    pub error: u32,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
pub const CORE: u64 = 0x100000000 as u64;
pub const HEAP: u64 = 0x590010000000 as u64;
pub const HEAP_SIZE: i32 = 1024 as i32 * 1024 as i32;
use super::core_tables::ro_data;
use super::core_tables::relocated_rw;
static parameter_bytes: [u8; 16] = [
    64u8,
    83u8,
    168 as i32 as u8,
    171 as i32 as u8,
    178 as i32 as u8,
    136 as i32 as u8,
    156 as i32 as u8,
    117u8,
    255 as i32 as u8,
    28u8,
    108u8,
    174 as i32 as u8,
    117u8,
    105u8,
    0u8,
    119u8,
];
static output_bias: [u8; 16] = [
    123u8,
    208 as i32 as u8,
    75u8,
    97u8,
    46u8,
    135 as i32 as u8,
    125u8,
    4u8,
    72u8,
    63u8,
    136 as i32 as u8,
    17u8,
    200 as i32 as u8,
    165 as i32 as u8,
    177 as i32 as u8,
    165 as i32 as u8,
];
unsafe fn locate(ctx: *mut material_context, mut address: u64) -> *mut u8 {
    let mut p: *mut material_context = ctx;
    if address >= 90160758521864 as u64
        && address.wrapping_sub(90160758521864 as u64) < 266240 as u64
    {
        return (&raw mut (*p).stack as *mut u8)
            .offset(address.wrapping_sub(90160758521864 as u64) as isize)
            as *mut u8;
    }
    if address >= 4301705216 as u64
        && address.wrapping_sub(4301705216 as u64) < 170020 as u64
    {
        return (&raw mut (*p).rw as *mut u8)
            .offset(address.wrapping_sub(4301705216 as u64) as isize)
            as *mut u8;
    }
    if address >= 93458756796416 as u64
        && address.wrapping_sub(93458756796416 as u64) < 40 as u64
    {
        return (&raw mut (*p).record as *mut u8)
            .offset(address.wrapping_sub(93458756796416 as u64) as isize)
            as *mut u8;
    }
    if address >= 94558268424192 as u64
        && address.wrapping_sub(94558268424192 as u64) < 48 as u64
    {
        return (&raw mut (*p).input as *mut u8)
            .offset(address.wrapping_sub(94558268424192 as u64) as isize)
            as *mut u8;
    }
    if address >= 94558268489728 as u64
        && address.wrapping_sub(94558268489728 as u64) < 16 as u64
    {
        return (&raw mut (*p).parameter as *mut u8)
            .offset(address.wrapping_sub(94558268489728 as u64) as isize)
            as *mut u8;
    }
    if address >= 94558268555264 as u64
        && address.wrapping_sub(94558268555264 as u64) < 48 as u64
    {
        return (&raw mut (*p).output as *mut u8)
            .offset(address.wrapping_sub(94558268555264 as u64) as isize)
            as *mut u8;
    }
    let mut i: u32 = 0 as u32;
    while i < (*p).allocated {
        if (*p).sizes[i as usize] != 0
            && address >= (*p).allocations[i as usize]
            && address.wrapping_sub((*p).allocations[i as usize]) < (*p).sizes[i as usize]
        {
            return (&raw mut (*p).heap as *mut u8)
                .offset(address.wrapping_sub(HEAP as u64) as isize)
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
pub(super) unsafe fn whole_region(ctx: *mut material_context, address: u64, size: u64) -> Option<*mut u8> {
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
    region!(94558268489728, parameter);
    region!(94558268555264, output);
    let mut index = 0;
    while index < (*ctx).allocated {
        let length = (*ctx).sizes[index as usize];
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
pub unsafe fn temari_spc_material_read(ctx: *mut material_context, address: u64, size: u64) -> u64 {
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
pub unsafe fn temari_spc_material_write(ctx: *mut material_context, address: u64, size: u64, value: u64) {
    if size > 0 && size <= 8 {
        if let Some(data) = whole_region(ctx, address, size) {
            super::memory::write_word(data, size as usize, value);
            if let Some(offset) = address.checked_sub(94558268555264) {
                if offset < 48 {
                    for byte in &mut (&mut (*ctx).output_writes)[offset as usize..offset as usize + size as usize] {
                        *byte = byte.wrapping_add(1);
                    }
                }
            }
            return;
        }
    }
    write_slow(ctx, address, size, value)
}

#[inline(never)]
pub(super) unsafe fn read_slow(ctx: *mut material_context,
    mut address: u64,
    mut size: u64,
) -> u64 {
    if size > 8 as u64 {
        (*ctx).error = 1 as u32;
        return 0 as u64;
    }
    let mut result: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut p: *mut u8 = locate(ctx, address.wrapping_add(i));
        let mut value: u8 = 0 as u8;
        if !p.is_null() {
            value = *p;
        } else if address.wrapping_add(i) >= 4294967296 as u64
            && address.wrapping_add(i).wrapping_sub(4294967296 as u64) < 900552 as u64
        {
            value = ro_data[address.wrapping_add(i).wrapping_sub(4294967296 as u64) as usize];
        } else {
            (*ctx).error = 2 as u32;
        }
        result |= (value as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return result;
}
#[inline(never)]
pub(super) unsafe fn write_slow(ctx: *mut material_context,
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
            if address.wrapping_add(i) >= 94558268555264 as u64
                && address
                    .wrapping_add(i)
                    .wrapping_sub(94558268555264 as u64)
                    < 48 as u64
            {
                (*ctx).output_writes[address
                    .wrapping_add(i)
                    .wrapping_sub(94558268555264 as u64)
                    as usize] = (*ctx).output_writes[address
                    .wrapping_add(i)
                    .wrapping_sub(94558268555264 as u64)
                    as usize]
                    .wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }
}
pub unsafe fn temari_spc_material_encrypt(
    mut input: *const u8,
    mut length: usize,
    mut output: *mut u8,
) -> i32 {
    let mut current_block: u64;
    if input.is_null() || output.is_null() {
        return -(1 as i32);
    }
    if length != 16 as usize && length != 32 as usize && length != 48 as usize {
        return -(2 as i32);
    }
    let mut p: *mut material_context = calloc(
        1 as usize,
        ::core::mem::size_of::<material_context>() as usize,
    ) as *mut material_context;
    if p.is_null() {
        return -(3 as i32);
    }
    let mut result: i32 = 0 as i32;
    memcpy(
        &raw mut (*p).rw as *mut u8 as *mut ::core::ffi::c_void,
        &raw const relocated_rw as *const u8 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[u8; 170020]>() as usize,
    );
    memcpy(
        &raw mut (*p).input as *mut u8 as *mut ::core::ffi::c_void,
        input as *const ::core::ffi::c_void,
        length,
    );
    memcpy(
        &raw mut (*p).parameter as *mut u8 as *mut ::core::ffi::c_void,
        &raw const parameter_bytes as *const u8 as *const ::core::ffi::c_void,
        16 as usize,
    );
    temari_spc_material_write(p,
        93458756796416 as u64,
        4 as u64,
        3413142425 as u64,
    );
    temari_spc_material_write(p,
        93458756796424 as u64,
        8 as u64,
        4306092407890111960 as u64,
    );
    temari_spc_material_write(p,
        93458756796432 as u64,
        8 as u64,
        2245194242024127539 as u64,
    );
    temari_spc_material_write(p,
        93458756796440 as u64,
        8 as u64,
        987212107293662904 as u64,
    );
    temari_spc_material_write(p,
        93458756796448 as u64,
        4 as u64,
        (length as u64).wrapping_add(1591163848 as u64)
            as u32 as u64,
    );
    temari_spc_material_write(p,
        90160758784008 as u64,
        8 as u64,
        6442450943 as u64,
    );
    let mut regs: [u64; 50] = [
        0u64,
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
    let mut pc: u64 = 0x526bc0 as u64;
    let mut steps: u32 = 0 as u32;
    loop {
        if !(pc != 2147483647 as u64 && (*p).error == 0 && {
            let fresh0 = steps;
            steps = steps.wrapping_add(1);
            fresh0 < 10000 as u32
        }) {
            current_block = 9587810615301548814;
            break;
        }
        if pc == 1879048203 as u64 {
            let mut n: u64 = regs[5 as i32 as usize];
            let mut aligned: u64 = (if n != 0 { n } else { 1 as u64 })
                .wrapping_add(31 as u64)
                .wrapping_div(16 as u64)
                .wrapping_mul(16 as u64);
            if (*p).allocated >= 32 as u32
                || n > HEAP_SIZE as u64
                || aligned > (HEAP_SIZE as u64).wrapping_sub((*p).heap_used)
            {
                result = -(4 as i32);
                current_block = 9587810615301548814;
                break;
            } else {
                let fresh1 = (*p).allocated;
                (*p).allocated = (*p).allocated.wrapping_add(1);
                let mut i_0: u32 = fresh1;
                let mut pointer: u64 = (HEAP as u64).wrapping_add((*p).heap_used);
                (*p).heap_used = (*p).heap_used.wrapping_add(aligned);
                (*p).allocations[i_0 as usize] = pointer;
                (*p).sizes[i_0 as usize] = if n != 0 { n } else { 1 as u64 };
                regs[0 as i32 as usize] = pointer;
            }
        } else if pc == 1879048199 as u64 {
            let mut pointer_0: u64 = regs[5 as i32 as usize];
            let mut found: i32 = (pointer_0 == 0 as u64) as i32;
            let mut i_1: u32 = 0 as u32;
            while i_1 < (*p).allocated {
                if (*p).sizes[i_1 as usize] != 0 && (*p).allocations[i_1 as usize] == pointer_0 {
                    (*p).sizes[i_1 as usize] = 0 as u64;
                    (*p).freed = (*p).freed.wrapping_add(1);
                    found = 1 as i32;
                    break;
                } else {
                    i_1 = i_1.wrapping_add(1);
                }
            }
            if found == 0 {
                result = -(5 as i32);
                current_block = 9587810615301548814;
                break;
            } else {
                regs[0 as i32 as usize] = 0 as u64;
            }
        } else {
            match pc {
                5401536 => {
                    pc = temari_spc_material_block_526bc0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5401672 => {
                    pc = temari_spc_material_block_526c48(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5402060 => {
                    pc = temari_spc_material_block_526dcc(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5402109 => {
                    pc = temari_spc_material_block_526dfd(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5402192 => {
                    pc = temari_spc_material_block_526e50(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5404101 => {
                    pc = temari_spc_material_block_5275c5(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5405248 => {
                    pc = temari_spc_material_block_527a40(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5405990 => {
                    pc = temari_spc_material_block_527d26(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5406144 => {
                    pc = temari_spc_material_block_527dc0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5406300 => {
                    pc = temari_spc_material_block_527e5c(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5406384 => {
                    pc = temari_spc_material_block_527eb0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5407054 => {
                    pc = temari_spc_material_block_52814e(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5407169 => {
                    pc = temari_spc_material_block_5281c1(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5409580 => {
                    pc = temari_spc_material_block_528b2c(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5411877 => {
                    pc = temari_spc_material_block_529425(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5412021 => {
                    pc = temari_spc_material_block_5294b5(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5412139 => {
                    pc = temari_spc_material_block_52952b(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5414458 => {
                    pc = temari_spc_material_block_529e3a(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5416786 => {
                    pc = temari_spc_material_block_52a752(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5419178 => {
                    pc = temari_spc_material_block_52b0aa(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5420128 => {
                    pc = temari_spc_material_block_52b460(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5420624 => {
                    pc = temari_spc_material_block_52b650(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5420640 => {
                    pc = temari_spc_material_block_52b660(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5420732 => {
                    pc = temari_spc_material_block_52b6bc(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5420928 => {
                    pc = temari_spc_material_block_52b780(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5421260 => {
                    pc = temari_spc_material_block_52b8cc(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5421268 => {
                    pc = temari_spc_material_block_52b8d4(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5421355 => {
                    pc = temari_spc_material_block_52b92b(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5421744 => {
                    pc = temari_spc_material_block_52bab0(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5422449 => {
                    pc = temari_spc_material_block_52bd71(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5422457 => {
                    pc = temari_spc_material_block_52bd79(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5422539 => {
                    pc = temari_spc_material_block_52bdcb(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5422960 => {
                    pc = temari_spc_material_block_52bf70(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5423641 => {
                    pc = temari_spc_material_block_52c219(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5423652 => {
                    pc = temari_spc_material_block_52c224(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5423735 => {
                    pc = temari_spc_material_block_52c277(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5424034 => {
                    pc = temari_spc_material_block_52c3a2(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5424532 => {
                    pc = temari_spc_material_block_52c594(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5424553 => {
                    pc = temari_spc_material_block_52c5a9(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5424627 => {
                    pc = temari_spc_material_block_52c5f3(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5424873 => {
                    pc = temari_spc_material_block_52c6e9(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5425750 => {
                    pc = temari_spc_material_block_52ca56(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5425761 => {
                    pc = temari_spc_material_block_52ca61(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5425834 => {
                    pc = temari_spc_material_block_52caaa(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5426150 => {
                    pc = temari_spc_material_block_52cbe6(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427059 => {
                    pc = temari_spc_material_block_52cf73(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427067 => {
                    pc = temari_spc_material_block_52cf7b(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427310 => {
                    pc = temari_spc_material_block_52d06e(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427683 => {
                    pc = temari_spc_material_block_52d1e3(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5428444 => {
                    pc = temari_spc_material_block_52d4dc(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5428585 => {
                    pc = temari_spc_material_block_52d569(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5430434 => {
                    pc = temari_spc_material_block_52dca2(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5432374 => {
                    pc = temari_spc_material_block_52e436(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5434331 => {
                    pc = temari_spc_material_block_52ebdb(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5436363 => {
                    pc = temari_spc_material_block_52f3cb(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5438605 => {
                    pc = temari_spc_material_block_52fc8d(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5440699 => {
                    pc = temari_spc_material_block_5304bb(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5441715 => {
                    pc = temari_spc_material_block_5308b3(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427140 => {
                    pc = temari_spc_material_block_52cfc4(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427176 => {
                    pc = temari_spc_material_block_52cfe8(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427181 => {
                    pc = temari_spc_material_block_52cfed(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427187 => {
                    pc = temari_spc_material_block_52cff3(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427193 => {
                    pc = temari_spc_material_block_52cff9(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427202 => {
                    pc = temari_spc_material_block_52d002(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427207 => {
                    pc = temari_spc_material_block_52d007(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427216 => {
                    pc = temari_spc_material_block_52d010(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427222 => {
                    pc = temari_spc_material_block_52d016(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5427264 => {
                    pc = temari_spc_material_block_52d040(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                5407008 => {
                    pc = temari_spc_material_block_528120(p,
                        &raw mut regs as *mut u64,
                        CORE as u64);
                    continue;
                }
                _ => {
                    result = -(6 as i32);
                    current_block = 10494165753505607199;
                    break;
                }
            }
        }
        pc = temari_spc_material_read(p, regs[7 as i32 as usize], 8 as u64)
            .wrapping_sub(CORE as u64);
        regs[7 as i32 as usize] =
            regs[7 as i32 as usize].wrapping_add(8 as u64);
        regs[17 as i32 as usize] = 0 as u64;
        regs[16 as i32 as usize] = regs[17 as i32 as usize];
    }
    match current_block {
        9587810615301548814 => {
            if (*p).error != 0 {
                result = -(20 as i32) - (*p).error as i32;
            } else if pc != 2147483647 as u64
                || regs[0 as i32 as usize] as u32 != 2112336097 as u32
                || (*p).allocated != 8 as u32
                || (*p).freed != 8 as u32
            {
                result = -(7 as i32);
            }
            let mut i_2: usize = 0 as usize;
            while i_2 < length {
                if (*p).output_writes[i_2 as usize] as i32 != 2 as i32
                {
                    result = -(8 as i32);
                }
                i_2 = i_2.wrapping_add(1);
            }
        }
        _ => {}
    }
    let mut decoded: [u8; 48] = [0; 48];
    if result == 0 {
        let mut i_3: usize = 0 as usize;
        while i_3 < length {
            decoded[i_3 as usize] = ((*p).output[i_3 as usize] as i32
                ^ output_bias[i_3.wrapping_rem(16 as usize) as usize] as i32)
                as u8;
            i_3 = i_3.wrapping_add(1);
        }
        memcpy(
            output as *mut ::core::ffi::c_void,
            &raw mut decoded as *mut u8 as *const ::core::ffi::c_void,
            length,
        );
    }
    memset(
        &raw mut decoded as *mut u8 as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<[u8; 48]>() as usize,
    );
    memset(
        p as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<material_context>() as usize,
    );
    free(p as *mut ::core::ffi::c_void);
    return result;
}
