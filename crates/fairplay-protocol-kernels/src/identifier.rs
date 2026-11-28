// Ported from the verified integer kernel; workspace access remains guarded.
#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::memory::{calloc, free, memcpy, memset};

pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type __darwin_ptrdiff_t = isize;
pub type __darwin_size_t = usize;
pub type ptrdiff_t = isize;
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct const_page {
    pub rva: u64,
    pub bytes: [u8; 4096],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct context {
    pub frame: [u8; 139264],
    pub initialized: [u8; 139264],
    pub source: [u8; 16],
    pub written: [u8; 16],
    pub error: ::core::ffi::c_uint,
}
pub const __DARWIN_NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL: *mut ::core::ffi::c_void = __DARWIN_NULL;
static pages: [const_page; 18] =
    unsafe { ::core::mem::transmute(*include_bytes!("data/identifier-pages.bin")) };
const slot_address: [u64; 128] = [
    4301847352 as u64,
    4301847353 as u64,
    4301847354 as u64,
    4301847355 as u64,
    4301847356 as u64,
    4301847357 as u64,
    4301847358 as u64,
    4301847359 as u64,
    4301848408 as u64,
    4301848409 as u64,
    4301848410 as u64,
    4301848411 as u64,
    4301848412 as u64,
    4301848413 as u64,
    4301848414 as u64,
    4301848415 as u64,
    4301849528 as u64,
    4301849529 as u64,
    4301849530 as u64,
    4301849531 as u64,
    4301849532 as u64,
    4301849533 as u64,
    4301849534 as u64,
    4301849535 as u64,
    4301849648 as u64,
    4301849649 as u64,
    4301849650 as u64,
    4301849651 as u64,
    4301849652 as u64,
    4301849653 as u64,
    4301849654 as u64,
    4301849655 as u64,
    4301850176 as u64,
    4301850177 as u64,
    4301850178 as u64,
    4301850179 as u64,
    4301850180 as u64,
    4301850181 as u64,
    4301850182 as u64,
    4301850183 as u64,
    4301851584 as u64,
    4301851585 as u64,
    4301851586 as u64,
    4301851587 as u64,
    4301851588 as u64,
    4301851589 as u64,
    4301851590 as u64,
    4301851591 as u64,
    4301851824 as u64,
    4301851825 as u64,
    4301851826 as u64,
    4301851827 as u64,
    4301851828 as u64,
    4301851829 as u64,
    4301851830 as u64,
    4301851831 as u64,
    4301851920 as u64,
    4301851921 as u64,
    4301851922 as u64,
    4301851923 as u64,
    4301851924 as u64,
    4301851925 as u64,
    4301851926 as u64,
    4301851927 as u64,
    4301851984 as u64,
    4301851985 as u64,
    4301851986 as u64,
    4301851987 as u64,
    4301851988 as u64,
    4301851989 as u64,
    4301851990 as u64,
    4301851991 as u64,
    4301852696 as u64,
    4301852697 as u64,
    4301852698 as u64,
    4301852699 as u64,
    4301852700 as u64,
    4301852701 as u64,
    4301852702 as u64,
    4301852703 as u64,
    4301852704 as u64,
    4301852705 as u64,
    4301852706 as u64,
    4301852707 as u64,
    4301852708 as u64,
    4301852709 as u64,
    4301852710 as u64,
    4301852711 as u64,
    4301854336 as u64,
    4301854337 as u64,
    4301854338 as u64,
    4301854339 as u64,
    4301854340 as u64,
    4301854341 as u64,
    4301854342 as u64,
    4301854343 as u64,
    4301854496 as u64,
    4301854497 as u64,
    4301854498 as u64,
    4301854499 as u64,
    4301854500 as u64,
    4301854501 as u64,
    4301854502 as u64,
    4301854503 as u64,
    4301855288 as u64,
    4301855289 as u64,
    4301855290 as u64,
    4301855291 as u64,
    4301855292 as u64,
    4301855293 as u64,
    4301855294 as u64,
    4301855295 as u64,
    4301855472 as u64,
    4301855473 as u64,
    4301855474 as u64,
    4301855475 as u64,
    4301855476 as u64,
    4301855477 as u64,
    4301855478 as u64,
    4301855479 as u64,
    4301856168 as u64,
    4301856169 as u64,
    4301856170 as u64,
    4301856171 as u64,
    4301856172 as u64,
    4301856173 as u64,
    4301856174 as u64,
    4301856175 as u64,
];
static slot_value: [u8; 128] = [
    190 as ::core::ffi::c_int as u8,
    109 as ::core::ffi::c_int as u8,
    49 as ::core::ffi::c_int as u8,
    9 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    98 as ::core::ffi::c_int as u8,
    147 as ::core::ffi::c_int as u8,
    220 as ::core::ffi::c_int as u8,
    98 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    174 as ::core::ffi::c_int as u8,
    147 as ::core::ffi::c_int as u8,
    119 as ::core::ffi::c_int as u8,
    50 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    191 as ::core::ffi::c_int as u8,
    218 as ::core::ffi::c_int as u8,
    150 as ::core::ffi::c_int as u8,
    63 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    63 as ::core::ffi::c_int as u8,
    17 as ::core::ffi::c_int as u8,
    105 as ::core::ffi::c_int as u8,
    44 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    79 as ::core::ffi::c_int as u8,
    42 as ::core::ffi::c_int as u8,
    169 as ::core::ffi::c_int as u8,
    78 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    223 as ::core::ffi::c_int as u8,
    161 as ::core::ffi::c_int as u8,
    226 as ::core::ffi::c_int as u8,
    104 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    251 as ::core::ffi::c_int as u8,
    14 as ::core::ffi::c_int as u8,
    190 as ::core::ffi::c_int as u8,
    89 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    179 as ::core::ffi::c_int as u8,
    41 as ::core::ffi::c_int as u8,
    174 as ::core::ffi::c_int as u8,
    79 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    234 as ::core::ffi::c_int as u8,
    57 as ::core::ffi::c_int as u8,
    143 as ::core::ffi::c_int as u8,
    63 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    107 as ::core::ffi::c_int as u8,
    153 as ::core::ffi::c_int as u8,
    72 as ::core::ffi::c_int as u8,
    30 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    103 as ::core::ffi::c_int as u8,
    17 as ::core::ffi::c_int as u8,
    58 as ::core::ffi::c_int as u8,
    29 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    59 as ::core::ffi::c_int as u8,
    251 as ::core::ffi::c_int as u8,
    16 as ::core::ffi::c_int as u8,
    4 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    142 as ::core::ffi::c_int as u8,
    44 as ::core::ffi::c_int as u8,
    83 as ::core::ffi::c_int as u8,
    39 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    23 as ::core::ffi::c_int as u8,
    75 as ::core::ffi::c_int as u8,
    81 as ::core::ffi::c_int as u8,
    42 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    110 as ::core::ffi::c_int as u8,
    24 as ::core::ffi::c_int as u8,
    183 as ::core::ffi::c_int as u8,
    92 as ::core::ffi::c_int as u8,
    1 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
    0 as ::core::ffi::c_int as u8,
];
std::thread_local! { static ACTIVE: std::cell::Cell<*mut context> = const { std::cell::Cell::new(std::ptr::null_mut()) }; }
unsafe fn locate(mut address: uint64_t, mut known: *mut *mut uint8_t) -> *mut uint8_t {
    if address >= 90160758648832 as uint64_t
        && address.wrapping_sub(90160758648832 as uint64_t) < 0x22000 as uint64_t
    {
        *known = (&raw mut (*ACTIVE.with(|slot| slot.get())).initialized as *mut uint8_t)
            .offset(address.wrapping_sub(90160758648832 as uint64_t) as isize)
            as *mut uint8_t;
        return (&raw mut (*ACTIVE.with(|slot| slot.get())).frame as *mut uint8_t)
            .offset(address.wrapping_sub(90160758648832 as uint64_t) as isize)
            as *mut uint8_t;
    }
    return ::core::ptr::null_mut::<uint8_t>();
}
// Both immutable tables are sorted. Preserve absent bytes as None so the
// guarded reader continues to reject unmapped memory instead of inventing zeros.
// The 128 overrides form sixteen disjoint runs of eight consecutive bytes.
// Keep only the run starts in the executable; tests verify the original table.
static slot_bases: [u64; 16] = {
    let mut bases = [0; 16];
    let mut i = 0;
    while i < 16 {
        bases[i] = slot_address[i * 8];
        i += 1;
    }
    bases
};
fn constant_byte(address: u64) -> Option<u8> {
    let next = slot_bases.partition_point(|&base| base <= address);
    if next > 0 {
        let offset = address - slot_bases[next - 1];
        if offset < 8 {
            return Some(slot_value[(next - 1) * 8 + offset as usize]);
        }
    }
    let rva = address.checked_sub(0x1_0000_0000)?;
    let base = rva & !4095;
    let index = pages.binary_search_by_key(&base, |page| page.rva).ok()?;
    pages[index].bytes.get((rva - base) as usize).copied()
}

const FRAME_BASE: u64 = 90160758648832;
const SOURCE_BASE: u64 = 96757291679744;

#[cfg(test)]
#[path = "identifier_access_tests.rs"]
mod access_tests;

#[inline(always)]
fn span(address: u64, base: u64, length: usize, size: u64) -> Option<usize> {
    let offset = address.checked_sub(base)?;
    (offset.checked_add(size)? <= length as u64).then_some(offset as usize)
}

// All immutable regions are disjoint from the mutable frame and source. A word
// is read together only when no page edge, hole or slot override divides it.
#[inline(never)]
fn constant_word(address: u64, size: u64) -> Option<u64> {
    if size == 0 || size > 8 {
        return None;
    }
    let end = address.checked_add(size - 1)?;
    let count = size as usize;
    let next = slot_bases.partition_point(|&base| base <= address);
    if next > 0 {
        let offset = address - slot_bases[next - 1];
        if offset < 8 {
            if size <= 8 - offset {
                let index = (next - 1) * 8 + offset as usize;
                return Some(unsafe {
                    super::memory::read_word(slot_value.as_ptr().add(index), count)
                });
            }
            return None;
        }
    }
    if slot_bases.get(next).is_some_and(|&base| base <= end) {
        return None;
    }
    let rva = address.checked_sub(0x1_0000_0000)?;
    let base = rva & !4095;
    let offset = (rva - base) as usize;
    if count > 4096 - offset {
        return None;
    }
    let page = pages.binary_search_by_key(&base, |page| page.rva).ok()?;
    Some(unsafe { super::memory::read_word(pages[page].bytes.as_ptr().add(offset), count) })
}

#[inline(always)]
unsafe fn temari_spc_identifier_read(address: u64, size: u64) -> u64 {
    if size > 0 && size <= 8 {
        let ctx = ACTIVE.with(|slot| slot.get());
        if let Some(offset) = span(address, FRAME_BASE, 139264, size) {
            let known = std::slice::from_raw_parts(
                (&raw const (*ctx).initialized).cast::<u8>().add(offset),
                size as usize,
            );
            if known.iter().all(|&b| b != 0) {
                return super::memory::read_word(
                    (&raw const (*ctx).frame).cast::<u8>().add(offset),
                    size as usize,
                );
            }
        }
        if let Some(offset) = span(address, SOURCE_BASE, 16, size) {
            return super::memory::read_word(
                (&raw const (*ctx).source).cast::<u8>().add(offset),
                size as usize,
            );
        }
        if let Some(value) = constant_word(address, size) {
            return value;
        }
    }
    read_slow(address, size)
}

#[inline(always)]
unsafe fn temari_spc_identifier_write(address: u64, size: u64, value: u64) {
    if size > 0 && size <= 8 {
        let ctx = ACTIVE.with(|slot| slot.get());
        if let Some(offset) = span(address, FRAME_BASE, 139264, size) {
            super::memory::write_word(
                (&raw mut (*ctx).frame).cast::<u8>().add(offset),
                size as usize,
                value,
            );
            std::ptr::write_bytes(
                (&raw mut (*ctx).initialized).cast::<u8>().add(offset),
                1,
                size as usize,
            );
            return;
        }
        if let Some(offset) = span(address, SOURCE_BASE, 16, size) {
            super::memory::write_word(
                (&raw mut (*ctx).source).cast::<u8>().add(offset),
                size as usize,
                value,
            );
            std::ptr::write_bytes(
                (&raw mut (*ctx).written).cast::<u8>().add(offset),
                1,
                size as usize,
            );
            return;
        }
    }
    write_slow(address, size, value)
}

#[inline(never)]
unsafe fn read_slow(mut address: uint64_t, mut size: uint64_t) -> uint64_t {
    if size == 0 || size > 8 as uint64_t {
        (*ACTIVE.with(|slot| slot.get())).error = 1 as ::core::ffi::c_uint;
        return 0 as uint64_t;
    }
    let mut value: uint64_t = 0 as uint64_t;
    let mut i: uint64_t = 0 as uint64_t;
    while i < size {
        let mut a: uint64_t = address.wrapping_add(i);
        let mut byte: uint8_t = 0 as uint8_t;
        let mut known: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
        let mut p: *mut uint8_t = locate(a, &raw mut known);
        let mut found: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if !p.is_null() {
            if *known == 0 {
                (*ACTIVE.with(|slot| slot.get())).error = 2 as ::core::ffi::c_uint;
            } else {
                byte = *p;
            }
            found = 1 as ::core::ffi::c_int;
        }
        if a >= 96757291679744 as uint64_t
            && a.wrapping_sub(96757291679744 as uint64_t) < 16 as uint64_t
        {
            byte = (*ACTIVE.with(|slot| slot.get())).source
                [a.wrapping_sub(96757291679744 as uint64_t) as usize];
            found = 1 as ::core::ffi::c_int;
        }
        if found == 0 {
            if let Some(value) = constant_byte(a) {
                byte = value;
                found = 1;
            }
        }
        if found == 0 {
            (*ACTIVE.with(|slot| slot.get())).error = 3 as ::core::ffi::c_uint;
        }
        value |= (byte as uint64_t) << (8 as uint64_t).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return value;
}
#[inline(never)]
unsafe fn write_slow(
    mut address: uint64_t,
    mut size: uint64_t,
    mut value: uint64_t,
) {
    if size == 0 || size > 8 as uint64_t {
        (*ACTIVE.with(|slot| slot.get())).error = 4 as ::core::ffi::c_uint;
        return;
    }
    let mut i: uint64_t = 0 as uint64_t;
    while i < size {
        let mut a: uint64_t = address.wrapping_add(i);
        let mut known: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
        let mut p: *mut uint8_t = locate(a, &raw mut known);
        if !p.is_null() {
            *p = (value >> (8 as uint64_t).wrapping_mul(i)) as uint8_t;
            *known = 1 as uint8_t;
        } else if a >= 96757291679744 as uint64_t
            && a.wrapping_sub(96757291679744 as uint64_t) < 16 as uint64_t
        {
            (*ACTIVE.with(|slot| slot.get())).source
                [a.wrapping_sub(96757291679744 as uint64_t) as usize] =
                (value >> (8 as uint64_t).wrapping_mul(i)) as uint8_t;
            (*ACTIVE.with(|slot| slot.get())).written
                [a.wrapping_sub(96757291679744 as uint64_t) as usize] = 1 as uint8_t;
        } else {
            (*ACTIVE.with(|slot| slot.get())).error = 5 as ::core::ffi::c_uint;
        }
        i = i.wrapping_add(1);
    }
}
unsafe fn temari_spc_identifier_block_24f8de(
    mut p0: *mut u64,
    mut p1: u64,
    mut p2: u64,
    mut p3: u64,
    mut p4: u64,
    mut p5: u64,
    mut p6: u64,
) -> u64 {
    let mut v0: *mut u64 = (p0 as *mut u8)
        .offset((16 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v1: u64 = *v0;
    let mut v2: u8 = ((v1 == (15 as u64)) as ::core::ffi::c_int
        as u8 as u64
        & 1 as u64) as u8;
    let mut v3: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v4: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v5: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v6: u64 = *v5;
    let mut v7: *mut u64 = (p0 as *mut u8)
        .offset((112 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v8: u64 = *v7;
    let mut v9: *mut u64 = (p0 as *mut u8)
        .offset((104 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v10: u64 = *v9;
    let mut v11: *mut u64 = (p0 as *mut u8)
        .offset((96 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v12: u64 = *v11;
    let mut v13: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v14: u64 = *v13;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v16: u64 = *v15;
    let mut v17: *mut u64 = (p0 as *mut u8)
        .offset((72 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v18: u64 = *v17;
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((64 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: u64 = *v19;
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((56 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((48 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: u64 = *v23;
    let mut v25: *mut u64 = (p0 as *mut u8)
        .offset((40 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v26: *mut u64 = (p0 as *mut u8)
        .offset((32 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v27: u64 = *v26;
    let mut v28: *mut u64 = (p0 as *mut u8)
        .offset((24 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v29: u64 = *v28;
    let mut v30: *mut u64 = (p0 as *mut u8)
        .offset((8 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v31: u64 = *v30;
    let mut v32: u64 = v2 as u64;
    let mut v33: u64 = (if v2 as ::core::ffi::c_int != 0 {
        2398 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v34: u64 = v27.wrapping_add(v33);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v27.wrapping_add(v32);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 =
        v37.wrapping_add(10312216477696 as u64);
    let mut v39: u64 = (v38 as i64 >> 30 as u64) as u64;
    let mut v40: u64 = v39.wrapping_add(v6);
    let mut v41: u64 = temari_spc_identifier_read(v40, 4 as u64);
    let mut v42: u64 = v41 << 32 as u64;
    let mut v43: u64 = (v42 as i64 >> 32 as u64) as u64;
    let mut v44: u64 = v43.wrapping_add(v20);
    let mut v45: u64 = v1.wrapping_add(1 as u64);
    let mut v46: u8 = ((v1 == (18446744073709551615 as u64))
        as ::core::ffi::c_int as u8 as u64
        & 1 as u64) as u8;
    let mut v47: u64 = v1 ^ (18446744073709551615 as u64);
    let mut v48: u64 = v45 & v47;
    let mut v49: u8 = ((v45 == (0 as u64)) as ::core::ffi::c_int
        as u8 as u64
        & 1 as u64) as u8;
    let mut v50: u8 = v45 as u8;
    let mut v51: u8 = (v50 as u64 >> 4 as u64) as u8;
    let mut v52: u8 = v51 ^ v50;
    let mut v53: u8 = (v52 as u64 >> 2 as u64) as u8;
    let mut v54: u8 = v53 ^ v52;
    let mut v55: u8 = (v54 as u64 >> 1 as u64) as u8;
    let mut v56: u8 = v55 ^ v54;
    *p0 = v44;
    *v30 = v31;
    *v0 = v45;
    *v28 = v29;
    *v26 = v27;
    *v25 = v35;
    *v23 = v24;
    *v21 = v22;
    *v19 = v20;
    *v17 = v18;
    *v15 = v16;
    *v13 = v14;
    *v11 = v12;
    *v9 = v10;
    *v7 = v8;
    *v5 = v6;
    let mut v73: u8 = v56 << 2 as u64;
    let mut v74: u8 = v73 & 4u8;
    let mut v75: u8 = v46;
    let mut v76: u8 = v74 | v75;
    let mut v77: u8 = v76 ^ 4u8;
    let mut v78: u64 = v77 as u64;
    let mut v79: u64 = (if v49 as ::core::ffi::c_int != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v80: u64 = v45 >> 56 as u64;
    let mut v81: u64 = v80 & (128 as u64);
    let mut v82: u64 = v48 >> 52 as u64;
    let mut v83: u64 = v82 & (2048 as u64);
    let mut v84: u64 = v81 | v79;
    let mut v85: u64 = v84 | v83;
    let mut v86: u64 = v85 | v78;
    *v4 = v86;
    *v3 = 2245 as u64;
    let mut v89: u64 = v44.wrapping_sub(p1);
    return v89;
}
unsafe fn temari_spc_identifier_block_24f908(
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
    let mut v29: u64 =
        v9.wrapping_add(18446744073709542000 as u64);
    temari_spc_identifier_write(v29, 8 as u64, v22);
    let mut v31: u8 = ((v22 == (0 as u64)) as ::core::ffi::c_int
        as u8 as u64
        & 1 as u64) as u8;
    let mut v32: u64 = v31 as u64;
    let mut v33: u64 = (if v31 as ::core::ffi::c_int != 0 {
        16 as u64
    } else {
        2 as u64
    }) as u64;
    let mut v34: u64 = v33.wrapping_add(v7);
    let mut v35: u64 = v34 & (4294967295 as u64);
    let mut v36: u64 = v7.wrapping_add(v32);
    let mut v37: u64 = v36 << 32 as u64;
    let mut v38: u64 = (v37 as i64 >> 30 as u64) as u64;
    let mut v39: u64 = v38.wrapping_add(v26);
    let mut v40: u64 = temari_spc_identifier_read(v39, 4 as u64);
    let mut v41: u64 = v40 << 32 as u64;
    let mut v42: u64 = (v41 as i64 >> 32 as u64) as u64;
    let mut v43: u64 = p1.wrapping_add(2423048 as u64);
    let mut v44: u64 = v42.wrapping_add(v43);
    let mut v45: u8 = ((v44 < v43) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v46: u64 =
        (18446744073707128567 as u64).wrapping_sub(p1);
    let mut v47: u64 = v46 ^ v42;
    let mut v48: u64 = v44 ^ v43;
    let mut v49: u64 = v48 & v47;
    let mut v50: u8 = ((v44 == (0 as u64)) as ::core::ffi::c_int
        as u8 as u64
        & 1 as u64) as u8;
    let mut v51: u8 = v44 as u8;
    let mut v52: u8 = (v51 as u64 >> 4 as u64) as u8;
    let mut v53: u8 = v52 ^ v51;
    let mut v54: u8 = (v53 as u64 >> 2 as u64) as u8;
    let mut v55: u8 = v54 ^ v53;
    let mut v56: u8 = (v55 as u64 >> 1 as u64) as u8;
    let mut v57: u8 = v56 ^ v55;
    *p0 = v42;
    *v0 = v1;
    *v2 = v44;
    *v3 = v35;
    *v4 = v5;
    *v6 = v35;
    *v8 = v9;
    *v10 = v11;
    *v12 = 4294924396 as u64;
    *v13 = v14;
    *v15 = v16;
    *v17 = v18;
    *v19 = v20;
    *v21 = v22;
    *v23 = v24;
    *v25 = v26;
    let mut v74: u8 = v57 << 2 as u64;
    let mut v75: u8 = v74 & 4u8;
    let mut v76: u8 = v45;
    let mut v77: u8 = v75 | v76;
    let mut v78: u8 = v77 ^ 4u8;
    let mut v79: u64 = v78 as u64;
    let mut v80: u64 = (if v50 as ::core::ffi::c_int != 0 {
        64 as u64
    } else {
        0 as u64
    }) as u64;
    let mut v81: u64 = v44 >> 56 as u64;
    let mut v82: u64 = v81 & (128 as u64);
    let mut v83: u64 = v49 >> 52 as u64;
    let mut v84: u64 = v83 & (2048 as u64);
    let mut v85: u64 = v82 | v80;
    let mut v86: u64 = v85 | v84;
    let mut v87: u64 = v86 | v79;
    *v27 = v87;
    *v28 = 2245 as u64;
    let mut v90: u64 = v44.wrapping_sub(p1);
    return v90;
}
unsafe fn temari_spc_identifier_block_24f947(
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
    let mut v5: u64 = *v4;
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
    let mut v19: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v20: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v21: u64 = v16.wrapping_add(7 as u64);
    let mut v22: u64 = temari_spc_identifier_read(v21, 1 as u64);
    let mut v23: u64 = v22 & (255 as u64);
    let mut v24: u64 = v16.wrapping_add(12 as u64);
    let mut v25: u64 = temari_spc_identifier_read(v24, 1 as u64);
    let mut v26: u64 = v25 & (255 as u64);
    let mut v27: u64 = v23 ^ (173 as u64);
    let mut v28: u64 = v5 << 32 as u64;
    let mut v29: u64 =
        v28.wrapping_add(18446737493819654144 as u64);
    let mut v30: u64 = p1.wrapping_add(6880032 as u64);
    let mut v31: u64 = (v29 as i64 >> 29 as u64) as u64;
    let mut v32: u64 = v31.wrapping_add(v30);
    let mut v33: u64 = temari_spc_identifier_read(v32, 8 as u64);
    let mut v34: u64 =
        v33.wrapping_add(18446744073219307337 as u64);
    let mut v35: u64 = v34.wrapping_add(v27);
    let mut v36: u64 = temari_spc_identifier_read(v35, 1 as u64);
    let mut v37: u64 = v36 ^ v22;
    let mut v38: u64 =
        v7.wrapping_add(18446744073709551512 as u64);
    let mut v39: u64 = v37 & (255 as u64);
    temari_spc_identifier_write(v38, 1 as u64, v39);
    let mut v41: u64 = v26 ^ (13 as u64);
    let mut v42: u64 =
        v28.wrapping_add(18446733744313204736 as u64);
    let mut v43: u64 = (v42 as i64 >> 29 as u64) as u64;
    let mut v44: u64 = v43.wrapping_add(v30);
    let mut v45: u64 = temari_spc_identifier_read(v44, 8 as u64);
    let mut v46: u64 =
        v45.wrapping_add(18446744073555771378 as u64);
    let mut v47: u64 = v46.wrapping_add(v41);
    let mut v48: u64 = temari_spc_identifier_read(v47, 1 as u64);
    let mut v49: u64 =
        v7.wrapping_add(18446744073709551472 as u64);
    temari_spc_identifier_write(v49, 8 as u64, v45);
    let mut v51: u64 = v16.wrapping_add(8 as u64);
    let mut v52: u64 = temari_spc_identifier_read(v51, 1 as u64);
    let mut v53: u64 = v48 & (1 as u64);
    let mut v54: u64 = v53 | (122 as u64);
    let mut v55: u64 = v53 << 1 as u64;
    let mut v56: u64 = v55 ^ (2 as u64);
    let mut v57: u64 = v56.wrapping_add(v54);
    let mut v58: u64 = (230 as u64).wrapping_sub(v57);
    let mut v59: u64 = v57.wrapping_add(133 as u64);
    let mut v60: u64 = v57.wrapping_add(240 as u64);
    let mut v61: u64 = v25 ^ (35 as u64);
    let mut v62: u64 = v61.wrapping_add(1 as u64);
    let mut v63: u64 = v62 << 1 as u64;
    let mut v64: u64 = v63 & (202 as u64);
    let mut v65: u64 = v25 ^ (27 as u64);
    let mut v66: u64 = v62 ^ (229 as u64);
    let mut v67: u64 = v65.wrapping_add(27 as u64);
    let mut v68: u64 = v67.wrapping_add(v66);
    let mut v69: u64 = v68.wrapping_add(v64);
    let mut v70: u64 = v69 << 1 as u64;
    let mut v71: u64 = v70 & (110 as u64);
    let mut v72: u64 = v69 ^ (55 as u64);
    let mut v73: u64 = v71.wrapping_add(v72);
    let mut v74: u64 = v73.wrapping_add(201 as u64);
    let mut v75: u64 = v74 & v59;
    let mut v76: u8 = v75 as u8;
    let mut v77: u8 = v76 << 1 as u64;
    let mut v78: u8 =
        v77 & 34u8;
    let mut v79: u8 = ((v78 as ::core::ffi::c_int == v76 as ::core::ffi::c_int)
        as ::core::ffi::c_int as u8 as u64
        & 1 as u64) as u8;
    let mut v80: u64 = v52 & (255 as u64);
    let mut v81: u64 = if v79 as ::core::ffi::c_int != 0 {
        v60
    } else {
        v58
    };
    let mut v82: u64 = v81.wrapping_add(v73);
    let mut v83: u64 = v82 << 1 as u64;
    let mut v84: u64 = v83.wrapping_add(60 as u64);
    let mut v85: u64 = v84 & (44 as u64);
    let mut v86: u64 = v48 ^ (130 as u64);
    let mut v87: u64 = v48 << 1 as u64;
    let mut v88: u64 = v87 & (232 as u64);
    let mut v89: u64 = v86.wrapping_sub(v88);
    let mut v90: u64 = v89 & (254 as u64);
    let mut v91: u64 = v90.wrapping_add(245 as u64);
    let mut v92: u64 = v91 & (254 as u64);
    let mut v93: u64 = v92 ^ (18 as u64);
    let mut v94: u64 = v93 << 1 as u64;
    let mut v95: u64 = v94 & (120 as u64);
    let mut v96: u64 = v93.wrapping_add(60 as u64);
    let mut v97: u64 = v96.wrapping_sub(v95);
    let mut v98: u64 = v82.wrapping_add(116 as u64);
    let mut v99: u64 = v98.wrapping_sub(v85);
    let mut v100: u64 = v99 ^ v97;
    let mut v101: u64 = v52 ^ (147 as u64);
    let mut v102: u64 = v101.wrapping_add(1 as u64);
    let mut v103: u64 = v52 ^ (171 as u64);
    let mut v104: u64 = v102 ^ (125 as u64);
    let mut v105: u64 = v102 << 1 as u64;
    let mut v106: u64 = v105 & (250 as u64);
    let mut v107: u64 = v103.wrapping_add(131 as u64);
    let mut v108: u64 = v107.wrapping_add(v104);
    let mut v109: u64 = v108.wrapping_add(v106);
    let mut v110: u64 = v109 << 1 as u64;
    let mut v111: u64 = v110 & (196 as u64);
    let mut v112: u64 = v80 ^ (189 as u64);
    let mut v113: u64 = v16.wrapping_add(15 as u64);
    let mut v114: u64 = temari_spc_identifier_read(v113, 1 as u64);
    let mut v115: u64 = v114 & (255 as u64);
    let mut v116: u32 = v100 as u32;
    let mut v117: u32 =
        v116 & 255u32;
    let mut v118: u32 =
        v117 ^ 58u32;
    let mut v119: u32 = v118 << 1 as u64;
    let mut v120: u32 =
        v119 & 92u32;
    let mut v121: u32 = v118.wrapping_sub(v120);
    let mut v122: u32 = v121 << 24 as u64;
    let mut v123: u32 = v122.wrapping_add(771751936u32);
    let mut v124: u32 =
        v123 ^ 771751936u32;
    let mut v125: u32 = v124 << 1 as u64;
    let mut v126: u32 =
        v125 & 2415919104u32;
    let mut v127: u32 = v124.wrapping_add(1223091156u32);
    let mut v128: u32 = v127.wrapping_sub(v126);
    let mut v129: u64 = v115 ^ (77 as u64);
    let mut v130: u64 = v109.wrapping_add(98 as u64);
    let mut v131: u64 = v130.wrapping_sub(v111);
    let mut v132: u64 = v112.wrapping_add(v46);
    let mut v133: u64 = temari_spc_identifier_read(v132, 1 as u64);
    let mut v134: u64 = v131 ^ v133;
    let mut v135: u64 = v16.wrapping_add(5 as u64);
    let mut v136: u64 = temari_spc_identifier_read(v135, 1 as u64);
    let mut v137: u32 = v136 as u32;
    let mut v138: u32 =
        v137 & 255u32;
    let mut v139: u32 = v134 as u32;
    let mut v140: u32 =
        v139 & 255u32;
    let mut v141: u32 =
        v140 ^ 225u32;
    let mut v142: u32 = v141 << 1 as u64;
    let mut v143: u32 =
        v142 & 106u32;
    let mut v144: u32 = v141.wrapping_sub(v143);
    let mut v145: u32 = v144 << 24 as u64;
    let mut v146: u32 = v145.wrapping_add(3036676096u32);
    let mut v147: u32 =
        v146 ^ 3036676096u32;
    let mut v148: u32 = v147 << 1 as u64;
    let mut v149: u32 =
        v148 & 503316480u32;
    let mut v150: u32 = v147.wrapping_add(251779694u32);
    let mut v151: u32 = v150.wrapping_sub(v149);
    let mut v152: u32 =
        v138 ^ 855572127u32;
    let mut v153: u32 = v137 << 1 as u64;
    let mut v154: u32 =
        v153 & 286u32;
    let mut v155: u32 = v154.wrapping_add(v152);
    let mut v156: u32 =
        v138 ^ 2298484400u32;
    let mut v157: u32 = v138 << 1 as u64;
    let mut v158: u32 =
        v157 & 460u32;
    let mut v159: u32 =
        v158 ^ 4294966975u32;
    let mut v160: u32 =
        v159.wrapping_add(1u32);
    let mut v161: u32 = v156.wrapping_add(1140910936u32);
    let mut v162: u32 = v161.wrapping_add(v155);
    let mut v163: u32 = v162.wrapping_add(v160);
    let mut v164: u32 = v163 << 1 as u64;
    let mut v165: u32 =
        v164 & 4270838278u32;
    let mut v166: u32 = v163.wrapping_add(2135419139u32);
    let mut v167: u32 = v166.wrapping_sub(v165);
    let mut v168: u32 =
        v167 ^ 2159548157u32;
    let mut v169: u32 = v155.wrapping_add(3439395185u32);
    let mut v170: u32 = v169.wrapping_add(v168);
    let mut v171: u64 = v170 as u64;
    let mut v172: u64 =
        v7.wrapping_add(18446744073709551520 as u64);
    temari_spc_identifier_write(v172, 8 as u64, v5);
    let mut v174: u64 =
        v28.wrapping_add(18446734912544309248 as u64);
    let mut v175: u64 = (v174 as i64 >> 29 as u64) as u64;
    let mut v176: u64 = v175.wrapping_add(v30);
    let mut v177: u64 = temari_spc_identifier_read(v176, 8 as u64);
    let mut v178: u64 =
        v177.wrapping_add(18446744072863025890 as u64);
    let mut v179: u64 = v178.wrapping_add(v171);
    let mut v180: u64 = temari_spc_identifier_read(v179, 1 as u64);
    let mut v181: u64 = v129.wrapping_add(v34);
    let mut v182: u64 = temari_spc_identifier_read(v181, 1 as u64);
    let mut v183: u64 = v182 ^ v114;
    let mut v184: u64 =
        v7.wrapping_add(18446744073709551440 as u64);
    let mut v185: u64 = v183 & (255 as u64);
    temari_spc_identifier_write(v184, 1 as u64, v185);
    let mut v187: u32 = v183 as u32;
    let mut v188: u32 =
        v187 & 255u32;
    let mut v189: u32 =
        v188 ^ 129u32;
    let mut v190: u32 = v187 << 1 as u64;
    let mut v191: u32 =
        v190 & 156u32;
    let mut v192: u32 = v189.wrapping_sub(v191);
    let mut v193: u32 = v192.wrapping_add(1779982158u32);
    let mut v194: u32 =
        v128 ^ 1223091156u32;
    let mut v195: u32 =
        v193 ^ 1779982158u32;
    let mut v196: u32 = v194 | v195;
    let mut v197: u32 = v196 << 1 as u64;
    let mut v198: u32 =
        v197 & 2785042968u32;
    let mut v199: u32 = v196.wrapping_add(1392521484u32);
    let mut v200: u32 = v199.wrapping_sub(v198);
    let mut v201: u8 = v180 as u8;
    let mut v202: u8 = (if 6 as u64 & 7 as u64
        == 0 as u64
    {
        v201 as u64
    } else {
        (v201 as u64) << (6 as u64 & 7 as u64)
            | v201 as u64
                >> (8 as u64)
                    .wrapping_sub(6 as u64 & 7 as u64)
    }) as u8;
    let mut v203: u8 =
        v202 ^ 197u8;
    let mut v204: u64 =
        v7.wrapping_add(18446744073709551552 as u64);
    let mut v205: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v206: u64 = v205.wrapping_add(3 as u64);
    let mut v207: u64 = temari_spc_identifier_read(v206, 1 as u64);
    let mut v208: u64 = v207 & (255 as u64);
    let mut v209: u8 = (if 2 as u64 & 7 as u64
        == 0 as u64
    {
        v203 as u64
    } else {
        (v203 as u64) << (2 as u64 & 7 as u64)
            | v203 as u64
                >> (8 as u64)
                    .wrapping_sub(2 as u64 & 7 as u64)
    }) as u8;
    let mut v210: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v211: u64 = v210.wrapping_add(10 as u64);
    let mut v212: u64 = temari_spc_identifier_read(v211, 1 as u64);
    let mut v213: u64 = v212 & (255 as u64);
    let mut v214: u8 =
        v209 ^ 52u8;
    let mut v215: u32 = v214 as u32;
    let mut v216: u32 = v215 << 1 as u64;
    let mut v217: u32 =
        v216 & 314u32;
    let mut v218: u32 = v215.wrapping_sub(v217);
    let mut v219: u32 = v218 << 16 as u64;
    let mut v220: u32 = v219.wrapping_add(748486656u32);
    let mut v221: u32 =
        v220 ^ 748486656u32;
    let mut v222: u32 = v221 << 1 as u64;
    let mut v223: u32 =
        v222 & 1324220416u32;
    let mut v224: u32 = v221.wrapping_add(1735902157u32);
    let mut v225: u32 = v224.wrapping_sub(v223);
    let mut v226: u64 = temari_spc_identifier_read(v38, 1 as u64);
    let mut v227: u32 = v226 as u32;
    let mut v228: u32 =
        v227 & 255u32;
    let mut v229: u32 =
        v228 ^ 97u32;
    let mut v230: u32 = v229 << 1 as u64;
    let mut v231: u32 =
        v230 & 202u32;
    let mut v232: u32 = v229.wrapping_add(1364810341u32);
    let mut v233: u32 = v232.wrapping_sub(v231);
    let mut v234: u32 =
        v225 ^ 1735902157u32;
    let mut v235: u32 =
        v233 ^ 1364810341u32;
    let mut v236: u32 = v234 | v235;
    let mut v237: u32 = v236 << 1 as u64;
    let mut v238: u32 =
        v237 & 847131164u32;
    let mut v239: u32 = v236.wrapping_add(1497307406u32);
    let mut v240: u32 = v239.wrapping_sub(v238);
    let mut v241: u64 = v208 ^ (175 as u64);
    let mut v242: u64 = v241.wrapping_add(v34);
    let mut v243: u64 = temari_spc_identifier_read(v242, 1 as u64);
    let mut v244: u64 = v243 ^ v207;
    let mut v245: u64 =
        v7.wrapping_add(18446744073709551280 as u64);
    let mut v246: u64 = v244 & (255 as u64);
    temari_spc_identifier_write(v245, 1 as u64, v246);
    let mut v248: u64 = v213 ^ (207 as u64);
    let mut v249: u64 =
        v28.wrapping_add(18446736016350904320 as u64);
    let mut v250: u64 = (v249 as i64 >> 29 as u64) as u64;
    let mut v251: u64 = v250.wrapping_add(v30);
    let mut v252: u64 = temari_spc_identifier_read(v251, 8 as u64);
    let mut v253: u64 =
        v252.wrapping_add(18446744072390071969 as u64);
    let mut v254: u64 = v253.wrapping_add(v248);
    let mut v255: u64 = temari_spc_identifier_read(v254, 1 as u64);
    let mut v256: u64 = v255 >> 4 as u64;
    let mut v257: u64 = v256 & (2 as u64);
    let mut v258: u64 = (166 as u64).wrapping_sub(v257);
    let mut v259: u64 = v258 ^ (30 as u64);
    let mut v260: u64 = v259.wrapping_add(16 as u64);
    let mut v261: u64 = v255 & (255 as u64);
    let mut v262: u64 = v260 ^ v261;
    let mut v263: u64 = v262 & (51 as u64);
    let mut v264: u64 = v263 ^ (220 as u64);
    let mut v265: u64 = v262 | (81 as u64);
    let mut v266: u64 = v263 ^ v265;
    let mut v267: u64 = v266 << 1 as u64;
    let mut v268: u64 = v267 & (230 as u64);
    let mut v269: u64 = v268 ^ (117 as u64);
    let mut v270: u64 = v264.wrapping_add(22 as u64);
    let mut v271: u64 = v270.wrapping_add(v269);
    let mut v272: u64 = v255 & (204 as u64);
    let mut v273: u64 = v272 ^ (251 as u64);
    let mut v274: u64 = v273.wrapping_add(95 as u64);
    let mut v275: u64 = v271 ^ v274;
    let mut v276: u32 = v275 as u32;
    let mut v277: u32 =
        v276 & 255u32;
    let mut v278: u32 =
        v277 ^ 7u32;
    let mut v279: u32 = v278 << 1 as u64;
    let mut v280: u32 =
        v279 & 342u32;
    let mut v281: u32 = v278.wrapping_sub(v280);
    let mut v282: u32 = v281 << 8 as u64;
    let mut v283: u32 = v282.wrapping_add(3309218560u32);
    let mut v284: u32 =
        v283 ^ 3309218560u32;
    let mut v285: u32 = v284 << 1 as u64;
    let mut v286: u32 =
        v285 & 1598557696u32;
    let mut v287: u32 = v284.wrapping_add(799278954u32);
    let mut v288: u32 = v287.wrapping_sub(v286);
    let mut v289: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v290: u64 = v289.wrapping_add(9 as u64);
    let mut v291: u64 = temari_spc_identifier_read(v290, 1 as u64);
    let mut v292: u64 = v291 & (255 as u64);
    let mut v293: u32 =
        v288 ^ 799278954u32;
    let mut v294: u32 =
        v151 ^ 251779694u32;
    let mut v295: u32 = v293 | v294;
    let mut v296: u32 = v295 << 1 as u64;
    let mut v297: u32 =
        v296 & 1434037036u32;
    let mut v298: u32 = v295.wrapping_add(717018518u32);
    let mut v299: u32 = v298.wrapping_sub(v297);
    let mut v300: u64 = v292 ^ (44 as u64);
    let mut v301: u64 = v300.wrapping_add(v178);
    let mut v302: u64 = temari_spc_identifier_read(v301, 1 as u64);
    let mut v303: u32 = v302 as u32;
    let mut v304: u32 =
        v303 & 255u32;
    let mut v305: u32 =
        v304 ^ 138u32;
    let mut v306: u32 = v305 << 1 as u64;
    let mut v307: u32 =
        v306 & 392u32;
    let mut v308: u32 = v305.wrapping_sub(v307);
    let mut v309: u32 = v308 << 16 as u64;
    let mut v310: u32 = v309.wrapping_add(281280512u32);
    let mut v311: u32 =
        v310 ^ 281280512u32;
    let mut v312: u32 = v311 << 1 as u64;
    let mut v313: u32 =
        v312 & 1947860992u32;
    let mut v314: u32 = v311.wrapping_add(2047694012u32);
    let mut v315: u32 = v314.wrapping_sub(v313);
    let mut v316: u32 =
        v299 ^ 717018518u32;
    let mut v317: u32 =
        v315 ^ 2047694012u32;
    let mut v318: u32 = v316 | v317;
    let mut v319: u32 = v318 << 1 as u64;
    let mut v320: u32 =
        v319 & 1463929742u32;
    let mut v321: u32 = v318.wrapping_add(731964871u32);
    let mut v322: u32 = v321.wrapping_sub(v320);
    let mut v323: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v324: u64 = v323.wrapping_add(11 as u64);
    let mut v325: u64 = temari_spc_identifier_read(v324, 1 as u64);
    let mut v326: u64 = v325 & (255 as u64);
    let mut v327: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v328: u64 = v327.wrapping_add(6 as u64);
    let mut v329: u64 = temari_spc_identifier_read(v328, 1 as u64);
    let mut v330: u64 = v329 & (255 as u64);
    let mut v331: u64 = v330 ^ (205 as u64);
    let mut v332: u64 = v331.wrapping_add(v253);
    let mut v333: u64 = temari_spc_identifier_read(v332, 1 as u64);
    let mut v334: u64 = v326 ^ (134 as u64);
    let mut v335: u64 = v334.wrapping_add(v34);
    let mut v336: u64 = temari_spc_identifier_read(v335, 1 as u64);
    let mut v337: u64 = v336 ^ v325;
    let mut v338: u64 =
        v7.wrapping_add(18446744073709551496 as u64);
    let mut v339: u64 = v337 & (255 as u64);
    temari_spc_identifier_write(v338, 1 as u64, v339);
    let mut v341: u32 = v337 as u32;
    let mut v342: u32 =
        v341 & 255u32;
    let mut v343: u32 =
        v342 ^ 74u32;
    let mut v344: u32 = v343 << 1 as u64;
    let mut v345: u32 =
        v344 & 394u32;
    let mut v346: u32 = v343.wrapping_add(1517558469u32);
    let mut v347: u32 = v346.wrapping_sub(v345);
    let mut v348: u32 =
        v322 ^ 731964871u32;
    let mut v349: u32 =
        v347 ^ 1517558469u32;
    let mut v350: u32 = v348 | v349;
    let mut v351: u32 = v350 << 1 as u64;
    let mut v352: u32 =
        v351 & 3506441100u32;
    let mut v353: u32 = v350.wrapping_add(1753220550u32);
    let mut v354: u32 = v353.wrapping_sub(v352);
    let mut v355: u64 = v354 as u64;
    let mut v356: u64 =
        v7.wrapping_add(18446744073709551528 as u64);
    temari_spc_identifier_write(v356, 4 as u64, v355);
    let mut v358: u64 = v333 >> 4 as u64;
    let mut v359: u64 = v358 & (2 as u64);
    let mut v360: u64 = (99 as u64).wrapping_sub(v359);
    let mut v361: u64 = v333 & (255 as u64);
    let mut v362: u64 = v360 ^ v361;
    let mut v363: u32 = v362 as u32;
    let mut v364: u32 =
        v363 ^ 85u32;
    let mut v365: u32 = v364 << 8 as u64;
    let mut v366: u32 = v364 << 9 as u64;
    let mut v367: u32 =
        v366 & 79360u32;
    let mut v368: u32 = v365.wrapping_add(848141189u32);
    let mut v369: u32 = v368.wrapping_sub(v367);
    let mut v370: u32 =
        v240 ^ 1497307406u32;
    let mut v371: u32 =
        v369 ^ 848141189u32;
    let mut v372: u32 = v371 | v370;
    let mut v373: u32 = v372 << 1 as u64;
    let mut v374: u32 =
        v373 & 1130978992u32;
    let mut v375: u32 = v372.wrapping_add(565489496u32);
    let mut v376: u32 = v375.wrapping_sub(v374);
    let mut v377: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v378: u64 = v377.wrapping_add(2 as u64);
    let mut v379: u64 = temari_spc_identifier_read(v378, 1 as u64);
    let mut v380: u64 = v379 & (255 as u64);
    let mut v381: u64 = v380 ^ (96 as u64);
    let mut v382: u64 = v381.wrapping_add(v253);
    let mut v383: u64 = temari_spc_identifier_read(v382, 1 as u64);
    let mut v384: u64 = v383 >> 4 as u64;
    let mut v385: u64 = v384 & (2 as u64);
    let mut v386: u64 = (22 as u64).wrapping_sub(v385);
    let mut v387: u64 = v386 ^ (46 as u64);
    let mut v388: u64 = v387.wrapping_add(48 as u64);
    let mut v389: u64 = v388 & (42 as u64);
    let mut v390: u64 = v389.wrapping_add(9 as u64);
    let mut v391: u64 = v383 & (255 as u64);
    let mut v392: u64 = v390 ^ v391;
    let mut v393: u32 = v392 as u32;
    let mut v394: u32 =
        v393 ^ 225u32;
    let mut v395: u32 = v394 << 1 as u64;
    let mut v396: u32 =
        v395 & 10u32;
    let mut v397: u32 = v394.wrapping_sub(v396);
    let mut v398: u32 = v397 << 8 as u64;
    let mut v399: u32 = v398.wrapping_add(2225210624u32);
    let mut v400: u32 =
        v399 ^ 2225210624u32;
    let mut v401: u32 = v400 << 1 as u64;
    let mut v402: u32 =
        v401 & 2037093888u32;
    let mut v403: u32 = v400.wrapping_add(1018547126u32);
    let mut v404: u32 = v403.wrapping_sub(v402);
    let mut v405: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v406: u64 = v405.wrapping_add(13 as u64);
    let mut v407: u64 = temari_spc_identifier_read(v406, 1 as u64);
    let mut v408: u64 = v407 & (255 as u64);
    let mut v409: u64 = v408 ^ (160 as u64);
    let mut v410: u64 = v409.wrapping_add(v178);
    let mut v411: u64 = temari_spc_identifier_read(v410, 1 as u64);
    let mut v412: u32 = v411 as u32;
    let mut v413: u32 =
        v412 & 255u32;
    let mut v414: u32 =
        v413 ^ 45u32;
    let mut v415: u32 = v414 << 1 as u64;
    let mut v416: u32 =
        v415 & 30u32;
    let mut v417: u32 = v414.wrapping_sub(v416);
    let mut v418: u32 = v417 << 16 as u64;
    let mut v419: u32 = v418.wrapping_add(1527709696u32);
    let mut v420: u32 =
        v419 ^ 1527709696u32;
    let mut v421: u32 =
        v420 & 1298071552u32;
    let mut v422: u32 =
        v419 & 71303168u32;
    let mut v423: u32 = v421 ^ v422;
    let mut v424: u32 = v420.wrapping_add(1226772395u32);
    let mut v425: u32 = v423 << 1 as u64;
    let mut v426: u32 = v424.wrapping_sub(v425);
    let mut v427: u32 =
        v426 ^ 1226772395u32;
    let mut v428: u32 =
        v200 ^ 1392521484u32;
    let mut v429: u32 = v427 | v428;
    let mut v430: u32 = v429 << 1 as u64;
    let mut v431: u32 =
        v430 & 288317370u32;
    let mut v432: u32 = v429.wrapping_add(144158685u32);
    let mut v433: u32 = v432.wrapping_sub(v431);
    let mut v434: u64 = temari_spc_identifier_read(v245, 1 as u64);
    let mut v435: u32 = v434 as u32;
    let mut v436: u32 =
        v435 & 255u32;
    let mut v437: u32 =
        v436 ^ 221u32;
    let mut v438: u32 = v437 << 1 as u64;
    let mut v439: u32 =
        v438 & 436u32;
    let mut v440: u32 = v437.wrapping_add(151594970u32);
    let mut v441: u32 = v440.wrapping_sub(v439);
    let mut v442: u32 =
        v404 ^ 1018547126u32;
    let mut v443: u32 =
        v441 ^ 151594970u32;
    let mut v444: u32 = v442 | v443;
    let mut v445: u32 = v444 << 1 as u64;
    let mut v446: u32 =
        v445 & 2023262242u32;
    let mut v447: u32 = v444.wrapping_add(1011631121u32);
    let mut v448: u32 = v447.wrapping_sub(v446);
    let mut v449: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v450: u64 = v449.wrapping_add(14 as u64);
    let mut v451: u64 = temari_spc_identifier_read(v450, 1 as u64);
    let mut v452: u64 = v451 & (255 as u64);
    let mut v453: u64 = v452 ^ (131 as u64);
    let mut v454: u64 = v453.wrapping_add(v253);
    let mut v455: u64 = temari_spc_identifier_read(v454, 1 as u64);
    let mut v456: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v457: u64 = temari_spc_identifier_read(v456, 1 as u64);
    let mut v458: u64 = v457 & (255 as u64);
    let mut v459: u64 = v457 ^ (8 as u64);
    let mut v460: u64 = v459.wrapping_add(1 as u64);
    let mut v461: u64 = v457 ^ (48 as u64);
    let mut v462: u64 = v460 ^ (250 as u64);
    let mut v463: u64 = v460 << 1 as u64;
    let mut v464: u64 = v463 & (244 as u64);
    let mut v465: u64 = v461.wrapping_add(6 as u64);
    let mut v466: u64 = v465.wrapping_add(v462);
    let mut v467: u64 = v466.wrapping_add(v464);
    let mut v468: u64 = v467 << 1 as u64;
    let mut v469: u64 = v468 & (160 as u64);
    let mut v470: u64 = v458 ^ (38 as u64);
    let mut v471: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v472: u64 = v467.wrapping_add(80 as u64);
    let mut v473: u64 = v472.wrapping_sub(v469);
    let mut v474: u64 =
        v471.wrapping_add(18446744073555771378 as u64);
    let mut v475: u64 = v474.wrapping_add(v470);
    let mut v476: u64 = temari_spc_identifier_read(v475, 1 as u64);
    let mut v477: u64 = v473 ^ v476;
    let mut v478: u32 = v477 as u32;
    let mut v479: u32 =
        v478 & 255u32;
    let mut v480: u32 =
        v479 ^ 96u32;
    let mut v481: u32 = v480 << 1 as u64;
    let mut v482: u32 =
        v481 & 178u32;
    let mut v483: u32 = v480.wrapping_sub(v482);
    let mut v484: u32 = v483 << 24 as u64;
    let mut v485: u32 = v484.wrapping_add(3640655872u32);
    let mut v486: u32 =
        v485 ^ 3640655872u32;
    let mut v487: u32 = v486 << 1 as u64;
    let mut v488: u32 =
        v487 & 838860800u32;
    let mut v489: u32 = v486.wrapping_add(419517076u32);
    let mut v490: u32 = v489.wrapping_sub(v488);
    let mut v491: u64 = v455 >> 4 as u64;
    let mut v492: u64 = v491 & (2 as u64);
    let mut v493: u64 = v492 | (105 as u64);
    let mut v494: u64 = v455 & (255 as u64);
    let mut v495: u64 = v493 ^ v494;
    let mut v496: u32 = v495 as u32;
    let mut v497: u32 =
        v496 ^ 25u32;
    let mut v498: u32 = v497 << 1 as u64;
    let mut v499: u32 =
        v498 & 240u32;
    let mut v500: u32 = v497.wrapping_sub(v499);
    let mut v501: u32 = v500 << 8 as u64;
    let mut v502: u32 = v501.wrapping_add(3169220608u32);
    let mut v503: u32 =
        v502 ^ 3169220608u32;
    let mut v504: u32 = v503 << 1 as u64;
    let mut v505: u32 =
        v504 & 323506688u32;
    let mut v506: u32 = v503.wrapping_add(161753351u32);
    let mut v507: u32 = v506.wrapping_sub(v505);
    let mut v508: u32 =
        v448 ^ 1011631121u32;
    let mut v509: u32 =
        v490 ^ 419517076u32;
    let mut v510: u32 = v509 | v508;
    let mut v511: u32 = v510 << 1 as u64;
    let mut v512: u32 =
        v511 & 326234850u32;
    let mut v513: u32 = v510.wrapping_add(163117425u32);
    let mut v514: u32 = v513.wrapping_sub(v512);
    let mut v515: u32 =
        v507 ^ 161753351u32;
    let mut v516: u32 =
        v433 ^ 144158685u32;
    let mut v517: u32 = v515 | v516;
    let mut v518: u32 = v517 << 1 as u64;
    let mut v519: u32 =
        v518 & 3182754982u32;
    let mut v520: u32 = v517.wrapping_sub(v519);
    let mut v521: u32 = v520.wrapping_add(1591377491u32);
    let mut v522: u64 = v521 as u64;
    let mut v523: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v524: u64 = v523.wrapping_add(1 as u64);
    let mut v525: u64 = temari_spc_identifier_read(v524, 1 as u64);
    let mut v526: u64 = v525 & (255 as u64);
    let mut v527: u64 = v526 ^ (162 as u64);
    let mut v528: u64 = v527.wrapping_add(v178);
    let mut v529: u64 = temari_spc_identifier_read(v528, 1 as u64);
    let mut v530: u32 = v529 as u32;
    let mut v531: u32 =
        v530 & 255u32;
    let mut v532: u32 =
        v531 ^ 22u32;
    let mut v533: u32 = v532 << 1 as u64;
    let mut v534: u32 =
        v533 & 378u32;
    let mut v535: u32 = v532.wrapping_sub(v534);
    let mut v536: u32 = v535 << 16 as u64;
    let mut v537: u32 = v536.wrapping_add(884801536u32);
    let mut v538: u32 =
        v537 ^ 884801536u32;
    let mut v539: u32 = v538 << 1 as u64;
    let mut v540: u32 =
        v539 & 1422917632u32;
    let mut v541: u32 = v538.wrapping_add(1785236240u32);
    let mut v542: u32 = v541.wrapping_sub(v540);
    let mut v543: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v544: u64 = v543.wrapping_add(4 as u64);
    let mut v545: u64 = temari_spc_identifier_read(v544, 1 as u64);
    let mut v546: u64 = v545 & (255 as u64);
    let mut v547: u32 =
        v514 ^ 163117425u32;
    let mut v548: u32 =
        v542 ^ 1785236240u32;
    let mut v549: u32 = v547 | v548;
    let mut v550: u32 = v549 << 1 as u64;
    let mut v551: u32 =
        v550 & 369947890u32;
    let mut v552: u32 = v549.wrapping_sub(v551);
    let mut v553: u32 = v552.wrapping_add(184973945u32);
    let mut v554: u64 = v553 as u64;
    let mut v555: u64 = v545 ^ (84 as u64);
    let mut v556: u64 = v555.wrapping_add(1 as u64);
    let mut v557: u64 = v545 ^ (108 as u64);
    let mut v558: u64 = v556 ^ (83 as u64);
    let mut v559: u64 = v556 << 1 as u64;
    let mut v560: u64 = v559 & (166 as u64);
    let mut v561: u64 = v557.wrapping_add(173 as u64);
    let mut v562: u64 = v561.wrapping_add(v558);
    let mut v563: u64 = v562.wrapping_add(v560);
    let mut v564: u64 = v563 << 1 as u64;
    let mut v565: u64 = v564 & (54 as u64);
    let mut v566: u64 = v546 ^ (122 as u64);
    let mut v567: u64 = v563.wrapping_add(27 as u64);
    let mut v568: u64 = v567.wrapping_sub(v565);
    let mut v569: u64 = v566.wrapping_add(v474);
    let mut v570: u64 = temari_spc_identifier_read(v569, 1 as u64);
    let mut v571: u64 = v568 ^ v570;
    let mut v572: u32 = v571 as u32;
    let mut v573: u32 =
        v572 & 255u32;
    let mut v574: u32 =
        v573 ^ 203u32;
    let mut v575: u32 = v574 << 1 as u64;
    let mut v576: u32 =
        v575 & 74u32;
    let mut v577: u32 = v574.wrapping_sub(v576);
    let mut v578: u32 = v577 << 24 as u64;
    let mut v579: u32 = v578.wrapping_add(620756992u32);
    let mut v580: u32 =
        v579 ^ 620756992u32;
    let mut v581: u32 = v580 << 1 as u64;
    let mut v582: u32 =
        v581 & 1476395008u32;
    let mut v583: u32 = v580.wrapping_add(739717238u32);
    let mut v584: u32 = v583.wrapping_sub(v582);
    let mut v585: u32 =
        v584 ^ 739717238u32;
    let mut v586: u32 =
        v376 ^ 565489496u32;
    let mut v587: u32 = v585 | v586;
    let mut v588: u32 = v587 << 1 as u64;
    let mut v589: u32 =
        v588 & 1484582604u32;
    let mut v590: u32 = v587.wrapping_add(742291302u32);
    let mut v591: u32 = v590.wrapping_sub(v589);
    let mut v592: u64 = v591 as u64;
    let mut v593: u64 =
        v7.wrapping_add(18446744073709551400 as u64);
    temari_spc_identifier_write(v593, 4 as u64, v592);
    let mut v595: u64 =
        v7.wrapping_add(18446744073709551456 as u64);
    temari_spc_identifier_write(v595, 4 as u64, v522);
    let mut v597: u32 = (v521 as u64 >> 16 as u64) as u32;
    let mut v598: u32 =
        v597 & 255u32;
    let mut v599: u32 =
        v598 ^ 158u32;
    let mut v600: u32 = v599 << 1 as u64;
    let mut v601: u32 =
        v600 & 136u32;
    let mut v602: u32 = v599.wrapping_add(599490884u32);
    let mut v603: u32 = v602.wrapping_sub(v601);
    let mut v604: u32 =
        v603 ^ 62629057u32;
    let mut v605: u32 = v604 << 1 as u64;
    let mut v606: u32 =
        v605 & 70138u32;
    let mut v607: u32 = v604.wrapping_add(460294397u32);
    let mut v608: u32 = v607.wrapping_sub(v606);
    let mut v609: u8 =
        v209 ^ 118u8;
    let mut v610: u64 = v609 as u64;
    let mut v611: u64 = temari_spc_identifier_read(v172, 8 as u64);
    let mut v612: u64 = v611 << 32 as u64;
    let mut v613: u64 =
        v612.wrapping_add(18446736613351358464 as u64);
    let mut v614: u64 = (v613 as i64 >> 29 as u64) as u64;
    let mut v615: u64 = v614.wrapping_add(v30);
    let mut v616: u64 = temari_spc_identifier_read(v615, 8 as u64);
    let mut v617: u64 =
        v7.wrapping_add(18446744073709551544 as u64);
    temari_spc_identifier_write(v617, 8 as u64, v616);
    let mut v619: u64 = v610 << 2 as u64;
    let mut v620: u64 =
        v619.wrapping_add(18446744072643986006 as u64);
    let mut v621: u64 = v620.wrapping_add(v616);
    let mut v622: u64 = temari_spc_identifier_read(v621, 4 as u64);
    let mut v623: u32 = v622 as u32;
    let mut v624: u32 = v623 << 4 as u64;
    let mut v625: u32 =
        v624 ^ 3557197632u32;
    let mut v626: u32 = v625 << 1 as u64;
    let mut v627: u32 =
        v626 & 215843072u32;
    let mut v628: u32 = v625.wrapping_add(107921539u32);
    let mut v629: u32 = v628.wrapping_sub(v627);
    let mut v630: u32 = v623 << 1 as u64;
    let mut v631: u32 =
        v630 ^ 4202746088u32;
    let mut v632: u32 = v631 << 1 as u64;
    let mut v633: u32 =
        v632 & 2934367280u32;
    let mut v634: u32 = v631.wrapping_add(1467183640u32);
    let mut v635: u32 = v634.wrapping_sub(v633);
    let mut v636: u32 = v635 ^ v629;
    let mut v637: u32 =
        v521 & 255u32;
    let mut v638: u32 =
        v637 ^ 201u32;
    let mut v639: u32 = v638 << 1 as u64;
    let mut v640: u32 =
        v639 & 362u32;
    let mut v641: u32 = v638.wrapping_add(918297013u32);
    let mut v642: u32 = v641.wrapping_sub(v640);
    let mut v643: u32 =
        v642 ^ 1205803453u32;
    let mut v644: u32 = v643 << 1 as u64;
    let mut v645: u32 =
        v644 & 3233945390u32;
    let mut v646: u32 = v643.wrapping_add(1785277335u32);
    let mut v647: u32 = v646.wrapping_sub(v645);
    let mut v648: u64 =
        v612.wrapping_add(18446734311248887808 as u64);
    let mut v649: u64 = (v648 as i64 >> 29 as u64) as u64;
    let mut v650: u64 = v649.wrapping_add(v30);
    let mut v651: u64 = temari_spc_identifier_read(v650, 8 as u64);
    temari_spc_identifier_write(v49, 8 as u64, v651);
    let mut v653: u64 = v275 << 2 as u64;
    let mut v654: u64 = v653 & (1020 as u64);
    let mut v655: u64 = v654 ^ (8 as u64);
    let mut v656: u64 =
        v655.wrapping_add(18446744072051102318 as u64);
    let mut v657: u64 = v656.wrapping_add(v651);
    let mut v658: u64 = temari_spc_identifier_read(v657, 4 as u64);
    let mut v659: u32 = v658 as u32;
    let mut v660: u32 =
        v659 & 1073741824u32;
    let mut v661: u32 =
        v660 ^ 1150899876u32;
    let mut v662: u32 = v661.wrapping_add(147762861u32);
    let mut v663: u32 =
        v662 & 1073741824u32;
    let mut v664: u32 =
        v663 | 387182213u32;
    let mut v665: u32 = v636 ^ v664;
    let mut v666: u32 =
        v659 & 3221225471u32;
    let mut v667: u32 =
        v666 ^ 842288004u32;
    let mut v668: u32 = v667 << 1 as u64;
    let mut v669: u32 =
        v668 & 539503962u32;
    let mut v670: u32 = v667.wrapping_add(269751981u32);
    let mut v671: u32 = v670.wrapping_sub(v669);
    let mut v672: u32 =
        v671 ^ 73274909u32;
    let mut v673: u32 = v672 << 1 as u64;
    let mut v674: u32 =
        v673 & 4212497052u32;
    let mut v675: u32 = v672.wrapping_add(2106248526u32);
    let mut v676: u32 = v675.wrapping_sub(v674);
    let mut v677: u32 = v665 ^ v676;
    let mut v678: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v679: u32 = v678 as u32;
    let mut v680: u32 = (v679 as u64 >> 16 as u64) as u32;
    let mut v681: u32 =
        v680 & 255u32;
    let mut v682: u32 =
        v681 ^ 4293779452u32;
    let mut v683: u32 = v680 << 1 as u64;
    let mut v684: u32 =
        v683 & 508u32;
    let mut v685: u32 =
        v684 ^ 4u32;
    let mut v686: u32 =
        v683 ^ 126468u32;
    let mut v687: u32 = v686 << 1 as u64;
    let mut v688: u32 =
        v687 & 24u32;
    let mut v689: u32 =
        v686.wrapping_add(13u32);
    let mut v690: u32 = v689.wrapping_sub(v688);
    let mut v691: u32 =
        v690 & 60u32;
    let mut v692: u32 =
        v691 ^ 1052879u32;
    let mut v693: u32 = v691 << 1 as u64;
    let mut v694: u32 =
        v693 ^ 4294967271u32;
    let mut v695: u32 =
        v682.wrapping_add(135006u32);
    let mut v696: u32 = v695.wrapping_add(v685);
    let mut v697: u32 = v696.wrapping_add(v692);
    let mut v698: u32 = v697.wrapping_add(v694);
    let mut v699: u64 = v698 as u64;
    let mut v700: u64 =
        v7.wrapping_add(18446744073709551416 as u64);
    temari_spc_identifier_write(v700, 4 as u64, v554);
    let mut v702: u32 = (v553 as u64 >> 24 as u64) as u32;
    let mut v703: u64 = v702 as u64;
    let mut v704: u64 =
        v7.wrapping_add(18446744073709551504 as u64);
    temari_spc_identifier_write(v704, 4 as u64, v703);
    let mut v706: u64 =
        v612.wrapping_add(18446738103705010176 as u64);
    let mut v707: u64 = (v706 as i64 >> 29 as u64) as u64;
    let mut v708: u64 = v707.wrapping_add(v30);
    let mut v709: u64 = temari_spc_identifier_read(v708, 8 as u64);
    let mut v710: u64 =
        v709.wrapping_add(18446744072999766329 as u64);
    let mut v711: u32 = v702 << 2 as u64;
    let mut v712: u32 =
        v711 ^ 788u32;
    let mut v713: u64 = v712 as u64;
    let mut v714: u64 = v710.wrapping_add(v713);
    let mut v715: u64 = temari_spc_identifier_read(v714, 4 as u64);
    let mut v716: u64 =
        v7.wrapping_add(18446744073709551536 as u64);
    temari_spc_identifier_write(v716, 8 as u64, v709);
    let mut v718: u64 = temari_spc_identifier_read(v184, 1 as u64);
    let mut v719: u64 =
        v612.wrapping_add(18446738477367164928 as u64);
    let mut v720: u64 = (v719 as i64 >> 29 as u64) as u64;
    let mut v721: u64 = v720.wrapping_add(v30);
    let mut v722: u64 = temari_spc_identifier_read(v721, 8 as u64);
    let mut v723: u64 =
        v722.wrapping_add(18446744072154471970 as u64);
    let mut v724: u64 = v718 << 2 as u64;
    let mut v725: u64 = v724 & (1020 as u64);
    let mut v726: u64 = v725 ^ (244 as u64);
    let mut v727: u64 = v726.wrapping_add(v723);
    let mut v728: u64 = temari_spc_identifier_read(v727, 4 as u64);
    let mut v729: u64 = v715 ^ v728;
    let mut v730: u64 = v729 ^ v622;
    let mut v731: u32 = v730 as u32;
    let mut v732: u32 = v677 ^ v647;
    let mut v733: u32 = v732 ^ v731;
    let mut v734: u64 = v733 as u64;
    let mut v735: u64 =
        v7.wrapping_add(18446744073709551464 as u64);
    temari_spc_identifier_write(v735, 8 as u64, v734);
    let mut v737: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v738: u64 =
        v737.wrapping_add(18446744072643986006 as u64);
    let mut v739: u64 = v699 << 2 as u64;
    let mut v740: u64 = v739.wrapping_add(v738);
    let mut v741: u64 = temari_spc_identifier_read(v740, 4 as u64);
    let mut v742: u32 = v741 as u32;
    let mut v743: u32 = v742 << 1 as u64;
    let mut v744: u32 =
        v743 ^ 4202746088u32;
    let mut v745: u32 = v744 << 1 as u64;
    let mut v746: u32 =
        v745 & 1580181212u32;
    let mut v747: u32 = v744.wrapping_add(790090607u32);
    let mut v748: u32 = v747.wrapping_sub(v746);
    let mut v749: u32 = v742 << 4 as u64;
    let mut v750: u32 =
        v749 ^ 3557197632u32;
    let mut v751: u32 = v750 << 1 as u64;
    let mut v752: u32 =
        v751 & 152395904u32;
    let mut v753: u32 = v750.wrapping_add(76197966u32);
    let mut v754: u32 = v753.wrapping_sub(v752);
    let mut v755: u64 = temari_spc_identifier_read(v593, 4 as u64);
    let mut v756: u64 = v755 >> 24 as u64;
    let mut v757: u64 = v756 & (255 as u64);
    let mut v758: u64 = v757 << 2 as u64;
    let mut v759: u64 = v758 ^ (732 as u64);
    let mut v760: u64 = v759.wrapping_add(v710);
    let mut v761: u64 = temari_spc_identifier_read(v760, 4 as u64);
    let mut v762: u64 = v757 ^ v761;
    let mut v763: u32 = v762 as u32;
    let mut v764: u32 = v754 ^ v748;
    let mut v765: u32 = v764 ^ v742;
    let mut v766: u32 =
        v765 ^ 3604810581u32;
    let mut v767: u32 =
        v763 ^ 3398770500u32;
    let mut v768: u32 = v766 & v767;
    let mut v769: u32 = v768 << 1 as u64;
    let mut v770: u32 =
        v769 & 987163094u32;
    let mut v771: u32 = v768.wrapping_sub(v770);
    let mut v772: u32 = v766.wrapping_add(v767);
    let mut v773: u32 =
        v772 ^ 4136573311u32;
    let mut v774: u32 = v772 << 1 as u64;
    let mut v775: u32 =
        v774 & 3978179326u32;
    let mut v776: u32 = v775.wrapping_add(v773);
    let mut v777: u32 = v771 << 1 as u64;
    let mut v778: u32 = v777.wrapping_add(987163094u32);
    let mut v779: u32 =
        v778 ^ 3307804200u32;
    let mut v780: u32 =
        v779.wrapping_add(2u32);
    let mut v781: u32 =
        v780 ^ 4289715839u32;
    let mut v782: u32 = v776.wrapping_add(v781);
    let mut v783: u32 = v780 << 1 as u64;
    let mut v784: u32 =
        v783 & 4284464380u32;
    let mut v785: u32 = v782.wrapping_add(v784);
    let mut v786: u32 = v785 << 1 as u64;
    let mut v787: u32 = v786.wrapping_add(327290884u32);
    let mut v788: u32 =
        v787 & 4256481144u32;
    let mut v789: u32 =
        v553 & 255u32;
    let mut v790: u32 =
        v789 ^ 121u32;
    let mut v791: u32 = v790 << 1 as u64;
    let mut v792: u32 =
        v791 & 440u32;
    let mut v793: u32 = v790.wrapping_add(1051410908u32);
    let mut v794: u32 = v793.wrapping_sub(v792);
    let mut v795: u32 =
        v794 ^ 1445937629u32;
    let mut v796: u32 = v795 << 1 as u64;
    let mut v797: u32 =
        v796 & 2164290014u32;
    let mut v798: u32 = v795.wrapping_add(1473951983u32);
    let mut v799: u32 = v798.wrapping_sub(v797);
    let mut v800: u64 = temari_spc_identifier_read(v245, 1 as u64);
    let mut v801: u64 = v800 << 2 as u64;
    let mut v802: u64 = v801 & (1020 as u64);
    let mut v803: u64 = v802 ^ (232 as u64);
    let mut v804: u64 = v803.wrapping_add(v723);
    let mut v805: u64 = temari_spc_identifier_read(v804, 4 as u64);
    let mut v806: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v807: u64 =
        v806.wrapping_add(18446744072051102318 as u64);
    let mut v808: u64 = v495 << 2 as u64;
    let mut v809: u64 = v808 ^ (616 as u64);
    let mut v810: u64 = v807.wrapping_add(v809);
    let mut v811: u64 = temari_spc_identifier_read(v810, 4 as u64);
    let mut v812: u64 = v811 ^ v805;
    let mut v813: u32 = v812 as u32;
    let mut v814: u32 = v799 ^ v813;
    let mut v815: u32 = v785.wrapping_add(2291886014u32);
    let mut v816: u32 = v815.wrapping_sub(v788);
    let mut v817: u32 = v814 ^ v816;
    let mut v818: u32 =
        v608 ^ 997174721u32;
    let mut v819: u64 = v818 as u64;
    let mut v820: u64 = v819 << 2 as u64;
    let mut v821: u64 = v820.wrapping_add(v738);
    let mut v822: u64 = temari_spc_identifier_read(v821, 4 as u64);
    let mut v823: u64 = v822 << 4 as u64;
    let mut v824: u64 = v823 & (4294967280 as u64);
    let mut v825: u64 = v824 ^ (3557197632 as u64);
    let mut v826: u64 = v825 << 1 as u64;
    let mut v827: u64 = v826 & (1635349536 as u64);
    let mut v828: u64 = v825.wrapping_sub(v827);
    let mut v829: u32 = v828 as u32;
    let mut v830: u32 = v829.wrapping_add(817674781u32);
    let mut v831: u32 = v822 as u32;
    let mut v832: u32 = v831 << 1 as u64;
    let mut v833: u32 =
        v832 ^ 4202746088u32;
    let mut v834: u32 = v833 << 1 as u64;
    let mut v835: u32 =
        v834 & 1700121720u32;
    let mut v836: u32 = v833.wrapping_add(850060861u32);
    let mut v837: u32 = v836.wrapping_sub(v835);
    let mut v838: u32 = v755 as u32;
    let mut v839: u32 =
        v838 & 255u32;
    let mut v840: u32 =
        v839 ^ 156u32;
    let mut v841: u32 = v840 << 1 as u64;
    let mut v842: u32 =
        v841 & 120u32;
    let mut v843: u32 = v840.wrapping_add(317301564u32);
    let mut v844: u32 = v843.wrapping_sub(v842);
    let mut v845: u32 =
        v844 ^ 570492204u32;
    let mut v846: u32 = v845 << 1 as u64;
    let mut v847: u32 =
        v846 & 537988062u32;
    let mut v848: u32 = v845.wrapping_add(269256175u32);
    let mut v849: u32 = v848.wrapping_sub(v847);
    let mut v850: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v851: u32 = v850 as u32;
    let mut v852: u32 = (v851 as u64 >> 24 as u64) as u32;
    let mut v853: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v854: u64 =
        v853.wrapping_add(18446744072999766329 as u64);
    let mut v855: u32 = v852 << 2 as u64;
    let mut v856: u32 =
        v855 ^ 808u32;
    let mut v857: u64 = v856 as u64;
    let mut v858: u64 = v854.wrapping_add(v857);
    let mut v859: u64 = temari_spc_identifier_read(v858, 4 as u64);
    let mut v860: u64 = v392 << 2 as u64;
    let mut v861: u64 = v860 ^ (1008 as u64);
    let mut v862: u64 = v807.wrapping_add(v861);
    let mut v863: u64 = temari_spc_identifier_read(v862, 4 as u64);
    let mut v864: u64 = temari_spc_identifier_read(v38, 1 as u64);
    let mut v865: u64 = v864 << 2 as u64;
    let mut v866: u64 = v865 & (1020 as u64);
    let mut v867: u64 = v866 ^ (916 as u64);
    let mut v868: u64 = v867.wrapping_add(v723);
    let mut v869: u64 = temari_spc_identifier_read(v868, 4 as u64);
    let mut v870: u64 = v859 ^ v863;
    let mut v871: u64 = v870 ^ v869;
    let mut v872: u64 = v871 ^ v822;
    let mut v873: u32 = v872 as u32;
    let mut v874: u32 = v849 ^ v837;
    let mut v875: u32 = v874 ^ v830;
    let mut v876: u32 = v875 ^ v873;
    let mut v877: u32 = v876 ^ v852;
    let mut v878: u64 = v877 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v878);
    let mut v880: u64 = temari_spc_identifier_read(v700, 4 as u64);
    let mut v881: u64 = v880 >> 14 as u64;
    let mut v882: u64 = v881 & (1020 as u64);
    let mut v883: u64 = v882 ^ (472 as u64);
    let mut v884: u64 = v883.wrapping_add(v738);
    let mut v885: u64 = temari_spc_identifier_read(v884, 4 as u64);
    let mut v886: u32 = v885 as u32;
    let mut v887: u64 = v885 << 4 as u64;
    let mut v888: u64 = v887 & (4294967280 as u64);
    let mut v889: u64 = v888 ^ (3557197632 as u64);
    let mut v890: u64 = v889 << 1 as u64;
    let mut v891: u64 = v890 & (2895568480 as u64);
    let mut v892: u64 = v889.wrapping_sub(v891);
    let mut v893: u32 = v892 as u32;
    let mut v894: u32 = v893.wrapping_add(1447784242u32);
    let mut v895: u64 = temari_spc_identifier_read(v595, 4 as u64);
    let mut v896: u32 = v895 as u32;
    let mut v897: u32 = (v896 as u64 >> 24 as u64) as u32;
    let mut v898: u32 = v886 << 1 as u64;
    let mut v899: u32 =
        v898 ^ 4202746088u32;
    let mut v900: u32 = v899 << 1 as u64;
    let mut v901: u32 =
        v900 & 2936737844u32;
    let mut v902: u32 = v899.wrapping_add(1468368923u32);
    let mut v903: u32 = v902.wrapping_sub(v901);
    let mut v904: u64 = temari_spc_identifier_read(v356, 1 as u64);
    let mut v905: u32 = v904 as u32;
    let mut v906: u32 =
        v905 & 255u32;
    let mut v907: u32 =
        v906 ^ 23u32;
    let mut v908: u32 = v907 << 1 as u64;
    let mut v909: u32 =
        v908 & 76u32;
    let mut v910: u32 = v907.wrapping_add(1774391334u32);
    let mut v911: u32 = v910.wrapping_sub(v909);
    let mut v912: u32 =
        v911 ^ 678047913u32;
    let mut v913: u32 = v912 << 1 as u64;
    let mut v914: u32 =
        v913 & 37906770u32;
    let mut v915: u32 = v912.wrapping_add(691254441u32);
    let mut v916: u32 = v915.wrapping_sub(v914);
    let mut v917: u32 = v897 << 2 as u64;
    let mut v918: u32 =
        v917 ^ 32u32;
    let mut v919: u64 = v918 as u64;
    let mut v920: u64 = v854.wrapping_add(v919);
    let mut v921: u64 = temari_spc_identifier_read(v920, 4 as u64);
    let mut v922: u32 =
        v817 ^ 3086496531u32;
    let mut v923: u32 =
        v922.wrapping_add(1u32);
    let mut v924: u32 =
        v923 ^ 2046783487u32;
    let mut v925: u32 = v923 << 1 as u64;
    let mut v926: u32 =
        v925 & 4093566974u32;
    let mut v927: u32 = v926.wrapping_add(v924);
    let mut v928: u64 = v755 >> 6 as u64;
    let mut v929: u64 = v928 & (1020 as u64);
    let mut v930: u64 = v929 ^ (248 as u64);
    let mut v931: u64 = v807.wrapping_add(v930);
    let mut v932: u64 = temari_spc_identifier_read(v931, 4 as u64);
    let mut v933: u64 = temari_spc_identifier_read(v338, 1 as u64);
    let mut v934: u64 = v933 << 2 as u64;
    let mut v935: u64 = v934 & (1020 as u64);
    let mut v936: u64 = v935 ^ (104 as u64);
    let mut v937: u64 = v936.wrapping_add(v723);
    let mut v938: u64 = temari_spc_identifier_read(v937, 4 as u64);
    let mut v939: u64 = v921 ^ v932;
    let mut v940: u64 = v939 ^ v938;
    let mut v941: u64 = v940 ^ v885;
    let mut v942: u32 = v941 as u32;
    temari_spc_identifier_write(v184, 8 as u64, v722);
    let mut v944: u32 = v903 ^ v894;
    let mut v945: u32 = v944 ^ v942;
    let mut v946: u32 = v945 ^ v916;
    let mut v947: u32 = v946 ^ v897;
    let mut v948: u64 = v947 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v948);
    let mut v950: u32 =
        v817 ^ 201295534u32;
    let mut v951: u32 = v817 << 1 as u64;
    let mut v952: u32 =
        v951 & 2002253814u32;
    let mut v953: u32 =
        v952 ^ 1610674850u32;
    let mut v954: u32 = v953.wrapping_add(v950);
    let mut v955: u32 = v927.wrapping_add(v954);
    let mut v956: u32 = v955 << 1 as u64;
    let mut v957: u32 = v956.wrapping_add(346630156u32);
    let mut v958: u32 =
        v957 & 901939268u32;
    let mut v959: u32 = v955.wrapping_add(1698026536u32);
    let mut v960: u32 = v959.wrapping_sub(v958);
    let mut v961: u32 =
        v960 ^ 3843997660u32;
    let mut v962: u32 = v961.wrapping_add(v954);
    let mut v963: u32 = v962 << 1 as u64;
    let mut v964: u32 = v963.wrapping_add(2292713482u32);
    let mut v965: u32 =
        v964 & 3138004720u32;
    let mut v966: u32 = v962.wrapping_add(567875453u32);
    let mut v967: u32 = v966.wrapping_sub(v965);
    let mut v968: u64 = v967 as u64;
    temari_spc_identifier_write(v245, 4 as u64, v968);
    let mut v970: u32 = (v967 as u64 >> 16 as u64) as u32;
    let mut v971: u32 =
        v970 & 255u32;
    let mut v972: u32 =
        v971 ^ 26u32;
    let mut v973: u32 = v972 << 1 as u64;
    let mut v974: u32 =
        v973 & 498u32;
    let mut v975: u32 = v972.wrapping_add(823354617u32);
    let mut v976: u32 = v975.wrapping_sub(v974);
    let mut v977: u32 =
        v976 ^ 152266477u32;
    let mut v978: u32 = v977 << 1 as u64;
    let mut v979: u32 =
        v978 & 2452u32;
    let mut v980: u32 = v977.wrapping_add(95849674u32);
    let mut v981: u32 = v980.wrapping_sub(v979);
    let mut v982: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v983: u32 = v982 as u32;
    let mut v984: u32 = (v983 as u64 >> 8 as u64) as u32;
    let mut v985: u32 =
        v984 & 255u32;
    let mut v986: u32 =
        v985 ^ 98u32;
    let mut v987: u32 = v986 << 1 as u64;
    let mut v988: u32 =
        v987 & 230u32;
    let mut v989: u32 = v986.wrapping_add(792737139u32);
    let mut v990: u32 = v989.wrapping_sub(v988);
    let mut v991: u32 =
        v990 ^ 454049137u32;
    let mut v992: u32 = v991 << 1 as u64;
    let mut v993: u32 =
        v992 & 1075840244u32;
    let mut v994: u32 = v991.wrapping_add(675082874u32);
    let mut v995: u32 = v994.wrapping_sub(v993);
    let mut v996: u32 =
        v947 & 255u32;
    let mut v997: u64 = v996 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v997);
    let mut v999: u32 =
        v996 ^ 78u32;
    let mut v1000: u32 = v999 << 1 as u64;
    let mut v1001: u32 =
        v1000 & 396u32;
    let mut v1002: u32 = v999.wrapping_add(3664755910u32);
    let mut v1003: u32 = v1002.wrapping_sub(v1001);
    let mut v1004: u32 =
        v1003 ^ 1206452422u32;
    let mut v1005: u32 = v1004 << 1 as u64;
    let mut v1006: u32 =
        v1005 & 453335936u32;
    let mut v1007: u32 = v1004.wrapping_add(2378952128u32);
    let mut v1008: u32 = v1007.wrapping_sub(v1006);
    let mut v1009: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v1010: u64 = v1009 >> 24 as u64;
    let mut v1011: u64 = v1010 & (255 as u64);
    let mut v1012: u32 =
        v981 ^ 1035374175u32;
    let mut v1013: u64 = v1012 as u64;
    let mut v1014: u64 = v1013 << 2 as u64;
    let mut v1015: u64 = v1014.wrapping_add(v738);
    let mut v1016: u64 = temari_spc_identifier_read(v1015, 4 as u64);
    let mut v1017: u64 = v1016 << 1 as u64;
    let mut v1018: u64 = v1011 << 2 as u64;
    let mut v1019: u64 = v1018 ^ (856 as u64);
    let mut v1020: u64 = v1019.wrapping_add(v854);
    let mut v1021: u64 = temari_spc_identifier_read(v1020, 4 as u64);
    let mut v1022: u32 =
        v995 ^ 476904067u32;
    let mut v1023: u64 = v1022 as u64;
    let mut v1024: u64 = v1023 << 2 as u64;
    let mut v1025: u64 = v1024.wrapping_add(v807);
    let mut v1026: u64 = temari_spc_identifier_read(v1025, 4 as u64);
    let mut v1027: u32 =
        v1008 ^ 273502648u32;
    let mut v1028: u64 = v1027 as u64;
    let mut v1029: u64 = v1028 << 2 as u64;
    let mut v1030: u64 = v1029.wrapping_add(v723);
    let mut v1031: u64 = temari_spc_identifier_read(v1030, 4 as u64);
    let mut v1032: u64 = v1021 ^ v1026;
    let mut v1033: u64 = v1032 ^ v1031;
    let mut v1034: u64 = v1033 ^ v1016;
    let mut v1035: u64 = v1034 ^ v1011;
    let mut v1036: u32 = v1035 as u32;
    let mut v1037: u64 = v1009 & (255 as u64);
    temari_spc_identifier_write(v595, 8 as u64, v1037);
    let mut v1039: u64 = v1009 >> 8 as u64;
    let mut v1040: u64 = v1039 & (255 as u64);
    temari_spc_identifier_write(v593, 8 as u64, v1040);
    let mut v1042: u32 = v1009 as u32;
    let mut v1043: u32 = (v1042 as u64 >> 16 as u64) as u32;
    let mut v1044: u32 =
        v1043 & 255u32;
    let mut v1045: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v1046: u32 = v1045 as u32;
    let mut v1047: u64 = v1045 & (4294967295 as u64);
    let mut v1048: u32 =
        v1046 & 255u32;
    let mut v1049: u32 =
        v1048 ^ 153u32;
    temari_spc_identifier_write(v735, 4 as u64, v1047);
    let mut v1051: u32 = v1046 << 1 as u64;
    let mut v1052: u32 =
        v1051 & 12u32;
    let mut v1053: u32 = v1016 as u32;
    let mut v1054: u32 = v1053 << 4 as u64;
    let mut v1055: u32 =
        v1054 ^ 3557197632u32;
    let mut v1056: u32 = v1055 << 1 as u64;
    let mut v1057: u32 =
        v1056 & 676752384u32;
    let mut v1058: u32 = v1055.wrapping_add(338376207u32);
    let mut v1059: u32 = v1058.wrapping_sub(v1057);
    let mut v1060: u64 = v1017 & (4294967294 as u64);
    let mut v1061: u64 = v1060 ^ (4202746088 as u64);
    let mut v1062: u64 = v1061 << 1 as u64;
    let mut v1063: u64 = v1062 & (2643502816 as u64);
    let mut v1064: u64 = v1061.wrapping_sub(v1063);
    let mut v1065: u32 = v1064 as u32;
    let mut v1066: u32 = v1065.wrapping_add(1321751408u32);
    let mut v1067: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v1068: u32 = v1067 as u32;
    let mut v1069: u32 =
        v1068 ^ 77u32;
    let mut v1070: u32 = v1069 << 1 as u64;
    let mut v1071: u32 =
        v1070 & 170u32;
    let mut v1072: u32 = v1069.wrapping_add(52410453u32);
    let mut v1073: u32 = v1072.wrapping_sub(v1071);
    let mut v1074: u32 =
        v1073 ^ 18553924u32;
    let mut v1075: u32 = v1074 << 1 as u64;
    let mut v1076: u32 =
        v1075 & 89284u32;
    let mut v1077: u32 = v1074.wrapping_add(1167638114u32);
    let mut v1078: u32 = v1077.wrapping_sub(v1076);
    let mut v1079: u32 = (v1046 as u64 >> 16 as u64) as u32;
    let mut v1080: u32 =
        v1079 & 255u32;
    let mut v1081: u32 =
        v1080 ^ 33u32;
    let mut v1082: u32 = (v1046 as u64 >> 15 as u64) as u32;
    let mut v1083: u32 =
        v1082 & 60u32;
    let mut v1084: u32 = v1081.wrapping_sub(v1083);
    let mut v1085: u32 = v1084.wrapping_add(1212063006u32);
    let mut v1086: u32 =
        v1085 ^ 138074128u32;
    let mut v1087: u32 = v1085 << 1 as u64;
    let mut v1088: u32 =
        v1087 & 2147485342u32;
    let mut v1089: u32 = v1059 ^ v1036;
    let mut v1090: u32 = v1089 ^ v1066;
    let mut v1091: u32 = v1090 ^ v1078;
    let mut v1092: u64 = v1091 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v1092);
    let mut v1094: u32 =
        v1044 ^ 253u32;
    let mut v1095: u32 = v1094 << 1 as u64;
    let mut v1096: u32 =
        v1095 & 86u32;
    let mut v1097: u32 = v1094.wrapping_add(41113131u32);
    let mut v1098: u32 = v1097.wrapping_sub(v1096);
    let mut v1099: u32 =
        v1098 ^ 5322275u32;
    let mut v1100: u32 = v1099 << 1 as u64;
    let mut v1101: u32 =
        v1100 & 67404954u32;
    let mut v1102: u32 = v1099.wrapping_add(2077380173u32);
    let mut v1103: u32 = v1102.wrapping_sub(v1101);
    let mut v1104: u32 =
        v1048 ^ 116u32;
    let mut v1105: u32 =
        v1051 & 2u32;
    let mut v1106: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v1107: u32 = v1106 as u32;
    let mut v1108: u32 = (v1107 as u64 >> 8 as u64) as u32;
    let mut v1109: u32 =
        v1108 & 255u32;
    let mut v1110: u32 = (v1107 as u64 >> 16 as u64) as u32;
    let mut v1111: u32 =
        v1110 & 255u32;
    let mut v1112: u32 =
        v1103 ^ 2045783802u32;
    let mut v1113: u64 = v1112 as u64;
    let mut v1114: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v1115: u64 =
        v1114.wrapping_add(18446744072643986006 as u64);
    let mut v1116: u64 = v1113 << 2 as u64;
    let mut v1117: u64 = v1116.wrapping_add(v1115);
    let mut v1118: u64 = temari_spc_identifier_read(v1117, 4 as u64);
    let mut v1119: u32 = v1118 as u32;
    let mut v1120: u32 = v1119 << 1 as u64;
    let mut v1121: u32 =
        v1120 ^ 4202746088u32;
    let mut v1122: u32 = v1121 << 1 as u64;
    let mut v1123: u32 =
        v1122 & 507394684u32;
    let mut v1124: u32 = v1121.wrapping_add(253697342u32);
    let mut v1125: u32 = v1124.wrapping_sub(v1123);
    let mut v1126: u32 = (v1107 as u64 >> 24 as u64) as u32;
    let mut v1127: u64 = v1126 as u64;
    let mut v1128: u32 = v1086.wrapping_add(2010356559u32);
    let mut v1129: u32 = v1128.wrapping_sub(v1088);
    let mut v1130: u32 =
        v1129 ^ 936893984u32;
    let mut v1131: u64 = v1130 as u64;
    let mut v1132: u32 = v1125 ^ v1126;
    let mut v1133: u64 = v1132 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v1133);
    temari_spc_identifier_write(v700, 8 as u64, v1127);
    let mut v1136: u64 = v1131 << 2 as u64;
    let mut v1137: u64 = v1136.wrapping_add(v1115);
    let mut v1138: u64 = temari_spc_identifier_read(v1137, 4 as u64);
    let mut v1139: u32 = v1138 as u32;
    let mut v1140: u32 = v1139 << 4 as u64;
    let mut v1141: u32 =
        v1140 ^ 3557197632u32;
    let mut v1142: u32 = v1141 << 1 as u64;
    let mut v1143: u32 =
        v1142 & 3633397920u32;
    let mut v1144: u32 = v1141.wrapping_add(1816698963u32);
    let mut v1145: u32 = v1144.wrapping_sub(v1143);
    let mut v1146: u64 = v1138 << 1 as u64;
    let mut v1147: u64 = v1146 & (4294967294 as u64);
    let mut v1148: u64 = v1147 ^ (4202746088 as u64);
    let mut v1149: u64 = v1148 << 1 as u64;
    let mut v1150: u64 = v1149 & (2351399576 as u64);
    let mut v1151: u64 = v1148.wrapping_sub(v1150);
    let mut v1152: u32 = v1151 as u32;
    let mut v1153: u32 = v1152.wrapping_add(1175699788u32);
    let mut v1154: u32 = v1153 ^ v1145;
    let mut v1155: u32 =
        v1109 ^ 225u32;
    let mut v1156: u32 = v1155 << 1 as u64;
    let mut v1157: u32 =
        v1156 & 84u32;
    let mut v1158: u32 = v1155.wrapping_add(1224052522u32);
    let mut v1159: u32 = v1158.wrapping_sub(v1157);
    let mut v1160: u32 =
        v1159 ^ 234469154u32;
    let mut v1161: u32 = v1160 << 1 as u64;
    let mut v1162: u32 =
        v1161 & 134863874u32;
    let mut v1163: u32 = v1160.wrapping_add(376892929u32);
    let mut v1164: u32 = v1163.wrapping_sub(v1162);
    let mut v1165: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v1166: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v1167: u64 = v1166 ^ v1165;
    let mut v1168: u32 = v1167 as u32;
    let mut v1169: u32 =
        v1168 ^ 214u32;
    let mut v1170: u32 = v1169 << 1 as u64;
    let mut v1171: u32 =
        v1170 & 4294967222u32;
    let mut v1172: u32 = v1169.wrapping_add(2055735003u32);
    let mut v1173: u32 = v1172.wrapping_sub(v1171);
    let mut v1174: u32 =
        v1173 ^ 579409112u32;
    let mut v1175: u32 = v1174 << 1 as u64;
    let mut v1176: u32 =
        v1175 & 2952791578u32;
    let mut v1177: u32 = v1174.wrapping_add(1563961101u32);
    let mut v1178: u32 = v1177.wrapping_sub(v1176);
    let mut v1179: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v1180: u32 = v1179 as u32;
    let mut v1181: u32 =
        v1180 & 255u32;
    let mut v1182: u32 = (v1180 as u64 >> 8 as u64) as u32;
    let mut v1183: u32 =
        v1182 & 255u32;
    let mut v1184: u32 = (v1180 as u64 >> 24 as u64) as u32;
    let mut v1185: u64 = v1184 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v1185);
    let mut v1187: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v1188: u64 =
        v1187.wrapping_add(18446744072999766329 as u64);
    let mut v1189: u32 = v1184 << 2 as u64;
    let mut v1190: u32 =
        v1189 ^ 384u32;
    let mut v1191: u64 = v1190 as u64;
    let mut v1192: u64 = v1188.wrapping_add(v1191);
    let mut v1193: u64 = temari_spc_identifier_read(v1192, 4 as u64);
    let mut v1194: u32 =
        v1168 ^ 200u32;
    let mut v1195: u32 = v1194 << 1 as u64;
    let mut v1196: u32 =
        v1195 & 300u32;
    let mut v1197: u32 = v1194.wrapping_add(2818878614u32);
    let mut v1198: u32 = v1197.wrapping_sub(v1196);
    let mut v1199: u32 =
        v1164 ^ 1400559168u32;
    let mut v1200: u64 = v1199 as u64;
    let mut v1201: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v1202: u64 =
        v1201.wrapping_add(18446744072051102318 as u64);
    let mut v1203: u64 = v1200 << 2 as u64;
    let mut v1204: u64 = v1202.wrapping_add(v1203);
    let mut v1205: u64 = temari_spc_identifier_read(v1204, 4 as u64);
    let mut v1206: u32 =
        v1198 ^ 691383426u32;
    let mut v1207: u32 = v1206 << 1 as u64;
    let mut v1208: u32 =
        v1207 & 35786664u32;
    let mut v1209: u32 = v1206.wrapping_add(2706591700u32);
    let mut v1210: u32 = v1209.wrapping_sub(v1208);
    let mut v1211: u32 =
        v1210 ^ 543313771u32;
    let mut v1212: u64 = v1211 as u64;
    let mut v1213: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v1214: u64 =
        v1213.wrapping_add(18446744072154471970 as u64);
    let mut v1215: u64 = v1212 << 2 as u64;
    let mut v1216: u64 = v1214.wrapping_add(v1215);
    let mut v1217: u64 = temari_spc_identifier_read(v1216, 4 as u64);
    let mut v1218: u64 = v1193 ^ v1205;
    let mut v1219: u64 = v1218 ^ v1217;
    let mut v1220: u64 = v1219 ^ v1138;
    let mut v1221: u32 = v1220 as u32;
    let mut v1222: u32 = v1154 ^ v1178;
    let mut v1223: u32 = v1222 ^ v1221;
    let mut v1224: u64 = v1223 as u64;
    temari_spc_identifier_write(v704, 8 as u64, v1224);
    let mut v1226: u64 = temari_spc_identifier_read(v735, 4 as u64);
    let mut v1227: u32 = v1226 as u32;
    let mut v1228: u32 = (v1227 as u64 >> 24 as u64) as u32;
    let mut v1229: u32 = v1228 << 2 as u64;
    let mut v1230: u32 =
        v1229 ^ 712u32;
    let mut v1231: u64 = v1230 as u64;
    let mut v1232: u64 = v1188.wrapping_add(v1231);
    let mut v1233: u64 = temari_spc_identifier_read(v1232, 4 as u64);
    let mut v1234: u32 =
        v1111 ^ 89u32;
    let mut v1235: u32 = v1234 << 1 as u64;
    let mut v1236: u32 =
        v1235 & 474u32;
    let mut v1237: u32 = v1234.wrapping_add(2309692909u32);
    let mut v1238: u32 = v1237.wrapping_sub(v1236);
    let mut v1239: u32 =
        v1238 ^ 220875053u32;
    let mut v1240: u32 = v1239 << 1 as u64;
    let mut v1241: u32 =
        v1240 & 16952224u32;
    let mut v1242: u32 = v1239.wrapping_add(317158864u32);
    let mut v1243: u32 = v1242.wrapping_sub(v1241);
    let mut v1244: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v1245: u32 = v1244 as u32;
    let mut v1246: u32 =
        v1245 ^ 224u32;
    let mut v1247: u32 = v1246 << 1 as u64;
    let mut v1248: u32 =
        v1247 & 330u32;
    let mut v1249: u32 = v1246.wrapping_add(12767909u32);
    let mut v1250: u32 = v1249.wrapping_sub(v1248);
    let mut v1251: u32 =
        v1250 ^ 5288637u32;
    let mut v1252: u32 = v1251 << 1 as u64;
    let mut v1253: u32 =
        v1252 & 2131104u32;
    let mut v1254: u32 = v1251.wrapping_add(959994448u32);
    let mut v1255: u32 = v1254.wrapping_sub(v1253);
    let mut v1256: u32 =
        v1243 ^ 2523275605u32;
    let mut v1257: u64 = v1256 as u64;
    let mut v1258: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v1259: u64 = v1257 << 2 as u64;
    let mut v1260: u64 =
        v1259.wrapping_add(18446744072643986006 as u64);
    let mut v1261: u64 = v1260.wrapping_add(v1258);
    let mut v1262: u64 = temari_spc_identifier_read(v1261, 4 as u64);
    let mut v1263: u32 =
        v1181 ^ 249u32;
    let mut v1264: u32 = v1263 << 1 as u64;
    let mut v1265: u32 =
        v1264 & 240u32;
    let mut v1266: u32 = v1263.wrapping_add(992846712u32);
    let mut v1267: u32 = v1266.wrapping_sub(v1265);
    let mut v1268: u32 =
        v1255 ^ 967457471u32;
    let mut v1269: u64 = v1268 as u64;
    let mut v1270: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v1271: u64 =
        v1270.wrapping_add(18446744072051102318 as u64);
    let mut v1272: u64 = v1269 << 2 as u64;
    let mut v1273: u64 = v1272.wrapping_add(v1271);
    let mut v1274: u64 = temari_spc_identifier_read(v1273, 4 as u64);
    let mut v1275: u32 =
        v1267 ^ 444961401u32;
    let mut v1276: u32 = v1275 << 1 as u64;
    let mut v1277: u32 =
        v1276 & 4225950u32;
    let mut v1278: u32 = v1275.wrapping_add(69221839u32);
    let mut v1279: u32 = v1278.wrapping_sub(v1277);
    let mut v1280: u32 =
        v1279 ^ 629672993u32;
    let mut v1281: u64 = v1280 as u64;
    let mut v1282: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v1283: u64 =
        v1282.wrapping_add(18446744072154471970 as u64);
    let mut v1284: u64 = v1281 << 2 as u64;
    let mut v1285: u64 = v1283.wrapping_add(v1284);
    let mut v1286: u64 = temari_spc_identifier_read(v1285, 4 as u64);
    let mut v1287: u32 = v1119 << 4 as u64;
    let mut v1288: u32 =
        v1287 ^ 3557197632u32;
    let mut v1289: u32 = v1288 << 1 as u64;
    let mut v1290: u32 =
        v1289 & 2112692640u32;
    let mut v1291: u32 = v1288.wrapping_add(1056346324u32);
    let mut v1292: u32 = v1291.wrapping_sub(v1290);
    let mut v1293: u32 = v1049.wrapping_sub(v1052);
    let mut v1294: u32 = v1293.wrapping_add(2043810054u32);
    let mut v1295: u32 =
        v1294 ^ 1036210500u32;
    let mut v1296: u32 = v1295 << 1 as u64;
    let mut v1297: u32 =
        v1296 & 136318806u32;
    let mut v1298: u32 = v1295.wrapping_add(1050150827u32);
    let mut v1299: u32 = v1298.wrapping_sub(v1297);
    let mut v1300: u32 =
        v1183 ^ 122u32;
    let mut v1301: u32 = v1300 << 1 as u64;
    let mut v1302: u32 =
        v1301 & 168u32;
    let mut v1303: u32 = v1300.wrapping_add(1727717716u32);
    let mut v1304: u32 = v1303.wrapping_sub(v1302);
    let mut v1305: u32 =
        v1304 ^ 928837693u32;
    let mut v1306: u32 = v1305 << 1 as u64;
    let mut v1307: u32 =
        v1306 & 34103010u32;
    let mut v1308: u32 = v1305.wrapping_add(22818673u32);
    let mut v1309: u32 = v1308.wrapping_sub(v1307);
    let mut v1310: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v1311: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v1312: u64 =
        v1311.wrapping_add(18446744072999766329 as u64);
    let mut v1313: u64 = v1310 << 2 as u64;
    let mut v1314: u64 = v1313 & (17179869180 as u64);
    let mut v1315: u64 = v1314 ^ (424 as u64);
    let mut v1316: u64 = v1315.wrapping_add(v1312);
    let mut v1317: u64 = temari_spc_identifier_read(v1316, 4 as u64);
    let mut v1318: u32 = v1104.wrapping_sub(v1105);
    let mut v1319: u32 = v1318.wrapping_add(153590785u32);
    let mut v1320: u32 =
        v1319 ^ 17222884u32;
    let mut v1321: u32 = v1320 << 1 as u64;
    let mut v1322: u32 =
        v1321 & 272663232u32;
    let mut v1323: u32 = v1320.wrapping_add(536004960u32);
    let mut v1324: u32 = v1323.wrapping_sub(v1322);
    let mut v1325: u32 =
        v1309 ^ 1358577398u32;
    let mut v1326: u64 = v1325 as u64;
    let mut v1327: u64 = v1326 << 2 as u64;
    let mut v1328: u64 = v1271.wrapping_add(v1327);
    let mut v1329: u64 = temari_spc_identifier_read(v1328, 4 as u64);
    let mut v1330: u32 =
        v1324 ^ 399743457u32;
    let mut v1331: u64 = v1330 as u64;
    let mut v1332: u64 = v1331 << 2 as u64;
    let mut v1333: u64 = v1283.wrapping_add(v1332);
    let mut v1334: u64 = temari_spc_identifier_read(v1333, 4 as u64);
    let mut v1335: u64 = v1317 ^ v1329;
    let mut v1336: u64 = v1335 ^ v1334;
    let mut v1337: u64 = v1336 ^ v1118;
    let mut v1338: u32 = v1337 as u32;
    let mut v1339: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v1340: u32 = v1339 as u32;
    let mut v1341: u32 = v1292 ^ v1299;
    let mut v1342: u32 = v1341 ^ v1340;
    let mut v1343: u32 = v1342 ^ v1338;
    let mut v1344: u64 = v1343 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v1344);
    let mut v1346: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v1347: u32 = v1346 as u32;
    let mut v1348: u32 = v1347 << 1 as u64;
    let mut v1349: u32 =
        v1348 & 32768u32;
    let mut v1350: u32 =
        v1347 & 16384u32;
    let mut v1351: u8 = ((v1350 == v1349) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v1352: u32 =
        v1181 ^ 154u32;
    let mut v1353: u32 = v1352 << 1 as u64;
    let mut v1354: u32 =
        v1353 & 260u32;
    let mut v1355: u32 = v1352.wrapping_add(36924290u32);
    let mut v1356: u32 = v1355.wrapping_sub(v1354);
    let mut v1357: u32 =
        v1356 ^ 272197922u32;
    let mut v1358: u32 = v1357 << 1 as u64;
    let mut v1359: u32 =
        v1358 & 605296010u32;
    let mut v1360: u32 = v1357.wrapping_add(937118405u32);
    let mut v1361: u32 = v1360.wrapping_sub(v1359);
    let mut v1362: u32 = v1262 as u32;
    let mut v1363: u32 = v1362 << 1 as u64;
    let mut v1364: u32 =
        v1363 ^ 4202746088u32;
    let mut v1365: u32 = v1364 << 1 as u64;
    let mut v1366: u32 =
        v1365 & 1581174632u32;
    let mut v1367: u32 = v1364.wrapping_add(790587316u32);
    let mut v1368: u32 = v1367.wrapping_sub(v1366);
    let mut v1369: u32 = v1362 << 4 as u64;
    let mut v1370: u32 =
        v1369 ^ 3557197632u32;
    let mut v1371: u32 = v1370 << 1 as u64;
    let mut v1372: u32 =
        v1371 & 197621408u32;
    let mut v1373: u32 = v1370.wrapping_add(98810711u32);
    let mut v1374: u32 = v1373.wrapping_sub(v1372);
    let mut v1375: u32 = v1233 as u32;
    let mut v1376: u32 =
        v1375 & 4294934527u32;
    let mut v1377: u32 =
        v1376 ^ 1872709188u32;
    let mut v1378: u32 = v1377 << 1 as u64;
    let mut v1379: u32 =
        v1378 & 14184962u32;
    let mut v1380: u32 = v1377.wrapping_add(7125249u32);
    let mut v1381: u32 = v1380.wrapping_sub(v1379);
    let mut v1382: u32 =
        v1381 ^ 2931585u32;
    let mut v1383: u32 = v1382 << 1 as u64;
    let mut v1384: u32 =
        v1383 & 2443444064u32;
    let mut v1385: u32 = v1382.wrapping_add(1221722032u32);
    let mut v1386: u32 = v1385.wrapping_sub(v1384);
    let mut v1387: u32 =
        v1375 | 4294934527u32;
    let mut v1388: u32 = v1387.wrapping_add(562428973u32);
    let mut v1389: u32 =
        v1388 ^ 4290421699u32;
    let mut v1390: u32 = v1389.wrapping_add(1709813083u32);
    let mut v1391: u32 =
        v1390 ^ 1143573834u32;
    let mut v1392: u32 =
        v1228 ^ 143u32;
    let mut v1393: u32 = v1391 | v1392;
    let mut v1394: u32 = v1393 << 1 as u64;
    let mut v1395: u32 =
        v1394 & 1058244690u32;
    let mut v1396: u32 = v1393.wrapping_add(1602864169u32);
    let mut v1397: u32 = v1396.wrapping_sub(v1395);
    let mut v1398: u64 = v1274 ^ v1286;
    let mut v1399: u64 = v1398 ^ v1262;
    let mut v1400: u32 = v1399 as u32;
    let mut v1401: u32 = v1374 ^ v1361;
    let mut v1402: u32 = v1401 ^ v1368;
    let mut v1403: u32 = v1402 ^ v1386;
    let mut v1404: u32 = v1403 ^ v1397;
    let mut v1405: u32 = v1404 ^ v1400;
    let mut v1406: u64 = v1405 as u64;
    let mut v1407: u64 = temari_spc_identifier_read(v704, 8 as u64);
    let mut v1408: u64 = v1407 & (255 as u64);
    let mut v1409: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v1410: u64 = v1409 & (4294967295 as u64);
    let mut v1411: u64 = v1410 ^ v1408;
    temari_spc_identifier_write(v245, 8 as u64, v1411);
    let mut v1413: u32 =
        v1347 ^ 2720113693u32;
    let mut v1414: u32 = (if v1351 as ::core::ffi::c_int != 0 {
        32768 as u64
    } else {
        0 as u64
    }) as u32;
    let mut v1415: u32 = v1414.wrapping_add(v1413);
    let mut v1416: u32 = v1415 << 1 as u64;
    let mut v1417: u32 = v1416.wrapping_add(4294934528u32);
    let mut v1418: u32 =
        v1417 & 2371528910u32;
    let mut v1419: u32 = v1407 as u32;
    let mut v1420: u32 = (v1419 as u64 >> 16 as u64) as u32;
    let mut v1421: u32 =
        v1420 & 255u32;
    let mut v1422: u32 =
        v1421 ^ 46u32;
    let mut v1423: u32 = v1422 << 1 as u64;
    let mut v1424: u32 =
        v1423 & 498u32;
    let mut v1425: u32 = v1422.wrapping_add(208152569u32);
    let mut v1426: u32 = v1425.wrapping_sub(v1424);
    let mut v1427: u32 =
        v1426 ^ 6826969u32;
    let mut v1428: u32 = v1427 << 1 as u64;
    let mut v1429: u32 =
        v1428 & 28184u32;
    let mut v1430: u32 = v1427.wrapping_sub(v1429);
    let mut v1431: u32 = v1430.wrapping_add(1622226700u32);
    let mut v1432: u32 =
        v1421 ^ 38u32;
    let mut v1433: u32 = v1432 << 1 as u64;
    let mut v1434: u32 =
        v1433 & 92u32;
    let mut v1435: u32 = v1432.wrapping_add(47028526u32);
    let mut v1436: u32 = v1435.wrapping_sub(v1434);
    let mut v1437: u32 =
        v1436 ^ 12975407u32;
    let mut v1438: u32 = v1437 << 1 as u64;
    let mut v1439: u32 =
        v1438 & 67126914u32;
    let mut v1440: u32 = v1437.wrapping_add(250655553u32);
    let mut v1441: u32 = v1440.wrapping_sub(v1439);
    let mut v1442: u32 =
        v1441 ^ 4077332626u32;
    let mut v1443: u32 = v1442 << 1 as u64;
    let mut v1444: u32 =
        v1443.wrapping_add(62u32);
    let mut v1445: u32 =
        v1444 & 2799381130u32;
    let mut v1446: u32 = v1442.wrapping_add(1399690596u32);
    let mut v1447: u32 = v1446.wrapping_sub(v1445);
    let mut v1448: u32 =
        v1431 ^ 2471412968u32;
    let mut v1449: u32 = v1448 << 1 as u64;
    let mut v1450: u32 =
        v1449.wrapping_add(2u32);
    let mut v1451: u32 =
        v1450 & 3326931482u32;
    let mut v1452: u32 = v1448.wrapping_add(1663465742u32);
    let mut v1453: u32 = v1452.wrapping_sub(v1451);
    temari_spc_identifier_write(v735, 8 as u64, v1406);
    let mut v1455: u32 = (v1405 as u64 >> 8 as u64) as u32;
    let mut v1456: u32 =
        v1455 & 255u32;
    let mut v1457: u32 =
        v1456 ^ 11u32;
    let mut v1458: u32 = v1457 << 1 as u64;
    let mut v1459: u32 =
        v1458 & 214u32;
    let mut v1460: u32 = v1457.wrapping_add(1859294059u32);
    let mut v1461: u32 = v1460.wrapping_sub(v1459);
    let mut v1462: u32 = (v1405 as u64 >> 16 as u64) as u32;
    let mut v1463: u32 =
        v1462 & 255u32;
    let mut v1464: u32 =
        v1463 ^ 242u32;
    let mut v1465: u32 = v1464 << 1 as u64;
    let mut v1466: u32 =
        v1465 & 86u32;
    let mut v1467: u32 = v1464.wrapping_add(1213997099u32);
    let mut v1468: u32 = v1467.wrapping_sub(v1466);
    let mut v1469: u32 =
        v1468 ^ 157098158u32;
    let mut v1470: u32 = v1469 << 1 as u64;
    let mut v1471: u32 =
        v1470 & 33689238u32;
    let mut v1472: u32 = v1469.wrapping_add(863586123u32);
    let mut v1473: u32 = v1472.wrapping_sub(v1471);
    let mut v1474: u32 = v1415.wrapping_add(1185748071u32);
    let mut v1475: u32 = v1474.wrapping_sub(v1418);
    let mut v1476: u64 = v1475 as u64;
    let mut v1477: u32 =
        v1475 & 255u32;
    let mut v1478: u64 = v1477 as u64;
    temari_spc_identifier_write(v595, 8 as u64, v1478);
    let mut v1480: u32 =
        v1477 ^ 120u32;
    let mut v1481: u32 = v1480 << 1 as u64;
    let mut v1482: u32 =
        v1481 & 236u32;
    let mut v1483: u32 = v1480.wrapping_add(1557927798u32);
    let mut v1484: u32 = v1483.wrapping_sub(v1482);
    let mut v1485: u32 =
        v1484 ^ 501002870u32;
    let mut v1486: u32 = v1485 << 1 as u64;
    let mut v1487: u32 =
        v1486 & 2147575570u32;
    let mut v1488: u32 = v1485.wrapping_add(1378022281u32);
    let mut v1489: u32 = v1488.wrapping_sub(v1487);
    let mut v1490: u64 = v1407 >> 8 as u64;
    let mut v1491: u64 = v1490 & (255 as u64);
    temari_spc_identifier_write(v338, 8 as u64, v1491);
    let mut v1493: u32 = (v1419 as u64 >> 24 as u64) as u32;
    let mut v1494: u32 =
        v1473 ^ 1920485170u32;
    let mut v1495: u64 = v1494 as u64;
    let mut v1496: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v1497: u64 =
        v1496.wrapping_add(18446744072643986006 as u64);
    let mut v1498: u64 = v1495 << 2 as u64;
    let mut v1499: u64 = v1498.wrapping_add(v1497);
    let mut v1500: u64 = temari_spc_identifier_read(v1499, 4 as u64);
    let mut v1501: u32 = v1493 << 2 as u64;
    let mut v1502: u32 =
        v1501 ^ 724u32;
    let mut v1503: u64 = v1502 as u64;
    let mut v1504: u64 = v1312.wrapping_add(v1503);
    let mut v1505: u64 = temari_spc_identifier_read(v1504, 4 as u64);
    let mut v1506: u32 =
        v1489 ^ 321017490u32;
    let mut v1507: u64 = v1506 as u64;
    let mut v1508: u64 = v1507 << 2 as u64;
    let mut v1509: u64 = v1508.wrapping_add(v1283);
    let mut v1510: u64 = temari_spc_identifier_read(v1509, 4 as u64);
    let mut v1511: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v1512: u64 = v1511 >> 6 as u64;
    let mut v1513: u64 = v1512 & (1020 as u64);
    let mut v1514: u64 = v1513 ^ (392 as u64);
    let mut v1515: u64 = v1514.wrapping_add(v1271);
    let mut v1516: u64 = temari_spc_identifier_read(v1515, 4 as u64);
    let mut v1517: u32 = v1447 ^ v1453;
    let mut v1518: u32 = v1517 ^ v1431;
    let mut v1519: u32 =
        v1518 ^ 1559943007u32;
    let mut v1520: u32 =
        v1519.wrapping_add(30u32);
    let mut v1521: u64 = v1520 as u64;
    let mut v1522: u64 =
        v7.wrapping_add(18446744073709551384 as u64);
    temari_spc_identifier_write(v1522, 4 as u64, v1476);
    let mut v1524: u32 = (v1475 as u64 >> 6 as u64) as u32;
    let mut v1525: u32 =
        v1524 & 1020u32;
    let mut v1526: u32 =
        v1525 ^ 268u32;
    let mut v1527: u64 = v1526 as u64;
    let mut v1528: u64 = v1271.wrapping_add(v1527);
    let mut v1529: u64 = temari_spc_identifier_read(v1528, 4 as u64);
    let mut v1530: u64 = v1521 << 2 as u64;
    let mut v1531: u64 = v1530.wrapping_add(v1497);
    let mut v1532: u64 = temari_spc_identifier_read(v1531, 4 as u64);
    let mut v1533: u32 = v1532 as u32;
    let mut v1534: u32 = v1533 << 4 as u64;
    let mut v1535: u32 =
        v1534 ^ 3557197632u32;
    let mut v1536: u32 = v1535 << 1 as u64;
    let mut v1537: u32 =
        v1536 & 3327686848u32;
    let mut v1538: u32 = v1535.wrapping_add(1663843433u32);
    let mut v1539: u32 = v1538.wrapping_sub(v1537);
    let mut v1540: u32 = v1533 << 1 as u64;
    let mut v1541: u32 =
        v1540 ^ 4202746088u32;
    let mut v1542: u32 = v1541 << 1 as u64;
    let mut v1543: u32 =
        v1542 & 1293051560u32;
    let mut v1544: u32 = v1541.wrapping_add(646525781u32);
    let mut v1545: u32 = v1544.wrapping_sub(v1543);
    let mut v1546: u32 = v1545 ^ v1539;
    let mut v1547: u32 =
        v1461 ^ 579965737u32;
    let mut v1548: u32 = v1547 << 1 as u64;
    let mut v1549: u32 =
        v1548 & 268576618u32;
    let mut v1550: u32 = v1547.wrapping_add(1000436661u32);
    let mut v1551: u32 = v1550.wrapping_sub(v1549);
    let mut v1552: u64 = temari_spc_identifier_read(v356, 1 as u64);
    let mut v1553: u32 = v1552 as u32;
    let mut v1554: u32 =
        v1553 & 255u32;
    let mut v1555: u32 =
        v1554 ^ 188u32;
    let mut v1556: u32 = v1555 << 1 as u64;
    let mut v1557: u32 =
        v1556 & 442u32;
    let mut v1558: u32 = v1555.wrapping_add(1936124637u32);
    let mut v1559: u32 = v1558.wrapping_sub(v1557);
    let mut v1560: u32 =
        v1559 ^ 1005873353u32;
    let mut v1561: u32 = v1560 << 1 as u64;
    let mut v1562: u32 =
        v1561 & 2416181996u32;
    let mut v1563: u32 = v1560.wrapping_add(2051422582u32);
    let mut v1564: u32 = v1563.wrapping_sub(v1562);
    let mut v1565: u32 =
        v1554 ^ 94u32;
    let mut v1566: u32 = v1565 << 1 as u64;
    let mut v1567: u32 =
        v1566 & 396u32;
    let mut v1568: u32 = v1565.wrapping_add(264907462u32);
    let mut v1569: u32 = v1568.wrapping_sub(v1567);
    let mut v1570: u32 = (v1475 as u64 >> 24 as u64) as u32;
    let mut v1571: u64 = v1570 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v1571);
    let mut v1573: u32 = v1570 << 2 as u64;
    let mut v1574: u32 =
        v1573 ^ 228u32;
    let mut v1575: u64 = v1574 as u64;
    let mut v1576: u64 = v1312.wrapping_add(v1575);
    let mut v1577: u64 = temari_spc_identifier_read(v1576, 4 as u64);
    let mut v1578: u32 =
        v1569 ^ 117056210u32;
    let mut v1579: u32 = v1578 << 1 as u64;
    let mut v1580: u32 =
        v1579 & 308287224u32;
    let mut v1581: u32 = v1578.wrapping_add(230236028u32);
    let mut v1582: u32 = v1581.wrapping_sub(v1580);
    let mut v1583: u32 =
        v1551 ^ 2011329446u32;
    let mut v1584: u64 = v1583 as u64;
    let mut v1585: u64 = v1584 << 2 as u64;
    let mut v1586: u64 = v1585.wrapping_add(v1271);
    let mut v1587: u64 = temari_spc_identifier_read(v1586, 4 as u64);
    let mut v1588: u32 =
        v1582 ^ 76093434u32;
    let mut v1589: u64 = v1588 as u64;
    let mut v1590: u64 = v1589 << 2 as u64;
    let mut v1591: u64 = v1590.wrapping_add(v1283);
    let mut v1592: u64 = temari_spc_identifier_read(v1591, 4 as u64);
    let mut v1593: u64 = v1577 ^ v1587;
    let mut v1594: u64 = v1593 ^ v1592;
    let mut v1595: u64 = v1594 ^ v1532;
    let mut v1596: u32 = v1595 as u32;
    let mut v1597: u32 = v1546 ^ v1596;
    let mut v1598: u32 = v1597 ^ v1564;
    let mut v1599: u64 = v1598 as u64;
    let mut v1600: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v1601: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v1602: u64 = v1601 >> 14 as u64;
    let mut v1603: u64 = v1602 & (1020 as u64);
    let mut v1604: u64 = v1603 ^ (972 as u64);
    let mut v1605: u64 = v1604.wrapping_add(v1497);
    let mut v1606: u64 = temari_spc_identifier_read(v1605, 4 as u64);
    let mut v1607: u32 = v1600 as u32;
    let mut v1608: u32 =
        v1607 ^ 154u32;
    let mut v1609: u32 = v1608 << 1 as u64;
    let mut v1610: u32 =
        v1609 & 358u32;
    let mut v1611: u32 = v1608.wrapping_add(1825072307u32);
    let mut v1612: u32 = v1611.wrapping_sub(v1610);
    let mut v1613: u32 =
        v1612 ^ 954232487u32;
    let mut v1614: u32 = v1613 << 1 as u64;
    let mut v1615: u32 =
        v1614 & 2286950904u32;
    let mut v1616: u32 = v1613.wrapping_add(1690000636u32);
    let mut v1617: u32 = v1616.wrapping_sub(v1615);
    let mut v1618: u32 = v1500 as u32;
    let mut v1619: u32 = v1618 << 1 as u64;
    let mut v1620: u32 =
        v1619 ^ 4202746088u32;
    let mut v1621: u32 = v1620 << 1 as u64;
    let mut v1622: u32 =
        v1621 & 1158805680u32;
    let mut v1623: u32 = v1620.wrapping_add(579402841u32);
    let mut v1624: u32 = v1623.wrapping_sub(v1622);
    let mut v1625: u32 = v1618 << 4 as u64;
    let mut v1626: u32 =
        v1625 ^ 3557197632u32;
    let mut v1627: u32 = v1626 << 1 as u64;
    let mut v1628: u32 =
        v1627 & 3977267072u32;
    let mut v1629: u32 = v1626.wrapping_add(1988633539u32);
    let mut v1630: u32 = v1629.wrapping_sub(v1628);
    let mut v1631: u64 = v1505 ^ v1510;
    let mut v1632: u64 = v1631 ^ v1516;
    let mut v1633: u64 = v1632 ^ v1500;
    let mut v1634: u32 = v1633 as u32;
    let mut v1635: u32 = v1630 ^ v1624;
    let mut v1636: u32 = v1635 ^ v1634;
    let mut v1637: u32 = v1636 ^ v1617;
    let mut v1638: u32 = v1637 ^ v1493;
    let mut v1639: u64 = v1638 as u64;
    temari_spc_identifier_write(v704, 4 as u64, v1639);
    let mut v1641: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v1642: u32 = v1641 as u32;
    let mut v1643: u32 = (v1642 as u64 >> 24 as u64) as u32;
    let mut v1644: u32 = v1643 << 2 as u64;
    let mut v1645: u32 =
        v1644 ^ 144u32;
    let mut v1646: u64 = v1645 as u64;
    let mut v1647: u64 = v1312.wrapping_add(v1646);
    let mut v1648: u64 = temari_spc_identifier_read(v1647, 4 as u64);
    let mut v1649: u64 = v1529 & (4294966783 as u64);
    let mut v1650: u64 = v1649 ^ (2421881029 as u64);
    let mut v1651: u64 = v1650 << 1 as u64;
    let mut v1652: u64 = v1651 & (4137137088 as u64);
    let mut v1653: u64 =
        v1650.wrapping_add(4216052704 as u64);
    let mut v1654: u64 = v1653.wrapping_sub(v1652);
    let mut v1655: u64 = temari_spc_identifier_read(v245, 8 as u64);
    let mut v1656: u32 = v1655 as u32;
    let mut v1657: u32 =
        v1656 ^ 191u32;
    let mut v1658: u32 = v1657 << 1 as u64;
    let mut v1659: u32 =
        v1658 & 180u32;
    let mut v1660: u32 = v1657.wrapping_add(2009210458u32);
    let mut v1661: u32 = v1660.wrapping_sub(v1659);
    let mut v1662: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v1663: u64 = v1654 & (4294967295 as u64);
    let mut v1664: u64 = v1663 ^ (2121231108 as u64);
    temari_spc_identifier_write(v700, 8 as u64, v1664);
    let mut v1666: u64 = v1664 << 1 as u64;
    let mut v1667: u64 = v1666 & (433838252 as u64);
    let mut v1668: u64 = (0 as u64).wrapping_sub(v1667);
    let mut v1669: u64 = v1668 & (4294967292 as u64);
    temari_spc_identifier_write(v593, 8 as u64, v1669);
    let mut v1671: u32 =
        v1661 ^ 935729930u32;
    let mut v1672: u64 = v1671 as u64;
    let mut v1673: u64 =
        v7.wrapping_add(18446744073709551424 as u64);
    temari_spc_identifier_write(v1673, 8 as u64, v1672);
    let mut v1675: u64 = v1529 & (512 as u64);
    let mut v1676: u64 = v1675 ^ (3958894249 as u64);
    let mut v1677: u64 = v1529 << 1 as u64;
    let mut v1678: u64 = v1677 & (1024 as u64);
    let mut v1679: u64 = v1678.wrapping_add(v1676);
    let mut v1680: u64 =
        v1679.wrapping_add(2147360608 as u64);
    let mut v1681: u32 = v1679 as u32;
    let mut v1682: u32 = v1681.wrapping_add(336073047u32);
    let mut v1683: u64 = v1606 << 32 as u64;
    let mut v1684: u64 = v1606 & (4294836224 as u64);
    let mut v1685: u64 = v1683 | v1684;
    let mut v1686: u64 = v1685 >> 17 as u64;
    let mut v1687: u32 = v1686 as u32;
    let mut v1688: u32 =
        v1687 ^ 1127232281u32;
    let mut v1689: u32 = (if 17 as u64 & 31 as u64
        == 0 as u64
    {
        v1688 as u64
    } else {
        (v1688 as u64) << (17 as u64 & 31 as u64)
            | v1688 as u64
                >> (32 as u64)
                    .wrapping_sub(17 as u64 & 31 as u64)
    }) as u32;
    let mut v1690: u32 = v1689 << 1 as u64;
    let mut v1691: u32 =
        v1690 ^ 921033768u32;
    let mut v1692: u32 = v1691 << 1 as u64;
    let mut v1693: u32 =
        v1692 & 64142308u32;
    let mut v1694: u32 = v1691.wrapping_add(32071155u32);
    let mut v1695: u32 = v1694.wrapping_sub(v1693);
    let mut v1696: u32 = v1648 as u32;
    let mut v1697: u32 = v1689 << 4 as u64;
    let mut v1698: u32 =
        v1697 ^ 3073302848u32;
    let mut v1699: u32 = v1698 << 1 as u64;
    let mut v1700: u32 =
        v1699 & 2330634912u32;
    let mut v1701: u32 = v1698.wrapping_add(1165317469u32);
    let mut v1702: u32 = v1701.wrapping_sub(v1700);
    let mut v1703: u32 = v1695 ^ v1696;
    let mut v1704: u32 = v1703 ^ v1702;
    let mut v1705: u32 = v1704 ^ v1689;
    let mut v1706: u32 =
        v1705 ^ 360445952u32;
    let mut v1707: u32 = v1706 & v1682;
    let mut v1708: u32 = v1707 << 1 as u64;
    let mut v1709: u32 =
        v1708 & 280825856u32;
    let mut v1710: u8 = ((v1707 == v1709) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v1711: u32 = v1671 << 1 as u64;
    let mut v1712: u32 =
        v1711 & 596u32;
    let mut v1713: u32 = v1662 as u32;
    let mut v1714: u32 = (v1713 as u64 >> 24 as u64) as u32;
    let mut v1715: u64 =
        (1475214514 as u64).wrapping_sub(v1679);
    let mut v1716: u64 = if v1710 as ::core::ffi::c_int != 0 {
        v1680
    } else {
        v1715
    };
    let mut v1717: u32 =
        v1642 & 255u32;
    let mut v1718: u64 = temari_spc_identifier_read(v1522, 4 as u64);
    let mut v1719: u32 =
        v1598 & 255u32;
    let mut v1720: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v1721: u32 = v1720 as u32;
    let mut v1722: u32 = v1719 ^ v1721;
    let mut v1723: u32 =
        v1722 ^ 139u32;
    let mut v1724: u32 = v1723 << 1 as u64;
    let mut v1725: u32 =
        v1724 & 132u32;
    let mut v1726: u32 = v1723.wrapping_add(784761154u32);
    let mut v1727: u32 = v1726.wrapping_sub(v1725);
    let mut v1728: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v1729: u64 = v1728 >> 24 as u64;
    let mut v1730: u64 = v1729 & (255 as u64);
    let mut v1731: u32 = v1730 as u32;
    let mut v1732: u32 =
        v1727 ^ 1272361027u32;
    let mut v1733: u32 = v1732 << 1 as u64;
    let mut v1734: u32 =
        v1733 & 33557612u32;
    let mut v1735: u32 = v1732.wrapping_add(21431862u32);
    let mut v1736: u32 = v1735.wrapping_sub(v1734);
    let mut v1737: u32 = v1736 ^ v1731;
    let mut v1738: u64 = v1737 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v1738);
    temari_spc_identifier_write(v735, 8 as u64, v1730);
    let mut v1741: u32 = v1728 as u32;
    let mut v1742: u32 = (v1741 as u64 >> 16 as u64) as u32;
    let mut v1743: u32 =
        v1742 & 255u32;
    let mut v1744: u32 =
        v1743 ^ 201u32;
    let mut v1745: u32 = v1744 << 1 as u64;
    let mut v1746: u32 =
        v1745 & 286u32;
    let mut v1747: u32 = v1744.wrapping_add(1018762895u32);
    let mut v1748: u32 = v1747.wrapping_sub(v1746);
    let mut v1749: u32 =
        v1748 ^ 494753757u32;
    let mut v1750: u32 = v1749 << 1 as u64;
    let mut v1751: u32 =
        v1750 & 1082687900u32;
    let mut v1752: u32 = v1749.wrapping_add(879582414u32);
    let mut v1753: u32 = v1752.wrapping_sub(v1751);
    let mut v1754: u32 = (v1598 as u64 >> 8 as u64) as u32;
    let mut v1755: u32 =
        v1754 & 255u32;
    let mut v1756: u64 = v1755 as u64;
    temari_spc_identifier_write(v1522, 8 as u64, v1756);
    temari_spc_identifier_write(v595, 4 as u64, v1599);
    let mut v1759: u32 = (v1598 as u64 >> 24 as u64) as u32;
    let mut v1760: u32 =
        v1753 ^ 363404753u32;
    let mut v1761: u64 = v1760 as u64;
    let mut v1762: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v1763: u64 =
        v1762.wrapping_add(18446744072643986006 as u64);
    let mut v1764: u64 = v1761 << 2 as u64;
    let mut v1765: u64 = v1764.wrapping_add(v1763);
    let mut v1766: u64 = temari_spc_identifier_read(v1765, 4 as u64);
    let mut v1767: u64 = v1766 << 1 as u64;
    let mut v1768: u64 = v1767 & (4294967294 as u64);
    let mut v1769: u64 =
        v7.wrapping_add(18446744073709551368 as u64);
    temari_spc_identifier_write(v1769, 8 as u64, v1768);
    let mut v1771: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v1772: u64 =
        v1771.wrapping_add(18446744072999766329 as u64);
    let mut v1773: u32 = v1759 << 2 as u64;
    let mut v1774: u32 =
        v1773 ^ 1016u32;
    let mut v1775: u64 = v1774 as u64;
    let mut v1776: u64 = v1772.wrapping_add(v1775);
    let mut v1777: u64 = temari_spc_identifier_read(v1776, 4 as u64);
    let mut v1778: u64 = v1777 ^ v1766;
    let mut v1779: u32 = v1778 as u32;
    let mut v1780: u32 = v1759 ^ v1779;
    let mut v1781: u64 = v1780 as u64;
    temari_spc_identifier_write(v38, 8 as u64, v1781);
    let mut v1783: u64 = v1718 >> 14 as u64;
    let mut v1784: u64 = v1783 & (1020 as u64);
    let mut v1785: u64 = v1784 ^ (692 as u64);
    let mut v1786: u64 = v1763.wrapping_add(v1785);
    let mut v1787: u64 = temari_spc_identifier_read(v1786, 4 as u64);
    let mut v1788: u32 = v1787 as u32;
    let mut v1789: u32 = v1788 << 4 as u64;
    let mut v1790: u32 =
        v1789 ^ 3557197632u32;
    let mut v1791: u32 = v1790 << 1 as u64;
    let mut v1792: u32 =
        v1791 & 2213630688u32;
    let mut v1793: u32 = v1790.wrapping_add(1106815355u32);
    let mut v1794: u32 = v1793.wrapping_sub(v1792);
    let mut v1795: u32 = v1788 << 1 as u64;
    let mut v1796: u32 =
        v1795 ^ 4202746088u32;
    let mut v1797: u32 = v1796 << 1 as u64;
    let mut v1798: u32 =
        v1797 & 3420854584u32;
    let mut v1799: u32 = v1796.wrapping_add(1710427293u32);
    let mut v1800: u32 = v1799.wrapping_sub(v1798);
    let mut v1801: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v1802: u32 = v1801 as u32;
    let mut v1803: u32 =
        v1802 ^ 110u32;
    let mut v1804: u32 = v1803 << 1 as u64;
    let mut v1805: u32 =
        v1804 & 186u32;
    let mut v1806: u32 = v1803.wrapping_add(80523101u32);
    let mut v1807: u32 = v1806.wrapping_sub(v1805);
    let mut v1808: u32 =
        v1807 ^ 550039549u32;
    let mut v1809: u32 = v1808 << 1 as u64;
    let mut v1810: u32 =
        v1809 & 547790u32;
    let mut v1811: u32 = v1808.wrapping_add(21245415u32);
    let mut v1812: u32 = v1811.wrapping_sub(v1810);
    let mut v1813: u32 =
        v1717 ^ 110u32;
    let mut v1814: u32 = v1813 << 1 as u64;
    let mut v1815: u32 =
        v1814 & 30u32;
    let mut v1816: u32 = v1813.wrapping_add(4002661647u32);
    let mut v1817: u32 = v1816.wrapping_sub(v1815);
    let mut v1818: u32 =
        v1817 ^ 680767775u32;
    let mut v1819: u32 = v1818 << 1 as u64;
    let mut v1820: u32 =
        v1819 & 49232u32;
    let mut v1821: u32 = v1818.wrapping_add(953966632u32);
    let mut v1822: u32 = v1821.wrapping_sub(v1820);
    let mut v1823: u32 =
        v1717 ^ 249u32;
    let mut v1824: u32 = v1823 << 1 as u64;
    let mut v1825: u32 =
        v1824 & 88u32;
    let mut v1826: u32 = v1823.wrapping_add(506550572u32);
    let mut v1827: u32 = v1826.wrapping_sub(v1825);
    let mut v1828: u32 = v1714 << 2 as u64;
    let mut v1829: u32 =
        v1828 ^ 264u32;
    let mut v1830: u64 = v1829 as u64;
    let mut v1831: u64 = v1772.wrapping_add(v1830);
    let mut v1832: u64 = temari_spc_identifier_read(v1831, 4 as u64);
    let mut v1833: u32 =
        v1827 ^ 150845789u32;
    let mut v1834: u32 = v1833 << 1 as u64;
    let mut v1835: u32 =
        v1834 & 83937438u32;
    let mut v1836: u32 = v1833.wrapping_add(1672701007u32);
    let mut v1837: u32 = v1836.wrapping_sub(v1835);
    let mut v1838: u32 =
        v1812 ^ 624979432u32;
    let mut v1839: u64 = v1838 as u64;
    let mut v1840: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v1841: u64 =
        v1840.wrapping_add(18446744072051102318 as u64);
    let mut v1842: u64 = v1839 << 2 as u64;
    let mut v1843: u64 = v1841.wrapping_add(v1842);
    let mut v1844: u64 = temari_spc_identifier_read(v1843, 4 as u64);
    let mut v1845: u32 =
        v1837 ^ 1971291358u32;
    let mut v1846: u64 = v1845 as u64;
    let mut v1847: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v1848: u64 =
        v1847.wrapping_add(18446744072154471970 as u64);
    let mut v1849: u64 = v1846 << 2 as u64;
    let mut v1850: u64 = v1848.wrapping_add(v1849);
    let mut v1851: u64 = temari_spc_identifier_read(v1850, 4 as u64);
    let mut v1852: u64 = v1832 ^ v1844;
    let mut v1853: u64 = v1852 ^ v1851;
    let mut v1854: u64 = v1853 ^ v1787;
    let mut v1855: u32 = v1854 as u32;
    let mut v1856: u32 = v1794 ^ v1822;
    let mut v1857: u32 = v1856 ^ v1800;
    let mut v1858: u32 = v1857 ^ v1855;
    let mut v1859: u32 = v1858 ^ v1714;
    let mut v1860: u64 = v1859 as u64;
    let mut v1861: u32 =
        v1859 & 255u32;
    let mut v1862: u32 = (v1858 as u64 >> 8 as u64) as u32;
    let mut v1863: u32 =
        v1862 & 255u32;
    let mut v1864: u64 = v1863 as u64;
    let mut v1865: u64 =
        v7.wrapping_add(18446744073709551376 as u64);
    temari_spc_identifier_write(v1865, 8 as u64, v1864);
    temari_spc_identifier_write(v338, 4 as u64, v1860);
    let mut v1868: u32 = (v1858 as u64 >> 16 as u64) as u32;
    let mut v1869: u32 =
        v1868 & 255u32;
    let mut v1870: u64 = temari_spc_identifier_read(v1673, 8 as u64);
    let mut v1871: u32 = v1870 as u32;
    let mut v1872: u32 = v1871.wrapping_sub(v1712);
    let mut v1873: u32 = v1872.wrapping_add(94568746u32);
    let mut v1874: u32 = v1643 ^ v1705;
    let mut v1875: u32 =
        v1874 ^ 360446317u32;
    let mut v1876: u32 = v1716 as u32;
    let mut v1877: u32 =
        v1876 & 1811414537u32;
    let mut v1878: u32 = v1875.wrapping_add(2483679735u32);
    let mut v1879: u32 = v1878.wrapping_add(v1877);
    let mut v1880: u32 = v1879 << 1 as u64;
    let mut v1881: u32 =
        v1880 & 3528376324u32;
    let mut v1882: u32 = v1879.wrapping_add(1764188162u32);
    let mut v1883: u32 = v1882.wrapping_sub(v1881);
    let mut v1884: u64 = temari_spc_identifier_read(v245, 8 as u64);
    let mut v1885: u32 = v1884 as u32;
    let mut v1886: u32 =
        v1885 ^ 196u32;
    let mut v1887: u32 = v1886 << 1 as u64;
    let mut v1888: u32 =
        v1887 & 348u32;
    let mut v1889: u32 = v1886.wrapping_add(2205504430u32);
    let mut v1890: u32 = v1889.wrapping_sub(v1888);
    let mut v1891: u32 =
        v1890 ^ 1112869870u32;
    let mut v1892: u32 = v1891 << 1 as u64;
    let mut v1893: u32 =
        v1892 & 2151691832u32;
    let mut v1894: u32 = v1891.wrapping_add(2059320092u32);
    let mut v1895: u32 = v1894.wrapping_sub(v1893);
    let mut v1896: u32 =
        v1895 ^ 3147752379u32;
    let mut v1897: u64 = v1896 as u64;
    let mut v1898: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v1899: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v1900: u32 = v1898 as u32;
    let mut v1901: u32 = v1899 as u32;
    let mut v1902: u32 = v1900.wrapping_add(216919126u32);
    let mut v1903: u32 = v1902.wrapping_add(v1901);
    let mut v1904: u64 = v1897 << 2 as u64;
    let mut v1905: u64 = v1904.wrapping_add(v1848);
    let mut v1906: u64 = temari_spc_identifier_read(v1905, 4 as u64);
    let mut v1907: u32 = v1906 as u32;
    let mut v1908: u32 = v1873 ^ v1883;
    let mut v1909: u32 = v1908 ^ v1907;
    let mut v1910: u32 = v1909 ^ v1903;
    let mut v1911: u32 =
        v1869 ^ 225u32;
    let mut v1912: u32 = v1911 << 1 as u64;
    let mut v1913: u32 =
        v1912 & 132u32;
    let mut v1914: u32 = v1911.wrapping_add(24972354u32);
    let mut v1915: u32 = v1914.wrapping_sub(v1913);
    let mut v1916: u32 =
        v1915 ^ 138383171u32;
    let mut v1917: u32 = v1916 << 1 as u64;
    let mut v1918: u32 =
        v1917 & 277154438u32;
    let mut v1919: u32 = v1916.wrapping_add(174771523u32);
    let mut v1920: u32 = v1919.wrapping_sub(v1918);
    let mut v1921: u32 =
        v1920 ^ 52973140u32;
    let mut v1922: u64 = v1921 as u64;
    let mut v1923: u64 = v1922 << 2 as u64;
    let mut v1924: u64 = v1923.wrapping_add(v1763);
    let mut v1925: u64 = temari_spc_identifier_read(v1924, 4 as u64);
    let mut v1926: u64 = v1925 & (4294967295 as u64);
    temari_spc_identifier_write(v593, 8 as u64, v1926);
    let mut v1928: u32 = v1925 as u32;
    let mut v1929: u32 = v1928 << 4 as u64;
    let mut v1930: u32 =
        v1929 ^ 3557197632u32;
    let mut v1931: u32 = v1930 << 1 as u64;
    let mut v1932: u32 =
        v1931 & 3891872384u32;
    let mut v1933: u32 = v1930.wrapping_add(1945936197u32);
    let mut v1934: u32 = v1933.wrapping_sub(v1932);
    let mut v1935: u32 = (v1910 as u64 >> 24 as u64) as u32;
    let mut v1936: u64 = v1935 as u64;
    let mut v1937: u32 = v1934 ^ v1935;
    let mut v1938: u64 = v1937 as u64;
    temari_spc_identifier_write(v245, 4 as u64, v1938);
    temari_spc_identifier_write(v700, 8 as u64, v1936);
    let mut v1941: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v1942: u64 = v1941 >> 8 as u64;
    let mut v1943: u64 = v1942 & (255 as u64);
    let mut v1944: u64 = v1943 ^ (28 as u64);
    let mut v1945: u32 = v1941 as u32;
    let mut v1946: u32 =
        v1945 & 255u32;
    let mut v1947: u64 = v1941 >> 7 as u64;
    let mut v1948: u64 = v1947 & (64 as u64);
    let mut v1949: u64 = v1944.wrapping_sub(v1948);
    let mut v1950: u64 = v1949 & (4294967295 as u64);
    temari_spc_identifier_write(v704, 8 as u64, v1950);
    let mut v1952: u32 =
        v1910 & 255u32;
    let mut v1953: u32 = (v1910 as u64 >> 8 as u64) as u32;
    let mut v1954: u32 =
        v1953 & 255u32;
    let mut v1955: u32 =
        v1910 & 110u32;
    let mut v1956: u32 =
        v1955 ^ 100u32;
    let mut v1957: u32 = v1956 << 1 as u64;
    let mut v1958: u32 =
        v1957 & 212u32;
    let mut v1959: u32 = v1956.wrapping_add(753326187u32);
    let mut v1960: u32 = v1959.wrapping_sub(v1958);
    let mut v1961: u32 =
        v1954 ^ 14u32;
    let mut v1962: u32 = v1961 << 1 as u64;
    let mut v1963: u32 =
        v1962 & 432u32;
    let mut v1964: u32 = v1961.wrapping_add(3343669208u32);
    let mut v1965: u32 = v1964.wrapping_sub(v1963);
    let mut v1966: u32 = v1766 as u32;
    let mut v1967: u32 = v1966 << 4 as u64;
    let mut v1968: u32 =
        v1967 ^ 3557197632u32;
    let mut v1969: u32 = v1968 << 1 as u64;
    let mut v1970: u32 =
        v1969 & 2220068576u32;
    let mut v1971: u32 = v1968.wrapping_add(1110034299u32);
    let mut v1972: u32 = v1971.wrapping_sub(v1970);
    let mut v1973: u64 = temari_spc_identifier_read(v1769, 8 as u64);
    let mut v1974: u32 = v1973 as u32;
    let mut v1975: u32 =
        v1974 ^ 4202746088u32;
    let mut v1976: u32 = v1975 << 1 as u64;
    let mut v1977: u32 =
        v1976 & 2747999572u32;
    let mut v1978: u32 = v1975.wrapping_add(1373999787u32);
    let mut v1979: u32 = v1978.wrapping_sub(v1977);
    let mut v1980: u32 =
        v1965 ^ 1589958640u32;
    let mut v1981: u32 = v1980 << 1 as u64;
    let mut v1982: u32 =
        v1981 & 1115774u32;
    let mut v1983: u32 = v1980.wrapping_add(2726077247u32);
    let mut v1984: u32 = v1983.wrapping_sub(v1982);
    let mut v1985: u32 =
        v1861 ^ 203u32;
    let mut v1986: u32 = v1985 << 1 as u64;
    let mut v1987: u32 =
        v1986 & 194u32;
    let mut v1988: u32 = v1985.wrapping_add(109029217u32);
    let mut v1989: u32 = v1988.wrapping_sub(v1987);
    let mut v1990: u32 =
        v1989 ^ 7538547u32;
    let mut v1991: u32 = v1990 << 1 as u64;
    let mut v1992: u32 =
        v1991 & 202990398u32;
    let mut v1993: u32 = v1990.wrapping_add(1858007455u32);
    let mut v1994: u32 = v1993.wrapping_sub(v1992);
    let mut v1995: u32 =
        v1861 ^ 251u32;
    let mut v1996: u32 = v1995 << 1 as u64;
    let mut v1997: u32 =
        v1996 & 80u32;
    let mut v1998: u32 = v1995.wrapping_add(88299816u32);
    let mut v1999: u32 = v1998.wrapping_sub(v1997);
    let mut v2000: u32 =
        v1999 ^ 826492258u32;
    let mut v2001: u32 = v2000 << 1 as u64;
    let mut v2002: u32 =
        v2001 & 1207974684u32;
    let mut v2003: u32 = v2000.wrapping_add(1830411662u32);
    let mut v2004: u32 = v2003.wrapping_sub(v2002);
    let mut v2005: u32 =
        v1984 ^ 1005855546u32;
    let mut v2006: u64 = v2005 as u64;
    let mut v2007: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v2008: u64 = temari_spc_identifier_read(v38, 8 as u64);
    let mut v2009: u64 =
        v2007.wrapping_add(18446744072051102318 as u64);
    let mut v2010: u64 = v2006 << 2 as u64;
    let mut v2011: u64 = v2010.wrapping_add(v2009);
    let mut v2012: u64 = temari_spc_identifier_read(v2011, 4 as u64);
    let mut v2013: u64 = v2012 ^ v2008;
    let mut v2014: u32 =
        v2004 ^ 1494860192u32;
    let mut v2015: u64 = v2014 as u64;
    let mut v2016: u64 = v2015 << 2 as u64;
    let mut v2017: u64 = v2016.wrapping_add(v1848);
    let mut v2018: u64 = temari_spc_identifier_read(v2017, 4 as u64);
    let mut v2019: u64 = v2013 ^ v2018;
    let mut v2020: u32 = v2019 as u32;
    let mut v2021: u32 = v1994 ^ v1972;
    let mut v2022: u32 = v2021 ^ v1979;
    let mut v2023: u32 = v2022 ^ v2020;
    let mut v2024: u64 = v2023 as u64;
    temari_spc_identifier_write(v38, 8 as u64, v2024);
    let mut v2026: u32 = (v1910 as u64 >> 16 as u64) as u32;
    let mut v2027: u32 =
        v2026 & 255u32;
    let mut v2028: u32 =
        v2027 ^ 132u32;
    let mut v2029: u32 = v2028 << 1 as u64;
    let mut v2030: u32 =
        v2029 & 316u32;
    let mut v2031: u32 = v2028.wrapping_add(1736075422u32);
    let mut v2032: u32 = v2031.wrapping_sub(v2030);
    let mut v2033: u32 =
        v2032 ^ 3060953990u32;
    let mut v2034: u32 = v2033 << 1 as u64;
    let mut v2035: u32 =
        v2034 & 2148548132u32;
    let mut v2036: u32 = v2033.wrapping_add(4007403282u32);
    let mut v2037: u32 = v2036.wrapping_sub(v2035);
    let mut v2038: u32 =
        v2037 ^ 1070859396u32;
    let mut v2039: u64 = v2038 as u64;
    let mut v2040: u64 = v2039 << 2 as u64;
    let mut v2041: u64 = v2040.wrapping_add(v1763);
    let mut v2042: u64 = temari_spc_identifier_read(v2041, 4 as u64);
    let mut v2043: u32 = v2042 as u32;
    let mut v2044: u64 = v2042 << 3 as u64;
    let mut v2045: u64 = v2044 & (4294967288 as u64);
    let mut v2046: u64 = v2045 ^ (3926082464 as u64);
    let mut v2047: u64 = v2046 << 1 as u64;
    let mut v2048: u64 = v2047 & (3925188480 as u64);
    let mut v2049: u64 = v2046.wrapping_sub(v2048);
    let mut v2050: u32 = v2049 as u32;
    let mut v2051: u32 = v2050.wrapping_add(1962594240u32);
    let mut v2052: u32 =
        v2043 ^ 46110603u32;
    let mut v2053: u32 = v2052 << 1 as u64;
    let mut v2054: u32 =
        v2053.wrapping_add(2u32);
    let mut v2055: u32 =
        v2054 & 889088466u32;
    let mut v2056: u32 = v2052.wrapping_add(444544234u32);
    let mut v2057: u32 = v2056.wrapping_sub(v2055);
    let mut v2058: u32 =
        v2051 ^ 1962594240u32;
    let mut v2059: u32 = v2051 ^ v2043;
    let mut v2060: u32 =
        v2059 ^ 1984256075u32;
    let mut v2061: u32 = v2060.wrapping_add(v2058);
    let mut v2062: u32 = v2061 << 1 as u64;
    let mut v2063: u32 =
        v2062.wrapping_add(2u32);
    let mut v2064: u32 =
        v2063 & 2164944914u32;
    let mut v2065: u32 = v2061.wrapping_add(1082472458u32);
    let mut v2066: u32 = v2065.wrapping_sub(v2064);
    let mut v2067: u32 = v2057 ^ v2066;
    let mut v2068: u32 = v2067 ^ v2043;
    let mut v2069: u32 =
        v2068 ^ 2814010516u32;
    let mut v2070: u32 = v2069.wrapping_add(v2058);
    let mut v2071: u64 = temari_spc_identifier_read(v1865, 8 as u64);
    let mut v2072: u32 = v2071 as u32;
    let mut v2073: u32 =
        v2072 ^ 227u32;
    let mut v2074: u32 = v2073 << 1 as u64;
    let mut v2075: u32 =
        v2074 & 4294967254u32;
    let mut v2076: u32 = v2073.wrapping_add(279819755u32);
    let mut v2077: u32 = v2076.wrapping_sub(v2075);
    let mut v2078: u32 =
        v2077 ^ 11373931u32;
    let mut v2079: u32 = v2078 << 1 as u64;
    let mut v2080: u32 =
        v2079 & 8086u32;
    let mut v2081: u32 = v2078.wrapping_add(1846939595u32);
    let mut v2082: u32 = v2081.wrapping_sub(v2080);
    let mut v2083: u32 =
        v1722 ^ 232u32;
    let mut v2084: u32 = v2083 << 1 as u64;
    let mut v2085: u32 =
        v2084 & 202u32;
    let mut v2086: u32 = v2083.wrapping_add(921109349u32);
    let mut v2087: u32 = v2086.wrapping_sub(v2085);
    let mut v2088: u32 =
        v2087 ^ 334561632u32;
    let mut v2089: u32 = v2088 << 1 as u64;
    let mut v2090: u32 =
        v2089 & 1032604u32;
    let mut v2091: u32 = v2088.wrapping_add(175104206u32);
    let mut v2092: u32 = v2091.wrapping_sub(v2090);
    let mut v2093: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v2094: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v2095: u64 =
        v2094.wrapping_add(18446744072999766329 as u64);
    let mut v2096: u64 = v2093 << 2 as u64;
    let mut v2097: u64 = v2096 & (17179869180 as u64);
    let mut v2098: u64 = v2097 ^ (184 as u64);
    let mut v2099: u64 = v2098.wrapping_add(v2095);
    let mut v2100: u64 = temari_spc_identifier_read(v2099, 4 as u64);
    let mut v2101: u32 =
        v2082 ^ 2115385319u32;
    let mut v2102: u64 = v2101 as u64;
    let mut v2103: u64 = v2102 << 2 as u64;
    let mut v2104: u64 = v2103.wrapping_add(v2009);
    let mut v2105: u64 = temari_spc_identifier_read(v2104, 4 as u64);
    let mut v2106: u32 =
        v2092 ^ 796516887u32;
    let mut v2107: u64 = v2106 as u64;
    let mut v2108: u64 = v2107 << 2 as u64;
    let mut v2109: u64 = v1848.wrapping_add(v2108);
    let mut v2110: u64 = temari_spc_identifier_read(v2109, 4 as u64);
    let mut v2111: u32 =
        v2070 ^ 2013231087u32;
    let mut v2112: u32 = v2070 << 1 as u64;
    let mut v2113: u32 =
        v2112 & 1878978526u32;
    let mut v2114: u32 = v2113.wrapping_add(v2111);
    let mut v2115: u32 = v2114 << 2 as u64;
    let mut v2116: u32 = v2115.wrapping_add(537010244u32);
    let mut v2117: u32 = v2114 << 1 as u64;
    let mut v2118: u32 =
        v2116 & 1086769200u32;
    let mut v2119: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v2120: u64 = v2100 ^ v2105;
    let mut v2121: u64 = v2120 ^ v2110;
    let mut v2122: u64 = v2121 ^ v2119;
    let mut v2123: u64 = v2122 ^ v2042;
    let mut v2124: u32 = v2123 as u32;
    let mut v2125: u32 = v2117.wrapping_add(811889722u32);
    let mut v2126: u32 = v2125.wrapping_sub(v2118);
    let mut v2127: u32 = v2126 ^ v2124;
    let mut v2128: u64 = v2127 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v2128);
    let mut v2130: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v2131: u64 = v2130 << 1 as u64;
    let mut v2132: u64 = v2131 & (4294967294 as u64);
    let mut v2133: u64 = v2132 ^ (4202746088 as u64);
    let mut v2134: u64 = v2133 << 1 as u64;
    let mut v2135: u64 = v2134 & (977826032 as u64);
    let mut v2136: u64 = v2133.wrapping_sub(v2135);
    let mut v2137: u32 = v2136 as u32;
    let mut v2138: u32 = v2137.wrapping_add(488913017u32);
    let mut v2139: u32 =
        v1946 ^ 254u32;
    let mut v2140: u32 = v2139 << 1 as u64;
    let mut v2141: u32 =
        v2140 & 152u32;
    let mut v2142: u32 = v2139.wrapping_add(1699941452u32);
    let mut v2143: u32 = v2142.wrapping_sub(v2141);
    let mut v2144: u32 =
        v2143 ^ 725716040u32;
    let mut v2145: u32 = v2144 << 1 as u64;
    let mut v2146: u32 =
        v2145 & 2552302230u32;
    let mut v2147: u32 = v2144.wrapping_sub(v2146);
    let mut v2148: u32 = v2147.wrapping_add(1819839819u32);
    let mut v2149: u32 =
        v1946 ^ 155u32;
    let mut v2150: u32 = v2149 << 1 as u64;
    let mut v2151: u32 =
        v2150 & 70u32;
    let mut v2152: u32 = v2149.wrapping_add(183253795u32);
    let mut v2153: u32 = v2152.wrapping_sub(v2151);
    let mut v2154: u32 =
        v2153 ^ 2432512620u32;
    let mut v2155: u32 = v2154 << 1 as u64;
    let mut v2156: u32 =
        v2155 & 603983820u32;
    let mut v2157: u32 = v2154.wrapping_add(1923512294u32);
    let mut v2158: u32 = v2157.wrapping_sub(v2156);
    let mut v2159: u64 = temari_spc_identifier_read(v1522, 8 as u64);
    let mut v2160: u32 = v2159 as u32;
    let mut v2161: u32 =
        v2160 ^ 88u32;
    let mut v2162: u32 = v2161 << 1 as u64;
    let mut v2163: u32 =
        v2162 & 184u32;
    let mut v2164: u32 = v2161.wrapping_add(73652316u32);
    let mut v2165: u32 = v2164.wrapping_sub(v2163);
    let mut v2166: u32 =
        v2165 ^ 29562938u32;
    let mut v2167: u32 = v2166 << 1 as u64;
    let mut v2168: u32 =
        v2167 & 188751060u32;
    let mut v2169: u32 = v2166.wrapping_add(771108458u32);
    let mut v2170: u32 = v2169.wrapping_sub(v2168);
    let mut v2171: u32 =
        v2148 & 2692024574u32;
    let mut v2172: u32 =
        v2171 ^ 4456570u32;
    let mut v2173: u32 = v2172 << 1 as u64;
    let mut v2174: u32 =
        v2173 & 6820164u32;
    let mut v2175: u32 = v2172.wrapping_add(3527188130u32);
    let mut v2176: u32 = v2175.wrapping_sub(v2174);
    let mut v2177: u32 =
        v2176 ^ 1346215074u32;
    let mut v2178: u32 = v2177 << 1 as u64;
    let mut v2179: u32 =
        v2178 & 1094964792u32;
    let mut v2180: u32 = v2177.wrapping_add(614592284u32);
    let mut v2181: u32 = v2180.wrapping_sub(v2179);
    let mut v2182: u32 =
        v2158 ^ 3904339495u32;
    let mut v2183: u64 = v2182 as u64;
    let mut v2184: u64 = v2183 << 2 as u64;
    let mut v2185: u64 = v2184.wrapping_add(v1848);
    let mut v2186: u64 = temari_spc_identifier_read(v2185, 4 as u64);
    let mut v2187: u32 = v2186 as u32;
    let mut v2188: u32 =
        v2187 & 3178585342u32;
    let mut v2189: u32 =
        v2188 ^ 2638300294u32;
    let mut v2190: u32 = v2189 << 1 as u64;
    let mut v2191: u32 =
        v2190 & 4337908u32;
    let mut v2192: u32 = v2189.wrapping_add(44153467u32);
    let mut v2193: u32 = v2192.wrapping_sub(v2191);
    let mut v2194: u32 =
        v2193 ^ 9480802u32;
    let mut v2195: u32 = v2194 << 1 as u64;
    let mut v2196: u32 =
        v2195 & 2847432590u32;
    let mut v2197: u32 = v2194.wrapping_add(3571199943u32);
    let mut v2198: u32 = v2197.wrapping_sub(v2196);
    let mut v2199: u32 =
        v2148 & 8954113u32;
    let mut v2200: u32 =
        v2199 ^ 33025u32;
    let mut v2201: u32 = v2200 << 1 as u64;
    let mut v2202: u32 =
        v2201 & 82434u32;
    let mut v2203: u32 = v2200.wrapping_add(2872225769u32);
    let mut v2204: u32 = v2203.wrapping_sub(v2202);
    let mut v2205: u32 =
        v2204 ^ 1630977799u32;
    let mut v2206: u32 = v2205 << 1 as u64;
    let mut v2207: u32 =
        v2206 & 286849116u32;
    let mut v2208: u32 = v2205.wrapping_add(480017470u32);
    let mut v2209: u32 = v2208.wrapping_sub(v2207);
    let mut v2210: u32 =
        v2187 & 1082138881u32;
    let mut v2211: u32 =
        v2210 ^ 1073741824u32;
    let mut v2212: u32 = v2187 << 1 as u64;
    let mut v2213: u32 =
        v2212 & 16384u32;
    let mut v2214: u32 = v2211.wrapping_sub(v2213);
    let mut v2215: u32 = v2214.wrapping_add(156853896u32);
    let mut v2216: u32 =
        v2215 ^ 23934088u32;
    let mut v2217: u32 = v2216 << 1 as u64;
    let mut v2218: u32 =
        v2217 & 2152343040u32;
    let mut v2219: u32 = v2216.wrapping_add(1735334674u32);
    let mut v2220: u32 = v2219.wrapping_sub(v2218);
    let mut v2221: u32 =
        v2209 ^ 3591917009u32;
    let mut v2222: u32 = v2181 ^ v2198;
    let mut v2223: u32 =
        v2222 ^ 1080937118u32;
    let mut v2224: u32 = v2223 | v2221;
    let mut v2225: u32 = v2224 << 1 as u64;
    let mut v2226: u32 =
        v2225 & 1420404330u32;
    let mut v2227: u32 = v2224.wrapping_sub(v2226);
    let mut v2228: u32 = v2227.wrapping_add(710202165u32);
    let mut v2229: u32 =
        v2228 & 765486355u32;
    let mut v2230: u32 =
        v2229 ^ 220210179u32;
    let mut v2231: u32 = v2230 << 1 as u64;
    let mut v2232: u32 =
        v2231 & 1509949952u32;
    let mut v2233: u32 = v2230.wrapping_add(1024725480u32);
    let mut v2234: u32 = v2233.wrapping_sub(v2232);
    let mut v2235: u32 =
        v2234 ^ 439114230u32;
    let mut v2236: u32 = v2235 << 1 as u64;
    let mut v2237: u32 =
        v2236 & 141608470u32;
    let mut v2238: u32 = v2235.wrapping_add(70935371u32);
    let mut v2239: u32 = v2238.wrapping_sub(v2237);
    let mut v2240: u32 =
        v2228 & 2422053100u32;
    let mut v2241: u32 =
        v2240 ^ 2152798316u32;
    let mut v2242: u32 = v2241 << 1 as u64;
    let mut v2243: u32 =
        v2242 & 9044168u32;
    let mut v2244: u32 = v2241.wrapping_add(199565430u32);
    let mut v2245: u32 = v2244.wrapping_sub(v2243);
    let mut v2246: u32 =
        v2245 ^ 65019966u32;
    let mut v2247: u32 = v2246 << 1 as u64;
    let mut v2248: u32 =
        v2247 & 284767296u32;
    let mut v2249: u32 = v2246.wrapping_add(142383651u32);
    let mut v2250: u32 = v2249.wrapping_sub(v2248);
    let mut v2251: u32 =
        v2187 & 34243072u32;
    let mut v2252: u32 =
        v2251 ^ 655360u32;
    let mut v2253: u32 = v2252 << 1 as u64;
    let mut v2254: u32 =
        v2253 & 68158464u32;
    let mut v2255: u32 = v2252.wrapping_add(1003055102u32);
    let mut v2256: u32 = v2255.wrapping_sub(v2254);
    let mut v2257: u32 =
        v2256 ^ 442461610u32;
    let mut v2258: u32 = v2257 << 1 as u64;
    let mut v2259: u32 =
        v2258 & 1272972320u32;
    let mut v2260: u32 = v2257.wrapping_add(636502715u32);
    let mut v2261: u32 = v2260.wrapping_sub(v2259);
    let mut v2262: u32 = v2261 ^ v2250;
    let mut v2263: u32 =
        v2262 ^ 2249251020u32;
    let mut v2264: u32 = v2220 ^ v2239;
    let mut v2265: u32 =
        v2264 ^ 1777936213u32;
    let mut v2266: u32 = v2265 | v2263;
    let mut v2267: u32 = v2266 << 1 as u64;
    let mut v2268: u32 =
        v2267 & 3006427600u32;
    let mut v2269: u32 = v2266.wrapping_add(1503213800u32);
    let mut v2270: u32 = v2269.wrapping_sub(v2268);
    let mut v2271: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v2272: u64 = v2271 << 2 as u64;
    let mut v2273: u64 = v2272 & (17179869180 as u64);
    let mut v2274: u64 = v2273 ^ (264 as u64);
    let mut v2275: u64 = v2274.wrapping_add(v2095);
    let mut v2276: u64 = temari_spc_identifier_read(v2275, 4 as u64);
    let mut v2277: u32 =
        v2170 ^ 676785744u32;
    let mut v2278: u64 = v2277 as u64;
    let mut v2279: u64 = v2278 << 2 as u64;
    let mut v2280: u64 = v2279.wrapping_add(v2009);
    let mut v2281: u64 = temari_spc_identifier_read(v2280, 4 as u64);
    let mut v2282: u64 = v2276 ^ v2281;
    let mut v2283: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v2284: u64 = temari_spc_identifier_read(v595, 4 as u64);
    let mut v2285: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v2286: u64 =
        v2285.wrapping_add(18446744072643986006 as u64);
    let mut v2287: u64 = v2284 >> 14 as u64;
    let mut v2288: u64 = v2287 & (1020 as u64);
    let mut v2289: u64 = v2288 ^ (448 as u64);
    let mut v2290: u64 = v2289.wrapping_add(v2286);
    let mut v2291: u64 = temari_spc_identifier_read(v2290, 4 as u64);
    let mut v2292: u32 = v2291 as u32;
    let mut v2293: u32 = v2292 << 3 as u64;
    let mut v2294: u32 =
        v2293 ^ 3926082464u32;
    let mut v2295: u32 = v2294 << 1 as u64;
    let mut v2296: u32 =
        v2295 & 132092080u32;
    let mut v2297: u32 = v2294.wrapping_sub(v2296);
    let mut v2298: u32 = v2297.wrapping_add(66046041u32);
    let mut v2299: u32 =
        v2298 ^ 66046041u32;
    let mut v2300: u32 = v2298 ^ v2292;
    let mut v2301: u32 =
        v2300 ^ 22044626u32;
    let mut v2302: u32 = v2301.wrapping_add(v2299);
    let mut v2303: u32 = v2302 << 1 as u64;
    let mut v2304: u32 =
        v2303.wrapping_add(2u32);
    let mut v2305: u32 =
        v2304 & 1869228614u32;
    let mut v2306: u32 =
        v2292 ^ 46110603u32;
    let mut v2307: u32 = v2306 << 1 as u64;
    let mut v2308: u32 =
        v2307.wrapping_add(2u32);
    let mut v2309: u32 =
        v2308 & 2477644458u32;
    let mut v2310: u32 = v2306.wrapping_add(1238822230u32);
    let mut v2311: u32 = v2310.wrapping_sub(v2309);
    let mut v2312: u32 = v2302.wrapping_add(934614308u32);
    let mut v2313: u32 = v2312.wrapping_sub(v2305);
    let mut v2314: u32 = v2311 ^ v2313;
    let mut v2315: u32 = v2314 ^ v2292;
    let mut v2316: u32 =
        v2315 ^ 2200145922u32;
    let mut v2317: u32 = v2316.wrapping_add(v2299);
    let mut v2318: u32 =
        v2317 ^ 1052244863u32;
    let mut v2319: u32 = v2317 << 1 as u64;
    let mut v2320: u32 =
        v2319 & 2104489726u32;
    let mut v2321: u32 = v2320.wrapping_add(v2318);
    let mut v2322: u32 = v2321 << 2 as u64;
    let mut v2323: u32 = v2322.wrapping_add(85987844u32);
    let mut v2324: u32 = v2321 << 1 as u64;
    let mut v2325: u32 =
        v2323 & 1070684036u32;
    let mut v2326: u32 =
        v1952 ^ 205u32;
    let mut v2327: u32 = v2326 << 1 as u64;
    let mut v2328: u32 =
        v2327 & 192u32;
    let mut v2329: u32 = v2326.wrapping_add(124059488u32);
    let mut v2330: u32 = v2329.wrapping_sub(v2328);
    let mut v2331: u32 =
        v2330 ^ 56679008u32;
    let mut v2332: u32 = v2331 << 1 as u64;
    let mut v2333: u32 =
        v2332 & 329618u32;
    let mut v2334: u32 = v2331.wrapping_sub(v2333);
    let mut v2335: u32 = v2334.wrapping_add(1210221513u32);
    let mut v2336: u64 = temari_spc_identifier_read(v704, 8 as u64);
    let mut v2337: u32 = v2336 as u32;
    let mut v2338: u32 = v2337.wrapping_add(31971360u32);
    let mut v2339: u32 =
        v2338 ^ 2595118u32;
    let mut v2340: u32 = v2339 << 1 as u64;
    let mut v2341: u32 =
        v2340 & 50372482u32;
    let mut v2342: u32 = v2339.wrapping_add(95604673u32);
    let mut v2343: u32 = v2342.wrapping_sub(v2341);
    let mut v2344: u32 =
        v1960 ^ 217502562u32;
    let mut v2345: u32 = v2344 << 1 as u64;
    let mut v2346: u32 =
        v2345 & 1075846330u32;
    let mut v2347: u32 = v2344.wrapping_add(853372509u32);
    let mut v2348: u32 = v2347.wrapping_sub(v2346);
    let mut v2349: u32 =
        v2335 & 3221225361u32;
    let mut v2350: u32 =
        v2349 ^ 203859695u32;
    let mut v2351: u32 = v2350 << 1 as u64;
    let mut v2352: u32 =
        v2351 & 1662416384u32;
    let mut v2353: u32 =
        v2352 ^ 4294967223u32;
    let mut v2354: u32 = v2350.wrapping_add(831208229u32);
    let mut v2355: u32 = v2354.wrapping_add(v2353);
    let mut v2356: u64 = temari_spc_identifier_read(v338, 4 as u64);
    let mut v2357: u32 = v2356 as u32;
    let mut v2358: u32 = (v2357 as u64 >> 24 as u64) as u32;
    let mut v2359: u32 = v2324.wrapping_add(2725819589u32);
    let mut v2360: u32 = v2359.wrapping_sub(v2325);
    let mut v2361: u32 = v2358 << 2 as u64;
    let mut v2362: u32 =
        v2361 ^ 808u32;
    let mut v2363: u64 = v2362 as u64;
    let mut v2364: u64 = v2095.wrapping_add(v2363);
    let mut v2365: u64 = temari_spc_identifier_read(v2364, 4 as u64);
    let mut v2366: u32 =
        v2343 ^ 74616509u32;
    let mut v2367: u64 = v2366 as u64;
    let mut v2368: u64 = v2367 << 2 as u64;
    let mut v2369: u64 = v2368.wrapping_add(v2009);
    let mut v2370: u64 = temari_spc_identifier_read(v2369, 4 as u64);
    let mut v2371: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v2372: u64 = v2371 & (4294967295 as u64);
    let mut v2373: u64 = v2372 ^ (3435943302 as u64);
    temari_spc_identifier_write(v356, 4 as u64, v2373);
    let mut v2375: u32 = v2348 ^ v2355;
    let mut v2376: u32 =
        v2375 ^ 591814232u32;
    let mut v2377: u64 = v2376 as u64;
    let mut v2378: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v2379: u64 = v2377 << 2 as u64;
    let mut v2380: u64 =
        v2379.wrapping_add(18446744072154471970 as u64);
    let mut v2381: u64 = v2380.wrapping_add(v2378);
    let mut v2382: u64 = temari_spc_identifier_read(v2381, 4 as u64);
    let mut v2383: u64 = v2365 ^ v2370;
    let mut v2384: u64 = v2383 ^ v2382;
    let mut v2385: u64 = v2384 ^ v2291;
    let mut v2386: u32 = v2385 as u32;
    let mut v2387: u64 = v2282 ^ v2283;
    let mut v2388: u64 = v2387 ^ v2130;
    let mut v2389: u32 = v2388 as u32;
    let mut v2390: u32 = v2138 ^ v2389;
    let mut v2391: u32 = v2390 ^ v2270;
    let mut v2392: u64 = v2391 as u64;
    let mut v2393: u32 = v2360 ^ v2386;
    let mut v2394: u32 = v2393 ^ v2358;
    let mut v2395: u32 = v2394 ^ v2335;
    let mut v2396: u32 = v2373 as u32;
    let mut v2397: u32 = (v2396 as u64 >> 16 as u64) as u32;
    let mut v2398: u32 =
        v2397 & 255u32;
    let mut v2399: u32 =
        v2398 ^ 172u32;
    let mut v2400: u32 = v2399 << 1 as u64;
    let mut v2401: u32 =
        v2400 & 228u32;
    let mut v2402: u32 = v2399.wrapping_add(10850162u32);
    let mut v2403: u32 = v2402.wrapping_sub(v2401);
    let mut v2404: u32 =
        v2403 ^ 53913467u32;
    let mut v2405: u32 = v2404 << 1 as u64;
    let mut v2406: u32 =
        v2405 & 52720762u32;
    let mut v2407: u32 = v2404.wrapping_add(1106393661u32);
    let mut v2408: u32 = v2407.wrapping_sub(v2406);
    let mut v2409: u32 =
        v2408 ^ 1113657856u32;
    let mut v2410: u64 = v2409 as u64;
    let mut v2411: u64 = v2410 << 2 as u64;
    let mut v2412: u64 = v2411.wrapping_add(v2286);
    let mut v2413: u64 = temari_spc_identifier_read(v2412, 4 as u64);
    let mut v2414: u32 = (v2391 as u64 >> 8 as u64) as u32;
    let mut v2415: u32 =
        v2414 & 255u32;
    let mut v2416: u32 =
        v2415 ^ 2008940392u32;
    let mut v2417: u32 = v2415 << 1 as u64;
    let mut v2418: u32 =
        v2417 ^ 302u32;
    let mut v2419: u32 = v2414 << 1 as u64;
    let mut v2420: u32 =
        v2419 ^ 28541742u32;
    let mut v2421: u32 = v2420 << 1 as u64;
    let mut v2422: u32 =
        v2421 & 408u32;
    let mut v2423: u32 = v2420.wrapping_sub(v2422);
    let mut v2424: u32 =
        v2423.wrapping_add(461u32);
    let mut v2425: u32 =
        v2424 & 270u32;
    let mut v2426: u32 =
        v2425 ^ 3649153313u32;
    let mut v2427: u32 = v2423 << 1 as u64;
    let mut v2428: u32 =
        v2427.wrapping_add(922u32);
    let mut v2429: u32 =
        v2428 & 516u32;
    let mut v2430: u32 =
        v2429 ^ 4294966783u32;
    let mut v2431: u32 = v2416.wrapping_add(2931841116u32);
    let mut v2432: u32 = v2431.wrapping_add(v2418);
    let mut v2433: u32 = v2432.wrapping_add(v2426);
    let mut v2434: u32 = v2433.wrapping_add(v2430);
    let mut v2435: u64 = v2434 as u64;
    let mut v2436: u64 = temari_spc_identifier_read(v38, 8 as u64);
    let mut v2437: u32 = v2436 as u32;
    let mut v2438: u32 = (v2437 as u64 >> 24 as u64) as u32;
    let mut v2439: u64 = v2435 << 2 as u64;
    let mut v2440: u64 = v2439.wrapping_add(v2009);
    let mut v2441: u64 = temari_spc_identifier_read(v2440, 4 as u64);
    let mut v2442: u32 = v2438 << 2 as u64;
    let mut v2443: u32 =
        v2442 ^ 436u32;
    let mut v2444: u64 = v2443 as u64;
    let mut v2445: u64 = v2095.wrapping_add(v2444);
    let mut v2446: u64 = temari_spc_identifier_read(v2445, 4 as u64);
    let mut v2447: u32 =
        v2395 & 255u32;
    let mut v2448: u32 =
        v2447 ^ 142u32;
    let mut v2449: u32 = v2448 << 1 as u64;
    let mut v2450: u32 =
        v2449 & 190u32;
    let mut v2451: u32 = v2448.wrapping_add(1453203295u32);
    let mut v2452: u32 = v2451.wrapping_sub(v2450);
    let mut v2453: u32 =
        v2452 ^ 245010335u32;
    let mut v2454: u32 = v2453 << 1 as u64;
    let mut v2455: u32 =
        v2454 & 2685314804u32;
    let mut v2456: u32 = v2453.wrapping_add(1908888442u32);
    let mut v2457: u32 = v2456.wrapping_sub(v2455);
    let mut v2458: u32 =
        v2394 ^ 3012852873u32;
    let mut v2459: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v2460: u32 = v2459 as u32;
    let mut v2461: u32 = (v2460 as u64 >> 24 as u64) as u32;
    temari_spc_identifier_write(v245, 4 as u64, v2392);
    let mut v2463: u32 = (v2458 as u64 >> 24 as u64) as u32;
    let mut v2464: u64 = v2463 as u64;
    temari_spc_identifier_write(v593, 4 as u64, v2464);
    let mut v2466: u32 =
        v2461 ^ 141u32;
    let mut v2467: u64 = v2466 as u64;
    temari_spc_identifier_write(v735, 8 as u64, v2467);
    let mut v2469: u32 =
        v2457 ^ 700695371u32;
    let mut v2470: u64 = v2469 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v2470);
    let mut v2472: u64 = v2446 ^ v2441;
    let mut v2473: u32 = v2472 as u32;
    let mut v2474: u32 =
        v2473 & 268435456u32;
    let mut v2475: u32 =
        v2474.wrapping_mul(3u32);
    let mut v2476: u32 =
        v2475 ^ 1610317811u32;
    let mut v2477: u32 = v2476.wrapping_add(4222084447u32);
    let mut v2478: u32 = v2476.wrapping_add(2684649485u32);
    let mut v2479: u64 = v2413 << 1 as u64;
    let mut v2480: u64 = v2479 & (4294967294 as u64);
    let mut v2481: u64 = v2480 ^ (4202746088 as u64);
    let mut v2482: u64 = v2481 << 1 as u64;
    let mut v2483: u64 = v2482 & (1692510888 as u64);
    let mut v2484: u64 = v2481.wrapping_sub(v2483);
    let mut v2485: u32 = v2484 as u32;
    let mut v2486: u32 = v2485.wrapping_add(846255445u32);
    let mut v2487: u32 = v2413 as u32;
    let mut v2488: u32 = v2486 ^ v2487;
    let mut v2489: u64 = v2413 << 4 as u64;
    let mut v2490: u64 = v2489 & (4294967280 as u64);
    let mut v2491: u64 = v2490 ^ (3557197632 as u64);
    let mut v2492: u64 = v2491 << 1 as u64;
    let mut v2493: u64 = v2492 & (2594262336 as u64);
    let mut v2494: u64 = v2491.wrapping_sub(v2493);
    let mut v2495: u32 = v2494 as u32;
    let mut v2496: u32 = v2495.wrapping_add(1297131172u32);
    let mut v2497: u32 = v2488 ^ v2496;
    let mut v2498: u32 =
        v2497 ^ 2147483648u32;
    let mut v2499: u32 = v2498 & v2478;
    let mut v2500: u32 = v2499 << 1 as u64;
    let mut v2501: u32 =
        v2500 & 3502687500u32;
    let mut v2502: u8 = ((v2499 == v2501) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v2503: u32 = 3147752773u32.wrapping_sub(v2476);
    let mut v2504: u32 =
        v2447 ^ 239u32;
    let mut v2505: u32 = v2504 << 1 as u64;
    let mut v2506: u32 =
        v2505 & 10u32;
    let mut v2507: u32 = v2504.wrapping_add(267805957u32);
    let mut v2508: u32 = v2507.wrapping_sub(v2506);
    let mut v2509: u32 =
        v2508 ^ 1727982860u32;
    let mut v2510: u32 = v2509 << 1 as u64;
    let mut v2511: u32 =
        v2510 & 2449480456u32;
    let mut v2512: u32 = (v2391 as u64 >> 24 as u64) as u32;
    let mut v2513: u32 = if v2502 as ::core::ffi::c_int != 0 {
        v2477
    } else {
        v2503
    };
    let mut v2514: u32 =
        v2473 & 4026531839u32;
    let mut v2515: u32 = (v2458 as u64 >> 8 as u64) as u32;
    let mut v2516: u32 =
        v2515 & 255u32;
    let mut v2517: u64 = v2516 as u64;
    temari_spc_identifier_write(v595, 8 as u64, v2517);
    let mut v2519: u32 = (v2458 as u64 >> 16 as u64) as u32;
    let mut v2520: u32 =
        v2519 & 255u32;
    let mut v2521: u32 = (v2391 as u64 >> 16 as u64) as u32;
    let mut v2522: u32 =
        v2521 & 255u32;
    let mut v2523: u32 =
        v2522 ^ 141u32;
    let mut v2524: u32 = v2523 << 1 as u64;
    let mut v2525: u32 =
        v2524 & 400u32;
    let mut v2526: u32 = v2523.wrapping_add(4123300552u32);
    let mut v2527: u32 = v2526.wrapping_sub(v2525);
    let mut v2528: u32 =
        v2527 ^ 904041160u32;
    let mut v2529: u32 = v2528 << 1 as u64;
    let mut v2530: u32 =
        v2529 & 2148270124u32;
    let mut v2531: u32 = v2528.wrapping_add(3344386070u32);
    let mut v2532: u32 = v2531.wrapping_sub(v2530);
    let mut v2533: u32 =
        v2532 ^ 124864580u32;
    let mut v2534: u64 = v2533 as u64;
    let mut v2535: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v2536: u64 =
        v2535.wrapping_add(18446744072643986006 as u64);
    let mut v2537: u64 = v2534 << 2 as u64;
    let mut v2538: u64 = v2536.wrapping_add(v2537);
    let mut v2539: u64 = temari_spc_identifier_read(v2538, 4 as u64);
    let mut v2540: u32 = v2539 as u32;
    let mut v2541: u32 = v2540 << 4 as u64;
    let mut v2542: u32 =
        v2541 ^ 3557197632u32;
    let mut v2543: u32 = v2542 << 1 as u64;
    let mut v2544: u32 =
        v2543 & 426686656u32;
    let mut v2545: u32 = v2542.wrapping_add(213343343u32);
    let mut v2546: u32 = v2545.wrapping_sub(v2544);
    let mut v2547: u32 = v2546 ^ v2461;
    let mut v2548: u64 = v2547 as u64;
    temari_spc_identifier_write(v704, 4 as u64, v2548);
    let mut v2550: u32 = v2509.wrapping_add(1292336516u32);
    let mut v2551: u32 = v2550.wrapping_sub(v2511);
    let mut v2552: u32 =
        v2497 ^ 2187336581u32;
    let mut v2553: u64 = temari_spc_identifier_read(v38, 8 as u64);
    let mut v2554: u32 = v2553 as u32;
    let mut v2555: u32 =
        v2554 & 255u32;
    let mut v2556: u32 = (v2554 as u64 >> 8 as u64) as u32;
    let mut v2557: u32 =
        v2556 & 255u32;
    let mut v2558: u64 = v2553 >> 16 as u64;
    let mut v2559: u64 = v2558 & (255 as u64);
    let mut v2560: u32 = v2552.wrapping_add(2757532334u32);
    let mut v2561: u32 = v2560.wrapping_add(v2513);
    let mut v2562: u32 = v2561 << 1 as u64;
    let mut v2563: u32 =
        v2562 & 3102025666u32;
    let mut v2564: u32 = v2438 ^ v2514;
    let mut v2565: u32 =
        v2564 ^ 2745541761u32;
    let mut v2566: u32 = v2565 << 1 as u64;
    let mut v2567: u32 =
        v2566 & 1310010906u32;
    let mut v2568: u32 = v2565.wrapping_add(655005453u32);
    let mut v2569: u32 = v2568.wrapping_sub(v2567);
    let mut v2570: u32 =
        v2569 ^ 84055821u32;
    let mut v2571: u32 = v2570 << 1 as u64;
    let mut v2572: u32 =
        v2571 & 1444178384u32;
    let mut v2573: u32 = v2570.wrapping_add(722089192u32);
    let mut v2574: u32 = v2573.wrapping_sub(v2572);
    let mut v2575: u32 = v2561.wrapping_add(1551012833u32);
    let mut v2576: u32 = v2575.wrapping_sub(v2563);
    let mut v2577: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v2578: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v2579: u64 =
        v2577.wrapping_add(18446744072154471970 as u64);
    let mut v2580: u64 = v2578 << 2 as u64;
    let mut v2581: u64 = v2580.wrapping_add(v2579);
    let mut v2582: u64 = temari_spc_identifier_read(v2581, 4 as u64);
    let mut v2583: u32 = v2582 as u32;
    let mut v2584: u32 = v2574 ^ v2583;
    let mut v2585: u32 = v2584 ^ v2576;
    let mut v2586: u32 = v2585 ^ v2551;
    let mut v2587: u64 = v2586 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v2587);
    let mut v2589: u64 = v2539 << 1 as u64;
    let mut v2590: u64 = v2589 & (4294967294 as u64);
    let mut v2591: u64 = v2590 ^ (4202746088 as u64);
    let mut v2592: u64 = v2591 << 1 as u64;
    let mut v2593: u64 = v2592 & (18713448 as u64);
    let mut v2594: u64 = v2591.wrapping_sub(v2593);
    let mut v2595: u32 = v2594 as u32;
    let mut v2596: u32 = v2595.wrapping_add(9356725u32);
    let mut v2597: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v2598: u32 = v2597 as u32;
    let mut v2599: u32 =
        v2598 ^ 241u32;
    let mut v2600: u32 = v2599 << 1 as u64;
    let mut v2601: u32 =
        v2600 & 58u32;
    let mut v2602: u32 = v2599.wrapping_add(3307391005u32);
    let mut v2603: u32 = v2602.wrapping_sub(v2601);
    let mut v2604: u32 =
        v2603 ^ 1157759149u32;
    let mut v2605: u32 = v2604 << 1 as u64;
    let mut v2606: u32 =
        v2605 & 448u32;
    let mut v2607: u32 = v2604.wrapping_add(600121568u32);
    let mut v2608: u32 = v2607.wrapping_sub(v2606);
    let mut v2609: u32 =
        v2520 ^ 1u32;
    let mut v2610: u32 = v2609 << 1 as u64;
    let mut v2611: u32 =
        v2610 & 70u32;
    let mut v2612: u32 = v2609.wrapping_add(950099491u32);
    let mut v2613: u32 = v2612.wrapping_sub(v2611);
    let mut v2614: u32 =
        v2613 ^ 1554848419u32;
    let mut v2615: u32 = v2614 << 1 as u64;
    let mut v2616: u32 =
        v2615 & 2283274396u32;
    let mut v2617: u32 = v2614.wrapping_add(1177395278u32);
    let mut v2618: u32 = v2617.wrapping_sub(v2616);
    let mut v2619: u32 =
        v2555 ^ 16u32;
    let mut v2620: u32 = v2619 << 1 as u64;
    let mut v2621: u32 =
        v2620 & 98u32;
    let mut v2622: u32 = v2619.wrapping_add(894420529u32);
    let mut v2623: u32 = v2622.wrapping_sub(v2621);
    let mut v2624: u32 =
        v2623 ^ 386335794u32;
    let mut v2625: u32 = v2624 << 1 as u64;
    let mut v2626: u32 =
        v2625 & 1149273750u32;
    let mut v2627: u32 = v2624.wrapping_add(1928748875u32);
    let mut v2628: u32 = v2627.wrapping_sub(v2626);
    let mut v2629: u32 =
        v2555 ^ 106u32;
    let mut v2630: u32 = v2629 << 1 as u64;
    let mut v2631: u32 =
        v2630 & 472u32;
    let mut v2632: u32 = v2629.wrapping_add(38842092u32);
    let mut v2633: u32 = v2632.wrapping_sub(v2631);
    let mut v2634: u32 =
        v2633 ^ 5254843u32;
    let mut v2635: u32 = v2634 << 1 as u64;
    let mut v2636: u32 =
        v2635 & 67174870u32;
    let mut v2637: u32 = v2634.wrapping_add(100910315u32);
    let mut v2638: u32 = v2637.wrapping_sub(v2636);
    let mut v2639: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v2640: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v2641: u64 =
        v2639.wrapping_add(18446744072999766329 as u64);
    let mut v2642: u64 = v2640 << 2 as u64;
    let mut v2643: u64 = v2642.wrapping_add(v2641);
    let mut v2644: u64 = temari_spc_identifier_read(v2643, 4 as u64);
    let mut v2645: u32 =
        v2608 ^ 2749753516u32;
    let mut v2646: u64 = v2645 as u64;
    let mut v2647: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v2648: u64 =
        v2647.wrapping_add(18446744072051102318 as u64);
    let mut v2649: u64 = v2646 << 2 as u64;
    let mut v2650: u64 = v2649.wrapping_add(v2648);
    let mut v2651: u64 = temari_spc_identifier_read(v2650, 4 as u64);
    let mut v2652: u32 =
        v2638 ^ 67323127u32;
    let mut v2653: u64 = v2652 as u64;
    let mut v2654: u64 = v2653 << 2 as u64;
    let mut v2655: u64 = v2654.wrapping_add(v2579);
    let mut v2656: u64 = temari_spc_identifier_read(v2655, 4 as u64);
    let mut v2657: u64 = v2644 ^ v2651;
    let mut v2658: u64 = v2657 ^ v2656;
    let mut v2659: u64 = v2658 ^ v2539;
    let mut v2660: u32 = v2659 as u32;
    let mut v2661: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v2662: u32 = v2661 as u32;
    let mut v2663: u32 = v2628 ^ v2596;
    let mut v2664: u32 = v2663 ^ v2662;
    let mut v2665: u32 = v2664 ^ v2660;
    let mut v2666: u64 = v2665 as u64;
    temari_spc_identifier_write(v704, 4 as u64, v2666);
    let mut v2668: u32 = v2512 << 2 as u64;
    let mut v2669: u32 =
        v2668 ^ 912u32;
    let mut v2670: u64 = v2669 as u64;
    let mut v2671: u64 = v2641.wrapping_add(v2670);
    let mut v2672: u64 = temari_spc_identifier_read(v2671, 4 as u64);
    let mut v2673: u32 = v2672 as u32;
    let mut v2674: u32 = v2512 ^ v2673;
    let mut v2675: u32 =
        v2618 ^ 572646463u32;
    let mut v2676: u64 = v2675 as u64;
    let mut v2677: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v2678: u64 =
        v2677.wrapping_add(18446744072643986006 as u64);
    let mut v2679: u64 = v2676 << 2 as u64;
    let mut v2680: u64 = v2679.wrapping_add(v2678);
    let mut v2681: u64 = temari_spc_identifier_read(v2680, 4 as u64);
    let mut v2682: u32 = v2681 as u32;
    let mut v2683: u32 = v2682 << 1 as u64;
    let mut v2684: u32 =
        v2683 ^ 4202746088u32;
    let mut v2685: u32 = v2684 << 1 as u64;
    let mut v2686: u32 =
        v2685 & 2901014968u32;
    let mut v2687: u32 = v2684.wrapping_add(1450507484u32);
    let mut v2688: u32 = v2687.wrapping_sub(v2686);
    let mut v2689: u32 = v2682 << 4 as u64;
    let mut v2690: u32 =
        v2689 ^ 3557197632u32;
    let mut v2691: u32 = v2690 << 1 as u64;
    let mut v2692: u32 =
        v2691 & 2502097632u32;
    let mut v2693: u32 = v2690.wrapping_add(1251048824u32);
    let mut v2694: u32 = v2693.wrapping_sub(v2692);
    let mut v2695: u32 = v2694 ^ v2688;
    let mut v2696: u32 = v2695 ^ v2682;
    let mut v2697: u32 =
        v2696 ^ 509220399u32;
    let mut v2698: u32 = v2697 << 1 as u64;
    let mut v2699: u32 =
        v2698.wrapping_add(2u32);
    let mut v2700: u32 =
        v2699 & 2888185318u32;
    let mut v2701: u32 = v2697.wrapping_add(1444092660u32);
    let mut v2702: u32 = v2701.wrapping_sub(v2700);
    let mut v2703: u32 = v2674 ^ v2696;
    let mut v2704: u32 =
        v2703 ^ 3570338104u32;
    let mut v2705: u32 =
        v2704.wrapping_add(1u32);
    let mut v2706: u32 =
        v2705 ^ 4024303615u32;
    let mut v2707: u32 = v2705 << 1 as u64;
    let mut v2708: u32 =
        v2707 & 3753639934u32;
    let mut v2709: u32 =
        v2674 ^ 4101890240u32;
    let mut v2710: u32 = v2674 << 1 as u64;
    let mut v2711: u32 =
        v2710 & 2110914478u32;
    let mut v2712: u32 =
        v2711 ^ 352337454u32;
    let mut v2713: u32 = v2712.wrapping_add(v2709);
    let mut v2714: u32 = v2706.wrapping_add(v2713);
    let mut v2715: u32 = v2714.wrapping_add(v2708);
    let mut v2716: u32 = v2715 << 1 as u64;
    let mut v2717: u32 = v2716.wrapping_add(577896532u32);
    let mut v2718: u32 =
        v2717 & 766617910u32;
    let mut v2719: u32 =
        v2557 ^ 76u32;
    let mut v2720: u32 = v2719 << 1 as u64;
    let mut v2721: u32 =
        v2720 & 276u32;
    let mut v2722: u32 = v2719.wrapping_add(699369866u32);
    let mut v2723: u32 = v2722.wrapping_sub(v2721);
    let mut v2724: u32 =
        v2723 ^ 156862938u32;
    let mut v2725: u32 = v2724 << 1 as u64;
    let mut v2726: u32 =
        v2725 & 2362196u32;
    let mut v2727: u32 = v2724.wrapping_add(1142085034u32);
    let mut v2728: u32 = v2727.wrapping_sub(v2726);
    let mut v2729: u32 = v2715.wrapping_add(3893482693u32);
    let mut v2730: u32 = v2729.wrapping_sub(v2718);
    let mut v2731: u32 = v2702 ^ v2730;
    let mut v2732: u32 = v2731 ^ v2696;
    let mut v2733: u32 =
        v2732 ^ 2708350904u32;
    let mut v2734: u32 = v2733.wrapping_add(v2713);
    let mut v2735: u32 = v2734 << 1 as u64;
    let mut v2736: u32 = v2735.wrapping_add(36569170u32);
    let mut v2737: u32 =
        v2736 & 37957596u32;
    let mut v2738: u64 = temari_spc_identifier_read(v356, 1 as u64);
    let mut v2739: u32 = v2738 as u32;
    let mut v2740: u32 =
        v2739 & 255u32;
    let mut v2741: u32 =
        v2740 ^ 231u32;
    let mut v2742: u32 = v2741 << 1 as u64;
    let mut v2743: u32 =
        v2742 & 434u32;
    let mut v2744: u32 = v2741.wrapping_add(28113113u32);
    let mut v2745: u32 = v2744.wrapping_sub(v2743);
    let mut v2746: u32 =
        v2745 ^ 15720539u32;
    let mut v2747: u32 = v2746 << 1 as u64;
    let mut v2748: u32 =
        v2747 & 42083242u32;
    let mut v2749: u32 = v2746.wrapping_add(738005461u32);
    let mut v2750: u32 = v2749.wrapping_sub(v2748);
    let mut v2751: u32 =
        v2740 ^ 114u32;
    let mut v2752: u32 = v2751 << 1 as u64;
    let mut v2753: u32 =
        v2752 & 444u32;
    let mut v2754: u32 = v2751.wrapping_add(3980103902u32);
    let mut v2755: u32 = v2754.wrapping_sub(v2753);
    let mut v2756: u32 =
        v2755 ^ 744199646u32;
    let mut v2757: u32 = v2756 << 1 as u64;
    let mut v2758: u32 =
        v2757 & 2193634550u32;
    let mut v2759: u32 = v2756.wrapping_add(3925121659u32);
    let mut v2760: u32 = v2759.wrapping_sub(v2758);
    let mut v2761: u64 = v2559 ^ (167 as u64);
    let mut v2762: u64 = v2761 << 1 as u64;
    let mut v2763: u64 = v2762 & (288 as u64);
    let mut v2764: u64 = v2761.wrapping_add(58692752 as u64);
    let mut v2765: u64 = v2764.wrapping_sub(v2763);
    let mut v2766: u64 = v2765 ^ (24954032 as u64);
    let mut v2767: u64 = v2766 << 1 as u64;
    let mut v2768: u64 = v2767 & (67283452 as u64);
    let mut v2769: u64 = v2766.wrapping_sub(v2768);
    let mut v2770: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v2771: u64 = v2770 >> 8 as u64;
    let mut v2772: u64 = v2771 & (255 as u64);
    temari_spc_identifier_write(v735, 8 as u64, v2772);
    let mut v2774: u32 =
        v2728 ^ 1692718375u32;
    let mut v2775: u64 = v2774 as u64;
    let mut v2776: u32 =
        v2760 ^ 680828707u32;
    let mut v2777: u64 = v2776 as u64;
    let mut v2778: u64 = v2777 << 2 as u64;
    let mut v2779: u64 = v2778.wrapping_add(v2579);
    let mut v2780: u64 = temari_spc_identifier_read(v2779, 4 as u64);
    let mut v2781: u64 = v2775 << 2 as u64;
    let mut v2782: u64 = v2781.wrapping_add(v2648);
    let mut v2783: u64 = temari_spc_identifier_read(v2782, 4 as u64);
    let mut v2784: u64 = v2783 ^ v2780;
    let mut v2785: u32 = v2784 as u32;
    let mut v2786: u32 = v2734.wrapping_add(3258488855u32);
    let mut v2787: u32 = v2786.wrapping_sub(v2737);
    let mut v2788: u32 = v2787 ^ v2785;
    let mut v2789: u64 = temari_spc_identifier_read(v593, 4 as u64);
    let mut v2790: u32 = v2789 as u32;
    let mut v2791: u64 = v2789 << 2 as u64;
    let mut v2792: u64 = v2791 & (17179869180 as u64);
    let mut v2793: u64 = v2792 ^ (996 as u64);
    let mut v2794: u64 = v2793.wrapping_add(v2641);
    let mut v2795: u64 = temari_spc_identifier_read(v2794, 4 as u64);
    let mut v2796: u32 = v2795 as u32;
    let mut v2797: u32 =
        v2790 ^ 2892389294u32;
    let mut v2798: u32 =
        v2796 ^ 1727218852u32;
    let mut v2799: u32 = v2798.wrapping_add(v2797);
    let mut v2800: u32 =
        v2796 ^ 610418852u32;
    let mut v2801: u32 = v2800 & v2797;
    let mut v2802: u32 = v2801 << 1 as u64;
    let mut v2803: u32 =
        v2802 & 277091084u32;
    let mut v2804: u32 = v2801.wrapping_sub(v2803);
    let mut v2805: u32 = v2788 ^ v2750;
    let mut v2806: u64 = v2805 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v2806);
    let mut v2808: u32 = (v2805 as u64 >> 14 as u64) as u32;
    let mut v2809: u32 =
        v2808 & 1020u32;
    let mut v2810: u32 =
        v2809 ^ 556u32;
    let mut v2811: u64 = v2810 as u64;
    let mut v2812: u64 = v2678.wrapping_add(v2811);
    let mut v2813: u64 = temari_spc_identifier_read(v2812, 4 as u64);
    let mut v2814: u64 = v2813 & (4294967295 as u64);
    temari_spc_identifier_write(v593, 8 as u64, v2814);
    let mut v2816: u32 = v2813 as u32;
    let mut v2817: u32 = v2816 << 4 as u64;
    let mut v2818: u32 =
        v2817 ^ 3557197632u32;
    let mut v2819: u32 = v2818 << 1 as u64;
    let mut v2820: u32 =
        v2819 & 2891450656u32;
    let mut v2821: u32 = v2818.wrapping_add(1445725337u32);
    let mut v2822: u32 = v2821.wrapping_sub(v2820);
    let mut v2823: u32 = (v2788 as u64 >> 8 as u64) as u32;
    let mut v2824: u32 =
        v2823 & 255u32;
    let mut v2825: u64 = v2824 as u64;
    temari_spc_identifier_write(v700, 8 as u64, v2825);
    let mut v2827: u64 = v2813 << 1 as u64;
    let mut v2828: u64 = v2827 & (4294967294 as u64);
    let mut v2829: u64 = v2828 ^ (4202746088 as u64);
    let mut v2830: u64 = v2829 << 1 as u64;
    let mut v2831: u64 = v2830 & (576255048 as u64);
    let mut v2832: u64 = v2829.wrapping_sub(v2831);
    let mut v2833: u32 = v2832 as u32;
    let mut v2834: u32 = v2833.wrapping_add(288127524u32);
    let mut v2835: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v2836: u64 = v2835 & (255 as u64);
    temari_spc_identifier_write(v595, 8 as u64, v2836);
    let mut v2838: u64 = v2835 >> 8 as u64;
    let mut v2839: u64 = v2838 & (255 as u64);
    temari_spc_identifier_write(v1673, 8 as u64, v2839);
    let mut v2841: u64 = v2835 >> 24 as u64;
    let mut v2842: u64 = v2841 & (255 as u64);
    let mut v2843: u32 = v2842 as u32;
    let mut v2844: u32 = v2822 ^ v2843;
    let mut v2845: u32 = v2844 ^ v2834;
    let mut v2846: u64 = v2845 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v2846);
    temari_spc_identifier_write(v1522, 8 as u64, v2842);
    let mut v2849: u64 = v2769 << 2 as u64;
    let mut v2850: u64 = v2849.wrapping_add(462779384 as u64);
    let mut v2851: u64 = v2850 & (17179869180 as u64);
    let mut v2852: u64 = v2851 ^ (328740924 as u64);
    let mut v2853: u64 = v2678.wrapping_add(v2852);
    let mut v2854: u64 = temari_spc_identifier_read(v2853, 4 as u64);
    let mut v2855: u32 = v2854 as u32;
    let mut v2856: u32 = v2855 << 4 as u64;
    let mut v2857: u32 =
        v2856 ^ 3557197632u32;
    let mut v2858: u32 = v2857 << 1 as u64;
    let mut v2859: u32 =
        v2858 & 2413455872u32;
    let mut v2860: u32 = v2857.wrapping_add(1206727941u32);
    let mut v2861: u32 = v2860.wrapping_sub(v2859);
    let mut v2862: u32 = v2855 << 1 as u64;
    let mut v2863: u32 =
        v2862 ^ 4202746088u32;
    let mut v2864: u32 = v2863 << 1 as u64;
    let mut v2865: u32 =
        v2864 & 2122338916u32;
    let mut v2866: u32 = v2863.wrapping_add(1061169459u32);
    let mut v2867: u32 = v2866.wrapping_sub(v2865);
    let mut v2868: u32 = v2867 ^ v2861;
    let mut v2869: u32 =
        v2799 ^ 2092547581u32;
    let mut v2870: u32 = v2799 << 1 as u64;
    let mut v2871: u32 =
        v2870 & 4185095162u32;
    let mut v2872: u32 = v2871.wrapping_add(v2869);
    let mut v2873: u32 = v2804 << 1 as u64;
    let mut v2874: u32 = v2873.wrapping_add(864310028u32);
    let mut v2875: u32 =
        v2874 ^ 3430657266u32;
    let mut v2876: u32 =
        v2875.wrapping_add(2u32);
    let mut v2877: u32 =
        v2876 ^ 3955140509u32;
    let mut v2878: u32 = v2872.wrapping_add(v2877);
    let mut v2879: u32 = v2876 << 1 as u64;
    let mut v2880: u32 =
        v2879 & 3615313720u32;
    let mut v2881: u32 = v2878.wrapping_add(v2880);
    let mut v2882: u32 = v2881 << 1 as u64;
    let mut v2883: u32 = v2882.wrapping_add(789525708u32);
    let mut v2884: u32 =
        v2883 & 2213427880u32;
    let mut v2885: u32 = v2881.wrapping_add(3648960442u32);
    let mut v2886: u32 = v2885.wrapping_sub(v2884);
    let mut v2887: u32 = v2868 ^ v2886;
    let mut v2888: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v2889: u32 = v2888 as u32;
    let mut v2890: u32 =
        v2889 ^ 238u32;
    let mut v2891: u32 = v2890 << 1 as u64;
    let mut v2892: u32 =
        v2891 & 4294967184u32;
    let mut v2893: u32 = v2890.wrapping_add(3819206344u32);
    let mut v2894: u32 = v2893.wrapping_sub(v2892);
    let mut v2895: u32 =
        v2894 ^ 1780545240u32;
    let mut v2896: u32 = v2895 << 1 as u64;
    let mut v2897: u32 =
        v2896 & 17303116u32;
    let mut v2898: u32 = v2895.wrapping_add(1386576678u32);
    let mut v2899: u32 = v2898.wrapping_sub(v2897);
    let mut v2900: u64 = temari_spc_identifier_read(v245, 1 as u64);
    let mut v2901: u32 = v2900 as u32;
    let mut v2902: u32 =
        v2901 & 255u32;
    let mut v2903: u32 =
        v2902 ^ 208u32;
    let mut v2904: u32 = v2903 << 1 as u64;
    let mut v2905: u32 =
        v2904 & 132u32;
    let mut v2906: u32 = v2903.wrapping_add(1330261570u32);
    let mut v2907: u32 = v2906.wrapping_sub(v2905);
    let mut v2908: u32 =
        v2907 ^ 2244624128u32;
    let mut v2909: u32 = v2908 << 1 as u64;
    let mut v2910: u32 =
        v2909 & 67118162u32;
    let mut v2911: u32 = v2908.wrapping_add(654442025u32);
    let mut v2912: u32 = v2911.wrapping_sub(v2910);
    let mut v2913: u32 =
        v2902 ^ 123u32;
    let mut v2914: u32 = v2913 << 1 as u64;
    let mut v2915: u32 =
        v2914 & 100u32;
    let mut v2916: u32 = v2913.wrapping_add(969613106u32);
    let mut v2917: u32 = v2916.wrapping_sub(v2915);
    let mut v2918: u32 =
        v2917 ^ 30104355u32;
    let mut v2919: u32 = v2918 << 1 as u64;
    let mut v2920: u32 =
        v2919 & 1342260188u32;
    let mut v2921: u32 = v2918.wrapping_add(1756799470u32);
    let mut v2922: u32 = v2921.wrapping_sub(v2920);
    let mut v2923: u32 =
        v2922 ^ 1354163548u32;
    let mut v2924: u64 = v2923 as u64;
    let mut v2925: u64 = v2924 << 2 as u64;
    let mut v2926: u64 = v2925.wrapping_add(v2579);
    let mut v2927: u64 = temari_spc_identifier_read(v2926, 4 as u64);
    let mut v2928: u32 = v2927 as u32;
    let mut v2929: u32 =
        v2928 ^ 1873870424u32;
    let mut v2930: u32 =
        v2912 ^ 1299990079u32;
    let mut v2931: u32 = v2930 & v2929;
    let mut v2932: u32 = v2931 << 1 as u64;
    let mut v2933: u32 =
        v2932 & 446978008u32;
    let mut v2934: u32 = v2931.wrapping_sub(v2933);
    let mut v2935: u32 = v2930.wrapping_add(v2929);
    let mut v2936: u32 =
        v2935 ^ 4294442974u32;
    let mut v2937: u32 = v2935 << 1 as u64;
    let mut v2938: u32 =
        v2937 & 4293918652u32;
    let mut v2939: u32 = v2938.wrapping_add(v2936);
    let mut v2940: u32 = v2934 << 1 as u64;
    let mut v2941: u32 = v2940.wrapping_add(2594461656u32);
    let mut v2942: u32 =
        v2941 ^ 1700505638u32;
    let mut v2943: u32 =
        v2942.wrapping_add(2u32);
    let mut v2944: u32 =
        v2943 ^ 2147211203u32;
    let mut v2945: u32 = v2939.wrapping_add(v2944);
    let mut v2946: u32 = v2943 << 1 as u64;
    let mut v2947: u32 =
        v2946 & 4294422404u32;
    let mut v2948: u32 = v2945.wrapping_add(v2947);
    let mut v2949: u32 = v2948 << 1 as u64;
    let mut v2950: u32 = v2949.wrapping_add(1593534u32);
    let mut v2951: u32 =
        v2950 & 2091327026u32;
    let mut v2952: u32 =
        v2899 ^ 3676437358u32;
    let mut v2953: u64 = v2952 as u64;
    let mut v2954: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v2955: u64 =
        v2954.wrapping_add(18446744072051102318 as u64);
    let mut v2956: u64 = v2953 << 2 as u64;
    let mut v2957: u64 = v2956.wrapping_add(v2955);
    let mut v2958: u64 = temari_spc_identifier_read(v2957, 4 as u64);
    let mut v2959: u64 = v2958 ^ v2854;
    let mut v2960: u32 = v2959 as u32;
    let mut v2961: u32 = v2887 ^ v2960;
    let mut v2962: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v2963: u64 = v2962 >> 24 as u64;
    let mut v2964: u64 = v2963 & (255 as u64);
    let mut v2965: u32 = v2964 as u32;
    let mut v2966: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v2967: u64 =
        v2966.wrapping_add(18446744072999766329 as u64);
    let mut v2968: u64 = v2964 << 2 as u64;
    let mut v2969: u64 = v2968 ^ (640 as u64);
    let mut v2970: u64 = v2969.wrapping_add(v2967);
    let mut v2971: u64 = temari_spc_identifier_read(v2970, 4 as u64);
    let mut v2972: u32 = v2971 as u32;
    let mut v2973: u32 =
        v2972 & 2695389906u32;
    let mut v2974: u32 =
        v2973 ^ 2684879376u32;
    let mut v2975: u32 = v2974 << 1 as u64;
    let mut v2976: u32 =
        v2975 & 1091600640u32;
    let mut v2977: u32 = v2974.wrapping_add(4186687912u32);
    let mut v2978: u32 = v2977.wrapping_sub(v2976);
    let mut v2979: u32 =
        v2978 ^ 2039548857u32;
    let mut v2980: u32 = v2979 << 1 as u64;
    let mut v2981: u32 =
        v2980 & 3592520740u32;
    let mut v2982: u32 = v2979.wrapping_add(1796260402u32);
    let mut v2983: u32 = v2982.wrapping_sub(v2981);
    let mut v2984: u32 =
        v2965 & 45u32;
    let mut v2985: u32 =
        v2984 ^ 138805249u32;
    let mut v2986: u32 = v2985 << 1 as u64;
    let mut v2987: u32 =
        v2986 & 277086224u32;
    let mut v2988: u32 = v2985.wrapping_add(519213016u32);
    let mut v2989: u32 = v2988.wrapping_sub(v2987);
    let mut v2990: u32 =
        v2989 ^ 2398334936u32;
    let mut v2991: u32 = v2990 << 1 as u64;
    let mut v2992: u32 =
        v2991 & 572025898u32;
    let mut v2993: u32 = v2990.wrapping_add(2435593751u32);
    let mut v2994: u32 = v2993.wrapping_sub(v2992);
    let mut v2995: u32 =
        v2973 ^ 2146950573u32;
    let mut v2996: u32 =
        v2972 | 2147483631u32;
    let mut v2997: u32 =
        v2995 & 547971730u32;
    let mut v2998: u32 = v2997 ^ v2996;
    let mut v2999: u32 = v2998 << 1 as u64;
    let mut v3000: u32 =
        v2999 ^ 3131779705u32;
    let mut v3001: u32 = v2995.wrapping_add(2113730479u32);
    let mut v3002: u32 = v3001.wrapping_add(v3000);
    let mut v3003: u32 = v2835 as u32;
    let mut v3004: u32 = (v3003 as u64 >> 16 as u64) as u32;
    let mut v3005: u32 =
        v3004 & 255u32;
    let mut v3006: u32 =
        v3005 ^ 92u32;
    let mut v3007: u32 = v3006 << 1 as u64;
    let mut v3008: u32 =
        v3007 & 102u32;
    let mut v3009: u32 = v3006.wrapping_add(646451u32);
    let mut v3010: u32 = v3009.wrapping_sub(v3008);
    let mut v3011: u32 =
        v3010 ^ 122679u32;
    let mut v3012: u32 = v3011 << 1 as u64;
    let mut v3013: u32 =
        v3012 & 1050878u32;
    let mut v3014: u32 = v3011.wrapping_add(175774847u32);
    let mut v3015: u32 = v3014.wrapping_sub(v3013);
    let mut v3016: u32 =
        v2965 & 210u32;
    let mut v3017: u32 =
        v3016 ^ 2684371648u32;
    let mut v3018: u32 = v2962 as u32;
    let mut v3019: u32 = (v3018 as u64 >> 23 as u64) as u32;
    let mut v3020: u32 =
        v3019 & 32u32;
    let mut v3021: u32 = v3017.wrapping_sub(v3020);
    let mut v3022: u32 = v3021.wrapping_add(27767065u32);
    let mut v3023: u32 =
        v3022 ^ 2470169u32;
    let mut v3024: u32 = v3023 << 1 as u64;
    let mut v3025: u32 =
        v3024 & 33316u32;
    let mut v3026: u32 = v3023.wrapping_add(2939163u32);
    let mut v3027: u32 = v3026.wrapping_sub(v3025);
    let mut v3028: u32 =
        v3015 ^ 175251149u32;
    let mut v3029: u64 = v3028 as u64;
    let mut v3030: u64 = v3029 << 2 as u64;
    let mut v3031: u64 = v3030.wrapping_add(v2678);
    let mut v3032: u64 = temari_spc_identifier_read(v3031, 4 as u64);
    let mut v3033: u32 = v3032 as u32;
    let mut v3034: u32 = v3033 << 1 as u64;
    let mut v3035: u32 =
        v3034 ^ 4202746088u32;
    let mut v3036: u32 = v3035 << 1 as u64;
    let mut v3037: u32 =
        v3036 & 922989280u32;
    let mut v3038: u32 = v3035.wrapping_add(461494641u32);
    let mut v3039: u32 = v3038.wrapping_sub(v3037);
    let mut v3040: u32 = v3033 << 4 as u64;
    let mut v3041: u32 =
        v3040 ^ 3557197632u32;
    let mut v3042: u32 = v3041 << 1 as u64;
    let mut v3043: u32 =
        v3042 & 2625188384u32;
    let mut v3044: u32 = v3041.wrapping_add(1312594194u32);
    let mut v3045: u32 = v3044.wrapping_sub(v3043);
    let mut v3046: u32 = v3002 ^ v2994;
    let mut v3047: u32 = v3046 ^ v2972;
    let mut v3048: u32 =
        v3047 ^ 1098195220u32;
    let mut v3049: u32 = v3027 ^ v2983;
    let mut v3050: u32 =
        v3049 ^ 1781308346u32;
    let mut v3051: u32 = v3048.wrapping_add(v3050);
    let mut v3052: u32 = v3051 << 1 as u64;
    let mut v3053: u32 =
        v3052 & 573209586u32;
    let mut v3054: u32 = v3051.wrapping_add(286604793u32);
    let mut v3055: u32 = v3054.wrapping_sub(v3053);
    let mut v3056: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v3057: u32 = v3056 as u32;
    let mut v3058: u32 =
        v3057 ^ 75u32;
    let mut v3059: u32 = v3058 << 1 as u64;
    let mut v3060: u32 =
        v3059 & 4294967218u32;
    let mut v3061: u32 = v3058.wrapping_add(101060057u32);
    let mut v3062: u32 = v3061.wrapping_sub(v3060);
    let mut v3063: u32 =
        v3062 ^ 35675635u32;
    let mut v3064: u32 = v3063 << 1 as u64;
    let mut v3065: u32 =
        v3064 & 135015108u32;
    let mut v3066: u32 = v3063.wrapping_add(390569314u32);
    let mut v3067: u32 = v3066.wrapping_sub(v3065);
    let mut v3068: u32 =
        v3067 ^ 325176621u32;
    let mut v3069: u64 = v3068 as u64;
    let mut v3070: u64 = v3069 << 2 as u64;
    let mut v3071: u64 = v3070.wrapping_add(v2955);
    let mut v3072: u64 = temari_spc_identifier_read(v3071, 4 as u64);
    let mut v3073: u32 = v2948.wrapping_add(3193943928u32);
    let mut v3074: u32 = v3073.wrapping_sub(v2951);
    let mut v3075: u32 = v2961 ^ v3074;
    let mut v3076: u32 =
        v3075 & 255u32;
    let mut v3077: u32 = (v3075 as u64 >> 8 as u64) as u32;
    let mut v3078: u32 =
        v3077 & 255u32;
    let mut v3079: u32 = (v3075 as u64 >> 16 as u64) as u32;
    let mut v3080: u32 =
        v3079 & 255u32;
    let mut v3081: u64 = v3032 ^ v3072;
    let mut v3082: u32 = v3081 as u32;
    let mut v3083: u32 = v3045 ^ v3082;
    let mut v3084: u32 = v3083 ^ v3039;
    let mut v3085: u32 = v3084 ^ v3055;
    let mut v3086: u32 =
        v3085 ^ 4264488657u32;
    let mut v3087: u32 = (if 17 as u64 & 31 as u64
        == 0 as u64
    {
        v3086 as u64
    } else {
        (v3086 as u64) << (17 as u64 & 31 as u64)
            | v3086 as u64
                >> (32 as u64)
                    .wrapping_sub(17 as u64 & 31 as u64)
    }) as u32;
    let mut v3088: u32 =
        v3076 ^ 71u32;
    let mut v3089: u32 = v3088 << 1 as u64;
    let mut v3090: u32 =
        v3089 & 488u32;
    let mut v3091: u32 = v3088.wrapping_add(1272996084u32);
    let mut v3092: u32 = v3091.wrapping_sub(v3090);
    let mut v3093: u32 =
        v3092 ^ 972448181u32;
    let mut v3094: u32 = v3093 << 1 as u64;
    let mut v3095: u32 =
        v3094 & 1679820116u32;
    let mut v3096: u32 = v3093.wrapping_add(915931818u32);
    let mut v3097: u32 = v3096.wrapping_sub(v3095);
    let mut v3098: u32 =
        v3076 ^ 65u32;
    let mut v3099: u32 = v3098 << 1 as u64;
    let mut v3100: u32 =
        v3099 & 338u32;
    let mut v3101: u32 = v3098.wrapping_add(4113754025u32);
    let mut v3102: u32 = v3101.wrapping_sub(v3100);
    let mut v3103: u32 =
        v3102 ^ 1698885570u32;
    let mut v3104: u32 = v3103 << 1 as u64;
    let mut v3105: u32 =
        v3104 & 541065426u32;
    let mut v3106: u32 = v3103.wrapping_add(2041495657u32);
    let mut v3107: u32 = v3106.wrapping_sub(v3105);
    let mut v3108: u32 =
        v3087 ^ 2642406970u32;
    let mut v3109: u32 =
        v3107 ^ 3923691563u32;
    let mut v3110: u64 = v3109 as u64;
    let mut v3111: u32 = (if 15 as u64 & 31 as u64
        == 0 as u64
    {
        v3108 as u64
    } else {
        (v3108 as u64) << (15 as u64 & 31 as u64)
            | v3108 as u64
                >> (32 as u64)
                    .wrapping_sub(15 as u64 & 31 as u64)
    }) as u32;
    let mut v3112: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v3113: u64 =
        v3112.wrapping_add(18446744072154471970 as u64);
    let mut v3114: u64 = v3110 << 2 as u64;
    let mut v3115: u64 = v3114.wrapping_add(v3113);
    let mut v3116: u64 = temari_spc_identifier_read(v3115, 4 as u64);
    let mut v3117: u32 = v3116 as u32;
    let mut v3118: u32 = v3111 ^ v3117;
    let mut v3119: u32 = v3118 ^ v3097;
    let mut v3120: u64 = v3119 as u64;
    temari_spc_identifier_write(v704, 4 as u64, v3120);
    let mut v3122: u32 =
        v3018 & 255u32;
    let mut v3123: u32 =
        v3122 ^ 139u32;
    let mut v3124: u32 = v3123 << 1 as u64;
    let mut v3125: u32 =
        v3124 & 324u32;
    let mut v3126: u32 = v3123.wrapping_add(1960069794u32);
    let mut v3127: u32 = v3126.wrapping_sub(v3125);
    let mut v3128: u32 =
        v3127 ^ 948312586u32;
    let mut v3129: u32 = v3128 << 1 as u64;
    let mut v3130: u32 =
        v3129 & 2158011582u32;
    let mut v3131: u32 = v3128.wrapping_add(1081106015u32);
    let mut v3132: u32 = v3131.wrapping_sub(v3130);
    let mut v3133: u32 =
        v3122 ^ 215u32;
    let mut v3134: u32 = v3133 << 1 as u64;
    let mut v3135: u32 =
        v3134 & 290u32;
    let mut v3136: u32 = v3133.wrapping_add(613492625u32);
    let mut v3137: u32 = v3136.wrapping_sub(v3135);
    let mut v3138: u32 =
        v3137 ^ 160446417u32;
    let mut v3139: u32 = v3138 << 1 as u64;
    let mut v3140: u32 =
        v3139 & 1073890818u32;
    let mut v3141: u32 = v3138.wrapping_add(839213825u32);
    let mut v3142: u32 = v3141.wrapping_sub(v3140);
    let mut v3143: u32 =
        v3078 ^ 65u32;
    let mut v3144: u32 = v3143 << 1 as u64;
    let mut v3145: u32 =
        v3144 & 186u32;
    let mut v3146: u32 = v3143.wrapping_add(1697279581u32);
    let mut v3147: u32 = v3146.wrapping_sub(v3145);
    let mut v3148: u64 = temari_spc_identifier_read(v1522, 8 as u64);
    let mut v3149: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v3150: u64 = v3148 << 2 as u64;
    let mut v3151: u64 = v3150 & (17179869180 as u64);
    let mut v3152: u64 = v3151 ^ (572 as u64);
    let mut v3153: u64 = v3152.wrapping_add(v2967);
    let mut v3154: u64 = temari_spc_identifier_read(v3153, 4 as u64);
    let mut v3155: u64 = v3154 ^ v3149;
    let mut v3156: u32 =
        v3147 ^ 86715163u32;
    let mut v3157: u32 = v3156 << 1 as u64;
    let mut v3158: u32 =
        v3157 & 132990u32;
    let mut v3159: u32 = v3156.wrapping_add(335623103u32);
    let mut v3160: u32 = v3159.wrapping_sub(v3158);
    let mut v3161: u32 =
        v3142 ^ 520385432u32;
    let mut v3162: u64 = v3161 as u64;
    let mut v3163: u64 = v3162 << 2 as u64;
    let mut v3164: u64 = v3163.wrapping_add(v3113);
    let mut v3165: u64 = temari_spc_identifier_read(v3164, 4 as u64);
    let mut v3166: u64 = v3155 ^ v3165;
    let mut v3167: u32 =
        v3160 ^ 1946187432u32;
    let mut v3168: u64 = v3167 as u64;
    let mut v3169: u64 = v3168 << 2 as u64;
    let mut v3170: u64 = v3169.wrapping_add(v2955);
    let mut v3171: u64 = temari_spc_identifier_read(v3170, 4 as u64);
    let mut v3172: u64 = v3166 ^ v3171;
    let mut v3173: u32 = v3172 as u32;
    let mut v3174: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v3175: u32 = v3174 as u32;
    let mut v3176: u32 = v3132 ^ v3175;
    let mut v3177: u32 = v3176 ^ v3173;
    let mut v3178: u64 = v3177 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v3178);
    let mut v3180: u32 =
        v3080 ^ 51u32;
    let mut v3181: u32 = v3180 << 1 as u64;
    let mut v3182: u32 =
        v3181 & 458u32;
    let mut v3183: u32 = v3180.wrapping_add(363109605u32);
    let mut v3184: u32 = v3183.wrapping_sub(v3182);
    let mut v3185: u32 =
        v3184 ^ 128306661u32;
    let mut v3186: u32 = v3185 << 1 as u64;
    let mut v3187: u32 =
        v3186 & 536873990u32;
    let mut v3188: u32 = v3185.wrapping_add(1912210947u32);
    let mut v3189: u32 = v3188.wrapping_sub(v3187);
    let mut v3190: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v3191: u32 = v3190 as u32;
    let mut v3192: u32 = (v3191 as u64 >> 24 as u64) as u32;
    let mut v3193: u64 = v3192 as u64;
    temari_spc_identifier_write(v735, 4 as u64, v3193);
    let mut v3195: u32 =
        v3189 ^ 1677416403u32;
    let mut v3196: u64 = v3195 as u64;
    let mut v3197: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v3198: u64 =
        v3197.wrapping_add(18446744072643986006 as u64);
    let mut v3199: u64 = v3196 << 2 as u64;
    let mut v3200: u64 = v3199.wrapping_add(v3198);
    let mut v3201: u64 = temari_spc_identifier_read(v3200, 4 as u64);
    let mut v3202: u32 = v3201 as u32;
    let mut v3203: u32 = v3192 << 2 as u64;
    let mut v3204: u32 =
        v3203 ^ 552u32;
    let mut v3205: u64 = v3204 as u64;
    let mut v3206: u64 = v2967.wrapping_add(v3205);
    let mut v3207: u64 = temari_spc_identifier_read(v3206, 4 as u64);
    let mut v3208: u64 = v2962 >> 6 as u64;
    let mut v3209: u64 = v3208 & (1020 as u64);
    let mut v3210: u64 = v3209 ^ (24 as u64);
    let mut v3211: u64 = v3210.wrapping_add(v2955);
    let mut v3212: u64 = temari_spc_identifier_read(v3211, 4 as u64);
    let mut v3213: u32 = v3202 << 4 as u64;
    let mut v3214: u32 =
        v3213 ^ 3557197632u32;
    let mut v3215: u32 = v3214 << 1 as u64;
    let mut v3216: u32 =
        v3215 & 135449952u32;
    let mut v3217: u32 =
        0u32.wrapping_sub(v3216);
    let mut v3218: u64 = v3217 as u64;
    temari_spc_identifier_write(v593, 8 as u64, v3218);
    let mut v3220: u32 = v3202 << 1 as u64;
    let mut v3221: u32 =
        v3220 ^ 4202746088u32;
    let mut v3222: u32 = v3221 << 1 as u64;
    let mut v3223: u32 =
        v3222 & 2860007276u32;
    let mut v3224: u32 =
        0u32.wrapping_sub(v3223);
    let mut v3225: u64 = v3224 as u64;
    temari_spc_identifier_write(v245, 8 as u64, v3225);
    let mut v3227: u64 = v3212 & (4194304 as u64);
    let mut v3228: u64 = v3227 << 1 as u64;
    let mut v3229: u64 = v3228 ^ (8388608 as u64);
    let mut v3230: u64 = v3229.wrapping_add(732150530 as u64);
    let mut v3231: u64 = v3230 | v3227;
    let mut v3232: u32 = v3231 as u32;
    let mut v3233: u64 = v3207 ^ v3201;
    let mut v3234: u32 = v3233 as u32;
    let mut v3235: u32 =
        v3234 ^ 935329792u32;
    let mut v3236: u64 = v3229 | v3227;
    let mut v3237: u32 = v3236 as u32;
    let mut v3238: u32 = v3237.wrapping_add(4290772992u32);
    let mut v3239: u32 = v3238 & v3235;
    let mut v3240: u32 = v3239 << 1 as u64;
    let mut v3241: u32 =
        v3240 & 2263661212u32;
    let mut v3242: u8 = ((v3239 == v3241) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v3243: u32 = (v3075 as u64 >> 24 as u64) as u32;
    let mut v3244: u64 = v3243 as u64;
    let mut v3245: u32 = 740539138u32.wrapping_sub(v3237);
    let mut v3246: u32 = v3212 as u32;
    let mut v3247: u32 = if v3242 as ::core::ffi::c_int != 0 {
        v3232
    } else {
        v3245
    };
    let mut v3248: u32 = (v3018 as u64 >> 16 as u64) as u32;
    let mut v3249: u32 =
        v3248 & 255u32;
    let mut v3250: u32 =
        v3249 ^ 54u32;
    let mut v3251: u32 = v3250 << 1 as u64;
    let mut v3252: u32 =
        v3251 & 186u32;
    let mut v3253: u32 = v3250.wrapping_add(2472464477u32);
    let mut v3254: u32 = v3253.wrapping_sub(v3252);
    let mut v3255: u32 =
        v3254 ^ 1408980045u32;
    let mut v3256: u32 = v3255 << 1 as u64;
    let mut v3257: u32 =
        v3256 & 4395524u32;
    let mut v3258: u32 = v3255.wrapping_add(2553383170u32);
    let mut v3259: u32 = v3258.wrapping_sub(v3257);
    let mut v3260: u32 =
        v3259 ^ 1486097868u32;
    let mut v3261: u64 = v3260 as u64;
    let mut v3262: u64 = v3261 << 2 as u64;
    let mut v3263: u64 = v3198.wrapping_add(v3262);
    let mut v3264: u64 = temari_spc_identifier_read(v3263, 4 as u64);
    let mut v3265: u32 = v3264 as u32;
    let mut v3266: u32 = v3265 << 4 as u64;
    let mut v3267: u32 =
        v3266 ^ 3557197632u32;
    let mut v3268: u32 = v3267 << 1 as u64;
    let mut v3269: u32 =
        v3268 & 3704615648u32;
    let mut v3270: u32 = v3267.wrapping_add(1852307828u32);
    let mut v3271: u32 = v3270.wrapping_sub(v3269);
    let mut v3272: u32 = v3271 ^ v3243;
    let mut v3273: u64 = v3272 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v3273);
    temari_spc_identifier_write(v700, 8 as u64, v3244);
    let mut v3276: u32 = (v3177 as u64 >> 16 as u64) as u32;
    let mut v3277: u32 =
        v3276 & 255u32;
    let mut v3278: u32 =
        v3277 ^ 66u32;
    let mut v3279: u32 = v3278 << 1 as u64;
    let mut v3280: u32 =
        v3279 & 44u32;
    let mut v3281: u32 = v3278.wrapping_add(3017056278u32);
    let mut v3282: u32 = v3281.wrapping_sub(v3280);
    let mut v3283: u32 =
        v3282 ^ 333754767u32;
    let mut v3284: u32 = v3283 << 1 as u64;
    let mut v3285: u32 =
        v3284 & 6317404u32;
    let mut v3286: u32 = v3283.wrapping_add(2205790894u32);
    let mut v3287: u32 = v3286.wrapping_sub(v3285);
    let mut v3288: u32 =
        v3287 ^ 592028652u32;
    let mut v3289: u64 = v3288 as u64;
    let mut v3290: u64 = v3289 << 2 as u64;
    let mut v3291: u64 = v3290.wrapping_add(v3198);
    let mut v3292: u64 = temari_spc_identifier_read(v3291, 4 as u64);
    let mut v3293: u32 = v3292 as u32;
    let mut v3294: u32 = v3293 << 4 as u64;
    let mut v3295: u32 =
        v3294 ^ 3557197632u32;
    let mut v3296: u32 = v3295 << 1 as u64;
    let mut v3297: u32 =
        v3296 & 2536022464u32;
    let mut v3298: u32 = v3295.wrapping_add(1268011243u32);
    let mut v3299: u32 = v3298.wrapping_sub(v3297);
    let mut v3300: u64 = v3292 << 1 as u64;
    let mut v3301: u64 = v3300 & (4294967294 as u64);
    let mut v3302: u64 = v3301 ^ (4202746088 as u64);
    let mut v3303: u64 = v3302 << 1 as u64;
    let mut v3304: u64 = v3303 & (2848413576 as u64);
    let mut v3305: u64 = v3302.wrapping_sub(v3304);
    let mut v3306: u32 = v3305 as u32;
    let mut v3307: u32 = v3306.wrapping_add(1424206789u32);
    let mut v3308: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v3309: u32 = v3308 as u32;
    let mut v3310: u32 = (v3309 as u64 >> 24 as u64) as u32;
    let mut v3311: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v3312: u32 = v3311 as u32;
    let mut v3313: u32 = v3214.wrapping_add(67724982u32);
    let mut v3314: u32 = v3313.wrapping_add(v3312);
    let mut v3315: u64 = temari_spc_identifier_read(v735, 4 as u64);
    let mut v3316: u64 = v3315 ^ v3233;
    let mut v3317: u32 = v3316 as u32;
    let mut v3318: u32 =
        v3317 ^ 936736525u32;
    let mut v3319: u32 = v3318.wrapping_add(v3247);
    let mut v3320: u32 = v3319 << 1 as u64;
    let mut v3321: u32 = v3320.wrapping_add(2822277628u32);
    let mut v3322: u32 =
        v3321 & 3860481528u32;
    let mut v3323: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v3324: u32 = v3323 as u32;
    let mut v3325: u32 =
        v3324 ^ 4u32;
    let mut v3326: u32 = v3325 << 1 as u64;
    let mut v3327: u32 =
        v3326 & 154u32;
    let mut v3328: u32 = v3325.wrapping_add(2525089613u32);
    let mut v3329: u32 = v3328.wrapping_sub(v3327);
    let mut v3330: u32 =
        v3329 ^ 78763844u32;
    let mut v3331: u32 = v3330 << 1 as u64;
    let mut v3332: u32 =
        v3331 & 543220144u32;
    let mut v3333: u32 = v3330.wrapping_add(2566353112u32);
    let mut v3334: u32 = v3333.wrapping_sub(v3332);
    let mut v3335: u32 =
        v3246 & 4290772991u32;
    let mut v3336: u32 =
        v3335 ^ 2659514103u32;
    let mut v3337: u32 = v3336 << 1 as u64;
    let mut v3338: u32 =
        v3337 & 789750608u32;
    let mut v3339: u32 = v3336.wrapping_add(2542358952u32);
    let mut v3340: u32 = v3339.wrapping_sub(v3338);
    let mut v3341: u32 =
        v3340 ^ 1988221804u32;
    let mut v3342: u32 = v3341 << 1 as u64;
    let mut v3343: u32 =
        v3342 & 458297112u32;
    let mut v3344: u32 = v3341.wrapping_add(229148556u32);
    let mut v3345: u32 = v3344.wrapping_sub(v3343);
    let mut v3346: u32 = v3345 ^ v3314;
    let mut v3347: u32 =
        v3324 ^ 228u32;
    let mut v3348: u32 = v3347 << 1 as u64;
    let mut v3349: u32 =
        v3348 & 4294967188u32;
    let mut v3350: u32 = v3347.wrapping_add(4079237066u32);
    let mut v3351: u32 = v3350.wrapping_sub(v3349);
    let mut v3352: u32 =
        v3351 ^ 1919713994u32;
    let mut v3353: u32 = v3352 << 1 as u64;
    let mut v3354: u32 =
        v3353 & 73384u32;
    let mut v3355: u32 = v3352.wrapping_add(1780846420u32);
    let mut v3356: u32 = v3355.wrapping_sub(v3354);
    let mut v3357: u32 =
        v3356 ^ 3949804257u32;
    let mut v3358: u64 = v3357 as u64;
    let mut v3359: u64 = temari_spc_identifier_read(v245, 8 as u64);
    let mut v3360: u32 = v3359 as u32;
    let mut v3361: u32 = v3221.wrapping_add(1430003639u32);
    let mut v3362: u32 = v3361.wrapping_add(v3360);
    let mut v3363: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v3364: u64 =
        v3363.wrapping_add(18446744072154471970 as u64);
    let mut v3365: u64 = v3358 << 2 as u64;
    let mut v3366: u64 = v3365.wrapping_add(v3364);
    let mut v3367: u64 = temari_spc_identifier_read(v3366, 4 as u64);
    let mut v3368: u32 = v3367 as u32;
    let mut v3369: u32 = v3319.wrapping_add(1193895930u32);
    let mut v3370: u32 = v3369.wrapping_sub(v3322);
    let mut v3371: u32 = v3346 ^ v3362;
    let mut v3372: u32 = v3371 ^ v3368;
    let mut v3373: u32 = v3372 ^ v3370;
    let mut v3374: u32 = v3373 ^ v3334;
    let mut v3375: u64 = temari_spc_identifier_read(v1673, 8 as u64);
    let mut v3376: u32 = v3375 as u32;
    let mut v3377: u32 =
        v3376 ^ 210u32;
    let mut v3378: u32 = v3377 << 1 as u64;
    let mut v3379: u32 =
        v3378 & 222u32;
    let mut v3380: u32 = v3377.wrapping_add(2093535599u32);
    let mut v3381: u32 = v3380.wrapping_sub(v3379);
    let mut v3382: u32 =
        v3381 ^ 180909419u32;
    let mut v3383: u32 = v3382 << 1 as u64;
    let mut v3384: u32 =
        v3383 & 604003336u32;
    let mut v3385: u32 = v3382.wrapping_add(437988868u32);
    let mut v3386: u32 = v3385.wrapping_sub(v3384);
    let mut v3387: u64 = v3264 << 1 as u64;
    let mut v3388: u64 = v3387 & (4294967294 as u64);
    let mut v3389: u64 = v3388 ^ (4202746088 as u64);
    let mut v3390: u64 = v3389 << 1 as u64;
    let mut v3391: u64 = v3390 & (4172154884 as u64);
    let mut v3392: u64 = v3389.wrapping_sub(v3391);
    let mut v3393: u32 = v3392 as u32;
    let mut v3394: u32 = v3393.wrapping_add(2086077443u32);
    let mut v3395: u64 = temari_spc_identifier_read(v38, 1 as u64);
    let mut v3396: u32 = v3395 as u32;
    let mut v3397: u32 =
        v3396 & 255u32;
    let mut v3398: u32 =
        v3397 ^ 115u32;
    let mut v3399: u32 = v3398 << 1 as u64;
    let mut v3400: u32 =
        v3399 & 414u32;
    let mut v3401: u32 = v3398.wrapping_add(3885959887u32);
    let mut v3402: u32 = v3401.wrapping_sub(v3400);
    let mut v3403: u32 =
        v3402 ^ 1943702491u32;
    let mut v3404: u32 = v3403 << 1 as u64;
    let mut v3405: u32 =
        v3404 & 671811068u32;
    let mut v3406: u32 = v3403.wrapping_add(3082281726u32);
    let mut v3407: u32 = v3406.wrapping_sub(v3405);
    let mut v3408: u32 =
        v3397 ^ 203u32;
    let mut v3409: u32 = v3408 << 1 as u64;
    let mut v3410: u32 =
        v3409 & 270u32;
    let mut v3411: u32 = v3408.wrapping_add(398485127u32);
    let mut v3412: u32 = v3411.wrapping_sub(v3410);
    let mut v3413: u32 =
        v3412 ^ 128656007u32;
    let mut v3414: u32 = v3413 << 1 as u64;
    let mut v3415: u32 =
        v3414 & 12617422u32;
    let mut v3416: u32 = v3413.wrapping_add(1618234215u32);
    let mut v3417: u32 = v3416.wrapping_sub(v3415);
    let mut v3418: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v3419: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v3420: u64 =
        v3419.wrapping_add(18446744072999766329 as u64);
    let mut v3421: u64 = v3418 << 2 as u64;
    let mut v3422: u64 = v3421 & (17179869180 as u64);
    let mut v3423: u64 = v3422 ^ (608 as u64);
    let mut v3424: u64 = v3423.wrapping_add(v3420);
    let mut v3425: u64 = temari_spc_identifier_read(v3424, 4 as u64);
    let mut v3426: u32 =
        v3386 ^ 1813744188u32;
    let mut v3427: u64 = v3426 as u64;
    let mut v3428: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v3429: u64 =
        v3428.wrapping_add(18446744072051102318 as u64);
    let mut v3430: u64 = v3427 << 2 as u64;
    let mut v3431: u64 = v3430.wrapping_add(v3429);
    let mut v3432: u64 = temari_spc_identifier_read(v3431, 4 as u64);
    let mut v3433: u32 =
        v3417 ^ 1881083781u32;
    let mut v3434: u64 = v3433 as u64;
    let mut v3435: u64 = v3434 << 2 as u64;
    let mut v3436: u64 = v3435.wrapping_add(v3364);
    let mut v3437: u64 = temari_spc_identifier_read(v3436, 4 as u64);
    let mut v3438: u64 = v3425 ^ v3432;
    let mut v3439: u64 = v3438 ^ v3437;
    let mut v3440: u64 = v3439 ^ v3264;
    let mut v3441: u32 = v3440 as u32;
    let mut v3442: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v3443: u32 = v3442 as u32;
    let mut v3444: u32 = v3394 ^ v3443;
    let mut v3445: u32 = v3444 ^ v3441;
    let mut v3446: u32 = v3445 ^ v3407;
    let mut v3447: u32 = (v3374 as u64 >> 8 as u64) as u32;
    let mut v3448: u32 =
        v3447 & 255u32;
    let mut v3449: u32 =
        v3448 ^ 204u32;
    let mut v3450: u32 = v3449 << 1 as u64;
    let mut v3451: u32 =
        v3450 & 460u32;
    let mut v3452: u32 = v3449.wrapping_add(1340305382u32);
    let mut v3453: u32 = v3452.wrapping_sub(v3451);
    let mut v3454: u32 =
        v3453 ^ 514038598u32;
    let mut v3455: u32 = v3454 << 1 as u64;
    let mut v3456: u32 =
        v3455 & 545275576u32;
    let mut v3457: u32 = v3454.wrapping_add(920723292u32);
    let mut v3458: u32 = v3457.wrapping_sub(v3456);
    let mut v3459: u32 =
        v3446 & 255u32;
    let mut v3460: u32 =
        v3459 ^ 110u32;
    let mut v3461: u32 = v3446 << 1 as u64;
    let mut v3462: u32 =
        v3461 & 258u32;
    let mut v3463: u32 = v3460.wrapping_sub(v3462);
    let mut v3464: u32 = v3463.wrapping_add(294232193u32);
    let mut v3465: u32 =
        v3464 ^ 1101553861u32;
    let mut v3466: u32 = v3465 << 1 as u64;
    let mut v3467: u32 =
        v3466 & 137890u32;
    let mut v3468: u32 = v3465.wrapping_add(201788753u32);
    let mut v3469: u32 = v3468.wrapping_sub(v3467);
    let mut v3470: u32 =
        v3459 ^ 245u32;
    let mut v3471: u32 = v3470 << 1 as u64;
    let mut v3472: u32 =
        v3471 & 144u32;
    let mut v3473: u32 = v3470.wrapping_add(771618632u32);
    let mut v3474: u32 = v3473.wrapping_sub(v3472);
    let mut v3475: u32 =
        v3474 ^ 255685448u32;
    let mut v3476: u32 = v3475 << 1 as u64;
    let mut v3477: u32 =
        v3476 & 1098913678u32;
    let mut v3478: u32 = v3475.wrapping_add(1978166215u32);
    let mut v3479: u32 = v3478.wrapping_sub(v3477);
    let mut v3480: u32 = v3310 << 2 as u64;
    let mut v3481: u32 =
        v3480 ^ 564u32;
    let mut v3482: u64 = v3481 as u64;
    let mut v3483: u64 = v3420.wrapping_add(v3482);
    let mut v3484: u64 = temari_spc_identifier_read(v3483, 4 as u64);
    let mut v3485: u32 =
        v3458 ^ 1738664751u32;
    let mut v3486: u64 = v3485 as u64;
    let mut v3487: u64 = v3486 << 2 as u64;
    let mut v3488: u64 = v3487.wrapping_add(v3429);
    let mut v3489: u64 = temari_spc_identifier_read(v3488, 4 as u64);
    let mut v3490: u32 =
        v3479 ^ 1462300662u32;
    let mut v3491: u64 = v3490 as u64;
    let mut v3492: u64 = v3491 << 2 as u64;
    let mut v3493: u64 = v3492.wrapping_add(v3364);
    let mut v3494: u64 = temari_spc_identifier_read(v3493, 4 as u64);
    let mut v3495: u64 = v3484 ^ v3489;
    let mut v3496: u64 = v3495 ^ v3494;
    let mut v3497: u64 = v3496 ^ v3292;
    let mut v3498: u32 = v3497 as u32;
    let mut v3499: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v3500: u64 =
        v3499.wrapping_add(18446744072643986006 as u64);
    let mut v3501: u32 = (v3374 as u64 >> 14 as u64) as u32;
    let mut v3502: u32 =
        v3501 & 1020u32;
    let mut v3503: u32 =
        v3502 ^ 300u32;
    let mut v3504: u64 = v3503 as u64;
    let mut v3505: u64 = v3500.wrapping_add(v3504);
    let mut v3506: u64 = temari_spc_identifier_read(v3505, 4 as u64);
    let mut v3507: u32 = v3299 ^ v3307;
    let mut v3508: u32 = v3507 ^ v3498;
    let mut v3509: u32 = v3508 ^ v3469;
    let mut v3510: u32 = v3509 ^ v3310;
    let mut v3511: u64 = v3510 as u64;
    temari_spc_identifier_write(v338, 4 as u64, v3511);
    let mut v3513: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v3514: u64 = v3513 & (255 as u64);
    temari_spc_identifier_write(v735, 8 as u64, v3514);
    let mut v3516: u64 = v3513 >> 8 as u64;
    let mut v3517: u64 = v3516 & (255 as u64);
    temari_spc_identifier_write(v595, 8 as u64, v3517);
    let mut v3519: u32 = v3513 as u32;
    let mut v3520: u32 = (v3519 as u64 >> 24 as u64) as u32;
    let mut v3521: u32 = (v3374 as u64 >> 24 as u64) as u32;
    let mut v3522: u64 = v3521 as u64;
    temari_spc_identifier_write(v245, 4 as u64, v3522);
    let mut v3524: u32 =
        v3520 ^ 143u32;
    let mut v3525: u64 = v3524 as u64;
    temari_spc_identifier_write(v356, 8 as u64, v3525);
    let mut v3527: u32 = v3506 as u32;
    let mut v3528: u32 =
        v3527 & 16777216u32;
    let mut v3529: u32 =
        v3528 ^ 234356657u32;
    let mut v3530: u32 = v3529.wrapping_add(4151148159u32);
    let mut v3531: u32 = v3529.wrapping_add(17301583u32);
    let mut v3532: u64 = v3506 << 1 as u64;
    let mut v3533: u64 = v3532 & (4294967294 as u64);
    let mut v3534: u64 = v3533 ^ (4202746088 as u64);
    let mut v3535: u64 = v3534 << 1 as u64;
    let mut v3536: u64 = v3535 & (2716610028 as u64);
    let mut v3537: u64 = v3534.wrapping_sub(v3536);
    let mut v3538: u32 = v3537 as u32;
    let mut v3539: u32 = v3538.wrapping_add(1358305014u32);
    let mut v3540: u32 = v3527 << 4 as u64;
    let mut v3541: u32 =
        v3540 ^ 3557197632u32;
    let mut v3542: u32 = v3541 << 1 as u64;
    let mut v3543: u32 =
        v3542 & 3902044800u32;
    let mut v3544: u32 = v3541.wrapping_add(1951022410u32);
    let mut v3545: u32 = v3544.wrapping_sub(v3543);
    let mut v3546: u32 = v3539 ^ v3545;
    let mut v3547: u32 =
        v3531 & 16777216u32;
    let mut v3548: u32 = v3547 & v3546;
    let mut v3549: u8 = ((v3548 == 0 as u64 as u32)
        as ::core::ffi::c_int as u8 as u64
        & 1 as u64) as u8;
    let mut v3550: u32 = 291339745u32.wrapping_sub(v3529);
    let mut v3551: u64 = v3506 & (4278190079 as u64);
    let mut v3552: u64 = v3551 ^ (3099204334 as u64);
    let mut v3553: u64 = v3552 << 1 as u64;
    let mut v3554: u64 = v3553 & (23190566 as u64);
    let mut v3555: u64 = v3552.wrapping_add(28372499 as u64);
    let mut v3556: u64 = v3555.wrapping_sub(v3554);
    let mut v3557: u64 = v3556 & (4294967295 as u64);
    let mut v3558: u64 = v3557 ^ (8961027 as u64);
    let mut v3559: u64 = v3558 << 1 as u64;
    let mut v3560: u64 = v3559 & (2360260614 as u64);
    let mut v3561: u32 = (v3446 as u64 >> 24 as u64) as u32;
    let mut v3562: u64 = v3561 as u64;
    let mut v3563: u32 = if v3549 as ::core::ffi::c_int != 0 {
        v3530
    } else {
        v3550
    };
    let mut v3564: u32 = (v3446 as u64 >> 8 as u64) as u32;
    let mut v3565: u32 =
        v3564 & 255u32;
    let mut v3566: u32 = (v3446 as u64 >> 16 as u64) as u32;
    let mut v3567: u32 =
        v3566 & 255u32;
    let mut v3568: u64 = v3558.wrapping_sub(v3560);
    let mut v3569: u32 = v3568 as u32;
    let mut v3570: u32 = v3569.wrapping_add(1180130307u32);
    let mut v3571: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v3572: u32 = v3571 as u32;
    let mut v3573: u32 =
        v3572 & 255u32;
    let mut v3574: u64 = v3571 >> 8 as u64;
    let mut v3575: u64 = v3574 & (255 as u64);
    let mut v3576: u32 = (v3572 as u64 >> 16 as u64) as u32;
    let mut v3577: u32 =
        v3576 & 255u32;
    let mut v3578: u32 =
        v3577 ^ 112u32;
    let mut v3579: u32 = v3578 << 1 as u64;
    let mut v3580: u32 =
        v3579 & 484u32;
    let mut v3581: u32 = v3578.wrapping_add(3014395378u32);
    let mut v3582: u32 = v3581.wrapping_sub(v3580);
    let mut v3583: u32 =
        v3582 ^ 719848176u32;
    let mut v3584: u32 = v3583 << 1 as u64;
    let mut v3585: u32 =
        v3584 & 578814176u32;
    let mut v3586: u32 = v3583.wrapping_add(1934354544u32);
    let mut v3587: u32 = v3586.wrapping_sub(v3585);
    let mut v3588: u32 =
        v3587 ^ 3926912811u32;
    let mut v3589: u64 = v3588 as u64;
    let mut v3590: u64 = v3589 << 2 as u64;
    let mut v3591: u64 = v3590.wrapping_add(v3500);
    let mut v3592: u64 = temari_spc_identifier_read(v3591, 4 as u64);
    let mut v3593: u32 = v3592 as u32;
    let mut v3594: u32 = v3593 << 4 as u64;
    let mut v3595: u32 =
        v3594 ^ 3557197632u32;
    let mut v3596: u32 = v3595 << 1 as u64;
    let mut v3597: u32 =
        v3596 & 1403873920u32;
    let mut v3598: u32 = v3595.wrapping_add(701936972u32);
    let mut v3599: u32 = v3598.wrapping_sub(v3597);
    let mut v3600: u32 = v3599 ^ v3561;
    let mut v3601: u64 = v3600 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v3601);
    temari_spc_identifier_write(v704, 8 as u64, v3562);
    let mut v3604: u32 =
        v3374 & 255u32;
    let mut v3605: u32 =
        v3604 ^ 7u32;
    let mut v3606: u32 = v3374 << 1 as u64;
    let mut v3607: u32 =
        v3606 & 336u32;
    let mut v3608: u32 =
        v3565 ^ 156u32;
    let mut v3609: u32 = v3608 << 1 as u64;
    let mut v3610: u32 =
        v3609 & 496u32;
    let mut v3611: u32 = v3608.wrapping_add(1407354872u32);
    let mut v3612: u32 = v3611.wrapping_sub(v3610);
    let mut v3613: u32 =
        v3546 ^ 616311740u32;
    let mut v3614: u32 = v3563.wrapping_add(v3613);
    let mut v3615: u32 = v3614 << 1 as u64;
    let mut v3616: u32 = v3615.wrapping_add(4147446688u32);
    let mut v3617: u32 =
        v3616 & 2815762630u32;
    let mut v3618: u32 =
        v3612 ^ 317376360u32;
    let mut v3619: u32 = v3618 << 1 as u64;
    let mut v3620: u32 =
        v3619 & 2147597148u32;
    let mut v3621: u32 = v3618.wrapping_add(1752685998u32);
    let mut v3622: u32 = v3621.wrapping_sub(v3620);
    let mut v3623: u32 =
        v3573 ^ 214u32;
    let mut v3624: u32 = v3623 << 1 as u64;
    let mut v3625: u32 =
        v3624 & 294u32;
    let mut v3626: u32 = v3623.wrapping_add(165356691u32);
    let mut v3627: u32 = v3626.wrapping_sub(v3625);
    let mut v3628: u32 =
        v3627 ^ 24715959u32;
    let mut v3629: u32 = v3628 << 1 as u64;
    let mut v3630: u32 =
        v3629 & 4194794u32;
    let mut v3631: u32 = v3628.wrapping_add(1680632053u32);
    let mut v3632: u32 = v3631.wrapping_sub(v3630);
    let mut v3633: u32 =
        v3573 ^ 253u32;
    let mut v3634: u32 = v3633 << 1 as u64;
    let mut v3635: u32 =
        v3634 & 292u32;
    let mut v3636: u32 = v3633.wrapping_add(2017048466u32);
    let mut v3637: u32 = v3636.wrapping_sub(v3635);
    let mut v3638: u32 =
        v3637 ^ 813467539u32;
    let mut v3639: u32 = v3638 << 1 as u64;
    let mut v3640: u32 =
        v3639 & 277369154u32;
    let mut v3641: u32 = v3638.wrapping_add(532998305u32);
    let mut v3642: u32 = v3641.wrapping_sub(v3640);
    let mut v3643: u32 =
        v3622 ^ 696229256u32;
    let mut v3644: u64 = v3643 as u64;
    let mut v3645: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v3646: u64 =
        v3645.wrapping_add(18446744072051102318 as u64);
    let mut v3647: u64 = v3644 << 2 as u64;
    let mut v3648: u64 = v3647.wrapping_add(v3646);
    let mut v3649: u64 = temari_spc_identifier_read(v3648, 4 as u64);
    let mut v3650: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v3651: u64 = temari_spc_identifier_read(v356, 8 as u64);
    let mut v3652: u64 =
        v3650.wrapping_add(18446744072999766329 as u64);
    let mut v3653: u64 = v3651 << 2 as u64;
    let mut v3654: u64 = v3653.wrapping_add(v3652);
    let mut v3655: u64 = temari_spc_identifier_read(v3654, 4 as u64);
    let mut v3656: u64 = v3655 ^ v3649;
    let mut v3657: u32 =
        v3567 ^ 11u32;
    let mut v3658: u32 = v3657 << 1 as u64;
    let mut v3659: u32 =
        v3658 & 164u32;
    let mut v3660: u32 = v3657.wrapping_add(3243602770u32);
    let mut v3661: u32 = v3660.wrapping_sub(v3659);
    let mut v3662: u32 =
        v3642 ^ 1468127403u32;
    let mut v3663: u64 = v3662 as u64;
    let mut v3664: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v3665: u64 =
        v3664.wrapping_add(18446744072154471970 as u64);
    let mut v3666: u64 = v3663 << 2 as u64;
    let mut v3667: u64 = v3666.wrapping_add(v3665);
    let mut v3668: u64 = temari_spc_identifier_read(v3667, 4 as u64);
    let mut v3669: u64 = v3656 ^ v3668;
    let mut v3670: u32 = v3669 as u32;
    let mut v3671: u32 =
        v3661 ^ 1264018294u32;
    let mut v3672: u32 = v3671 << 1 as u64;
    let mut v3673: u32 =
        v3672 & 268437024u32;
    let mut v3674: u32 = v3671.wrapping_add(1022444304u32);
    let mut v3675: u32 = v3674.wrapping_sub(v3673);
    let mut v3676: u32 = v3614.wrapping_add(1334121011u32);
    let mut v3677: u32 = v3676.wrapping_sub(v3617);
    let mut v3678: u32 = v3677 ^ v3570;
    let mut v3679: u32 = v3678 ^ v3632;
    let mut v3680: u32 = v3679 ^ v3670;
    let mut v3681: u32 = v3680 ^ v3520;
    let mut v3682: u64 = v3575 ^ (177 as u64);
    let mut v3683: u64 = v3571 >> 7 as u64;
    let mut v3684: u64 = v3683 & (140 as u64);
    let mut v3685: u64 = v3682.wrapping_sub(v3684);
    let mut v3686: u64 = v3685.wrapping_add(40097350 as u64);
    let mut v3687: u64 = v3686 ^ (6481410 as u64);
    let mut v3688: u64 = v3687 << 1 as u64;
    let mut v3689: u64 = v3688 & (67250070 as u64);
    let mut v3690: u64 = v3687.wrapping_sub(v3689);
    let mut v3691: u32 =
        v3675 ^ 3069399989u32;
    let mut v3692: u64 = v3691 as u64;
    let mut v3693: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v3694: u64 =
        v3693.wrapping_add(18446744072643986006 as u64);
    let mut v3695: u64 = v3692 << 2 as u64;
    let mut v3696: u64 = v3694.wrapping_add(v3695);
    let mut v3697: u64 = temari_spc_identifier_read(v3696, 4 as u64);
    let mut v3698: u32 = v3697 as u32;
    let mut v3699: u32 = v3698 << 4 as u64;
    let mut v3700: u32 =
        v3699 ^ 3557197632u32;
    let mut v3701: u32 = v3700 << 1 as u64;
    let mut v3702: u32 =
        v3701 & 104470464u32;
    let mut v3703: u32 = v3700.wrapping_add(52235245u32);
    let mut v3704: u32 = v3703.wrapping_sub(v3702);
    let mut v3705: u32 = v3698 << 1 as u64;
    let mut v3706: u32 =
        v3705 ^ 4202746088u32;
    let mut v3707: u32 = v3706 << 1 as u64;
    let mut v3708: u32 =
        v3707 & 898688712u32;
    let mut v3709: u32 = v3706.wrapping_add(449344356u32);
    let mut v3710: u32 = v3709.wrapping_sub(v3708);
    let mut v3711: u32 = v3710 ^ v3704;
    let mut v3712: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v3713: u32 = v3712 as u32;
    let mut v3714: u32 =
        v3713 ^ 95u32;
    let mut v3715: u32 = v3714 << 1 as u64;
    let mut v3716: u32 =
        v3715 & 30u32;
    let mut v3717: u32 = v3714.wrapping_add(614554895u32);
    let mut v3718: u32 = v3717.wrapping_sub(v3716);
    let mut v3719: u32 =
        v3718 ^ 15010911u32;
    let mut v3720: u32 = v3719 << 1 as u64;
    let mut v3721: u32 =
        v3720 & 8430466u32;
    let mut v3722: u32 = v3719.wrapping_add(1391196609u32);
    let mut v3723: u32 = v3722.wrapping_sub(v3721);
    let mut v3724: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v3725: u64 = v3724 << 2 as u64;
    let mut v3726: u64 = v3725 & (17179869180 as u64);
    let mut v3727: u64 = v3726 ^ (408 as u64);
    let mut v3728: u64 = v3727.wrapping_add(v3652);
    let mut v3729: u64 = temari_spc_identifier_read(v3728, 4 as u64);
    let mut v3730: u32 =
        v3713 ^ 249u32;
    let mut v3731: u32 = v3730 << 1 as u64;
    let mut v3732: u32 =
        v3731 & 188u32;
    let mut v3733: u32 = v3730.wrapping_add(424767326u32);
    let mut v3734: u32 = v3733.wrapping_sub(v3732);
    let mut v3735: u64 = v3690 << 2 as u64;
    let mut v3736: u64 =
        v3735.wrapping_add(1512861484 as u64);
    let mut v3737: u64 = v3736 & (17179869180 as u64);
    let mut v3738: u64 = v3737 ^ (1378397676 as u64);
    let mut v3739: u64 = v3738.wrapping_add(v3646);
    let mut v3740: u64 = temari_spc_identifier_read(v3739, 4 as u64);
    let mut v3741: u32 =
        v3734 ^ 155582303u32;
    let mut v3742: u32 = v3741 << 1 as u64;
    let mut v3743: u32 =
        v3742 & 14532u32;
    let mut v3744: u32 = v3741.wrapping_add(1679973474u32);
    let mut v3745: u32 = v3744.wrapping_sub(v3743);
    let mut v3746: u32 =
        v3745 ^ 1949748351u32;
    let mut v3747: u64 = v3746 as u64;
    let mut v3748: u64 = v3747 << 2 as u64;
    let mut v3749: u64 = v3748.wrapping_add(v3665);
    let mut v3750: u64 = temari_spc_identifier_read(v3749, 4 as u64);
    let mut v3751: u64 = v3729 ^ v3740;
    let mut v3752: u64 = v3751 ^ v3750;
    let mut v3753: u64 = v3752 ^ v3697;
    let mut v3754: u32 = v3753 as u32;
    let mut v3755: u32 = v3711 ^ v3754;
    let mut v3756: u32 = v3755 ^ v3723;
    let mut v3757: u64 = v3756 as u64;
    let mut v3758: u32 = v3593 << 1 as u64;
    let mut v3759: u32 =
        v3758 ^ 4202746088u32;
    let mut v3760: u32 = v3759 << 1 as u64;
    let mut v3761: u32 =
        v3760 & 132234640u32;
    let mut v3762: u32 = v3759.wrapping_add(66117320u32);
    let mut v3763: u32 = v3762.wrapping_sub(v3761);
    let mut v3764: u32 =
        v3604 ^ 178u32;
    let mut v3765: u32 = v3764 << 1 as u64;
    let mut v3766: u32 =
        v3765 & 388u32;
    let mut v3767: u32 = v3764.wrapping_add(198917058u32);
    let mut v3768: u32 = v3767.wrapping_sub(v3766);
    let mut v3769: u32 =
        v3768 ^ 55000770u32;
    let mut v3770: u32 = v3769 << 1 as u64;
    let mut v3771: u32 =
        v3770 & 269489206u32;
    let mut v3772: u32 = v3769.wrapping_add(470358555u32);
    let mut v3773: u32 = v3772.wrapping_sub(v3771);
    let mut v3774: u64 = temari_spc_identifier_read(v704, 8 as u64);
    let mut v3775: u64 = v3774 << 2 as u64;
    let mut v3776: u64 = v3775 & (17179869180 as u64);
    let mut v3777: u64 = v3776 ^ (996 as u64);
    let mut v3778: u64 = v3777.wrapping_add(v3652);
    let mut v3779: u64 = temari_spc_identifier_read(v3778, 4 as u64);
    let mut v3780: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v3781: u64 = v3780 << 2 as u64;
    let mut v3782: u64 = v3781 & (17179869180 as u64);
    let mut v3783: u64 = v3782 ^ (880 as u64);
    let mut v3784: u64 = v3783.wrapping_add(v3646);
    let mut v3785: u64 = temari_spc_identifier_read(v3784, 4 as u64);
    let mut v3786: u32 = v3605.wrapping_sub(v3607);
    let mut v3787: u32 = v3786.wrapping_add(198354088u32);
    let mut v3788: u32 =
        v3787 ^ 64118890u32;
    let mut v3789: u32 = v3788 << 1 as u64;
    let mut v3790: u32 =
        v3789 & 3308u32;
    let mut v3791: u32 = v3788.wrapping_add(367672950u32);
    let mut v3792: u32 = v3791.wrapping_sub(v3790);
    let mut v3793: u32 =
        v3792 ^ 501938786u32;
    let mut v3794: u64 = v3793 as u64;
    let mut v3795: u64 = v3794 << 2 as u64;
    let mut v3796: u64 = v3665.wrapping_add(v3795);
    let mut v3797: u64 = temari_spc_identifier_read(v3796, 4 as u64);
    let mut v3798: u64 = v3779 ^ v3785;
    let mut v3799: u64 = v3798 ^ v3797;
    let mut v3800: u64 = v3799 ^ v3592;
    let mut v3801: u32 = v3800 as u32;
    let mut v3802: u64 = temari_spc_identifier_read(v338, 4 as u64);
    let mut v3803: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v3804: u32 = v3803 as u32;
    let mut v3805: u32 = v3763 ^ v3773;
    let mut v3806: u32 = v3805 ^ v3801;
    let mut v3807: u32 = v3806 ^ v3804;
    let mut v3808: u64 = v3807 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v3808);
    let mut v3810: u32 = (v3756 as u64 >> 8 as u64) as u32;
    let mut v3811: u32 =
        v3810 & 255u32;
    let mut v3812: u32 =
        v3811 ^ 101u32;
    let mut v3813: u32 = v3812 << 1 as u64;
    let mut v3814: u32 =
        v3813 & 42u32;
    let mut v3815: u32 = v3812.wrapping_add(2826087189u32);
    let mut v3816: u32 = v3815.wrapping_sub(v3814);
    let mut v3817: u32 = (v3680 as u64 >> 8 as u64) as u32;
    let mut v3818: u32 =
        v3817 & 255u32;
    let mut v3819: u32 =
        v3818 ^ 11u32;
    let mut v3820: u32 = (v3680 as u64 >> 7 as u64) as u32;
    let mut v3821: u32 =
        v3820 & 96u32;
    let mut v3822: u32 = (v3680 as u64 >> 24 as u64) as u32;
    let mut v3823: u64 = v3822 as u64;
    let mut v3824: u32 = (v3807 as u64 >> 24 as u64) as u32;
    let mut v3825: u64 = v3824 as u64;
    temari_spc_identifier_write(v593, 4 as u64, v3825);
    let mut v3827: u32 = (v3756 as u64 >> 24 as u64) as u32;
    let mut v3828: u64 = v3827 as u64;
    temari_spc_identifier_write(v704, 4 as u64, v3828);
    let mut v3830: u32 = v3819.wrapping_sub(v3821);
    let mut v3831: u32 = v3830.wrapping_add(9352752u32);
    let mut v3832: u32 =
        v3831 ^ 4895794u32;
    let mut v3833: u64 = v3832 as u64;
    temari_spc_identifier_write(v735, 8 as u64, v3833);
    let mut v3835: u32 = v3832 << 1 as u64;
    let mut v3836: u32 =
        v3835 & 25167806u32;
    let mut v3837: u32 =
        0u32.wrapping_sub(v3836);
    let mut v3838: u64 = v3837 as u64;
    temari_spc_identifier_write(v1673, 8 as u64, v3838);
    let mut v3840: u32 =
        v3816 ^ 1047762497u32;
    let mut v3841: u64 = v3840 as u64;
    temari_spc_identifier_write(v595, 8 as u64, v3841);
    let mut v3843: u32 = v3840 << 1 as u64;
    let mut v3844: u32 =
        v3843 & 738332690u32;
    let mut v3845: u32 =
        0u32.wrapping_sub(v3844);
    let mut v3846: u64 = v3845 as u64;
    temari_spc_identifier_write(v700, 8 as u64, v3846);
    let mut v3848: u32 = v3802 as u32;
    let mut v3849: u32 = (v3848 as u64 >> 24 as u64) as u32;
    let mut v3850: u32 =
        v3849 ^ 122u32;
    let mut v3851: u32 = (v3850 as u64 >> 1 as u64) as u32;
    let mut v3852: u64 = v3851 as u64;
    let mut v3853: u64 =
        v3852.wrapping_mul(1808407283 as u64);
    let mut v3854: u64 = v3853 >> 35 as u64;
    let mut v3855: u32 = v3854 as u32;
    let mut v3856: u32 = v3855.wrapping_mul(4294967258u32);
    let mut v3857: u32 = v3856.wrapping_add(v3850);
    let mut v3858: u32 = v3857 << 1 as u64;
    let mut v3859: u32 =
        v3857 ^ 3018848127u32;
    let mut v3860: u32 = v3858.wrapping_add(v3859);
    let mut v3861: u8 = ((v3860 == 3018848127 as u64 as u32)
        as ::core::ffi::c_int as u8 as u64
        & 1 as u64) as u8;
    let mut v3862: u64 = v3802 >> 25 as u64;
    let mut v3863: u64 = v3862 & (127 as u64);
    let mut v3864: u64 = v3863 ^ (61 as u64);
    let mut v3865: u64 = v3864.wrapping_mul(226050911 as u64);
    let mut v3866: u64 = v3865 >> 32 as u64;
    let mut v3867: u32 = v3866 as u32;
    let mut v3868: u32 =
        v3867.wrapping_mul(38u32);
    let mut v3869: u32 =
        v3867.wrapping_mul(76u32);
    let mut v3870: u32 =
        v3869 & 140u32;
    let mut v3871: u32 =
        v3868.wrapping_add(199u32);
    let mut v3872: u32 = v3871.wrapping_sub(v3870);
    let mut v3873: u32 =
        v3849 ^ 189u32;
    let mut v3874: u32 =
        v3872 & 255u32;
    let mut v3875: u32 = if v3861 as ::core::ffi::c_int != 0 {
        v3874
    } else {
        v3873
    };
    let mut v3876: u32 =
        v3875 ^ 209u32;
    let mut v3877: u32 = v3876 << 1 as u64;
    let mut v3878: u32 =
        v3877 & 198u32;
    let mut v3879: u32 = v3876.wrapping_add(19677539u32);
    let mut v3880: u32 = v3879.wrapping_sub(v3878);
    let mut v3881: u32 =
        v3875 ^ 246u32;
    let mut v3882: u32 = v3881 << 1 as u64;
    let mut v3883: u32 =
        v3882 & 426u32;
    let mut v3884: u32 = v3881.wrapping_add(3786222037u32);
    let mut v3885: u32 = v3884.wrapping_sub(v3883);
    let mut v3886: u32 =
        v3885 ^ 1704929764u32;
    let mut v3887: u32 = v3886 << 1 as u64;
    let mut v3888: u32 =
        v3887 & 140775522u32;
    let mut v3889: u32 = v3886.wrapping_add(3338610737u32);
    let mut v3890: u32 = v3889.wrapping_sub(v3888);
    let mut v3891: u32 = (v3680 as u64 >> 16 as u64) as u32;
    let mut v3892: u32 =
        v3891 & 255u32;
    let mut v3893: u32 =
        v3892 ^ 103u32;
    let mut v3894: u32 = v3893 << 1 as u64;
    let mut v3895: u32 =
        v3894 & 170u32;
    let mut v3896: u32 = v3893.wrapping_add(1056996181u32);
    let mut v3897: u32 = v3896.wrapping_sub(v3895);
    let mut v3898: u32 =
        v3897 ^ 369107830u32;
    let mut v3899: u32 = v3898 << 1 as u64;
    let mut v3900: u32 =
        v3899 & 302026386u32;
    let mut v3901: u32 = v3898.wrapping_add(185157449u32);
    let mut v3902: u32 = v3901.wrapping_sub(v3900);
    let mut v3903: u32 =
        v3902 ^ 571023339u32;
    let mut v3904: u64 = v3903 as u64;
    let mut v3905: u64 = v3904 << 2 as u64;
    let mut v3906: u64 = v3905.wrapping_add(v3694);
    let mut v3907: u64 = temari_spc_identifier_read(v3906, 4 as u64);
    let mut v3908: u32 =
        v3890 ^ 1120741388u32;
    let mut v3909: u64 = v3908 as u64;
    let mut v3910: u64 = v3909 << 2 as u64;
    let mut v3911: u64 = v3910.wrapping_add(v3652);
    let mut v3912: u64 = temari_spc_identifier_read(v3911, 4 as u64);
    let mut v3913: u64 = v3912 & (4294967295 as u64);
    temari_spc_identifier_write(v1522, 4 as u64, v3913);
    let mut v3915: u32 =
        v3880 ^ 12806503u32;
    let mut v3916: u64 = v3915 as u64;
    temari_spc_identifier_write(v1865, 8 as u64, v3916);
    let mut v3918: u64 = v3907 << 1 as u64;
    let mut v3919: u64 = v3918 & (4294967294 as u64);
    let mut v3920: u64 = v3919 ^ (4202746088 as u64);
    let mut v3921: u64 = v3920 << 1 as u64;
    let mut v3922: u64 = v3921 & (4030202120 as u64);
    let mut v3923: u64 = v3920.wrapping_sub(v3922);
    let mut v3924: u32 = v3923 as u32;
    let mut v3925: u32 = v3924.wrapping_add(2015101061u32);
    let mut v3926: u32 = v3907 as u32;
    let mut v3927: u32 = v3926 << 4 as u64;
    let mut v3928: u32 =
        v3927 ^ 3557197632u32;
    let mut v3929: u32 = v3928 << 1 as u64;
    let mut v3930: u32 =
        v3929 & 4170891840u32;
    let mut v3931: u32 = v3928.wrapping_add(2085445925u32);
    let mut v3932: u32 = v3931.wrapping_sub(v3930);
    let mut v3933: u32 = v3932 ^ v3925;
    let mut v3934: u32 = v3933 ^ v3926;
    let mut v3935: u32 =
        v3934 & 8192u32;
    let mut v3936: u32 = v3935 << 1 as u64;
    let mut v3937: u32 =
        v3935 ^ 2952265711u32;
    let mut v3938: u32 = v3936.wrapping_add(v3937);
    let mut v3939: u32 = v3938.wrapping_add(2137976384u32);
    let mut v3940: u32 = v3938.wrapping_add(1342701585u32);
    let mut v3941: u32 = v3912 as u32;
    let mut v3942: u32 =
        v3941 ^ 1727217664u32;
    let mut v3943: u32 = v3940 & v3942;
    let mut v3944: u32 = v3943 << 1 as u64;
    let mut v3945: u32 =
        v3944 & 2549514240u32;
    let mut v3946: u8 = ((v3943 == v3945) as ::core::ffi::c_int as u8
        as u64
        & 1 as u64) as u8;
    let mut v3947: u32 = v3915 << 1 as u64;
    let mut v3948: u32 =
        v3947 & 58985304u32;
    let mut v3949: u32 = 3747540510u32.wrapping_sub(v3938);
    let mut v3950: u32 = if v3946 as ::core::ffi::c_int != 0 {
        v3939
    } else {
        v3949
    };
    temari_spc_identifier_write(v1769, 4 as u64, v3757);
    let mut v3952: u32 =
        v3756 & 255u32;
    let mut v3953: u64 = temari_spc_identifier_read(v338, 4 as u64);
    let mut v3954: u32 = v3953 as u32;
    let mut v3955: u32 =
        v3954 & 255u32;
    let mut v3956: u32 =
        v3955 ^ 130u32;
    let mut v3957: u32 = v3956 << 1 as u64;
    let mut v3958: u32 =
        v3957 & 474u32;
    let mut v3959: u32 = v3956.wrapping_add(729581u32);
    let mut v3960: u32 = v3959.wrapping_sub(v3958);
    let mut v3961: u32 =
        v3960 ^ 2304396u32;
    let mut v3962: u32 = v3961 << 1 as u64;
    let mut v3963: u32 =
        v3962 & 4218502u32;
    let mut v3964: u32 = v3961.wrapping_add(1844588355u32);
    let mut v3965: u32 = v3964.wrapping_sub(v3963);
    let mut v3966: u32 = v3965 ^ v3822;
    let mut v3967: u64 = v3966 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v3967);
    let mut v3969: u64 =
        v7.wrapping_add(18446744073709551408 as u64);
    temari_spc_identifier_write(v3969, 8 as u64, v3823);
    let mut v3971: u32 =
        v3681 & 255u32;
    let mut v3972: u32 = v3681 << 1 as u64;
    let mut v3973: u32 =
        v3972 ^ 3421606058u32;
    let mut v3974: u32 = v3973 << 1 as u64;
    let mut v3975: u32 =
        v3974 & 192u32;
    let mut v3976: u32 = v3973.wrapping_sub(v3975);
    let mut v3977: u32 =
        v3976.wrapping_add(224u32);
    let mut v3978: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v3979: u32 = v3978 as u32;
    let mut v3980: u32 =
        v3979 & 255u32;
    let mut v3981: u64 = v3978 >> 8 as u64;
    let mut v3982: u64 = v3981 & (255 as u64);
    let mut v3983: u64 =
        v7.wrapping_add(18446744073709551360 as u64);
    temari_spc_identifier_write(v3983, 8 as u64, v3982);
    let mut v3985: u32 = (v3979 as u64 >> 16 as u64) as u32;
    let mut v3986: u32 =
        v3985 & 255u32;
    let mut v3987: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v3988: u32 = v3987 as u32;
    let mut v3989: u32 = v3952 ^ v3988;
    let mut v3990: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v3991: u64 = temari_spc_identifier_read(v1673, 8 as u64);
    let mut v3992: u64 = v3990.wrapping_add(30035935 as u64);
    let mut v3993: u64 = v3992.wrapping_add(v3991);
    let mut v3994: u64 = v3993 & (4294967295 as u64);
    temari_spc_identifier_write(v38, 8 as u64, v3994);
    let mut v3996: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v3997: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v3998: u64 = v3997.wrapping_add(v3996);
    let mut v3999: u64 = temari_spc_identifier_read(v1865, 8 as u64);
    let mut v4000: u32 = v3999 as u32;
    let mut v4001: u32 = v4000.wrapping_sub(v3948);
    let mut v4002: u32 = v4001.wrapping_add(1808926124u32);
    let mut v4003: u64 = temari_spc_identifier_read(v1522, 4 as u64);
    let mut v4004: u32 = v4003 as u32;
    let mut v4005: u32 = v4002 ^ v4004;
    let mut v4006: u32 =
        v4005 ^ 2695377520u32;
    let mut v4007: u32 = v4006.wrapping_add(v3950);
    let mut v4008: u32 = v4007 << 1 as u64;
    let mut v4009: u32 = v4008.wrapping_add(556934050u32);
    let mut v4010: u32 =
        v4009 & 926188596u32;
    let mut v4011: u32 =
        v3934 & 4294959103u32;
    let mut v4012: u32 =
        v4011 ^ 2818922977u32;
    let mut v4013: u32 = v4012 << 1 as u64;
    let mut v4014: u32 =
        v4013 & 3609037310u32;
    let mut v4015: u32 = v4012.wrapping_add(1804518655u32);
    let mut v4016: u32 = v4015.wrapping_sub(v4014);
    let mut v4017: u32 =
        v4016 ^ 730760414u32;
    let mut v4018: u32 = v4017 << 1 as u64;
    let mut v4019: u32 =
        v4018 & 2033100608u32;
    let mut v4020: u32 = v4017.wrapping_add(1016550304u32);
    let mut v4021: u32 = v4020.wrapping_sub(v4019);
    let mut v4022: u32 =
        v3980 ^ 52u32;
    let mut v4023: u32 = v4022 << 1 as u64;
    let mut v4024: u32 =
        v4023 & 298u32;
    let mut v4025: u32 = v4022.wrapping_add(18096021u32);
    let mut v4026: u32 = v4025.wrapping_sub(v4024);
    let mut v4027: u32 =
        v4026 ^ 1456921u32;
    let mut v4028: u32 = v4027 << 1 as u64;
    let mut v4029: u32 =
        v4028 & 748192u32;
    let mut v4030: u32 = v4027.wrapping_add(1786099024u32);
    let mut v4031: u32 = v4030.wrapping_sub(v4029);
    let mut v4032: u32 =
        v3980 ^ 121u32;
    let mut v4033: u32 = v4032 << 1 as u64;
    let mut v4034: u32 =
        v4033 & 114u32;
    let mut v4035: u32 = v4032.wrapping_add(10505529u32);
    let mut v4036: u32 = v4035.wrapping_sub(v4034);
    let mut v4037: u32 =
        v4036 ^ 2116905u32;
    let mut v4038: u32 = v4037 << 1 as u64;
    let mut v4039: u32 =
        v4038 & 16778158u32;
    let mut v4040: u32 = v4037.wrapping_add(969560535u32);
    let mut v4041: u32 = v4040.wrapping_sub(v4039);
    let mut v4042: u32 =
        v4041 ^ 961171819u32;
    let mut v4043: u64 = v4042 as u64;
    let mut v4044: u32 = (v3954 as u64 >> 8 as u64) as u32;
    let mut v4045: u32 =
        v4044 & 255u32;
    let mut v4046: u32 = (v3954 as u64 >> 16 as u64) as u32;
    let mut v4047: u32 =
        v4046 & 255u32;
    let mut v4048: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v4049: u64 =
        v4048.wrapping_add(18446744072154471970 as u64);
    let mut v4050: u64 = v4043 << 2 as u64;
    let mut v4051: u64 = v4049.wrapping_add(v4050);
    let mut v4052: u64 = temari_spc_identifier_read(v4051, 4 as u64);
    let mut v4053: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v4054: u64 =
        v4053.wrapping_add(18446744072051102318 as u64);
    let mut v4055: u64 = v3998 << 2 as u64;
    let mut v4056: u64 =
        v4055.wrapping_add(12272934948 as u64);
    let mut v4057: u64 = v4056 & (17179869180 as u64);
    let mut v4058: u64 = v4057 ^ (2206389436 as u64);
    let mut v4059: u64 = v4054.wrapping_add(v4058);
    let mut v4060: u64 = temari_spc_identifier_read(v4059, 4 as u64);
    let mut v4061: u64 = v4060 ^ v4052;
    let mut v4062: u32 = v4061 as u32;
    let mut v4063: u32 = v4007.wrapping_add(3962786795u32);
    let mut v4064: u32 = v4063.wrapping_sub(v4010);
    let mut v4065: u32 = v4021 ^ v4031;
    let mut v4066: u32 = v4065 ^ v4062;
    let mut v4067: u32 = v4066 ^ v4064;
    let mut v4068: u64 = v4067 as u64;
    temari_spc_identifier_write(v245, 4 as u64, v4068);
    let mut v4070: u64 = temari_spc_identifier_read(v1769, 4 as u64);
    let mut v4071: u32 = v4070 as u32;
    let mut v4072: u32 = (v4071 as u64 >> 16 as u64) as u32;
    let mut v4073: u32 =
        v4072 & 255u32;
    let mut v4074: u32 =
        v4073 ^ 170u32;
    let mut v4075: u32 = v4074 << 1 as u64;
    let mut v4076: u32 =
        v4075 & 196u32;
    let mut v4077: u32 = v4074.wrapping_add(35446882u32);
    let mut v4078: u32 = v4077.wrapping_sub(v4076);
    let mut v4079: u32 =
        v4078 ^ 411362127u32;
    let mut v4080: u32 = v4079 << 1 as u64;
    let mut v4081: u32 =
        v4080 & 825239554u32;
    let mut v4082: u32 = v4079.wrapping_add(1021170689u32);
    let mut v4083: u32 = v4082.wrapping_sub(v4081);
    let mut v4084: u32 =
        v4083 ^ 642111441u32;
    let mut v4085: u64 = v4084 as u64;
    let mut v4086: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v4087: u64 =
        v4086.wrapping_add(18446744072643986006 as u64);
    let mut v4088: u64 = v4085 << 2 as u64;
    let mut v4089: u64 = v4088.wrapping_add(v4087);
    let mut v4090: u64 = temari_spc_identifier_read(v4089, 4 as u64);
    let mut v4091: u32 = v4090 as u32;
    let mut v4092: u32 = v4091 << 4 as u64;
    let mut v4093: u32 =
        v4092 ^ 3557197632u32;
    let mut v4094: u32 = v4093 << 1 as u64;
    let mut v4095: u32 =
        v4094 & 3109260640u32;
    let mut v4096: u32 = v4093.wrapping_add(1554630330u32);
    let mut v4097: u32 = v4096.wrapping_sub(v4095);
    let mut v4098: u64 = v4097 as u64;
    temari_spc_identifier_write(v338, 4 as u64, v4098);
    let mut v4100: u32 = v4091 << 1 as u64;
    let mut v4101: u32 =
        v4100 ^ 4202746088u32;
    let mut v4102: u32 =
        v4101 & 1861595126u32;
    let mut v4103: u32 =
        v4100 & 10768u32;
    let mut v4104: u32 = v4102 ^ v4103;
    let mut v4105: u32 = v4101.wrapping_add(1861584359u32);
    let mut v4106: u32 = v4104 << 1 as u64;
    let mut v4107: u32 = v4105.wrapping_sub(v4106);
    let mut v4108: u32 =
        v3955 ^ 89u32;
    let mut v4109: u32 = v4108 << 1 as u64;
    let mut v4110: u32 =
        v4109 & 382u32;
    let mut v4111: u32 = v4108.wrapping_add(9700543u32);
    let mut v4112: u32 = v4111.wrapping_sub(v4110);
    let mut v4113: u32 =
        v4112 ^ 1480875u32;
    let mut v4114: u32 = v4113 << 1 as u64;
    let mut v4115: u32 =
        v4114 & 337638u32;
    let mut v4116: u32 = v4113.wrapping_add(1362596723u32);
    let mut v4117: u32 = v4116.wrapping_sub(v4115);
    let mut v4118: u32 =
        v3986 ^ 125u32;
    let mut v4119: u32 = v4118 << 1 as u64;
    let mut v4120: u32 =
        v4119 & 364u32;
    let mut v4121: u32 = v4118.wrapping_add(1758637238u32);
    let mut v4122: u32 = v4121.wrapping_sub(v4120);
    let mut v4123: u64 = temari_spc_identifier_read(v3969, 8 as u64);
    let mut v4124: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v4125: u64 =
        v4124.wrapping_add(18446744072999766329 as u64);
    let mut v4126: u64 = v4123 << 2 as u64;
    let mut v4127: u64 = v4126 & (17179869180 as u64);
    let mut v4128: u64 = v4127 ^ (352 as u64);
    let mut v4129: u64 = v4128.wrapping_add(v4125);
    let mut v4130: u64 = temari_spc_identifier_read(v4129, 4 as u64);
    let mut v4131: u32 =
        v4122 ^ 2867894199u32;
    let mut v4132: u32 = v4131 << 1 as u64;
    let mut v4133: u32 =
        v4132 & 4268u32;
    let mut v4134: u32 = v4131.wrapping_add(3181201494u32);
    let mut v4135: u32 = v4134.wrapping_sub(v4133);
    let mut v4136: u64 = temari_spc_identifier_read(v3983, 8 as u64);
    let mut v4137: u64 = v4136 << 2 as u64;
    let mut v4138: u64 = v4137 & (17179869180 as u64);
    let mut v4139: u64 = v4138 ^ (788 as u64);
    let mut v4140: u64 = v4139.wrapping_add(v4054);
    let mut v4141: u64 = temari_spc_identifier_read(v4140, 4 as u64);
    let mut v4142: u32 =
        v4117 ^ 1370820531u32;
    let mut v4143: u64 = v4142 as u64;
    let mut v4144: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v4145: u64 =
        v4144.wrapping_add(18446744072154471970 as u64);
    let mut v4146: u64 = v4143 << 2 as u64;
    let mut v4147: u64 = v4145.wrapping_add(v4146);
    let mut v4148: u64 = temari_spc_identifier_read(v4147, 4 as u64);
    let mut v4149: u64 = temari_spc_identifier_read(v338, 4 as u64);
    let mut v4150: u64 = v4130 ^ v4141;
    let mut v4151: u64 = v4150 ^ v4148;
    let mut v4152: u64 = v4151 ^ v4149;
    let mut v4153: u64 = v4152 ^ v4090;
    let mut v4154: u32 = v4153 as u32;
    let mut v4155: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v4156: u32 = v4155 as u32;
    let mut v4157: u32 = v4107 ^ v4156;
    let mut v4158: u32 = v4157 ^ v4154;
    let mut v4159: u64 = v4158 as u64;
    temari_spc_identifier_write(v356, 4 as u64, v4159);
    let mut v4161: u32 =
        v4135 ^ 2143253379u32;
    let mut v4162: u64 = v4161 as u64;
    let mut v4163: u64 = v4162 << 2 as u64;
    let mut v4164: u64 = v4087.wrapping_add(v4163);
    let mut v4165: u64 = temari_spc_identifier_read(v4164, 4 as u64);
    let mut v4166: u32 = v4165 as u32;
    let mut v4167: u32 = v4166 << 4 as u64;
    let mut v4168: u32 =
        v4167 ^ 3557197632u32;
    let mut v4169: u32 = v4168 << 1 as u64;
    let mut v4170: u32 =
        v4169 & 1965666816u32;
    let mut v4171: u32 = v4168.wrapping_add(982833418u32);
    let mut v4172: u32 = v4171.wrapping_sub(v4170);
    let mut v4173: u64 = temari_spc_identifier_read(v704, 4 as u64);
    let mut v4174: u32 = v4166 << 1 as u64;
    let mut v4175: u32 =
        v4174 ^ 4202746088u32;
    let mut v4176: u32 = v4175 << 1 as u64;
    let mut v4177: u32 =
        v4176 & 838210876u32;
    let mut v4178: u32 = v4175.wrapping_add(419105439u32);
    let mut v4179: u32 = v4178.wrapping_sub(v4177);
    let mut v4180: u32 =
        v3971 ^ 87u32;
    let mut v4181: u32 = v4180 << 1 as u64;
    let mut v4182: u32 =
        v4181 & 216u32;
    let mut v4183: u32 = v4180.wrapping_sub(v4182);
    let mut v4184: u32 = v4183.wrapping_add(357301612u32);
    let mut v4185: u32 =
        v4184 ^ 2408774764u32;
    let mut v4186: u32 = v4183 << 1 as u64;
    let mut v4187: u32 = v4186.wrapping_add(1571544u32);
    let mut v4188: u32 =
        v4187 & 1049892u32;
    let mut v4189: u32 = v4185.wrapping_sub(v4188);
    let mut v4190: u32 =
        v4045 ^ 182u32;
    let mut v4191: u32 = v4190 << 1 as u64;
    let mut v4192: u32 =
        v4191 & 4u32;
    let mut v4193: u32 = v4190.wrapping_add(839916034u32);
    let mut v4194: u32 = v4193.wrapping_sub(v4192);
    let mut v4195: u32 =
        v4194 ^ 309344770u32;
    let mut v4196: u32 = v4195 << 1 as u64;
    let mut v4197: u32 =
        v4196 & 1082146896u32;
    let mut v4198: u32 = v4195.wrapping_add(1716215848u32);
    let mut v4199: u32 = v4198.wrapping_sub(v4197);
    let mut v4200: u32 =
        v3977 & 220u32;
    let mut v4201: u32 =
        v4200 ^ 2249240661u32;
    let mut v4202: u32 = v3977 << 1 as u64;
    let mut v4203: u32 =
        v4202 & 144u32;
    let mut v4204: u32 =
        v4203 ^ 4294967167u32;
    let mut v4205: u32 = v4189.wrapping_add(67926674u32);
    let mut v4206: u32 =
        v4205 ^ 2664790928u32;
    let mut v4207: u32 =
        v4206.wrapping_add(110u32);
    let mut v4208: u32 =
        v4207 ^ 1539296623u32;
    let mut v4209: u64 = v4173 << 2 as u64;
    let mut v4210: u64 = v4209 & (17179869180 as u64);
    let mut v4211: u64 = v4210 ^ (656 as u64);
    let mut v4212: u64 = v4211.wrapping_add(v4125);
    let mut v4213: u64 = temari_spc_identifier_read(v4212, 4 as u64);
    let mut v4214: u32 =
        v4199 ^ 1177239651u32;
    let mut v4215: u64 = v4214 as u64;
    let mut v4216: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v4217: u64 =
        v4216.wrapping_add(18446744072051102318 as u64);
    let mut v4218: u64 = v4215 << 2 as u64;
    let mut v4219: u64 = v4217.wrapping_add(v4218);
    let mut v4220: u64 = temari_spc_identifier_read(v4219, 4 as u64);
    let mut v4221: u32 = v4207 << 1 as u64;
    let mut v4222: u32 =
        v4221 & 931109598u32;
    let mut v4223: u32 = v4201.wrapping_add(506429949u32);
    let mut v4224: u32 = v4223.wrapping_add(v4204);
    let mut v4225: u32 = v4224.wrapping_add(v4208);
    let mut v4226: u32 = v4225.wrapping_add(v4222);
    let mut v4227: u64 = v4226 as u64;
    let mut v4228: u64 = v4227 << 2 as u64;
    let mut v4229: u64 = v4145.wrapping_add(v4228);
    let mut v4230: u64 = temari_spc_identifier_read(v4229, 4 as u64);
    let mut v4231: u64 = v4213 ^ v4220;
    let mut v4232: u64 = v4231 ^ v4230;
    let mut v4233: u64 = v4232 ^ v4165;
    let mut v4234: u64 = v4233 ^ v4173;
    let mut v4235: u32 = v4234 as u32;
    let mut v4236: u32 = v4172 ^ v4179;
    let mut v4237: u32 = v4236 ^ v4235;
    let mut v4238: u32 = v4237 ^ v4205;
    let mut v4239: u64 = v4238 as u64;
    let mut v4240: u32 =
        v4047 ^ 158u32;
    let mut v4241: u32 = v4240 << 1 as u64;
    let mut v4242: u32 =
        v4241 & 500u32;
    let mut v4243: u32 = v4240.wrapping_add(2206271994u32);
    let mut v4244: u32 = v4243.wrapping_sub(v4242);
    let mut v4245: u32 =
        v4244 ^ 584123882u32;
    let mut v4246: u32 = v4245 << 1 as u64;
    let mut v4247: u32 =
        v4246 & 1082138546u32;
    let mut v4248: u32 = v4245.wrapping_add(3840430041u32);
    let mut v4249: u32 = v4248.wrapping_sub(v4247);
    let mut v4250: u32 =
        v4249 ^ 1169703829u32;
    let mut v4251: u64 = v4250 as u64;
    let mut v4252: u64 = v4251 << 2 as u64;
    let mut v4253: u64 = v4087.wrapping_add(v4252);
    let mut v4254: u64 = temari_spc_identifier_read(v4253, 4 as u64);
    let mut v4255: u32 =
        v3989 ^ 155u32;
    let mut v4256: u32 = v4255 << 1 as u64;
    let mut v4257: u32 =
        v4256 & 280u32;
    let mut v4258: u32 = v4255.wrapping_add(265672844u32);
    let mut v4259: u32 = v4258.wrapping_sub(v4257);
    let mut v4260: u32 =
        v4259 ^ 398841993u32;
    let mut v4261: u32 = v4260 << 1 as u64;
    let mut v4262: u32 =
        v4261 & 536878508u32;
    let mut v4263: u32 = v4260.wrapping_add(360849110u32);
    let mut v4264: u32 = v4263.wrapping_sub(v4262);
    let mut v4265: u64 = temari_spc_identifier_read(v593, 4 as u64);
    let mut v4266: u64 = v4265 << 2 as u64;
    let mut v4267: u64 = v4266 & (17179869180 as u64);
    let mut v4268: u64 = v4267 ^ (400 as u64);
    let mut v4269: u64 = v4268.wrapping_add(v4125);
    let mut v4270: u64 = temari_spc_identifier_read(v4269, 4 as u64);
    let mut v4271: u64 = temari_spc_identifier_read(v38, 8 as u64);
    let mut v4272: u32 =
        v4264 ^ 227679784u32;
    let mut v4273: u64 = v4272 as u64;
    let mut v4274: u64 = v4271 << 2 as u64;
    let mut v4275: u64 = v4274 & (17179869180 as u64);
    let mut v4276: u64 = v4275 ^ (70858340 as u64);
    let mut v4277: u64 = v4276.wrapping_add(v4217);
    let mut v4278: u64 = temari_spc_identifier_read(v4277, 4 as u64);
    let mut v4279: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v4280: u64 = v4273 << 2 as u64;
    let mut v4281: u64 = v4145.wrapping_add(v4280);
    let mut v4282: u64 = temari_spc_identifier_read(v4281, 4 as u64);
    let mut v4283: u32 = v4279 as u32;
    let mut v4284: u32 = (v4283 as u64 >> 24 as u64) as u32;
    let mut v4285: u64 = v4284 as u64;
    let mut v4286: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v4287: u32 = v4286 as u32;
    let mut v4288: u32 = (v4287 as u64 >> 16 as u64) as u32;
    let mut v4289: u32 =
        v4288 & 255u32;
    let mut v4290: u32 =
        v4289 ^ 224u32;
    let mut v4291: u32 = v4290 << 1 as u64;
    let mut v4292: u32 =
        v4291 & 354u32;
    let mut v4293: u32 = v4290.wrapping_add(182945713u32);
    let mut v4294: u32 = v4293.wrapping_sub(v4292);
    let mut v4295: u32 =
        v4294 ^ 71665593u32;
    let mut v4296: u32 = v4295 << 1 as u64;
    let mut v4297: u32 =
        v4296 & 486868466u32;
    let mut v4298: u32 = v4295.wrapping_add(516915961u32);
    let mut v4299: u32 = v4298.wrapping_sub(v4297);
    let mut v4300: u32 = (v4238 as u64 >> 8 as u64) as u32;
    let mut v4301: u64 = v4300 as u64;
    let mut v4302: u64 =
        v7.wrapping_add(18446744073709550624 as u64);
    temari_spc_identifier_write(v4302, 8 as u64, v4301);
    temari_spc_identifier_write(v700, 4 as u64, v4239);
    let mut v4305: u32 = (v4238 as u64 >> 24 as u64) as u32;
    let mut v4306: u64 = v4305 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v4306);
    let mut v4308: u32 =
        v4299 ^ 275612184u32;
    let mut v4309: u64 = v4308 as u64;
    temari_spc_identifier_write(v338, 8 as u64, v4309);
    temari_spc_identifier_write(v704, 8 as u64, v4285);
    let mut v4312: u32 = v4284 << 2 as u64;
    let mut v4313: u32 =
        v4312 ^ 220u32;
    let mut v4314: u64 = v4313 as u64;
    let mut v4315: u64 = v4125.wrapping_add(v4314);
    let mut v4316: u64 = temari_spc_identifier_read(v4315, 4 as u64);
    let mut v4317: u64 = v4316 & (4294967295 as u64);
    temari_spc_identifier_write(v735, 8 as u64, v4317);
    let mut v4319: u32 =
        v4284 & 64u32;
    let mut v4320: u32 =
        v4319 ^ 1191168510u32;
    let mut v4321: u8 = v4320 as u8;
    let mut v4322: u8 =
        v4321.wrapping_add(66u8);
    let mut v4323: u8 = v4316 as u8;
    let mut v4324: u8 = v4322 & v4323;
    let mut v4325: u8 = ((v4324 as ::core::ffi::c_int
        == 0 as u64 as u8 as ::core::ffi::c_int)
        as ::core::ffi::c_int as u8 as u64
        & 1 as u64) as u8;
    let mut v4326: u32 = v4320.wrapping_add(3220141952u32);
    let mut v4327: u32 = 1307511548u32.wrapping_sub(v4320);
    let mut v4328: u32 =
        v3989 ^ 141u32;
    let mut v4329: u32 = v4328 << 1 as u64;
    let mut v4330: u32 =
        v4329 & 354u32;
    let mut v4331: u32 = v4328.wrapping_add(457561777u32);
    let mut v4332: u32 = v4331.wrapping_sub(v4330);
    let mut v4333: u32 =
        v4332 ^ 729142322u32;
    let mut v4334: u32 = v4333 << 1 as u64;
    let mut v4335: u32 =
        v4334 & 1075839750u32;
    let mut v4336: u32 = v4333.wrapping_add(1771984259u32);
    let mut v4337: u32 = v4336.wrapping_sub(v4335);
    let mut v4338: u32 = v4254 as u32;
    let mut v4339: u32 = v4338 << 1 as u64;
    let mut v4340: u32 =
        v4339 ^ 4202746088u32;
    let mut v4341: u32 = v4340 << 1 as u64;
    let mut v4342: u32 =
        v4341 & 3418094920u32;
    let mut v4343: u32 = v4340.wrapping_add(1709047461u32);
    let mut v4344: u32 = v4343.wrapping_sub(v4342);
    let mut v4345: u32 = v4338 << 4 as u64;
    let mut v4346: u32 =
        v4345 ^ 3557197632u32;
    let mut v4347: u32 = v4346 << 1 as u64;
    let mut v4348: u32 =
        v4347 & 135903584u32;
    let mut v4349: u32 = v4346.wrapping_add(67951801u32);
    let mut v4350: u32 = v4349.wrapping_sub(v4348);
    let mut v4351: u64 = v4270 ^ v4278;
    let mut v4352: u64 = v4351 ^ v4282;
    let mut v4353: u64 = v4352 ^ v4254;
    let mut v4354: u32 = v4353 as u32;
    let mut v4355: u32 = v4350 ^ v4337;
    let mut v4356: u32 = v4355 ^ v4344;
    let mut v4357: u32 = v4356 ^ v4354;
    let mut v4358: u32 = (v4357 as u64 >> 24 as u64) as u32;
    let mut v4359: u32 = (v4287 as u64 >> 24 as u64) as u32;
    let mut v4360: u32 = v4265 as u32;
    let mut v4361: u32 = if v4325 as ::core::ffi::c_int != 0 {
        v4326
    } else {
        v4327
    };
    let mut v4362: u64 = v4361 as u64;
    temari_spc_identifier_write(v595, 8 as u64, v4362);
    let mut v4364: u32 =
        v4357 & 255u32;
    let mut v4365: u32 = v4364 ^ v4360;
    let mut v4366: u64 = v4365 as u64;
    temari_spc_identifier_write(v593, 8 as u64, v4366);
    let mut v4368: u32 = (v4238 as u64 >> 16 as u64) as u32;
    let mut v4369: u32 =
        v4368 & 255u32;
    let mut v4370: u32 =
        v4369 ^ 109u32;
    let mut v4371: u32 = v4370 << 1 as u64;
    let mut v4372: u32 =
        v4371 & 28u32;
    let mut v4373: u32 = v4370.wrapping_add(530999822u32);
    let mut v4374: u32 = v4373.wrapping_sub(v4372);
    let mut v4375: u32 =
        v4374 ^ 266758158u32;
    let mut v4376: u32 = v4375 << 1 as u64;
    let mut v4377: u32 =
        v4376 & 545260314u32;
    let mut v4378: u32 = v4375.wrapping_add(1408482701u32);
    let mut v4379: u32 = v4378.wrapping_sub(v4377);
    let mut v4380: u32 =
        v4379 ^ 1135853447u32;
    let mut v4381: u64 = v4380 as u64;
    let mut v4382: u64 = v4381 << 2 as u64;
    let mut v4383: u64 = v4382.wrapping_add(v4087);
    let mut v4384: u64 = temari_spc_identifier_read(v4383, 4 as u64);
    let mut v4385: u64 = v4384 << 4 as u64;
    let mut v4386: u64 = v4385 & (4294967280 as u64);
    let mut v4387: u64 = v4386 ^ (3557197632 as u64);
    let mut v4388: u64 = v4387 << 1 as u64;
    let mut v4389: u64 = v4388 & (1590331904 as u64);
    let mut v4390: u64 = v4387.wrapping_sub(v4389);
    let mut v4391: u32 = v4390 as u32;
    let mut v4392: u32 = v4391.wrapping_add(795165959u32);
    let mut v4393: u32 =
        v4358 ^ 16393u32;
    let mut v4394: u64 = v4393 as u64;
    temari_spc_identifier_write(v1673, 8 as u64, v4394);
    let mut v4396: u32 =
        v4358 | 1606382525u32;
    let mut v4397: u32 =
        v4393 & 215u32;
    let mut v4398: u32 = v4397 ^ v4396;
    let mut v4399: u64 = v4398 as u64;
    temari_spc_identifier_write(v1865, 8 as u64, v4399);
    let mut v4401: u32 = v4384 as u32;
    let mut v4402: u32 = v4401 << 1 as u64;
    let mut v4403: u32 =
        v4402 ^ 4202746088u32;
    let mut v4404: u32 = v4403 << 1 as u64;
    let mut v4405: u32 =
        v4404 & 3027881596u32;
    let mut v4406: u32 = v4403.wrapping_add(1513940798u32);
    let mut v4407: u32 = v4406.wrapping_sub(v4405);
    let mut v4408: u32 = v4359 << 2 as u64;
    let mut v4409: u32 =
        v4408 ^ 776u32;
    let mut v4410: u64 = v4409 as u64;
    let mut v4411: u64 = v4125.wrapping_add(v4410);
    let mut v4412: u64 = temari_spc_identifier_read(v4411, 4 as u64);
    let mut v4413: u64 = v4412 ^ v4384;
    let mut v4414: u32 = v4413 as u32;
    let mut v4415: u32 = v4407 ^ v4414;
    let mut v4416: u32 = v4415 ^ v4392;
    let mut v4417: u32 = v4416 ^ v4359;
    let mut v4418: u32 =
        v4417 ^ 21780838u32;
    let mut v4419: u32 =
        v4418 & 1406384720u32;
    let mut v4420: u32 =
        v4419 ^ 332599888u32;
    let mut v4421: u32 = v4420 << 1 as u64;
    let mut v4422: u32 =
        v4421 & 2214663296u32;
    let mut v4423: u32 = v4420.wrapping_add(1311558598u32);
    let mut v4424: u32 = v4423.wrapping_sub(v4422);
    let mut v4425: u32 =
        v4424 ^ 238899590u32;
    let mut v4426: u32 = v4425 << 1 as u64;
    let mut v4427: u32 =
        v4426 & 264857344u32;
    let mut v4428: u32 = v4425.wrapping_add(132428715u32);
    let mut v4429: u32 = v4428.wrapping_sub(v4427);
    let mut v4430: u32 =
        v4418 & 2888582575u32;
    let mut v4431: u32 =
        v4430 ^ 2098592u32;
    let mut v4432: u32 = v4431 << 1 as u64;
    let mut v4433: u32 =
        v4432 & 1477478414u32;
    let mut v4434: u32 = v4431.wrapping_add(2140718599u32);
    let mut v4435: u32 = v4434.wrapping_sub(v4433);
    let mut v4436: u32 =
        v4435 ^ 1067111949u32;
    let mut v4437: u32 = v4436 << 1 as u64;
    let mut v4438: u32 =
        v4437 & 3776431876u32;
    let mut v4439: u32 = v4436.wrapping_add(1888215938u32);
    let mut v4440: u32 = v4439.wrapping_sub(v4438);
    let mut v4441: u32 =
        v4440 ^ 816443938u32;
    let mut v4442: u32 =
        v4429 ^ 400995243u32;
    let mut v4443: u32 = v4442 | v4441;
    let mut v4444: u32 = v4443 << 1 as u64;
    let mut v4445: u32 =
        v4444 & 2139094592u32;
    let mut v4446: u32 = v4443.wrapping_add(1069547296u32);
    let mut v4447: u32 = v4446.wrapping_sub(v4445);
    let mut v4448: u64 = temari_spc_identifier_read(v245, 4 as u64);
    let mut v4449: u32 = v4448 as u32;
    let mut v4450: u32 =
        v4449 & 255u32;
    let mut v4451: u32 =
        v4450 ^ 234u32;
    let mut v4452: u32 = v4451 << 1 as u64;
    let mut v4453: u32 =
        v4452 & 186u32;
    let mut v4454: u32 = v4451.wrapping_add(395019869u32);
    let mut v4455: u32 = v4454.wrapping_sub(v4453);
    let mut v4456: u32 =
        v4455 ^ 19113501u32;
    let mut v4457: u32 = v4456 << 1 as u64;
    let mut v4458: u32 =
        v4457 & 155207630u32;
    let mut v4459: u32 = v4456.wrapping_add(614591463u32);
    let mut v4460: u32 = v4459.wrapping_sub(v4458);
    let mut v4461: u32 =
        v4450 ^ 218u32;
    let mut v4462: u32 = v4461 << 1 as u64;
    let mut v4463: u32 =
        v4462 & 306u32;
    let mut v4464: u32 = v4461.wrapping_add(1458155417u32);
    let mut v4465: u32 = v4464.wrapping_sub(v4463);
    let mut v4466: u32 =
        v4465 ^ 509193683u32;
    let mut v4467: u32 = v4466 << 1 as u64;
    let mut v4468: u32 =
        v4467 & 20978498u32;
    let mut v4469: u32 = v4466.wrapping_add(10931617u32);
    let mut v4470: u32 = v4469.wrapping_sub(v4468);
    let mut v4471: u32 =
        v4470 ^ 1209454421u32;
    let mut v4472: u64 = v4471 as u64;
    let mut v4473: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v4474: u64 =
        v4473.wrapping_add(18446744072154471970 as u64);
    let mut v4475: u64 = v4472 << 2 as u64;
    let mut v4476: u64 = v4474.wrapping_add(v4475);
    let mut v4477: u64 = temari_spc_identifier_read(v4476, 4 as u64);
    let mut v4478: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v4479: u32 = (v4357 as u64 >> 6 as u64) as u32;
    let mut v4480: u32 =
        v4479 & 1020u32;
    let mut v4481: u32 =
        v4480 ^ 496u32;
    let mut v4482: u64 = v4481 as u64;
    let mut v4483: u64 =
        v4482.wrapping_add(18446744072051102318 as u64);
    let mut v4484: u64 = v4483.wrapping_add(v4478);
    let mut v4485: u64 = temari_spc_identifier_read(v4484, 4 as u64);
    let mut v4486: u64 = v4485 ^ v4477;
    let mut v4487: u32 = v4486 as u32;
    let mut v4488: u32 = v4460 ^ v4487;
    let mut v4489: u32 = v4488 ^ v4447;
    let mut v4490: u64 = v4489 as u64;
    let mut v4491: u64 = v4448 >> 8 as u64;
    let mut v4492: u64 = v4491 & (255 as u64);
    temari_spc_identifier_write(v3969, 8 as u64, v4492);
    let mut v4494: u32 = (v4449 as u64 >> 16 as u64) as u32;
    let mut v4495: u32 =
        v4494 & 255u32;
    let mut v4496: u32 = (v4357 as u64 >> 14 as u64) as u32;
    let mut v4497: u32 =
        v4496 & 1020u32;
    let mut v4498: u32 =
        v4497 ^ 796u32;
    let mut v4499: u64 = v4498 as u64;
    let mut v4500: u64 = v4087.wrapping_add(v4499);
    let mut v4501: u64 = temari_spc_identifier_read(v4500, 4 as u64);
    let mut v4502: u64 = v4501 & (4294967295 as u64);
    let mut v4503: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v4504: u64 =
        v7.wrapping_add(18446744073709551328 as u64);
    temari_spc_identifier_write(v4504, 8 as u64, v4502);
    let mut v4506: u64 = v4501 << 1 as u64;
    let mut v4507: u64 = v4506 & (4294967294 as u64);
    temari_spc_identifier_write(v3983, 8 as u64, v4507);
    let mut v4509: u64 = v4503 << 2 as u64;
    let mut v4510: u64 = v4509 & (17179869180 as u64);
    let mut v4511: u64 = v4510 ^ (716 as u64);
    let mut v4512: u64 = v4511.wrapping_add(v4125);
    let mut v4513: u64 = temari_spc_identifier_read(v4512, 4 as u64);
    let mut v4514: u64 = v4513 ^ v4501;
    let mut v4515: u64 = v4514 & (4294967295 as u64);
    temari_spc_identifier_write(v1769, 8 as u64, v4515);
    let mut v4517: u32 =
        v4495 ^ 88u32;
    let mut v4518: u32 = v4517 << 1 as u64;
    let mut v4519: u32 =
        v4518 & 114u32;
    let mut v4520: u32 = v4517.wrapping_add(965925689u32);
    let mut v4521: u32 = v4520.wrapping_sub(v4519);
    let mut v4522: u32 =
        v4521 ^ 395757081u32;
    let mut v4523: u32 = v4522 << 1 as u64;
    let mut v4524: u32 =
        v4523 & 470295386u32;
    let mut v4525: u32 = v4522.wrapping_add(1607324077u32);
    let mut v4526: u32 = v4525.wrapping_sub(v4524);
    let mut v4527: u32 = (v4489 as u64 >> 8 as u64) as u32;
    let mut v4528: u32 =
        v4527 & 255u32;
    let mut v4529: u32 =
        v4528 ^ 96u32;
    let mut v4530: u64 =
        v7.wrapping_add(18446744073709551264 as u64);
    temari_spc_identifier_write(v4530, 4 as u64, v4490);
    let mut v4532: u64 =
        v7.wrapping_add(18446744073709551392 as u64);
    temari_spc_identifier_write(v4532, 8 as u64, v4490);
    let mut v4534: u32 =
        v4489 & 255u32;
    let mut v4535: u64 = v4534 as u64;
    temari_spc_identifier_write(v245, 8 as u64, v4535);
    let mut v4537: u32 = (v4489 as u64 >> 7 as u64) as u32;
    let mut v4538: u32 =
        v4537 & 38u32;
    let mut v4539: u32 = v4529.wrapping_sub(v4538);
    let mut v4540: u64 = v4539 as u64;
    temari_spc_identifier_write(v1522, 8 as u64, v4540);
    let mut v4542: u32 =
        v4526 ^ 1909050569u32;
    let mut v4543: u64 = v4542 as u64;
    let mut v4544: u64 = v4543 << 2 as u64;
    let mut v4545: u64 = v4544.wrapping_add(v4087);
    let mut v4546: u64 = temari_spc_identifier_read(v4545, 4 as u64);
    let mut v4547: u32 = v4546 as u32;
    let mut v4548: u32 = v4547 << 1 as u64;
    let mut v4549: u32 = v4358 << 2 as u64;
    let mut v4550: u32 =
        v4549 ^ 208u32;
    let mut v4551: u64 = v4550 as u64;
    let mut v4552: u64 = v4125.wrapping_add(v4551);
    let mut v4553: u64 = temari_spc_identifier_read(v4552, 4 as u64);
    let mut v4554: u64 = v4553 ^ v4546;
    let mut v4555: u64 = v4554 & (4294967295 as u64);
    temari_spc_identifier_write(v716, 8 as u64, v4555);
    let mut v4557: u64 = temari_spc_identifier_read(v338, 8 as u64);
    let mut v4558: u64 = v4557 << 2 as u64;
    let mut v4559: u64 = v4558.wrapping_add(v4087);
    let mut v4560: u64 = temari_spc_identifier_read(v4559, 4 as u64);
    let mut v4561: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v4562: u32 = v4561 as u32;
    let mut v4563: u32 =
        v4562 ^ 1727218852u32;
    let mut v4564: u64 = temari_spc_identifier_read(v595, 8 as u64);
    let mut v4565: u32 = v4564 as u32;
    let mut v4566: u32 = v4563.wrapping_add(v4565);
    let mut v4567: u32 = v4566 << 1 as u64;
    let mut v4568: u32 = v4567.wrapping_add(841055620u32);
    let mut v4569: u32 =
        v4568 & 706086014u32;
    let mut v4570: u64 = temari_spc_identifier_read(v4302, 8 as u64);
    let mut v4571: u32 = v4570 as u32;
    let mut v4572: u32 =
        v4571 & 255u32;
    let mut v4573: u32 =
        v4572 ^ 1877998441u32;
    let mut v4574: u32 = v4571 << 1 as u64;
    let mut v4575: u32 =
        v4574 & 120u32;
    let mut v4576: u32 =
        v4575 ^ 40u32;
    let mut v4577: u32 = v4560 as u32;
    let mut v4578: u32 = v4577 << 4 as u64;
    let mut v4579: u32 =
        v4578 ^ 3557197632u32;
    let mut v4580: u32 = v4579 << 1 as u64;
    let mut v4581: u32 =
        v4580 & 4123307552u32;
    let mut v4582: u32 = v4579.wrapping_add(2061653788u32);
    let mut v4583: u32 = v4582.wrapping_sub(v4581);
    let mut v4584: u32 = v4577 << 1 as u64;
    let mut v4585: u32 =
        v4584 ^ 4202746088u32;
    let mut v4586: u32 = v4585 << 1 as u64;
    let mut v4587: u32 =
        v4586 & 2099568964u32;
    let mut v4588: u32 = v4585.wrapping_add(1049784483u32);
    let mut v4589: u32 = v4588.wrapping_sub(v4587);
    let mut v4590: u32 = v4589 ^ v4583;
    let mut v4591: u64 = temari_spc_identifier_read(v704, 8 as u64);
    let mut v4592: u32 = v4591 as u32;
    let mut v4593: u32 =
        v4592 & 4294967231u32;
    let mut v4594: u32 =
        v4593 ^ 537155994u32;
    let mut v4595: u32 = v4594 << 1 as u64;
    let mut v4596: u32 =
        v4595 & 1074311232u32;
    let mut v4597: u32 = v4594.wrapping_add(3094150240u32);
    let mut v4598: u32 = v4597.wrapping_sub(v4596);
    let mut v4599: u32 =
        v4598 ^ 927923290u32;
    let mut v4600: u32 = v4599 << 1 as u64;
    let mut v4601: u32 =
        v4600 & 3392782358u32;
    let mut v4602: u32 = v4599.wrapping_add(1708974091u32);
    let mut v4603: u32 = v4602.wrapping_sub(v4601);
    let mut v4604: u32 =
        v4574 ^ 18674346u32;
    let mut v4605: u32 = v4604 << 1 as u64;
    let mut v4606: u32 =
        v4605 & 200u32;
    let mut v4607: u32 = v4604.wrapping_sub(v4606);
    let mut v4608: u32 =
        v4607.wrapping_add(100u32);
    let mut v4609: u32 =
        v4608 & 270u32;
    let mut v4610: u32 =
        v4609 ^ 2754872359u32;
    let mut v4611: u32 = v4607 << 1 as u64;
    let mut v4612: u32 =
        v4611.wrapping_add(200u32);
    let mut v4613: u32 =
        v4612 & 536u32;
    let mut v4614: u32 =
        v4613 ^ 4294967287u32;
    let mut v4615: u32 = v4573.wrapping_add(3957063977u32);
    let mut v4616: u32 = v4615.wrapping_add(v4576);
    let mut v4617: u32 = v4616.wrapping_add(v4610);
    let mut v4618: u32 = v4617.wrapping_add(v4614);
    let mut v4619: u64 = v4618 as u64;
    let mut v4620: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v4621: u64 =
        v4620.wrapping_add(18446744072051102318 as u64);
    let mut v4622: u64 = v4619 << 2 as u64;
    let mut v4623: u64 = v4622.wrapping_add(v4621);
    let mut v4624: u64 = temari_spc_identifier_read(v4623, 4 as u64);
    let mut v4625: u64 = v4624 ^ v4560;
    let mut v4626: u32 = v4625 as u32;
    let mut v4627: u32 = v4590 ^ v4626;
    let mut v4628: u32 = v4566.wrapping_add(236699905u32);
    let mut v4629: u32 = v4628.wrapping_sub(v4569);
    let mut v4630: u32 = v4627 ^ v4629;
    let mut v4631: u32 = v4630 ^ v4603;
    let mut v4632: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v4633: u32 = v4632 as u32;
    let mut v4634: u32 =
        v4633 ^ 75u32;
    let mut v4635: u32 = v4634 << 1 as u64;
    let mut v4636: u32 =
        v4635 & 354u32;
    let mut v4637: u32 = v4634.wrapping_add(22524081u32);
    let mut v4638: u32 = v4637.wrapping_sub(v4636);
    let mut v4639: u32 =
        v4638 ^ 2069425u32;
    let mut v4640: u32 = v4639 << 1 as u64;
    let mut v4641: u32 =
        v4640 & 43012846u32;
    let mut v4642: u32 = v4639.wrapping_add(1103964535u32);
    let mut v4643: u32 = v4642.wrapping_sub(v4641);
    let mut v4644: u32 =
        v4633 ^ 188u32;
    let mut v4645: u32 = v4644 << 1 as u64;
    let mut v4646: u32 =
        v4645 & 220u32;
    let mut v4647: u32 = v4644.wrapping_add(129933422u32);
    let mut v4648: u32 = v4647.wrapping_sub(v4646);
    let mut v4649: u32 =
        v4648 ^ 62300204u32;
    let mut v4650: u32 = v4649 << 1 as u64;
    let mut v4651: u32 =
        v4650 & 134227962u32;
    let mut v4652: u32 = v4649.wrapping_add(879760381u32);
    let mut v4653: u32 = v4652.wrapping_sub(v4651);
    let mut v4654: u32 =
        v4653 ^ 813175718u32;
    let mut v4655: u64 = v4654 as u64;
    let mut v4656: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v4657: u64 =
        v4656.wrapping_add(18446744072154471970 as u64);
    let mut v4658: u64 = v4655 << 2 as u64;
    let mut v4659: u64 = v4657.wrapping_add(v4658);
    let mut v4660: u64 = temari_spc_identifier_read(v4659, 4 as u64);
    let mut v4661: u32 = v4660 as u32;
    let mut v4662: u32 = v4643 ^ v4661;
    let mut v4663: u32 = v4631 ^ v4662;
    let mut v4664: u32 =
        v4663 ^ 4250334754u32;
    let mut v4665: u32 =
        v4664.wrapping_add(1u32);
    let mut v4666: u32 =
        v4665 ^ 3221223359u32;
    let mut v4667: u32 =
        v4662 ^ 2412273053u32;
    let mut v4668: u32 = v4665 << 1 as u64;
    let mut v4669: u32 =
        v4668 & 2147479422u32;
    let mut v4670: u32 = v4667.wrapping_add(1073743937u32);
    let mut v4671: u32 = v4670.wrapping_add(v4666);
    let mut v4672: u32 = v4671.wrapping_add(v4669);
    let mut v4673: u32 = v4672 << 1 as u64;
    let mut v4674: u32 =
        v4673 & 1504214866u32;
    let mut v4675: u64 = temari_spc_identifier_read(v3969, 8 as u64);
    let mut v4676: u32 = v4675 as u32;
    let mut v4677: u32 =
        v4676 ^ 11u32;
    let mut v4678: u32 = v4677 << 1 as u64;
    let mut v4679: u32 =
        v4678 & 210u32;
    let mut v4680: u32 = v4677.wrapping_add(151314281u32);
    let mut v4681: u32 = v4680.wrapping_sub(v4679);
    let mut v4682: u64 = temari_spc_identifier_read(v356, 4 as u64);
    let mut v4683: u32 = v4682 as u32;
    let mut v4684: u32 =
        v4683 & 255u32;
    let mut v4685: u32 = (v4683 as u64 >> 8 as u64) as u32;
    let mut v4686: u32 =
        v4685 & 255u32;
    let mut v4687: u32 =
        v4631 ^ 1923001279u32;
    let mut v4688: u32 = v4687 << 1 as u64;
    let mut v4689: u32 =
        v4688.wrapping_add(2u32);
    let mut v4690: u32 =
        v4689 & 4084994452u32;
    let mut v4691: u32 = v4687.wrapping_add(2042497227u32);
    let mut v4692: u32 = v4691.wrapping_sub(v4690);
    let mut v4693: u32 = v4672.wrapping_add(752107433u32);
    let mut v4694: u32 = v4693.wrapping_sub(v4674);
    let mut v4695: u32 = v4692 ^ v4694;
    let mut v4696: u32 = v4695 ^ v4631;
    let mut v4697: u32 =
        v4696 ^ 3624624931u32;
    let mut v4698: u32 = v4697.wrapping_add(v4667);
    let mut v4699: u64 = temari_spc_identifier_read(v4504, 8 as u64);
    let mut v4700: u32 = v4699 as u32;
    let mut v4701: u32 = v4700 << 4 as u64;
    let mut v4702: u32 =
        v4701 ^ 3557197632u32;
    let mut v4703: u32 = v4702 << 1 as u64;
    let mut v4704: u32 =
        v4703 & 2364974144u32;
    let mut v4705: u32 = v4702.wrapping_add(1182487084u32);
    let mut v4706: u32 = v4705.wrapping_sub(v4704);
    let mut v4707: u64 = temari_spc_identifier_read(v3983, 8 as u64);
    let mut v4708: u32 = v4707 as u32;
    let mut v4709: u32 =
        v4708 ^ 4202746088u32;
    let mut v4710: u32 = v4709 << 1 as u64;
    let mut v4711: u32 =
        v4710 & 2007616456u32;
    let mut v4712: u32 = v4709.wrapping_add(1003808229u32);
    let mut v4713: u32 = v4712.wrapping_sub(v4711);
    let mut v4714: u32 = v4713 ^ v4706;
    let mut v4715: u32 =
        v4681 ^ 4579181u32;
    let mut v4716: u32 = v4715 << 1 as u64;
    let mut v4717: u32 =
        v4716 & 310556036u32;
    let mut v4718: u32 = v4715.wrapping_add(1230330562u32);
    let mut v4719: u32 = v4718.wrapping_sub(v4717);
    let mut v4720: u32 =
        v4719 ^ 1075075634u32;
    let mut v4721: u64 = v4720 as u64;
    let mut v4722: u64 = v4721 << 2 as u64;
    let mut v4723: u64 = v4722.wrapping_add(v4621);
    let mut v4724: u64 = temari_spc_identifier_read(v4723, 4 as u64);
    let mut v4725: u32 = v4724 as u32;
    let mut v4726: u64 = v4724 | (124 as u64);
    let mut v4727: u64 = v4726.wrapping_add(228 as u64);
    let mut v4728: u64 = v4727 & (128 as u64);
    let mut v4729: u64 = v4728 | (540586766 as u64);
    let mut v4730: u64 = v4728 << 1 as u64;
    let mut v4731: u64 = v4730 ^ (4291754467 as u64);
    let mut v4732: u64 = v4729.wrapping_add(v4731);
    let mut v4733: u32 = v4732 as u32;
    let mut v4734: u32 = v4733.wrapping_add(1373406128u32);
    let mut v4735: u32 =
        v4684 ^ 39u32;
    let mut v4736: u32 = v4735 << 1 as u64;
    let mut v4737: u32 =
        v4736 & 156u32;
    let mut v4738: u32 = v4735.wrapping_add(1591547214u32);
    let mut v4739: u32 = v4738.wrapping_sub(v4737);
    let mut v4740: u32 =
        v4739 ^ 245170543u32;
    let mut v4741: u32 = v4740 << 1 as u64;
    let mut v4742: u32 =
        v4741 & 2155881696u32;
    let mut v4743: u32 = v4740.wrapping_add(1206573680u32);
    let mut v4744: u32 = v4743.wrapping_sub(v4742);
    let mut v4745: u32 =
        v4684 ^ 254u32;
    let mut v4746: u32 = v4745 << 1 as u64;
    let mut v4747: u32 =
        v4746 & 116u32;
    let mut v4748: u32 = v4745.wrapping_add(477101370u32);
    let mut v4749: u32 = v4748.wrapping_sub(v4747);
    let mut v4750: u32 =
        v4749 ^ 78336318u32;
    let mut v4751: u32 = v4750 << 1 as u64;
    let mut v4752: u32 =
        v4751 & 831020412u32;
    let mut v4753: u32 = v4750.wrapping_add(485912254u32);
    let mut v4754: u32 = v4753.wrapping_sub(v4752);
    let mut v4755: u32 =
        v4725 & 4294967167u32;
    let mut v4756: u32 =
        v4755 ^ 3486078844u32;
    let mut v4757: u32 = v4756 << 1 as u64;
    let mut v4758: u32 =
        v4757 & 1449126402u32;
    let mut v4759: u32 = v4756.wrapping_add(724563201u32);
    let mut v4760: u32 = v4759.wrapping_sub(v4758);
    let mut v4761: u32 =
        v4760 ^ 52290437u32;
    let mut v4762: u32 = v4761 << 1 as u64;
    let mut v4763: u32 =
        v4762 & 3182338702u32;
    let mut v4764: u32 = v4761.wrapping_add(1591169351u32);
    let mut v4765: u32 = v4764.wrapping_sub(v4763);
    let mut v4766: u64 = temari_spc_identifier_read(v1865, 8 as u64);
    let mut v4767: u64 = v4766 << 1 as u64;
    let mut v4768: u64 = v4767 ^ (1082235013 as u64);
    let mut v4769: u64 = temari_spc_identifier_read(v1673, 8 as u64);
    let mut v4770: u64 = v4768.wrapping_add(v4769);
    let mut v4771: u32 = v4770 as u32;
    let mut v4772: u32 = v4771.wrapping_add(364470678u32);
    let mut v4773: u32 =
        v4754 ^ 70435368u32;
    let mut v4774: u64 = v4773 as u64;
    let mut v4775: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v4776: u64 = temari_spc_identifier_read(v1769, 8 as u64);
    let mut v4777: u64 =
        v4775.wrapping_add(18446744072154471970 as u64);
    let mut v4778: u64 = v4774 << 2 as u64;
    let mut v4779: u64 = v4778.wrapping_add(v4777);
    let mut v4780: u64 = temari_spc_identifier_read(v4779, 4 as u64);
    let mut v4781: u64 = v4780 ^ v4776;
    let mut v4782: u32 = v4781 as u32;
    let mut v4783: u32 = v4714 ^ v4782;
    let mut v4784: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v4785: u32 = v4784 as u32;
    let mut v4786: u32 = v4783 ^ v4785;
    let mut v4787: u32 = v4786 ^ v4744;
    let mut v4788: u32 = v4787 ^ v4734;
    let mut v4789: u32 = v4788 ^ v4765;
    let mut v4790: u32 = v4547 << 4 as u64;
    let mut v4791: u32 =
        v4790 ^ 3557197632u32;
    let mut v4792: u32 = v4791 << 1 as u64;
    let mut v4793: u32 =
        v4792 & 2059934144u32;
    let mut v4794: u32 = v4791.wrapping_add(1029967081u32);
    let mut v4795: u32 = v4794.wrapping_sub(v4793);
    let mut v4796: u32 =
        v4548 ^ 4202746088u32;
    let mut v4797: u32 = v4796 << 1 as u64;
    let mut v4798: u32 =
        v4797 & 2877076364u32;
    let mut v4799: u32 = v4796.wrapping_add(1438538183u32);
    let mut v4800: u32 = v4799.wrapping_sub(v4798);
    let mut v4801: u32 = v4800 ^ v4795;
    let mut v4802: u32 =
        v4686 ^ 180u32;
    let mut v4803: u32 = v4802 << 1 as u64;
    let mut v4804: u32 =
        v4803 & 432u32;
    let mut v4805: u32 = v4802.wrapping_add(457668056u32);
    let mut v4806: u32 = v4805.wrapping_sub(v4804);
    let mut v4807: u32 =
        v4806 ^ 1306224090u32;
    let mut v4808: u32 = v4807 << 1 as u64;
    let mut v4809: u32 =
        v4808 & 603991386u32;
    let mut v4810: u32 = v4807.wrapping_add(323067565u32);
    let mut v4811: u32 = v4810.wrapping_sub(v4809);
    let mut v4812: u64 = temari_spc_identifier_read(v700, 1 as u64);
    let mut v4813: u32 = v4812 as u32;
    let mut v4814: u32 =
        v4813 & 255u32;
    let mut v4815: u32 =
        v4814 ^ 245u32;
    let mut v4816: u32 = v4815 << 1 as u64;
    let mut v4817: u32 =
        v4816 & 368u32;
    let mut v4818: u32 = v4815.wrapping_add(3228091320u32);
    let mut v4819: u32 = v4818.wrapping_sub(v4817);
    let mut v4820: u32 =
        v4819 ^ 1365426619u32;
    let mut v4821: u32 = v4820 << 1 as u64;
    let mut v4822: u32 =
        v4821 & 315744u32;
    let mut v4823: u32 = v4820.wrapping_add(650307760u32);
    let mut v4824: u32 = v4823.wrapping_sub(v4822);
    let mut v4825: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v4826: u32 = v4825 as u32;
    let mut v4827: u32 =
        v4811 ^ 1172147712u32;
    let mut v4828: u64 = v4827 as u64;
    let mut v4829: u64 = v4828 << 2 as u64;
    let mut v4830: u64 = v4829.wrapping_add(v4621);
    let mut v4831: u64 = temari_spc_identifier_read(v4830, 4 as u64);
    let mut v4832: u32 = v4831 as u32;
    let mut v4833: u32 = (v4789 as u64 >> 16 as u64) as u32;
    let mut v4834: u32 =
        v4814 ^ 127u32;
    let mut v4835: u32 = v4834 << 1 as u64;
    let mut v4836: u32 =
        v4835 & 508u32;
    let mut v4837: u32 = v4834.wrapping_add(2610241022u32);
    let mut v4838: u32 = v4837.wrapping_sub(v4836);
    let mut v4839: u32 =
        v4838 ^ 311758502u32;
    let mut v4840: u32 = v4839 << 1 as u64;
    let mut v4841: u32 =
        v4840 & 33566208u32;
    let mut v4842: u32 = v4839.wrapping_add(2472974080u32);
    let mut v4843: u32 = v4842.wrapping_sub(v4841);
    let mut v4844: u32 =
        v4843 ^ 442926311u32;
    let mut v4845: u64 = v4844 as u64;
    let mut v4846: u64 = v4845 << 2 as u64;
    let mut v4847: u64 = v4846.wrapping_add(v4777);
    let mut v4848: u64 = temari_spc_identifier_read(v4847, 4 as u64);
    let mut v4849: u32 = v4848 as u32;
    let mut v4850: u64 = temari_spc_identifier_read(v4530, 4 as u64);
    let mut v4851: u32 = v4850 as u32;
    let mut v4852: u32 = (v4851 as u64 >> 16 as u64) as u32;
    let mut v4853: u32 =
        v4852 & 255u32;
    let mut v4854: u32 =
        v4853 ^ 2u32;
    let mut v4855: u32 = v4854 << 1 as u64;
    let mut v4856: u32 =
        v4855 & 100u32;
    let mut v4857: u32 = v4854.wrapping_add(779305266u32);
    let mut v4858: u32 = v4857.wrapping_sub(v4856);
    let mut v4859: u32 =
        v4858 ^ 2473028588u32;
    let mut v4860: u32 = v4859 << 1 as u64;
    let mut v4861: u32 =
        v4860 & 570460376u32;
    let mut v4862: u32 = v4859.wrapping_sub(v4861);
    let mut v4863: u32 = v4862.wrapping_add(3515597932u32);
    let mut v4864: u32 =
        v4853 ^ 12u32;
    let mut v4865: u32 = v4864 << 1 as u64;
    let mut v4866: u32 =
        v4865 & 78u32;
    let mut v4867: u32 = v4864.wrapping_add(3512044839u32);
    let mut v4868: u32 = v4867.wrapping_sub(v4866);
    let mut v4869: u32 =
        v4868 ^ 191221735u32;
    let mut v4870: u32 = v4869 << 1 as u64;
    let mut v4871: u32 =
        v4870 & 341838472u32;
    let mut v4872: u32 = v4869.wrapping_add(2876255556u32);
    let mut v4873: u32 = v4872.wrapping_sub(v4871);
    let mut v4874: u32 =
        v4873 ^ 1900048272u32;
    let mut v4875: u64 = v4874 as u64;
    let mut v4876: u64 = temari_spc_identifier_read(v172, 8 as u64);
    let mut v4877: u64 = v4876 << 32 as u64;
    let mut v4878: u64 =
        v4877.wrapping_add(18446734976968818688 as u64);
    let mut v4879: u64 = (v4878 as i64 >> 29 as u64) as u64;
    let mut v4880: u64 = v4879.wrapping_add(v30);
    let mut v4881: u64 = temari_spc_identifier_read(v4880, 8 as u64);
    let mut v4882: u32 =
        v4863 ^ 1822420556u32;
    let mut v4883: u32 =
        v4863 ^ 1156710310u32;
    let mut v4884: u32 = v4883.wrapping_add(v4882);
    let mut v4885: u32 =
        v4884 ^ 2199927296u32;
    let mut v4886: u64 =
        v4881.wrapping_add(18446744072643234321 as u64);
    let mut v4887: u64 = v4875 << 2 as u64;
    let mut v4888: u64 = v4887.wrapping_add(v4886);
    let mut v4889: u64 = temari_spc_identifier_read(v4888, 4 as u64);
    let mut v4890: u32 = v4889 as u32;
    let mut v4891: u32 =
        v4833 & 255u32;
    let mut v4892: u32 =
        v4891 ^ 131u32;
    let mut v4893: u32 = v4892 << 1 as u64;
    let mut v4894: u32 =
        v4893 & 440u32;
    let mut v4895: u32 = v4892.wrapping_add(296706524u32);
    let mut v4896: u32 = v4895.wrapping_sub(v4894);
    let mut v4897: u32 =
        v4896 ^ 153039597u32;
    let mut v4898: u32 = v4897 << 1 as u64;
    let mut v4899: u32 =
        v4898 & 272693364u32;
    let mut v4900: u32 = v4897.wrapping_sub(v4899);
    let mut v4901: u32 = v4900.wrapping_add(1831402554u32);
    let mut v4902: u32 =
        v4891 ^ 70u32;
    let mut v4903: u32 = v4902 << 1 as u64;
    let mut v4904: u32 =
        v4903 & 458u32;
    let mut v4905: u32 = v4902.wrapping_add(725215461u32);
    let mut v4906: u32 = v4905.wrapping_sub(v4904);
    let mut v4907: u32 =
        v4906 ^ 192606933u32;
    let mut v4908: u32 = v4907 << 1 as u64;
    let mut v4909: u32 =
        v4908 & 8784492u32;
    let mut v4910: u32 = v4907.wrapping_add(191849782u32);
    let mut v4911: u32 = v4910.wrapping_sub(v4909);
    let mut v4912: u32 =
        v4901 ^ 1972940664u32;
    let mut v4913: u32 =
        v4901 ^ 1576451730u32;
    let mut v4914: u32 = v4913.wrapping_add(v4912);
    let mut v4915: u32 =
        v4911 ^ 724336468u32;
    let mut v4916: u64 = v4915 as u64;
    let mut v4917: u32 =
        v4914 ^ 2684461092u32;
    let mut v4918: u64 = v4916 << 2 as u64;
    let mut v4919: u64 = v4918.wrapping_add(v4886);
    let mut v4920: u64 = temari_spc_identifier_read(v4919, 4 as u64);
    let mut v4921: u32 = v4920 as u32;
    let mut v4922: u32 = v4917.wrapping_add(v4921);
    let mut v4923: u64 = v4922 as u64;
    temari_spc_identifier_write(v700, 8 as u64, v4923);
    let mut v4925: u32 = v4801 ^ v4772;
    let mut v4926: u32 = v4925 ^ v4826;
    let mut v4927: u32 = v4926 ^ v4832;
    let mut v4928: u32 = v4927 ^ v4849;
    let mut v4929: u32 = v4928 ^ v4824;
    let mut v4930: u64 = v4929 as u64;
    let mut v4931: u32 = (v4929 as u64 >> 16 as u64) as u32;
    let mut v4932: u32 =
        v4931 & 255u32;
    let mut v4933: u32 =
        v4932 ^ 86u32;
    let mut v4934: u32 = (v4929 as u64 >> 15 as u64) as u32;
    let mut v4935: u32 =
        v4934 & 80u32;
    let mut v4936: u32 = v4933.wrapping_sub(v4935);
    let mut v4937: u32 = v4936.wrapping_add(164882472u32);
    let mut v4938: u32 =
        v4937 ^ 1091822377u32;
    let mut v4939: u32 = v4938 << 1 as u64;
    let mut v4940: u32 =
        v4939 & 268437364u32;
    let mut v4941: u32 = v4938.wrapping_sub(v4940);
    let mut v4942: u32 = v4941.wrapping_add(403612602u32);
    let mut v4943: u32 =
        v4932 ^ 218u32;
    let mut v4944: u32 = v4943 << 1 as u64;
    let mut v4945: u32 =
        v4944 & 170u32;
    let mut v4946: u32 = v4943.wrapping_add(11940693u32);
    let mut v4947: u32 = v4946.wrapping_sub(v4945);
    let mut v4948: u32 =
        v4947 ^ 37401943u32;
    let mut v4949: u32 = v4948 << 1 as u64;
    let mut v4950: u32 =
        v4949 & 18355118u32;
    let mut v4951: u32 = v4948.wrapping_add(1306421719u32);
    let mut v4952: u32 = v4951.wrapping_sub(v4950);
    let mut v4953: u32 =
        v4942 ^ 1355720892u32;
    let mut v4954: u32 =
        v4942 ^ 2023799126u32;
    let mut v4955: u32 = v4954.wrapping_add(v4953);
    let mut v4956: u64 = v4955 as u64;
    temari_spc_identifier_write(v38, 4 as u64, v4956);
    let mut v4958: u32 =
        v4952 ^ 1330835386u32;
    let mut v4959: u64 = v4958 as u64;
    let mut v4960: u32 =
        v4955 ^ 3223519237u32;
    let mut v4961: u64 = v4959 << 2 as u64;
    let mut v4962: u64 = v4961.wrapping_add(v4886);
    let mut v4963: u64 = temari_spc_identifier_read(v4962, 4 as u64);
    let mut v4964: u32 = v4963 as u32;
    let mut v4965: u32 = v4960.wrapping_add(v4964);
    let mut v4966: u64 = v4965 as u64;
    temari_spc_identifier_write(v49, 8 as u64, v4966);
    let mut v4968: u32 = v4698 << 1 as u64;
    let mut v4969: u32 =
        v4968 & 3969612924u32;
    let mut v4970: u32 = v4698.wrapping_sub(v4969);
    let mut v4971: u32 = v4970.wrapping_add(1984806462u32);
    let mut v4972: u32 = (v4971 as u64 >> 16 as u64) as u32;
    let mut v4973: u32 =
        v4972 & 255u32;
    let mut v4974: u32 =
        v4973 ^ 49u32;
    let mut v4975: u32 = v4974 << 1 as u64;
    let mut v4976: u32 =
        v4975 & 338u32;
    let mut v4977: u32 = v4974.wrapping_add(963555241u32);
    let mut v4978: u32 = v4977.wrapping_sub(v4976);
    let mut v4979: u32 =
        v4978 ^ 153010125u32;
    let mut v4980: u32 = v4979 << 1 as u64;
    let mut v4981: u32 =
        v4980 & 1086354982u32;
    let mut v4982: u32 = v4979.wrapping_sub(v4981);
    let mut v4983: u32 = v4982.wrapping_add(577256211u32);
    let mut v4984: u32 =
        v4973 ^ 185u32;
    let mut v4985: u32 = v4984 << 1 as u64;
    let mut v4986: u32 =
        v4985 & 394u32;
    let mut v4987: u32 = v4984.wrapping_add(53141445u32);
    let mut v4988: u32 = v4987.wrapping_sub(v4986);
    let mut v4989: u32 =
        v4988 ^ 84466097u32;
    let mut v4990: u32 = v4989 << 1 as u64;
    let mut v4991: u32 =
        v4990 & 4213370u32;
    let mut v4992: u32 = v4989.wrapping_add(140617021u32);
    let mut v4993: u32 = v4992.wrapping_sub(v4991);
    let mut v4994: u32 =
        v4983 ^ 3991393477u32;
    let mut v4995: u32 =
        v4983 ^ 3314140463u32;
    let mut v4996: u32 = v4995.wrapping_add(v4994);
    let mut v4997: u64 = v4996 as u64;
    temari_spc_identifier_write(v617, 8 as u64, v4997);
    let mut v4999: u32 =
        v4993 ^ 239313768u32;
    let mut v5000: u64 = v4999 as u64;
    let mut v5001: u32 =
        v4996 ^ 1996349367u32;
    let mut v5002: u64 = v5000 << 2 as u64;
    let mut v5003: u64 = v5002.wrapping_add(v4886);
    let mut v5004: u64 = temari_spc_identifier_read(v5003, 4 as u64);
    let mut v5005: u32 = v5004 as u32;
    let mut v5006: u32 = v5001.wrapping_add(v5005);
    let mut v5007: u64 = v5006 as u64;
    temari_spc_identifier_write(v184, 8 as u64, v5007);
    let mut v5009: u64 =
        v4877.wrapping_add(18446736145199923200 as u64);
    let mut v5010: u64 = (v5009 as i64 >> 29 as u64) as u64;
    let mut v5011: u64 = v5010.wrapping_add(v30);
    let mut v5012: u64 = temari_spc_identifier_read(v5011, 8 as u64);
    let mut v5013: u64 =
        v5012.wrapping_add(18446744071950488833 as u64);
    let mut v5014: u32 = (v4971 as u64 >> 22 as u64) as u32;
    let mut v5015: u32 =
        v5014 & 1020u32;
    let mut v5016: u32 =
        v5015 ^ 948u32;
    let mut v5017: u64 = v5016 as u64;
    let mut v5018: u64 = v5013.wrapping_add(v5017);
    let mut v5019: u64 = temari_spc_identifier_read(v5018, 4 as u64);
    let mut v5020: u32 = v5019 as u32;
    let mut v5021: u32 = (v5020 as u64 >> 1 as u64) as u32;
    let mut v5022: u32 =
        v5021 & 67351192u32;
    let mut v5023: u32 =
        v5022 ^ 205320u32;
    let mut v5024: u32 = v5023 << 1 as u64;
    let mut v5025: u32 =
        v5024 & 278784u32;
    let mut v5026: u32 = v5023.wrapping_add(329410017u32);
    let mut v5027: u32 = v5026.wrapping_sub(v5025);
    let mut v5028: u32 =
        v5027 ^ 3269651584u32;
    let mut v5029: u32 = v5028 << 1 as u64;
    let mut v5030: u32 =
        v5029 & 2856365840u32;
    let mut v5031: u32 = v5028.wrapping_add(4154480524u32);
    let mut v5032: u32 = v5031.wrapping_sub(v5030);
    let mut v5033: u32 = v4884 << 1 as u64;
    let mut v5034: u32 =
        v5033 & 2042596350u32;
    let mut v5035: u32 = v4890.wrapping_add(1812970573u32);
    let mut v5036: u32 = v5035.wrapping_add(v4885);
    let mut v5037: u32 = v5036.wrapping_sub(v5034);
    let mut v5038: u32 = v5037 << 1 as u64;
    let mut v5039: u32 =
        v5038 & 988270202u32;
    temari_spc_identifier_write(v716, 8 as u64, v4930);
    let mut v5041: u32 =
        v4929 & 255u32;
    let mut v5042: u32 =
        v5041 ^ 123u32;
    let mut v5043: u32 = v5042 << 1 as u64;
    let mut v5044: u32 =
        v5043 & 164u32;
    let mut v5045: u32 = v5042.wrapping_add(848258130u32);
    let mut v5046: u32 = v5045.wrapping_sub(v5044);
    let mut v5047: u32 =
        v5046 ^ 310995907u32;
    let mut v5048: u32 = v5047 << 1 as u64;
    let mut v5049: u32 =
        v5048 & 265648u32;
    let mut v5050: u32 = v5047.wrapping_add(12760792u32);
    let mut v5051: u32 = v5050.wrapping_sub(v5049);
    let mut v5052: u32 = (v4789 as u64 >> 8 as u64) as u32;
    let mut v5053: u32 =
        v5052 & 255u32;
    let mut v5054: u32 =
        v5053 ^ 124u32;
    let mut v5055: u32 = v5054 << 1 as u64;
    let mut v5056: u32 =
        v5055 & 470u32;
    let mut v5057: u32 = v5054.wrapping_add(1840430571u32);
    let mut v5058: u32 = v5057.wrapping_sub(v5056);
    let mut v5059: u32 =
        v5058 ^ 565247463u32;
    let mut v5060: u32 = v5059 << 1 as u64;
    let mut v5061: u32 =
        v5060 & 2147486024u32;
    let mut v5062: u32 = v5059.wrapping_add(1916900516u32);
    let mut v5063: u32 = v5062.wrapping_sub(v5061);
    let mut v5064: u32 =
        v5051 ^ 549763551u32;
    let mut v5065: u64 = v5064 as u64;
    let mut v5066: u64 =
        v4877.wrapping_add(18446738004920762368 as u64);
    let mut v5067: u64 = (v5066 as i64 >> 29 as u64) as u64;
    let mut v5068: u64 = v5067.wrapping_add(v30);
    let mut v5069: u64 = temari_spc_identifier_read(v5068, 8 as u64);
    temari_spc_identifier_write(v704, 8 as u64, v5069);
    let mut v5071: u64 =
        v5069.wrapping_add(18446744073050448914 as u64);
    let mut v5072: u64 = v5065 << 2 as u64;
    let mut v5073: u64 = v5071.wrapping_add(v5072);
    let mut v5074: u64 = temari_spc_identifier_read(v5073, 4 as u64);
    let mut v5075: u32 =
        v5063 ^ 1044632728u32;
    let mut v5076: u64 = v5075 as u64;
    let mut v5077: u64 =
        v4877.wrapping_add(18446736231099269120 as u64);
    let mut v5078: u64 = (v5077 as i64 >> 29 as u64) as u64;
    let mut v5079: u64 = v5078.wrapping_add(v30);
    let mut v5080: u64 = temari_spc_identifier_read(v5079, 8 as u64);
    let mut v5081: u64 =
        v5080.wrapping_add(18446744072373261293 as u64);
    let mut v5082: u64 = v5076 << 2 as u64;
    let mut v5083: u64 = v5081.wrapping_add(v5082);
    let mut v5084: u64 = temari_spc_identifier_read(v5083, 4 as u64);
    let mut v5085: u64 = v5074 ^ v5084;
    let mut v5086: u64 = v5085 ^ v5019;
    let mut v5087: u32 = v5086 as u32;
    let mut v5088: u32 = v5037.wrapping_add(494135101u32);
    let mut v5089: u32 = v5088.wrapping_sub(v5039);
    let mut v5090: u32 = v5089 ^ v5087;
    let mut v5091: u32 = v5090 ^ v5032;
    let mut v5092: u32 = (v4929 as u64 >> 8 as u64) as u32;
    let mut v5093: u32 =
        v5092 & 255u32;
    let mut v5094: u32 =
        v5093 ^ 167u32;
    let mut v5095: u32 = v5094 << 1 as u64;
    let mut v5096: u32 =
        v5095 & 474u32;
    let mut v5097: u32 = v5094.wrapping_add(1999132141u32);
    let mut v5098: u32 = v5097.wrapping_sub(v5096);
    let mut v5099: u32 =
        v5098 ^ 933844844u32;
    let mut v5100: u32 = v5099 << 1 as u64;
    let mut v5101: u32 =
        v5100 & 16781232u32;
    let mut v5102: u32 = v5099.wrapping_add(451037144u32);
    let mut v5103: u32 = v5102.wrapping_sub(v5101);
    let mut v5104: u32 =
        v4789 & 255u32;
    let mut v5105: u32 =
        v5104 ^ 236u32;
    let mut v5106: u32 = v4789 << 1 as u64;
    let mut v5107: u32 =
        v5106 & 34u32;
    let mut v5108: u32 = v5105.wrapping_sub(v5107);
    let mut v5109: u64 = v5108 as u64;
    temari_spc_identifier_write(v1673, 8 as u64, v5109);
    let mut v5111: u64 = temari_spc_identifier_read(v4532, 8 as u64);
    let mut v5112: u64 = v5111 >> 22 as u64;
    let mut v5113: u64 = v5112 & (1020 as u64);
    let mut v5114: u64 = v5113 ^ (872 as u64);
    let mut v5115: u64 = v5114.wrapping_add(v5013);
    let mut v5116: u64 = temari_spc_identifier_read(v5115, 4 as u64);
    let mut v5117: u32 =
        v5103 ^ 1516455358u32;
    let mut v5118: u64 = v5117 as u64;
    let mut v5119: u64 = v5118 << 2 as u64;
    let mut v5120: u64 = v5119.wrapping_add(v5081);
    let mut v5121: u64 = temari_spc_identifier_read(v5120, 4 as u64);
    let mut v5122: u64 = v5121 ^ v5116;
    let mut v5123: u64 = v5122 & (4294967295 as u64);
    temari_spc_identifier_write(v338, 4 as u64, v5123);
    let mut v5125: u32 = (v4971 as u64 >> 8 as u64) as u32;
    let mut v5126: u32 =
        v5125 & 255u32;
    let mut v5127: u32 =
        v5126 ^ 112u32;
    let mut v5128: u32 = v5127 << 1 as u64;
    let mut v5129: u32 =
        v5128 & 448u32;
    let mut v5130: u32 = v5127.wrapping_add(3828599264u32);
    let mut v5131: u32 = v5130.wrapping_sub(v5129);
    let mut v5132: u32 =
        v5131 ^ 657975462u32;
    let mut v5133: u32 = v5132 << 1 as u64;
    let mut v5134: u32 =
        v5133 & 33557892u32;
    let mut v5135: u32 = v5132.wrapping_add(3116537538u32);
    let mut v5136: u32 = v5135.wrapping_sub(v5134);
    let mut v5137: u32 = v5091 << 1 as u64;
    let mut v5138: u32 =
        v5137 ^ 2088968978u32;
    let mut v5139: u32 = v5138 << 1 as u64;
    let mut v5140: u32 =
        v5139 & 3111840684u32;
    let mut v5141: u32 = v5138.wrapping_sub(v5140);
    let mut v5142: u32 = v5141.wrapping_add(1555920343u32);
    let mut v5143: u32 =
        v5091 ^ 3191968137u32;
    let mut v5144: u32 = v5143.wrapping_add(1797059730u32);
    let mut v5145: u32 =
        v5144 ^ 1988603711u32;
    let mut v5146: u32 = v5144 << 1 as u64;
    let mut v5147: u32 =
        v5146 & 3977207422u32;
    let mut v5148: u32 = v5147.wrapping_add(v5145);
    let mut v5149: u32 =
        v5142 & 3594119460u32;
    let mut v5150: u32 =
        v5149 ^ 905541125u32;
    let mut v5151: u32 = v5148.wrapping_add(v5150);
    let mut v5152: u32 =
        v4971 & 255u32;
    let mut v5153: u32 = v5142 << 1 as u64;
    let mut v5154: u32 =
        v5153 & 745787464u32;
    let mut v5155: u32 =
        v5154 ^ 3616358391u32;
    let mut v5156: u32 = v5151.wrapping_add(v5155);
    let mut v5157: u32 = v5156 << 1 as u64;
    let mut v5158: u32 = v5157.wrapping_add(1332769666u32);
    let mut v5159: u32 =
        v5158 & 2060597358u32;
    let mut v5160: u32 = v5156.wrapping_add(1696683512u32);
    let mut v5161: u32 = v5160.wrapping_sub(v5159);
    let mut v5162: u64 = v5161 as u64;
    temari_spc_identifier_write(v356, 8 as u64, v5162);
    let mut v5164: u32 =
        v5161 & 255u32;
    let mut v5165: u64 = v5164 as u64;
    temari_spc_identifier_write(v735, 8 as u64, v5165);
    temari_spc_identifier_write(v595, 4 as u64, v5162);
    let mut v5168: u32 = (v5161 as u64 >> 8 as u64) as u32;
    let mut v5169: u32 =
        v5168 & 255u32;
    let mut v5170: u64 = v5169 as u64;
    temari_spc_identifier_write(v593, 8 as u64, v5170);
    let mut v5172: u32 = (v4789 as u64 >> 22 as u64) as u32;
    let mut v5173: u32 =
        v5172 & 1020u32;
    let mut v5174: u32 =
        v5173 ^ 80u32;
    let mut v5175: u64 = v5174 as u64;
    let mut v5176: u64 = v5013.wrapping_add(v5175);
    let mut v5177: u64 = temari_spc_identifier_read(v5176, 4 as u64);
    let mut v5178: u32 =
        v5136 ^ 2059843457u32;
    let mut v5179: u64 = v5178 as u64;
    let mut v5180: u64 = v5179 << 2 as u64;
    let mut v5181: u64 = v5180.wrapping_add(v5081);
    let mut v5182: u64 = temari_spc_identifier_read(v5181, 4 as u64);
    let mut v5183: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v5184: u64 = v5183 >> 22 as u64;
    let mut v5185: u64 = v5184 & (1020 as u64);
    let mut v5186: u64 = v5185 ^ (164 as u64);
    let mut v5187: u64 = v5186.wrapping_add(v5013);
    let mut v5188: u64 = temari_spc_identifier_read(v5187, 4 as u64);
    let mut v5189: u64 = temari_spc_identifier_read(v1522, 8 as u64);
    let mut v5190: u32 = v5189 as u32;
    let mut v5191: u32 = v5190.wrapping_add(1954713363u32);
    let mut v5192: u32 =
        v5191 ^ 379817491u32;
    let mut v5193: u32 = v5192 << 1 as u64;
    let mut v5194: u32 =
        v5193 & 1073846006u32;
    let mut v5195: u32 = v5192.wrapping_add(743099259u32);
    let mut v5196: u32 = v5195.wrapping_sub(v5194);
    let mut v5197: u32 =
        v5196 ^ 1315687157u32;
    let mut v5198: u64 = v5197 as u64;
    let mut v5199: u64 = v5198 << 2 as u64;
    let mut v5200: u64 = v5199.wrapping_add(v5081);
    let mut v5201: u64 = temari_spc_identifier_read(v5200, 4 as u64);
    let mut v5202: u32 = v5116 as u32;
    let mut v5203: u32 = (v5202 as u64 >> 1 as u64) as u32;
    let mut v5204: u32 =
        v5203 & 67351192u32;
    let mut v5205: u32 =
        v5204 ^ 67211904u32;
    let mut v5206: u32 = v5205 << 1 as u64;
    let mut v5207: u32 =
        v5206 & 134374400u32;
    let mut v5208: u32 = v5205.wrapping_add(498693665u32);
    let mut v5209: u32 = v5208.wrapping_sub(v5207);
    let mut v5210: u32 =
        v5209 ^ 161053356u32;
    let mut v5211: u32 = v5210 << 1 as u64;
    let mut v5212: u32 =
        v5211 & 269636610u32;
    let mut v5213: u32 = v5210.wrapping_add(168372739u32);
    let mut v5214: u32 = v5213.wrapping_sub(v5212);
    let mut v5215: u32 = v4914 << 1 as u64;
    let mut v5216: u32 =
        v5215 & 1073528758u32;
    let mut v5217: u64 = temari_spc_identifier_read(v700, 8 as u64);
    let mut v5218: u32 = v5217 as u32;
    let mut v5219: u32 = v5218.wrapping_sub(v5216);
    let mut v5220: u32 = v5219 << 1 as u64;
    let mut v5221: u32 = v5220.wrapping_add(509389906u32);
    let mut v5222: u32 =
        v5221 & 388860242u32;
    let mut v5223: u32 =
        v5152 ^ 32u32;
    let mut v5224: u32 = v5223 << 1 as u64;
    let mut v5225: u32 =
        v5224 & 326u32;
    let mut v5226: u32 = v5223.wrapping_add(1013857955u32);
    let mut v5227: u32 = v5226.wrapping_sub(v5225);
    let mut v5228: u32 =
        v5227 ^ 211695275u32;
    let mut v5229: u32 = v5228 << 1 as u64;
    let mut v5230: u32 =
        v5229 & 27264340u32;
    let mut v5231: u32 = v5228.wrapping_add(248717994u32);
    let mut v5232: u32 = v5231.wrapping_sub(v5230);
    let mut v5233: u32 =
        v5232 ^ 1042492025u32;
    let mut v5234: u64 = v5233 as u64;
    let mut v5235: u64 = temari_spc_identifier_read(v704, 8 as u64);
    let mut v5236: u64 =
        v5235.wrapping_add(18446744073050448914 as u64);
    let mut v5237: u64 = v5234 << 2 as u64;
    let mut v5238: u64 = v5236.wrapping_add(v5237);
    let mut v5239: u64 = temari_spc_identifier_read(v5238, 4 as u64);
    let mut v5240: u32 = v5239 as u32;
    let mut v5241: u32 = v5240 << 1 as u64;
    let mut v5242: u32 =
        v5241 ^ 4180751780u32;
    let mut v5243: u32 = v5242 << 1 as u64;
    let mut v5244: u32 =
        v5243 & 903924560u32;
    let mut v5245: u32 = v5242.wrapping_sub(v5244);
    let mut v5246: u32 = v5245.wrapping_add(988833192u32);
    let mut v5247: u32 =
        v5240 ^ 2090375890u32;
    let mut v5248: u32 = v5247.wrapping_add(2544181448u32);
    let mut v5249: u32 =
        v5248 ^ 939523325u32;
    let mut v5250: u32 = v5248 << 1 as u64;
    let mut v5251: u32 =
        v5250 & 1879046650u32;
    let mut v5252: u32 = v5251.wrapping_add(v5249);
    let mut v5253: u32 =
        v5246 & 793395600u32;
    let mut v5254: u32 =
        v5253 ^ 710000961u32;
    let mut v5255: u32 = v5252.wrapping_add(v5254);
    let mut v5256: u32 = v5245 << 1 as u64;
    let mut v5257: u32 = v5256.wrapping_add(1977666384u32);
    let mut v5258: u32 =
        v5257 & 1586790944u32;
    let mut v5259: u32 =
        v5258 ^ 2877259263u32;
    let mut v5260: u32 = v5255.wrapping_add(v5259);
    let mut v5261: u32 = v5260 << 1 as u64;
    let mut v5262: u32 = v5261.wrapping_add(266142854u32);
    let mut v5263: u32 =
        v5262 & 306106156u32;
    let mut v5264: u64 = temari_spc_identifier_read(v338, 4 as u64);
    let mut v5265: u32 = v5264 as u32;
    let mut v5266: u32 = v5214 ^ v5265;
    let mut v5267: u32 = v5219.wrapping_add(1522866898u32);
    let mut v5268: u32 = v5267.wrapping_sub(v5222);
    let mut v5269: u32 = v5266 ^ v5268;
    let mut v5270: u32 = v5260.wrapping_add(3507349977u32);
    let mut v5271: u32 = v5270.wrapping_sub(v5263);
    let mut v5272: u32 = v5269 ^ v5271;
    let mut v5273: u32 = v5177 as u32;
    let mut v5274: u32 = (v5273 as u64 >> 1 as u64) as u32;
    let mut v5275: u32 =
        v5274 & 67351192u32;
    let mut v5276: u32 =
        v5275 ^ 176152u32;
    let mut v5277: u32 = v5276 << 1 as u64;
    let mut v5278: u32 =
        v5277 & 134554896u32;
    let mut v5279: u32 = v5276.wrapping_add(352492202u32);
    let mut v5280: u32 = v5279.wrapping_sub(v5278);
    let mut v5281: u32 =
        v5280 ^ 201898922u32;
    let mut v5282: u32 = v5281 << 1 as u64;
    let mut v5283: u32 =
        v5282 & 33339872u32;
    let mut v5284: u32 = v5281.wrapping_add(16669939u32);
    let mut v5285: u32 = v5284.wrapping_sub(v5283);
    let mut v5286: u64 = temari_spc_identifier_read(v38, 4 as u64);
    let mut v5287: u32 = v5286 as u32;
    let mut v5288: u32 = v5287 << 1 as u64;
    let mut v5289: u32 =
        v5288 & 2142896116u32;
    let mut v5290: u64 = temari_spc_identifier_read(v49, 8 as u64);
    let mut v5291: u32 = v5290 as u32;
    let mut v5292: u32 = v5291.wrapping_sub(v5289);
    let mut v5293: u32 = v5292 << 1 as u64;
    let mut v5294: u32 = v5293.wrapping_add(1578757264u32);
    let mut v5295: u32 =
        v5294 & 3373685152u32;
    let mut v5296: u64 = temari_spc_identifier_read(v245, 8 as u64);
    let mut v5297: u64 = v5296 << 2 as u64;
    let mut v5298: u64 = v5297 & (17179869180 as u64);
    let mut v5299: u64 = v5298 ^ (368 as u64);
    let mut v5300: u64 = v5299.wrapping_add(v5236);
    let mut v5301: u64 = temari_spc_identifier_read(v5300, 4 as u64);
    let mut v5302: u64 = v5182 ^ v5301;
    let mut v5303: u64 = v5302 ^ v5177;
    let mut v5304: u32 = v5303 as u32;
    let mut v5305: u32 = v5292.wrapping_add(2476221208u32);
    let mut v5306: u32 = v5305.wrapping_sub(v5295);
    let mut v5307: u32 = v5285 ^ v5304;
    let mut v5308: u32 = v5307 ^ v5306;
    let mut v5309: u64 = v5308 as u64;
    temari_spc_identifier_write(v49, 4 as u64, v5309);
    let mut v5311: u32 = v5188 as u32;
    let mut v5312: u32 = (v5311 as u64 >> 1 as u64) as u32;
    let mut v5313: u32 =
        v5312 & 67351192u32;
    let mut v5314: u32 =
        v5313 ^ 67175040u32;
    let mut v5315: u32 = v5314 << 1 as u64;
    let mut v5316: u32 =
        v5315 & 134496272u32;
    let mut v5317: u32 = v5314.wrapping_add(1326064746u32);
    let mut v5318: u32 = v5317.wrapping_sub(v5316);
    let mut v5319: u32 =
        v5318 ^ 693891362u32;
    let mut v5320: u32 = v5319 << 1 as u64;
    let mut v5321: u32 =
        v5320 & 1287620128u32;
    let mut v5322: u32 = v5319.wrapping_add(662686485u32);
    let mut v5323: u32 = v5322.wrapping_sub(v5321);
    let mut v5324: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v5325: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v5326: u64 = v5324 << 1 as u64;
    let mut v5327: u64 = v5326 & (3992698734 as u64);
    let mut v5328: u64 = v5327.wrapping_add(v5325);
    let mut v5329: u32 = v5328 as u32;
    let mut v5330: u32 = v5329 << 1 as u64;
    let mut v5331: u32 = v5330.wrapping_add(4033097008u32);
    let mut v5332: u32 =
        v5331 & 3383989660u32;
    let mut v5333: u64 = temari_spc_identifier_read(v1673, 8 as u64);
    let mut v5334: u32 = v5333 as u32;
    let mut v5335: u32 = v5334.wrapping_add(1141568785u32);
    let mut v5336: u32 =
        v5335 ^ 86429735u32;
    let mut v5337: u32 = v5336 << 1 as u64;
    let mut v5338: u32 =
        v5337 & 1576512u32;
    let mut v5339: u32 = v5336.wrapping_add(848185120u32);
    let mut v5340: u32 = v5339.wrapping_sub(v5338);
    let mut v5341: u32 =
        v5340 ^ 1940021942u32;
    let mut v5342: u64 = v5341 as u64;
    let mut v5343: u64 = v5342 << 2 as u64;
    let mut v5344: u64 = v5343.wrapping_add(v5236);
    let mut v5345: u64 = temari_spc_identifier_read(v5344, 4 as u64);
    let mut v5346: u64 = v5201 ^ v5345;
    let mut v5347: u64 = v5346 ^ v5188;
    let mut v5348: u32 = v5347 as u32;
    let mut v5349: u32 = v5329.wrapping_add(3708543334u32);
    let mut v5350: u32 = v5349.wrapping_sub(v5332);
    let mut v5351: u32 = v5323 ^ v5348;
    let mut v5352: u32 = v5351 ^ v5350;
    let mut v5353: u64 = v5352 as u64;
    let mut v5354: u32 =
        v5272 & 255u32;
    let mut v5355: u32 =
        v5354 ^ 251u32;
    let mut v5356: u32 = v5355 << 1 as u64;
    let mut v5357: u32 =
        v5356 & 344u32;
    let mut v5358: u32 = v5355.wrapping_add(3403965356u32);
    let mut v5359: u32 = v5358.wrapping_sub(v5357);
    let mut v5360: u32 =
        v5359 ^ 786704204u32;
    let mut v5361: u32 = v5360 << 1 as u64;
    let mut v5362: u32 =
        v5361 & 1208007412u32;
    let mut v5363: u32 = v5360.wrapping_add(3209059706u32);
    let mut v5364: u32 = v5363.wrapping_sub(v5362);
    let mut v5365: u32 =
        v5364 ^ 1531320599u32;
    let mut v5366: u64 = v5365 as u64;
    let mut v5367: u64 = temari_spc_identifier_read(v172, 8 as u64);
    let mut v5368: u64 = v5367 << 32 as u64;
    let mut v5369: u64 =
        v5368.wrapping_add(18446735260436660224 as u64);
    let mut v5370: u64 = (v5369 as i64 >> 29 as u64) as u64;
    let mut v5371: u64 = v5370.wrapping_add(v30);
    let mut v5372: u64 = temari_spc_identifier_read(v5371, 8 as u64);
    let mut v5373: u64 =
        v5372.wrapping_add(18446744072964641617 as u64);
    let mut v5374: u64 = v5373.wrapping_add(v5366);
    let mut v5375: u64 = temari_spc_identifier_read(v5374, 1 as u64);
    temari_spc_identifier_write(v716, 8 as u64, v5372);
    let mut v5377: u8 = v5375 as u8;
    let mut v5378: u8 =
        v5377 ^ 71u8;
    let mut v5379: u8 =
        v5378.wrapping_mul(226u8);
    let mut v5380: u8 =
        v5379 & 244u8;
    let mut v5381: u8 =
        v5378.wrapping_mul(241u8);
    let mut v5382: u8 =
        v5381 ^ 250u8;
    let mut v5383: u64 = v5375 << 5 as u64;
    let mut v5384: u64 = v5375 << 4 as u64;
    let mut v5385: u64 = v5384 & (112 as u64);
    let mut v5386: u64 = v5385 ^ (18446744073709551615 as u64);
    let mut v5387: u64 = v5383.wrapping_add(v5386);
    let mut v5388: u8 =
        v5378.wrapping_mul(68u8);
    let mut v5389: u8 =
        v5388 & 116u8;
    let mut v5390: u8 = v5379.wrapping_sub(v5389);
    let mut v5391: u8 = v5390 << 1 as u64;
    let mut v5392: u8 =
        v5390.wrapping_add(123u8);
    let mut v5393: u8 =
        v5392 & 86u8;
    let mut v5394: u8 =
        v5393 ^ 147u8;
    let mut v5395: u8 =
        v5391.wrapping_add(54u8);
    let mut v5396: u8 =
        v5395 & 44u8;
    let mut v5397: u8 =
        v5396 ^ 219u8;
    let mut v5398: u8 =
        v5382.wrapping_add(1u8);
    let mut v5399: u8 = v5398.wrapping_add(v5380);
    let mut v5400: u8 = v5399.wrapping_add(v5394);
    let mut v5401: u8 = v5400.wrapping_add(v5397);
    let mut v5402: u8 = v5401 << 1 as u64;
    let mut v5403: u8 =
        30u8.wrapping_sub(v5402);
    let mut v5404: u8 =
        v5403 | 159u8;
    let mut v5405: u8 =
        v5401.wrapping_add(161u8);
    let mut v5406: u8 = v5405.wrapping_add(v5404);
    let mut v5407: u8 = v5387 as u8;
    let mut v5408: u8 =
        v5407 & 240u8;
    let mut v5409: u8 =
        v5408.wrapping_add(150u8);
    let mut v5410: u64 =
        v7.wrapping_add(18446744073709542000 as u64);
    let mut v5411: u64 = temari_spc_identifier_read(v5410, 8 as u64);
    let mut v5412: u8 = v5409 ^ v5406;
    let mut v5413: u8 =
        v5412 ^ 70u8;
    let mut v5414: u64 = v5411.wrapping_add(7 as u64);
    let mut v5415: u64 = v5413 as u64;
    temari_spc_identifier_write(v5414, 1 as u64, v5415);
    let mut v5417: u32 = (v5352 as u64 >> 8 as u64) as u32;
    let mut v5418: u32 =
        v5417 & 255u32;
    let mut v5419: u32 =
        v5418 ^ 5u32;
    let mut v5420: u32 = v5419 << 1 as u64;
    let mut v5421: u32 =
        v5420 & 380u32;
    let mut v5422: u32 = v5419.wrapping_add(2620068798u32);
    let mut v5423: u32 = v5422.wrapping_sub(v5421);
    let mut v5424: u32 =
        v5423 ^ 476998575u32;
    let mut v5425: u32 = v5424 << 1 as u64;
    let mut v5426: u32 =
        v5425 & 8558132u32;
    let mut v5427: u32 = v5424.wrapping_add(1752910618u32);
    let mut v5428: u32 = v5427.wrapping_sub(v5426);
    let mut v5429: u32 =
        v5428 ^ 3896390550u32;
    let mut v5430: u64 = v5429 as u64;
    let mut v5431: u64 =
        v5368.wrapping_add(18446737579719000064 as u64);
    let mut v5432: u64 = (v5431 as i64 >> 29 as u64) as u64;
    let mut v5433: u64 = v5432.wrapping_add(v30);
    let mut v5434: u64 = temari_spc_identifier_read(v5433, 8 as u64);
    temari_spc_identifier_write(v617, 8 as u64, v5434);
    let mut v5436: u64 =
        v5434.wrapping_add(18446744073642079797 as u64);
    let mut v5437: u64 = v5436.wrapping_add(v5430);
    let mut v5438: u64 = temari_spc_identifier_read(v5437, 1 as u64);
    let mut v5439: u64 = v5438 << 1 as u64;
    let mut v5440: u64 = (56 as u64).wrapping_sub(v5439);
    let mut v5441: u64 = v5440 | (211 as u64);
    let mut v5442: u64 = temari_spc_identifier_read(v356, 8 as u64);
    let mut v5443: u64 = v5442 >> 24 as u64;
    let mut v5444: u64 = v5443 & (255 as u64);
    let mut v5445: u64 = v5444 ^ (76 as u64);
    let mut v5446: u64 = v5438.wrapping_add(122 as u64);
    let mut v5447: u64 = v5446.wrapping_add(v5441);
    let mut v5448: u64 = v5411.wrapping_add(14 as u64);
    let mut v5449: u64 = v5447 & (255 as u64);
    let mut v5450: u64 = v5449 ^ (149 as u64);
    temari_spc_identifier_write(v5448, 1 as u64, v5450);
    let mut v5452: u64 =
        v5368.wrapping_add(18446736617646325760 as u64);
    let mut v5453: u64 = (v5452 as i64 >> 29 as u64) as u64;
    let mut v5454: u64 = v5453.wrapping_add(v30);
    let mut v5455: u64 = temari_spc_identifier_read(v5454, 8 as u64);
    let mut v5456: u64 =
        v5455.wrapping_add(18446744073201995541 as u64);
    let mut v5457: u64 = v5456.wrapping_add(v5445);
    let mut v5458: u64 = temari_spc_identifier_read(v5457, 1 as u64);
    let mut v5459: u64 = v5458 & (255 as u64);
    let mut v5460: u64 = v5459 ^ (191 as u64);
    temari_spc_identifier_write(v5411, 1 as u64, v5460);
    let mut v5462: u32 = (v5352 as u64 >> 24 as u64) as u32;
    let mut v5463: u32 =
        v5462 ^ 150u32;
    let mut v5464: u64 = v5463 as u64;
    let mut v5465: u64 = v5456.wrapping_add(v5464);
    let mut v5466: u64 = temari_spc_identifier_read(v5465, 1 as u64);
    let mut v5467: u64 = v5411.wrapping_add(12 as u64);
    let mut v5468: u64 = v5466 & (255 as u64);
    let mut v5469: u64 = v5468 ^ (214 as u64);
    temari_spc_identifier_write(v5467, 1 as u64, v5469);
    let mut v5471: u64 = temari_spc_identifier_read(v735, 8 as u64);
    let mut v5472: u32 = v5471 as u32;
    let mut v5473: u32 =
        v5472 ^ 60u32;
    let mut v5474: u32 = v5473 << 1 as u64;
    let mut v5475: u32 =
        v5474 & 86u32;
    let mut v5476: u32 = v5473.wrapping_add(4155817515u32);
    let mut v5477: u32 = v5476.wrapping_sub(v5475);
    let mut v5478: u32 =
        v5477 ^ 2008292896u32;
    let mut v5479: u32 = v5478 << 1 as u64;
    let mut v5480: u32 =
        v5479 & 1580u32;
    let mut v5481: u32 = v5478.wrapping_add(3544650518u32);
    let mut v5482: u32 = v5481.wrapping_sub(v5480);
    let mut v5483: u32 =
        v5482 ^ 1397207814u32;
    let mut v5484: u64 = v5483 as u64;
    let mut v5485: u64 = v5373.wrapping_add(v5484);
    let mut v5486: u64 = temari_spc_identifier_read(v5485, 1 as u64);
    let mut v5487: u32 = v5486 as u32;
    let mut v5488: u32 =
        v5487 ^ 71u32;
    let mut v5489: u32 =
        v5488.wrapping_mul(241u32);
    let mut v5490: u32 =
        v5488.wrapping_mul(226u32);
    let mut v5491: u32 =
        v5490 & 178u32;
    let mut v5492: u64 = v5491 as u64;
    let mut v5493: u64 = v5486 << 4 as u64;
    let mut v5494: u64 = v5493 & (240 as u64);
    let mut v5495: u64 = v5494 ^ (112 as u64);
    let mut v5496: u64 = v5495 << 1 as u64;
    let mut v5497: u64 = v5496 & (64 as u64);
    let mut v5498: u64 = v5495.wrapping_sub(v5497);
    let mut v5499: u64 = v5498.wrapping_add(36 as u64);
    let mut v5500: u64 = v5499 & (112 as u64);
    let mut v5501: u64 = v5500 ^ (160 as u64);
    let mut v5502: u64 = v5499 & (80 as u64);
    let mut v5503: u64 = v5502 | (39 as u64);
    let mut v5504: u64 = v5500 ^ v5503;
    let mut v5505: u64 = v5504 << 1 as u64;
    let mut v5506: u64 = v5505 ^ (241 as u64);
    let mut v5507: u32 =
        v5489.wrapping_add(89u32);
    let mut v5508: u64 = v5507 as u64;
    let mut v5509: u64 = v5508.wrapping_sub(v5492);
    let mut v5510: u64 = v5501.wrapping_add(39 as u64);
    let mut v5511: u64 = v5510.wrapping_add(v5506);
    let mut v5512: u64 = v5511 & (246 as u64);
    let mut v5513: u64 = v5411.wrapping_add(3 as u64);
    let mut v5514: u64 = v5509 & (255 as u64);
    let mut v5515: u64 = v5514 ^ v5512;
    let mut v5516: u64 = v5515 ^ (201 as u64);
    temari_spc_identifier_write(v5513, 1 as u64, v5516);
    let mut v5518: u64 = temari_spc_identifier_read(v49, 4 as u64);
    let mut v5519: u64 = v5518 >> 8 as u64;
    let mut v5520: u64 = v5519 & (255 as u64);
    let mut v5521: u64 = v5520 ^ (60 as u64);
    let mut v5522: u64 = v5521 << 1 as u64;
    let mut v5523: u64 = v5522 & (352 as u64);
    let mut v5524: u64 = v5521.wrapping_sub(v5523);
    let mut v5525: u32 = v5524 as u32;
    let mut v5526: u32 = v5525.wrapping_add(3661248432u32);
    let mut v5527: u32 = (v5272 as u64 >> 8 as u64) as u32;
    let mut v5528: u32 =
        v5527 & 255u32;
    let mut v5529: u32 =
        v5528 ^ 191u32;
    let mut v5530: u32 = v5529 << 1 as u64;
    let mut v5531: u32 =
        v5530 & 268u32;
    let mut v5532: u32 = v5529.wrapping_add(14581894u32);
    let mut v5533: u32 = v5532.wrapping_sub(v5531);
    let mut v5534: u64 = temari_spc_identifier_read(v593, 8 as u64);
    let mut v5535: u32 = v5534 as u32;
    let mut v5536: u32 =
        v5535 ^ 249u32;
    let mut v5537: u32 = v5536 << 1 as u64;
    let mut v5538: u32 =
        v5537 & 358u32;
    let mut v5539: u32 = v5536.wrapping_add(1226858419u32);
    let mut v5540: u32 = v5539.wrapping_sub(v5538);
    let mut v5541: u64 = v5540 as u64;
    temari_spc_identifier_write(v184, 8 as u64, v5541);
    let mut v5543: u32 = (v5161 as u64 >> 16 as u64) as u32;
    let mut v5544: u32 =
        v5543 & 255u32;
    let mut v5545: u32 =
        v5544 ^ 100u32;
    let mut v5546: u32 = v5545 << 1 as u64;
    let mut v5547: u32 =
        v5546 & 140u32;
    let mut v5548: u32 = v5545.wrapping_add(158101830u32);
    let mut v5549: u32 = v5548.wrapping_sub(v5547);
    let mut v5550: u32 =
        v5549 ^ 50753611u32;
    let mut v5551: u32 = v5550 << 1 as u64;
    let mut v5552: u32 =
        v5551 & 268436102u32;
    let mut v5553: u32 = v5550.wrapping_sub(v5552);
    let mut v5554: u32 = v5553.wrapping_add(1031856451u32);
    let mut v5555: u32 =
        v5554 ^ 938139799u32;
    let mut v5556: u32 = v5555 << 1 as u64;
    let mut v5557: u32 =
        v5556.wrapping_add(110u32);
    let mut v5558: u32 =
        v5557 & 96u32;
    let mut v5559: u32 =
        v5555.wrapping_add(231u32);
    let mut v5560: u32 = v5559.wrapping_sub(v5558);
    let mut v5561: u32 =
        v5544 ^ 5u32;
    let mut v5562: u64 = temari_spc_identifier_read(v595, 4 as u64);
    let mut v5563: u32 = v5562 as u32;
    let mut v5564: u32 = (v5563 as u64 >> 15 as u64) as u32;
    let mut v5565: u32 =
        v5564 & 132u32;
    let mut v5566: u32 = v5561.wrapping_add(1853852226u32);
    let mut v5567: u32 = v5566.wrapping_sub(v5565);
    let mut v5568: u32 =
        v5567 ^ 721361422u32;
    let mut v5569: u32 = v5568 << 1 as u64;
    let mut v5570: u32 =
        v5569 & 151060542u32;
    let mut v5571: u32 = v5568.wrapping_add(132687903u32);
    let mut v5572: u32 = v5571.wrapping_sub(v5570);
    let mut v5573: u32 =
        v5572 ^ 1130903805u32;
    let mut v5574: u64 = v5573 as u64;
    let mut v5575: u32 = v5560 ^ v5554;
    let mut v5576: u64 =
        v5368.wrapping_add(18446736196739530752 as u64);
    let mut v5577: u64 = (v5576 as i64 >> 29 as u64) as u64;
    let mut v5578: u64 = v5577.wrapping_add(v30);
    let mut v5579: u64 = temari_spc_identifier_read(v5578, 8 as u64);
    let mut v5580: u64 = v5575 as u64;
    let mut v5581: u64 =
        v5579.wrapping_add(18446744072204152309 as u64);
    let mut v5582: u64 = v5581.wrapping_add(v5574);
    let mut v5583: u64 = temari_spc_identifier_read(v5582, 1 as u64);
    let mut v5584: u64 = v5583 ^ v5580;
    let mut v5585: u64 = temari_spc_identifier_read(v5410, 8 as u64);
    let mut v5586: u64 = v5585.wrapping_add(1 as u64);
    let mut v5587: u64 = v5584 & (255 as u64);
    let mut v5588: u64 = v5587 ^ (199 as u64);
    temari_spc_identifier_write(v5586, 1 as u64, v5588);
    let mut v5590: u32 =
        v5352 & 255u32;
    let mut v5591: u32 =
        v5590 ^ 39u32;
    let mut v5592: u32 = v5591 << 1 as u64;
    let mut v5593: u32 =
        v5592 & 58u32;
    let mut v5594: u32 = v5591.wrapping_add(575871261u32);
    let mut v5595: u32 = v5594.wrapping_sub(v5593);
    let mut v5596: u32 =
        v5595 ^ 5994885u32;
    let mut v5597: u32 = v5596 << 1 as u64;
    let mut v5598: u32 =
        v5597 & 67145180u32;
    let mut v5599: u32 = v5596.wrapping_add(519063278u32);
    let mut v5600: u32 = v5599.wrapping_sub(v5598);
    let mut v5601: u32 = (v5272 as u64 >> 24 as u64) as u32;
    let mut v5602: u32 =
        v5601 ^ 199u32;
    let mut v5603: u64 = v5602 as u64;
    let mut v5604: u64 = v5456.wrapping_add(v5603);
    let mut v5605: u64 = temari_spc_identifier_read(v5604, 1 as u64);
    let mut v5606: u64 = v5585.wrapping_add(4 as u64);
    let mut v5607: u64 = v5605 & (255 as u64);
    let mut v5608: u64 = v5607 ^ (102 as u64);
    temari_spc_identifier_write(v5606, 1 as u64, v5608);
    let mut v5610: u32 =
        v5600 ^ 1022895785u32;
    let mut v5611: u64 = v5610 as u64;
    let mut v5612: u64 = temari_spc_identifier_read(v716, 8 as u64);
    let mut v5613: u64 =
        v5612.wrapping_add(18446744072964641617 as u64);
    let mut v5614: u64 = v5613.wrapping_add(v5611);
    let mut v5615: u64 = temari_spc_identifier_read(v5614, 1 as u64);
    let mut v5616: u32 = v5615 as u32;
    let mut v5617: u32 =
        v5616 ^ 71u32;
    let mut v5618: u32 =
        v5617.wrapping_mul(241u32);
    let mut v5619: u32 =
        v5617.wrapping_mul(98u32);
    let mut v5620: u32 =
        v5619 & 126u32;
    let mut v5621: u64 = v5620 as u64;
    let mut v5622: u64 = v5615 << 4 as u64;
    let mut v5623: u64 = v5622 & (112 as u64);
    let mut v5624: u64 = v5623 ^ (240 as u64);
    let mut v5625: u64 = v5624 << 1 as u64;
    let mut v5626: u64 = v5625 & (160 as u64);
    let mut v5627: u32 =
        v5618.wrapping_add(63u32);
    let mut v5628: u64 = v5627 as u64;
    let mut v5629: u64 = v5628.wrapping_sub(v5621);
    let mut v5630: u64 = v5624.wrapping_add(91 as u64);
    let mut v5631: u64 = v5630.wrapping_sub(v5626);
    let mut v5632: u64 = v5631 & (251 as u64);
    let mut v5633: u64 = v5585.wrapping_add(15 as u64);
    let mut v5634: u64 = v5629 & (255 as u64);
    let mut v5635: u64 = v5632 ^ v5634;
    let mut v5636: u64 = v5635 ^ (167 as u64);
    temari_spc_identifier_write(v5633, 1 as u64, v5636);
    let mut v5638: u32 =
        v5526 ^ 1014898096u32;
    let mut v5639: u32 = v5638 << 1 as u64;
    let mut v5640: u32 =
        v5639 & 2214622742u32;
    let mut v5641: u32 = v5638.wrapping_add(3265886987u32);
    let mut v5642: u32 = v5641.wrapping_sub(v5640);
    let mut v5643: u32 =
        v5642 ^ 619532546u32;
    let mut v5644: u64 = v5643 as u64;
    let mut v5645: u64 = temari_spc_identifier_read(v617, 8 as u64);
    let mut v5646: u64 =
        v5645.wrapping_add(18446744073642079797 as u64);
    let mut v5647: u64 = v5646.wrapping_add(v5644);
    let mut v5648: u64 = temari_spc_identifier_read(v5647, 1 as u64);
    let mut v5649: u64 = v5648 << 1 as u64;
    let mut v5650: u64 = v5649.wrapping_add(6 as u64);
    let mut v5651: u64 = v5650 & (20 as u64);
    let mut v5652: u64 = v5648.wrapping_add(109 as u64);
    let mut v5653: u64 = v5652.wrapping_sub(v5651);
    let mut v5654: u64 = v5585.wrapping_add(10 as u64);
    let mut v5655: u64 = v5653 & (255 as u64);
    let mut v5656: u64 = v5655 ^ (176 as u64);
    temari_spc_identifier_write(v5654, 1 as u64, v5656);
    let mut v5658: u64 = temari_spc_identifier_read(v49, 4 as u64);
    let mut v5659: u32 = v5658 as u32;
    let mut v5660: u32 = (v5659 as u64 >> 16 as u64) as u32;
    let mut v5661: u32 =
        v5660 & 255u32;
    let mut v5662: u32 =
        v5661 ^ 141u32;
    let mut v5663: u32 = v5662 << 1 as u64;
    let mut v5664: u32 =
        v5663 & 342u32;
    let mut v5665: u32 = v5662.wrapping_add(1325943723u32);
    let mut v5666: u32 = v5665.wrapping_sub(v5664);
    let mut v5667: u32 =
        v5666 ^ 516473775u32;
    let mut v5668: u32 = v5667 << 1 as u64;
    let mut v5669: u32 =
        v5668 & 58790034u32;
    let mut v5670: u32 = v5667.wrapping_sub(v5669);
    let mut v5671: u32 = v5670.wrapping_add(164411465u32);
    let mut v5672: u32 =
        v5671 ^ 1477193864u32;
    let mut v5673: u32 = v5672 << 1 as u64;
    let mut v5674: u32 =
        v5673.wrapping_add(110u32);
    let mut v5675: u32 =
        v5674 & 156u32;
    let mut v5676: u32 =
        v5672.wrapping_add(133u32);
    let mut v5677: u32 = v5676.wrapping_sub(v5675);
    let mut v5678: u32 =
        v5661 ^ 230u32;
    let mut v5679: u32 = v5678 << 1 as u64;
    let mut v5680: u32 =
        v5679 & 112u32;
    let mut v5681: u32 = v5678.wrapping_add(601100088u32);
    let mut v5682: u32 = v5681.wrapping_sub(v5680);
    let mut v5683: u32 =
        v5682 ^ 64064776u32;
    let mut v5684: u32 = v5683 << 1 as u64;
    let mut v5685: u32 =
        v5684 & 1074551002u32;
    let mut v5686: u32 = v5683.wrapping_add(1845374061u32);
    let mut v5687: u32 = v5686.wrapping_sub(v5685);
    let mut v5688: u32 = v5677 ^ v5671;
    let mut v5689: u32 =
        v5659 & 255u32;
    let mut v5690: u32 =
        v5687 ^ 1308339941u32;
    let mut v5691: u64 = v5690 as u64;
    let mut v5692: u64 = v5688 as u64;
    let mut v5693: u64 = v5581.wrapping_add(v5691);
    let mut v5694: u64 = temari_spc_identifier_read(v5693, 1 as u64);
    let mut v5695: u64 = v5694 ^ v5692;
    let mut v5696: u64 = temari_spc_identifier_read(v5410, 8 as u64);
    let mut v5697: u64 = v5696.wrapping_add(9 as u64);
    let mut v5698: u64 = v5695 & (255 as u64);
    let mut v5699: u64 = v5698 ^ (225 as u64);
    temari_spc_identifier_write(v5697, 1 as u64, v5699);
    let mut v5701: u32 =
        v5533 ^ 8291284u32;
    let mut v5702: u64 = v5701 as u64;
    let mut v5703: u32 = v5701 << 1 as u64;
    let mut v5704: u32 =
        v5703 & 21071500u32;
    let mut v5705: u32 = v5701.wrapping_add(733266758u32);
    let mut v5706: u32 = v5705.wrapping_sub(v5704);
    let mut v5707: u32 =
        v5706 ^ 722780348u32;
    let mut v5708: u64 = v5707 as u64;
    let mut v5709: u64 = v5646.wrapping_add(v5708);
    let mut v5710: u64 = temari_spc_identifier_read(v5709, 1 as u64);
    let mut v5711: u64 = v5710 << 1 as u64;
    let mut v5712: u64 = v5711.wrapping_add(198 as u64);
    let mut v5713: u64 = v5712 & (128 as u64);
    let mut v5714: u64 = v5710.wrapping_add(163 as u64);
    let mut v5715: u64 = v5714.wrapping_add(v5713);
    let mut v5716: u64 = v5696.wrapping_add(6 as u64);
    let mut v5717: u64 = v5715 & (255 as u64);
    let mut v5718: u64 = v5717 ^ (196 as u64);
    temari_spc_identifier_write(v5716, 1 as u64, v5718);
    let mut v5720: u32 = (v5272 as u64 >> 16 as u64) as u32;
    let mut v5721: u64 = v5720 as u64;
    let mut v5722: u64 = v5658 >> 24 as u64;
    let mut v5723: u64 = v5722 & (255 as u64);
    let mut v5724: u64 = v5723 ^ (80 as u64);
    let mut v5725: u64 = v5724.wrapping_add(v5456);
    let mut v5726: u64 = temari_spc_identifier_read(v5725, 1 as u64);
    let mut v5727: u64 = v5696.wrapping_add(8 as u64);
    let mut v5728: u64 = v5726 & (255 as u64);
    let mut v5729: u64 = v5728 ^ (160 as u64);
    temari_spc_identifier_write(v5727, 1 as u64, v5729);
    let mut v5731: u32 =
        v5689 ^ 53u32;
    let mut v5732: u32 = v5731 << 1 as u64;
    let mut v5733: u32 =
        v5732 & 46u32;
    let mut v5734: u32 = v5731.wrapping_add(3561481751u32);
    let mut v5735: u32 = v5734.wrapping_sub(v5733);
    let mut v5736: u32 =
        v5735 ^ 1450424019u32;
    let mut v5737: u32 = v5736 << 1 as u64;
    let mut v5738: u32 =
        v5737 & 4203882u32;
    let mut v5739: u32 = v5736.wrapping_add(166248117u32);
    let mut v5740: u32 = v5739.wrapping_sub(v5738);
    let mut v5741: u32 =
        v5740 ^ 2346512017u32;
    let mut v5742: u64 = v5741 as u64;
    let mut v5743: u64 = v5613.wrapping_add(v5742);
    let mut v5744: u64 = temari_spc_identifier_read(v5743, 1 as u64);
    let mut v5745: u32 = v5744 as u32;
    let mut v5746: u32 =
        v5745 & 255u32;
    let mut v5747: u32 =
        v5746 ^ 71u32;
    let mut v5748: u32 =
        v5747.wrapping_mul(241u32);
    let mut v5749: u32 = v5747 << 1 as u64;
    let mut v5750: u32 =
        v5749 & 22u32;
    let mut v5751: u64 = v5750 as u64;
    let mut v5752: u32 =
        v5748.wrapping_add(11u32);
    let mut v5753: u64 = v5752 as u64;
    let mut v5754: u64 = v5753.wrapping_sub(v5751);
    let mut v5755: u64 = v5744 << 4 as u64;
    let mut v5756: u64 = v5755 & (240 as u64);
    let mut v5757: u64 = v5756 ^ (112 as u64);
    let mut v5758: u64 = v5757 << 1 as u64;
    let mut v5759: u64 = v5758 & (64 as u64);
    let mut v5760: u64 = v5757.wrapping_add(105 as u64);
    let mut v5761: u64 = v5760.wrapping_sub(v5759);
    let mut v5762: u64 = v5761 & (112 as u64);
    let mut v5763: u64 = v5762 ^ (224 as u64);
    let mut v5764: u64 = v5763 << 1 as u64;
    let mut v5765: u64 = v5764 & (64 as u64);
    let mut v5766: u64 = v5763.wrapping_add(44 as u64);
    let mut v5767: u64 = v5766.wrapping_sub(v5765);
    let mut v5768: u64 = v5767 ^ v5754;
    let mut v5769: u32 =
        v5720 & 255u32;
    let mut v5770: u32 =
        v5769 ^ 243u32;
    let mut v5771: u32 = v5770 << 1 as u64;
    let mut v5772: u32 =
        v5771 & 352u32;
    let mut v5773: u32 = v5770.wrapping_add(279860656u32);
    let mut v5774: u32 = v5773.wrapping_sub(v5772);
    let mut v5775: u32 =
        v5774 ^ 42733716u32;
    let mut v5776: u32 = v5775 << 1 as u64;
    let mut v5777: u32 =
        v5776 & 4456564u32;
    let mut v5778: u32 = v5775.wrapping_sub(v5777);
    let mut v5779: u32 = v5778.wrapping_add(203620410u32);
    let mut v5780: u32 =
        v5779 ^ 503399809u32;
    let mut v5781: u32 = v5780 << 1 as u64;
    let mut v5782: u32 =
        v5781.wrapping_add(110u32);
    let mut v5783: u32 =
        v5782 & 180u32;
    let mut v5784: u32 =
        v5780.wrapping_add(145u32);
    let mut v5785: u32 = v5784.wrapping_sub(v5783);
    let mut v5786: u32 = (v5352 as u64 >> 16 as u64) as u32;
    let mut v5787: u64 = v5696.wrapping_add(11 as u64);
    let mut v5788: u64 = v5768 & (255 as u64);
    let mut v5789: u64 = v5788 ^ (237 as u64);
    temari_spc_identifier_write(v5787, 1 as u64, v5789);
    let mut v5791: u64 = temari_spc_identifier_read(v204, 8 as u64);
    let mut v5792: u32 =
        v5769 ^ 168u32;
    let mut v5793: u32 = v5792 << 1 as u64;
    let mut v5794: u32 =
        v5793 & 126u32;
    let mut v5795: u32 = v5792.wrapping_add(59744063u32);
    let mut v5796: u32 = v5795.wrapping_sub(v5794);
    let mut v5797: u32 =
        v5796 ^ 27333677u32;
    let mut v5798: u32 = v5797 << 1 as u64;
    let mut v5799: u32 =
        v5798 & 289014u32;
    let mut v5800: u32 = v5797.wrapping_add(5387387u32);
    let mut v5801: u32 = v5800.wrapping_sub(v5799);
    let mut v5802: u32 =
        v5801 ^ 41729979u32;
    let mut v5803: u64 = v5802 as u64;
    let mut v5804: u32 = v5785 ^ v5779;
    let mut v5805: u64 = temari_spc_identifier_read(v5410, 8 as u64);
    let mut v5806: u64 = v5804 as u64;
    let mut v5807: u64 = v5581.wrapping_add(v5803);
    let mut v5808: u64 = temari_spc_identifier_read(v5807, 1 as u64);
    let mut v5809: u64 = v5808 ^ v5806;
    let mut v5810: u64 = v5805.wrapping_add(5 as u64);
    let mut v5811: u64 = v5809 & (255 as u64);
    let mut v5812: u64 = v5811 ^ (142 as u64);
    temari_spc_identifier_write(v5810, 1 as u64, v5812);
    let mut v5814: u32 =
        v5786 & 255u32;
    let mut v5815: u32 =
        v5814 ^ 9u32;
    let mut v5816: u32 = v5815 << 1 as u64;
    let mut v5817: u32 =
        v5816 & 458u32;
    let mut v5818: u32 = v5815.wrapping_add(6539237u32);
    let mut v5819: u32 = v5818.wrapping_sub(v5817);
    let mut v5820: u32 =
        v5819 ^ 2607077u32;
    let mut v5821: u32 = v5820 << 1 as u64;
    let mut v5822: u32 =
        v5821 & 8928844u32;
    let mut v5823: u32 = v5820.wrapping_sub(v5822);
    let mut v5824: u32 = v5823.wrapping_add(89595686u32);
    let mut v5825: u32 =
        v5786 & 69u32;
    let mut v5826: u32 =
        v5825 ^ 4294967291u32;
    let mut v5827: u32 = v5826.wrapping_add(4288894u32);
    let mut v5828: u32 =
        v5827 ^ 599544u32;
    let mut v5829: u32 = v5828 << 1 as u64;
    let mut v5830: u32 =
        v5829 & 8399240u32;
    let mut v5831: u32 = v5828.wrapping_add(876846300u32);
    let mut v5832: u32 = v5831.wrapping_sub(v5830);
    let mut v5833: u32 =
        v5824 ^ 85139214u32;
    let mut v5834: u32 = v5833 << 1 as u64;
    let mut v5835: u32 =
        v5834.wrapping_add(14u32);
    let mut v5836: u32 =
        v5835 & 28u32;
    let mut v5837: u32 =
        0u32.wrapping_sub(v5836);
    let mut v5838: u32 =
        v5833.wrapping_add(197u32);
    let mut v5839: u32 = v5838.wrapping_sub(v5836);
    let mut v5840: u32 = v5839 ^ v5824;
    let mut v5841: u32 =
        v5824 & 186u32;
    let mut v5842: u32 =
        v5841 ^ 2u32;
    let mut v5843: u32 = v5823 << 1 as u64;
    let mut v5844: u32 =
        v5843.wrapping_add(76u32);
    let mut v5845: u32 =
        v5844 & 256u32;
    let mut v5846: u32 = v5842.wrapping_sub(v5845);
    let mut v5847: u32 = v5846.wrapping_add(1416526465u32);
    let mut v5848: u32 =
        v5847 ^ 32422797u32;
    let mut v5849: u32 = v5848 << 1 as u64;
    let mut v5850: u32 =
        v5849 & 167838732u32;
    let mut v5851: u32 = v5848.wrapping_add(659922439u32);
    let mut v5852: u32 = v5851.wrapping_sub(v5850);
    let mut v5853: u32 =
        v5832 ^ 873187420u32;
    let mut v5854: u32 =
        v5852 ^ 1926586115u32;
    let mut v5855: u32 = v5854 | v5853;
    let mut v5856: u32 = v5855 << 1 as u64;
    let mut v5857: u32 =
        v5856 & 1115835250u32;
    let mut v5858: u32 = v5855.wrapping_add(1631659449u32);
    let mut v5859: u32 = v5858.wrapping_sub(v5857);
    let mut v5860: u32 =
        v5859 ^ 1631659439u32;
    let mut v5861: u64 = v5860 as u64;
    let mut v5862: u64 = v5840 as u64;
    let mut v5863: u64 = v5581.wrapping_add(v5861);
    let mut v5864: u64 = temari_spc_identifier_read(v5863, 1 as u64);
    let mut v5865: u64 = v5864 ^ v5862;
    let mut v5866: u32 =
        v5840 & 2147483392u32;
    let mut v5867: u64 = v5866 as u64;
    let mut v5868: u64 = p1.wrapping_add(29520 as u64);
    let mut v5869: u64 = v5865 & (255 as u64);
    let mut v5870: u64 = v5869 | v5867;
    let mut v5871: u64 = v5870 ^ (243 as u64);
    let mut v5872: u64 = v5865 << 1 as u64;
    let mut v5873: u64 = v5872 & (254 as u64);
    let mut v5874: u64 = v5873 | v5867;
    let mut v5875: u64 = v5874 ^ (230 as u64);
    let mut v5876: u64 = v5875 << 1 as u64;
    let mut v5877: u64 = v5876 & (56 as u64);
    let mut v5878: u64 = v5877.wrapping_sub(v5875);
    let mut v5879: u64 = v5871 << 1 as u64;
    let mut v5880: u64 = v5879 & (4294967040 as u64);
    let mut v5881: u64 = v5878.wrapping_add(2 as u64);
    let mut v5882: u64 = v5881 << 1 as u64;
    let mut v5883: u64 = v5882 & (72 as u64);
    let mut v5884: u64 = v5881 & (44 as u64);
    let mut v5885: u64 = v5884 ^ (153 as u64);
    let mut v5886: u64 = v5871.wrapping_add(125 as u64);
    let mut v5887: u64 = v5886.wrapping_sub(v5883);
    let mut v5888: u64 = v5887.wrapping_add(v5885);
    let mut v5889: u64 = v5888 & (255 as u64);
    let mut v5890: u64 = v5889 | v5880;
    let mut v5891: u64 = v5805.wrapping_add(13 as u64);
    temari_spc_identifier_write(v5891, 1 as u64, v5889);
    let mut v5893: u64 = temari_spc_identifier_read(v184, 8 as u64);
    let mut v5894: u32 = v5893 as u32;
    let mut v5895: u32 =
        v5894 ^ 698373110u32;
    let mut v5896: u32 = v5895 << 1 as u64;
    let mut v5897: u32 =
        v5896 & 16817292u32;
    let mut v5898: u32 = v5895.wrapping_add(466046534u32);
    let mut v5899: u32 = v5898.wrapping_sub(v5897);
    let mut v5900: u32 =
        v5899 ^ 2068267539u32;
    let mut v5901: u64 = v5900 as u64;
    let mut v5902: u64 = v5646.wrapping_add(v5901);
    let mut v5903: u64 = temari_spc_identifier_read(v5902, 1 as u64);
    let mut v5904: u64 = v5903 << 1 as u64;
    let mut v5905: u64 = (56 as u64).wrapping_sub(v5904);
    let mut v5906: u64 = v5905 | (73 as u64);
    let mut v5907: u64 = v5903.wrapping_add(191 as u64);
    let mut v5908: u64 = v5907.wrapping_add(v5906);
    let mut v5909: u32 =
        v5837 & 4294967040u32;
    let mut v5910: u64 = v5909 as u64;
    let mut v5911: u64 = v5908 & (255 as u64);
    let mut v5912: u64 = v5911 | v5910;
    let mut v5913: u64 = v5912 ^ (130 as u64);
    let mut v5914: u64 = v5805.wrapping_add(2 as u64);
    let mut v5915: u64 = v5913 & (255 as u64);
    temari_spc_identifier_write(v5914, 1 as u64, v5915);
    let mut v5917: u64 = temari_spc_identifier_read(v172, 8 as u64);
    let mut v5918: u64 = v5917 << 32 as u64;
    let mut v5919: u64 = v5917.wrapping_add(14 as u64);
    let mut v5920: u64 = v5919 & (4294967295 as u64);
    let mut v5921: u64 = (v5918 as i64 >> 30 as u64) as u64;
    let mut v5922: u64 = v5921.wrapping_add(v5868);
    let mut v5923: u64 = temari_spc_identifier_read(v5922, 4 as u64);
    let mut v5924: u64 = v5923 << 32 as u64;
    let mut v5925: u64 = (v5924 as i64 >> 32 as u64) as u64;
    let mut v5926: u64 = p1.wrapping_add(2423111 as u64);
    let mut v5927: u64 = v5926.wrapping_add(v5925);
    *p0 = v5925;
    *v0 = v5913;
    *v1 = v5920;
    *v2 = v5927;
    *v3 = v5890;
    *v4 = v5920;
    *v6 = v7;
    *v8 = v9;
    *v10 = 0 as u64;
    *v11 = v5612;
    *v12 = v5353;
    *v13 = v5579;
    *v14 = v5702;
    *v15 = v5791;
    *v17 = v5721;
    *v18 = v5868;
    *v19 = 68 as u64;
    *v20 = 2245 as u64;
    let mut v5946: u64 = v5927.wrapping_sub(p1);
    return v5946;
}
unsafe fn temari_spc_identifier_block_2551a9(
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
    let mut v14: *mut u64 = (p0 as *mut u8)
        .offset((80 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v15: *mut u64 = (p0 as *mut u8)
        .offset((88 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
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
    let mut v21: *mut u64 = (p0 as *mut u8)
        .offset((120 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v22: u64 = *v21;
    let mut v23: *mut u64 = (p0 as *mut u8)
        .offset((128 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v24: *mut u64 = (p0 as *mut u8)
        .offset((136 as u64 as isize * 1 as isize) as isize)
        as *mut u64;
    let mut v25: u64 = v12 << 1 as u64;
    let mut v26: u64 = v25 & (4294967294 as u64);
    let mut v27: u64 = v6 << 32 as u64;
    let mut v28: u64 = v6.wrapping_add(4294967291 as u64);
    let mut v29: u64 = v28 & (4294967295 as u64);
    let mut v30: u64 = (v27 as i64 >> 30 as u64) as u64;
    let mut v31: u64 = v22.wrapping_add(v30);
    let mut v32: u64 = temari_spc_identifier_read(v31, 4 as u64);
    let mut v33: u64 = v32 << 32 as u64;
    let mut v34: u64 = (v33 as i64 >> 32 as u64) as u64;
    let mut v35: u64 = p1.wrapping_add(2445737 as u64);
    let mut v36: u64 = v35.wrapping_add(v34);
    let mut v37: u64 = v19.wrapping_mul(2776553895 as u64);
    let mut v38: u64 = v37 & (4294967295 as u64);
    let mut v39: u64 = p1.wrapping_add(2445792 as u64);
    let mut v40: u64 = p1.wrapping_add(6880032 as u64);
    let mut v41: u64 = v36.wrapping_sub(p1);
    *p0 = v0;
    *v1 = v36;
    *v2 = v38;
    *v3 = v34;
    *v4 = 0 as u64;
    *v5 = v29;
    *v7 = v8;
    *v9 = v10;
    *v11 = v12;
    *v13 = v26;
    *v14 = v39;
    *v15 = v40;
    *v16 = v17;
    *v18 = v19;
    *v20 = v22;
    *v21 = v22;
    *v23 = 68 as u64;
    *v24 = 2245 as u64;
    return v41;
}
unsafe fn temari_spc_digest_prefix16(
    mut input: *const uint8_t,
    mut output: *mut uint8_t,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    if input.is_null() || output.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut p: *mut context =
        calloc(1 as size_t, ::core::mem::size_of::<context>() as size_t) as *mut context;
    if p.is_null() {
        return -(2 as ::core::ffi::c_int);
    }
    let mut previous: *mut context = ACTIVE.with(|slot| slot.get());
    ACTIVE.with(|slot| slot.set(p));
    memcpy(
        &raw mut (*p).source as *mut uint8_t as *mut ::core::ffi::c_void,
        input as *const ::core::ffi::c_void,
        16 as size_t,
    );
    let mut regs: [uint64_t; 50] = [
        0 as ::core::ffi::c_int as uint64_t,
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
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    temari_spc_identifier_write(
        90160758783936 as uint64_t,
        8 as uint64_t,
        96757291679744 as uint64_t,
    );
    regs[6 as ::core::ffi::c_int as usize] = 90160758784000 as ::core::ffi::c_ulonglong as uint64_t;
    regs[7 as ::core::ffi::c_int as usize] = 90160758652928 as ::core::ffi::c_ulonglong as uint64_t;
    regs[13 as ::core::ffi::c_int as usize] =
        96757291679744 as ::core::ffi::c_ulonglong as uint64_t;
    regs[2 as ::core::ffi::c_int as usize] = 15 as ::core::ffi::c_ulonglong as uint64_t;
    regs[4 as ::core::ffi::c_int as usize] = 8 as ::core::ffi::c_ulonglong as uint64_t;
    regs[8 as ::core::ffi::c_int as usize] = 4297390224 as ::core::ffi::c_ulonglong as uint64_t;
    regs[15 as ::core::ffi::c_int as usize] = 4294996816 as ::core::ffi::c_ulonglong as uint64_t;
    let mut pc: uint64_t = 0x24f8de as uint64_t;
    let mut steps: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    loop {
        if !(pc != 0x2551e0 as uint64_t && (*p).error == 0 && {
            let fresh0 = steps;
            steps = steps.wrapping_add(1);
            fresh0 < 100 as ::core::ffi::c_uint
        }) {
            current_block = 11584701595673473500;
            break;
        }
        match pc {
            2423006 => {
                pc = temari_spc_identifier_block_24f8de(
                    &raw mut regs as *mut uint64_t,
                    4294967296 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                );
            }
            2423048 => {
                pc = temari_spc_identifier_block_24f908(
                    &raw mut regs as *mut uint64_t,
                    4294967296 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                );
            }
            2423111 => {
                pc = temari_spc_identifier_block_24f947(
                    &raw mut regs as *mut uint64_t,
                    4294967296 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                );
            }
            2445737 => {
                pc = temari_spc_identifier_block_2551a9(
                    &raw mut regs as *mut uint64_t,
                    4294967296 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                    0 as uint64_t,
                );
            }
            _ => {
                result = -(3 as ::core::ffi::c_int);
                current_block = 1851643016521924884;
                break;
            }
        }
    }
    match current_block {
        11584701595673473500 => {
            if (*p).error != 0 || pc != 0x2551e0 as uint64_t {
                result = -(4 as ::core::ffi::c_int);
            } else {
                let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                loop {
                    if !(i < 16 as ::core::ffi::c_uint) {
                        current_block = 4068382217303356765;
                        break;
                    }
                    if (*p).written[i as usize] == 0 {
                        result = -(5 as ::core::ffi::c_int);
                        current_block = 1851643016521924884;
                        break;
                    } else {
                        i = i.wrapping_add(1);
                    }
                }
                match current_block {
                    1851643016521924884 => {}
                    _ => {
                        memcpy(
                            output as *mut ::core::ffi::c_void,
                            &raw mut (*p).source as *mut uint8_t as *const ::core::ffi::c_void,
                            16 as size_t,
                        );
                    }
                }
            }
        }
        _ => {}
    }
    memset(
        p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<context>() as size_t,
    );
    free(p as *mut ::core::ffi::c_void);
    ACTIVE.with(|slot| slot.set(previous));
    return result;
}
static input_basis: [u8; 16] = [
    63 as ::core::ffi::c_int as u8,
    39 as ::core::ffi::c_int as u8,
    208 as ::core::ffi::c_int as u8,
    207 as ::core::ffi::c_int as u8,
    104 as ::core::ffi::c_int as u8,
    192 as ::core::ffi::c_int as u8,
    138 as ::core::ffi::c_int as u8,
    6 as ::core::ffi::c_int as u8,
    79 as ::core::ffi::c_int as u8,
    182 as ::core::ffi::c_int as u8,
    252 as ::core::ffi::c_int as u8,
    120 as ::core::ffi::c_int as u8,
    39 as ::core::ffi::c_int as u8,
    126 as ::core::ffi::c_int as u8,
    248 as ::core::ffi::c_int as u8,
    159 as ::core::ffi::c_int as u8,
];
static output_basis: [u8; 16] = [
    117 as ::core::ffi::c_int as u8,
    164 as ::core::ffi::c_int as u8,
    37 as ::core::ffi::c_int as u8,
    83 as ::core::ffi::c_int as u8,
    158 as ::core::ffi::c_int as u8,
    48 as ::core::ffi::c_int as u8,
    103 as ::core::ffi::c_int as u8,
    139 as ::core::ffi::c_int as u8,
    126 as ::core::ffi::c_int as u8,
    177 as ::core::ffi::c_int as u8,
    107 as ::core::ffi::c_int as u8,
    228 as ::core::ffi::c_int as u8,
    175 as ::core::ffi::c_int as u8,
    63 as ::core::ffi::c_int as u8,
    43 as ::core::ffi::c_int as u8,
    205 as ::core::ffi::c_int as u8,
];
pub unsafe fn temari_spc_identifier_field20(
    mut digest: *const u8,
    mut output: *mut u8,
) -> ::core::ffi::c_int {
    if digest.is_null() || output.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut saved: [u8; 20] = [0; 20];
    let mut input: [u8; 16] = [0; 16];
    let mut result: [u8; 16] = [0; 16];
    memcpy(
        &raw mut saved as *mut u8 as *mut ::core::ffi::c_void,
        digest as *const ::core::ffi::c_void,
        20 as usize,
    );
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < 16 as ::core::ffi::c_uint {
        input[i as usize] = (saved[i as usize] as ::core::ffi::c_int
            ^ input_basis[i as usize] as ::core::ffi::c_int) as u8;
        i = i.wrapping_add(1);
    }
    let mut status: ::core::ffi::c_int = temari_spc_digest_prefix16(
        &raw mut input as *mut u8,
        &raw mut result as *mut u8,
    );
    if status != 0 {
        memset(
            &raw mut saved as *mut u8 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            20 as usize,
        );
        memset(
            &raw mut input as *mut u8 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            16 as usize,
        );
        memset(
            &raw mut result as *mut u8 as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            16 as usize,
        );
        return status;
    }
    let mut i_0: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i_0 < 16 as ::core::ffi::c_uint {
        *output.offset(i_0 as isize) = (result[i_0 as usize] as ::core::ffi::c_int
            ^ output_basis[i_0 as usize] as ::core::ffi::c_int)
            as u8;
        i_0 = i_0.wrapping_add(1);
    }
    memcpy(
        output.offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        (&raw mut saved as *mut u8).offset(16 as ::core::ffi::c_int as isize)
            as *const ::core::ffi::c_void,
        4 as usize,
    );
    memset(
        &raw mut saved as *mut u8 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        20 as usize,
    );
    memset(
        &raw mut input as *mut u8 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        16 as usize,
    );
    memset(
        &raw mut result as *mut u8 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        16 as usize,
    );
    return 0 as ::core::ffi::c_int;
}

#[cfg(test)]
mod lookup_tests {
    use super::*;

    fn linear_byte(address: u64) -> Option<u8> {
        if let Some(index) = slot_address.iter().position(|&a| a == address) {
            return Some(slot_value[index]);
        }
        let rva = address.checked_sub(0x1_0000_0000)?;
        pages.iter().find_map(|page| {
            let offset = rva.checked_sub(page.rva)?;
            page.bytes.get(usize::try_from(offset).ok()?).copied()
        })
    }

    #[test]
    fn indexed_constants_preserve_every_byte_and_hole() {
        assert!(slot_address.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(pages.windows(2).all(|pair| pair[0].rva < pair[1].rva));
        for &address in &slot_address {
            for address in [address - 1, address, address + 1] {
                assert_eq!(constant_byte(address), linear_byte(address));
            }
        }
        for page in &pages {
            assert_eq!(page.rva % 4096, 0);
            let start = 0x1_0000_0000 + page.rva;
            for address in start - 1..=start + 4096 {
                assert_eq!(constant_byte(address), linear_byte(address));
            }
        }
        for pair in pages.windows(2) {
            let middle = 0x1_0000_0000 + (pair[0].rva + 4096 + pair[1].rva) / 2;
            assert_eq!(constant_byte(middle), linear_byte(middle));
        }
        for address in [0, 0xffff_ffff, u64::MAX] {
            assert_eq!(constant_byte(address), linear_byte(address));
        }
    }
}
