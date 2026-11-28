#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut,
    unused_variables
)]
use super::memory::{memcpy,memset};
use super::forward_kernel::profile_run;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct context {
    pub stack: [u8; 125648],
    pub stack_init: [u8; 125648],
    pub digest: [u8; 16],
    pub retained: [u8; 16],
    pub table0: [u8; 1032],
    pub table1: [u8; 1032],
    pub init_digest: [u8; 16],
    pub init_retained: [u8; 16],
    pub init_table0: [u8; 1032],
    pub init_table1: [u8; 1032],
    pub error: u32,
}
pub const CORE: u64 = 0x100000000 as u64;
pub const FRAME: u64 = 0x520010000000 as u64;
pub const STACK_SIZE: i32 =
    0x1ea50 as i32 + 0x80 as i32;
pub const STACK_BASE: u64 =
    FRAME.wrapping_sub(0x1ea50 as u64);
pub const DIGEST: u64 = 0x510010000010 as u64;
pub const RETAINED: u64 = 0x510010010080 as u64;
pub const TABLE0: u64 = 0x500010000010 as u64;
pub const TABLE1: u64 = 0x500010010010 as u64;

use super::core_tables::ro_data as data_0;
// All relocations in this profile fall inside this immutable range. The
// precomputed image is checked against the original relocation records in tests;
// only its valid prefix is linked.
const RW_BASE: u64 = 0x66d000;
static data_1: [u8; 155096] = *include_bytes!("data/forward-readonly-rw.bin")
    .first_chunk::<155096>().unwrap();

fn readonly_byte(rva: u64) -> Option<u8> {
    if rva < data_0.len() as u64 {
        return Some(data_0[rva as usize]);
    }
    let offset = rva.checked_sub(RW_BASE)?;
    data_1.get(usize::try_from(offset).ok()?).copied()
}

