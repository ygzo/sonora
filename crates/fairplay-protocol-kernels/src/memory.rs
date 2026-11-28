//! Allocation and byte copies used by the private recovered integer kernels.
//! Only fixed-layout workspaces aligned to at most eight bytes use this API.
use std::{
    alloc::{alloc_zeroed, dealloc, Layout},
    ffi::{c_int, c_void},
    mem::size_of,
};
pub(super) unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(total) = count
        .checked_mul(size)
        .and_then(|n| n.checked_add(size_of::<usize>()))
    else {
        return std::ptr::null_mut();
    };
    let Ok(layout) = Layout::from_size_align(total, 8) else {
        return std::ptr::null_mut();
    };
    let p = alloc_zeroed(layout);
    if p.is_null() {
        return p.cast();
    }
    p.cast::<usize>().write(total);
    p.add(size_of::<usize>()).cast()
}
pub(super) unsafe fn free(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    let p = ptr.cast::<u8>().sub(size_of::<usize>());
    let total = p.cast::<usize>().read();
    dealloc(p, Layout::from_size_align_unchecked(total, 8));
}
pub(super) unsafe fn memcpy(dst: *mut c_void, src: *const c_void, size: usize) -> *mut c_void {
    std::ptr::copy_nonoverlapping(src.cast::<u8>(), dst.cast::<u8>(), size);
    dst
}
pub(super) unsafe fn memset(dst: *mut c_void, byte: c_int, size: usize) -> *mut c_void {
    std::ptr::write_bytes(dst.cast::<u8>(), byte as u8, size);
    dst
}

pub unsafe fn memcmp(left:*const core::ffi::c_void,right:*const core::ffi::c_void,length:usize)->i32{
 let left=left as *const u8;let right=right as *const u8;
 for i in 0..length{let a=*left.add(i);let b=*right.add(i);if a!=b{return i32::from(a)-i32::from(b);}}0
}

/// Read up to eight valid bytes without requiring alignment. Guest words are LE.
#[inline(always)]
pub(super) unsafe fn read_word(data: *const u8, size: usize) -> u64 {
    match size {
        0 => 0,
        1 => u64::from(data.read()),
        2 => u64::from(u16::from_le(data.cast::<u16>().read_unaligned())),
        4 => u64::from(u32::from_le(data.cast::<u32>().read_unaligned())),
        8 => u64::from_le(data.cast::<u64>().read_unaligned()),
        _ => {
            let mut bytes = [0; 8];
            bytes[..size].copy_from_slice(std::slice::from_raw_parts(data, size));
            u64::from_le_bytes(bytes)
        }
    }
}

/// Write up to eight valid bytes without requiring alignment.
#[inline(always)]
pub(super) unsafe fn write_word(data: *mut u8, size: usize, value: u64) {
    match size {
        0 => (),
        1 => data.write(value as u8),
        2 => data.cast::<u16>().write_unaligned((value as u16).to_le()),
        4 => data.cast::<u32>().write_unaligned((value as u32).to_le()),
        8 => data.cast::<u64>().write_unaligned(value.to_le()),
        _ => std::ptr::copy_nonoverlapping(value.to_le_bytes().as_ptr(), data, size),
    }
}