static digest_bias: [u8; 16] = [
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
unsafe fn locate(
    mut p: *mut context,
    mut a: u64,
    mut v: *mut *mut u8,
    mut initialized: *mut *mut u8,
) -> i32 {
    if a >= STACK_BASE as u64
        && a < (STACK_BASE as u64).wrapping_add(STACK_SIZE as u64)
    {
        *v = (&raw mut (*p).stack as *mut u8)
            .offset(a.wrapping_sub(STACK_BASE as u64) as isize) as *mut u8;
        *initialized = (&raw mut (*p).stack_init as *mut u8)
            .offset(a.wrapping_sub(STACK_BASE as u64) as isize)
            as *mut u8;
        return 1 as i32;
    }
    if a >= DIGEST as u64 && a < (DIGEST as u64).wrapping_add(16 as u64) {
        *v = (&raw mut (*p).digest as *mut u8)
            .offset(a.wrapping_sub(DIGEST as u64) as isize) as *mut u8;
        *initialized = (&raw mut (*p).init_digest as *mut u8)
            .offset(a.wrapping_sub(DIGEST as u64) as isize)
            as *mut u8;
        return 1 as i32;
    }
    if a >= RETAINED as u64 && a < (RETAINED as u64).wrapping_add(16 as u64) {
        *v = (&raw mut (*p).retained as *mut u8)
            .offset(a.wrapping_sub(RETAINED as u64) as isize) as *mut u8;
        *initialized = (&raw mut (*p).init_retained as *mut u8)
            .offset(a.wrapping_sub(RETAINED as u64) as isize)
            as *mut u8;
        return 1 as i32;
    }
    if a >= TABLE0 as u64 && a < (TABLE0 as u64).wrapping_add(1032 as u64) {
        *v = (&raw mut (*p).table0 as *mut u8)
            .offset(a.wrapping_sub(TABLE0 as u64) as isize) as *mut u8;
        *initialized = (&raw mut (*p).init_table0 as *mut u8)
            .offset(a.wrapping_sub(TABLE0 as u64) as isize)
            as *mut u8;
        return 1 as i32;
    }
    if a >= TABLE1 as u64 && a < (TABLE1 as u64).wrapping_add(1032 as u64) {
        *v = (&raw mut (*p).table1 as *mut u8)
            .offset(a.wrapping_sub(TABLE1 as u64) as isize) as *mut u8;
        *initialized = (&raw mut (*p).init_table1 as *mut u8)
            .offset(a.wrapping_sub(TABLE1 as u64) as isize)
            as *mut u8;
        return 1 as i32;
    }
    return 0 as i32;
}
unsafe fn read_byte(ctx: *mut context, mut a: u64) -> u8 {
    let mut p: *mut context = ctx;
    let mut v: *mut u8 = ::core::ptr::null_mut::<u8>();
    let mut initialized: *mut u8 = ::core::ptr::null_mut::<u8>();
    if locate(p, a, &raw mut v, &raw mut initialized) != 0 {
        if *initialized == 0 {
            (*p).error = 1 as u32;
            return 0 as u8;
        }
        return *v;
    }
    if let Some(rva) = a.checked_sub(CORE) {
        if let Some(byte) = readonly_byte(rva) {
            return byte;
        }
    }
    (*p).error = 2 as u32;
    return 0 as u8;
}
#[inline(never)]
pub unsafe fn profile_read(ctx: *mut context, mut a: u64, mut n: u64) -> u64 {
    if n > 8 as u64 {
        (*ctx).error = 3 as u32;
        return 0 as u64;
    }
    if n!=0 && a>=STACK_BASE as u64 && a-(STACK_BASE as u64)<=(STACK_SIZE as u64)-n{
        let i=(a-STACK_BASE as u64)as usize;let mut result=0;
        for j in 0..n as usize{if (*ctx).stack_init[i+j]==0{(*ctx).error=1;}else{result|=u64::from((*ctx).stack[i+j])<<(j*8);}}return result;
    }
    let mut v: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    while i < n {
        v |= (read_byte(ctx, a.wrapping_add(i)) as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return v;
}
#[inline(never)]
pub unsafe fn profile_write(ctx: *mut context, mut a: u64, mut n: u64, mut value: u64) {
    if n > 8 as u64 {
        (*ctx).error = 4 as u32;
        return;
    }
    if n!=0 && a>=STACK_BASE as u64 && a-(STACK_BASE as u64)<=(STACK_SIZE as u64)-n{
        let i=(a-STACK_BASE as u64)as usize;
        for j in 0..n as usize{(*ctx).stack[i+j]=(value>>(j*8))as u8;(*ctx).stack_init[i+j]=1;}return;
    }
    let mut i: u64 = 0 as u64;
    while i < n {
        let mut v: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut initialized: *mut u8 = ::core::ptr::null_mut::<u8>();
        if locate(ctx, a.wrapping_add(i), &raw mut v, &raw mut initialized) == 0 {
            (*ctx).error = 5 as u32;
        } else {
            *v = (value >> (8 as u64).wrapping_mul(i)) as u8;
            *initialized = 1 as u8;
        }
        i = i.wrapping_add(1);
    }
}
unsafe fn frame_word(
    mut p: *mut context,
    mut offset: i32,
    mut v: u64,
) {
    let mut index: usize = (0x1ea50 as i32 + offset) as usize;
    let mut i: u32 = 0 as u32;
    while i < 8 as u32 {
        (*p).stack[index.wrapping_add(i as usize) as usize] =
            (v >> (8 as u32).wrapping_mul(i)) as u8;
        (*p).stack_init[index.wrapping_add(i as usize) as usize] = 1 as u8;
        i = i.wrapping_add(1);
    }
}
pub unsafe fn temari_ckc_forward16(
    mut digest: *const u8,
    mut retained: *const u8,
    mut output: *mut u8,
) -> i32 {
    if digest.is_null() || retained.is_null() || output.is_null() {
        return -(1 as i32);
    }
    let mut state: context = context {
        stack: [0; 125648],
        stack_init: [0; 125648],
        digest: [0; 16],
        retained: [0; 16],
        table0: [0; 1032],
        table1: [0; 1032],
        init_digest: [0; 16],
        init_retained: [0; 16],
        init_table0: [0; 1032],
        init_table1: [0; 1032],
        error: 0,
    };
    memset(
        &raw mut state as *mut ::core::ffi::c_void,
        0 as i32,
        ::core::mem::size_of::<context>() as usize,
    );
    let mut i: u32 = 0 as u32;
    while i < 16 as u32 {
        state.digest[i as usize] = (*digest.offset(i as isize) as i32
            ^ digest_bias[i as usize] as i32)
            as u8;
        state.retained[i as usize] = *retained.offset(i as isize);
        state.init_retained[i as usize] = 1 as u8;
        state.init_digest[i as usize] = state.init_retained[i as usize];
        i = i.wrapping_add(1);
    }
    frame_word(
        &raw mut state,
        -(0x90 as i32),
        DIGEST as u64,
    );
    frame_word(&raw mut state, -(0x40 as i32), 0 as u64);
    frame_word(
        &raw mut state,
        -(0x858 as i32),
        0 as u64,
    );
    let mut regs: [u64; 17] = [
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
    ];
    regs[6 as i32 as usize] = FRAME as u64;
    regs[7 as i32 as usize] = STACK_BASE as u64;
    regs[8 as i32 as usize] = RETAINED as u64;
    regs[14 as i32 as usize] = RETAINED as u64;
    regs[4 as i32 as usize] = 10259 as u64;
    regs[1 as i32 as usize] = 15 as u64;
    regs[15 as i32 as usize] =
        CORE.wrapping_add(29520 as u64) as u64;
    regs[16 as i32 as usize] = 0x202 as u64;
    let mut status: u64 = profile_run(&raw mut state, 
        &raw mut regs as *mut u64,
        CORE as u64,
        TABLE0 as u64,
        TABLE1 as u64,
    );
    let mut result: i32 = if status != 0 {
        -(10 as i32)
    } else if state.error != 0 {
        -(20 as i32 + state.error as i32)
    } else {
        0 as i32
    };
    if result == 0 {
        memcpy(
            output as *mut ::core::ffi::c_void,
            &raw mut state.retained as *mut u8 as *const ::core::ffi::c_void,
            16 as usize,
        );
    }
    return result;
}

#[cfg(test)]mod fast_stack_tests{
 #[test]fn stack_spans_match_bytewise_lookup_at_boundaries_and_holes(){unsafe{
  use super::*;
  let p=super::super::memory::calloc(1,core::mem::size_of::<context>())as *mut context;assert!(!p.is_null());
  for i in 0..STACK_SIZE as usize{(*p).stack[i]=(i as u8).wrapping_mul(29);(*p).stack_init[i]=u8::from(i%7!=0);}
  for a in [STACK_BASE as u64-1,STACK_BASE as u64,STACK_BASE as u64+1,STACK_BASE as u64+123,STACK_BASE as u64+STACK_SIZE as u64-9,STACK_BASE as u64+STACK_SIZE as u64-1,STACK_BASE as u64+STACK_SIZE as u64,u64::MAX]{
   for n in 0..=9u64{
    (*p).error=0;let expected=if n>8{(*p).error=3;0}else{let mut v=0;for i in 0..n{v|=u64::from(read_byte(p,a.wrapping_add(i)))<<(8*i);}v};let error=(*p).error;
    (*p).error=0;assert_eq!(profile_read(p,a,n),expected);assert_eq!((*p).error,error);
   }
  }
  for n in 0..=9u64{for a in [STACK_BASE as u64,STACK_BASE as u64+1,STACK_BASE as u64+STACK_SIZE as u64-1]{
   (*p).stack.fill(0);(*p).stack_init.fill(0);(*p).error=0;let value=0x92a7804bfe19365du64;profile_write(p,a,n,value);let actual_error=(*p).error;
   let actual=(*p).stack.to_vec();let known=(*p).stack_init.to_vec();(*p).stack.fill(0);(*p).stack_init.fill(0);(*p).error=0;
   if n>8{(*p).error=4}else{for i in 0..n{let mut v=core::ptr::null_mut();let mut initialized=core::ptr::null_mut();if locate(p,a.wrapping_add(i),&mut v,&mut initialized)==0{(*p).error=5}else{*v=(value>>(8*i))as u8;*initialized=1;}}}
   assert_eq!(actual_error,(*p).error);assert_eq!(actual,(*p).stack);assert_eq!(known,(*p).stack_init);
  }}
  super::super::memory::free(p.cast());
 }}
}

#[cfg(test)]
mod readonly_tests {
    use super::*;

    const ORIGINAL: &[u8; 155096] = include_bytes!("data/core-rw_data.bin");
    const RELOCATIONS: &[u8; 23456] = include_bytes!("data/forward-relocations.bin");

    #[test]
    fn precomputed_readonly_range_matches_original_relocations() {
        // Reconstruct independently from the original unrelocated image and
        // relocation records. Account-dependent memory is never shared here.
        let mut expected = *ORIGINAL;
        let mut previous_end = 0;
        for record in RELOCATIONS.chunks_exact(16) {
            let target = u64::from_le_bytes(record[..8].try_into().unwrap());
            let addend = i64::from_le_bytes(record[8..].try_into().unwrap());
            assert!(target >= previous_end);
            let offset = usize::try_from(target.checked_sub(RW_BASE).unwrap()).unwrap();
            assert!(offset + 8 <= expected.len());
            expected[offset..offset + 8].copy_from_slice(&CORE.wrapping_add(addend as u64).to_le_bytes());
            previous_end = target + 8;
        }
        assert_eq!(data_1, expected);
        for (offset, &byte) in expected.iter().enumerate() {
            assert_eq!(readonly_byte(RW_BASE + offset as u64), Some(byte));
        }
        for (rva, &byte) in data_0.iter().enumerate() {
            assert_eq!(readonly_byte(rva as u64), Some(byte));
        }
        for rva in [data_0.len() as u64, RW_BASE - 1,
                    RW_BASE + data_1.len() as u64, u64::MAX] {
            assert_eq!(readonly_byte(rva), None);
        }
    }
}
