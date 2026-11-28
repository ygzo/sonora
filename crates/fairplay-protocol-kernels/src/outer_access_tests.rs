//! Compare whole-region access with the original guarded byte-wise behavior.
use super::*;

fn workspace() -> Box<outer_context> {
    let layout = std::alloc::Layout::new::<outer_context>();
    let pointer = unsafe { std::alloc::alloc_zeroed(layout) }.cast::<outer_context>();
    if pointer.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    // The workspace consists entirely of integers and integer arrays.
    unsafe { Box::from_raw(pointer) }
}

unsafe fn read_width(ctx: *mut outer_context, address: u64, size: u64) -> u64 {
    match size {
        0 => temari_spc_outer_read_sized::<0>(ctx, address),
        1 => temari_spc_outer_read_sized::<1>(ctx, address),
        2 => temari_spc_outer_read_sized::<2>(ctx, address),
        3 => temari_spc_outer_read_sized::<3>(ctx, address),
        4 => temari_spc_outer_read_sized::<4>(ctx, address),
        5 => temari_spc_outer_read_sized::<5>(ctx, address),
        6 => temari_spc_outer_read_sized::<6>(ctx, address),
        7 => temari_spc_outer_read_sized::<7>(ctx, address),
        8 => temari_spc_outer_read_sized::<8>(ctx, address),
        9 => temari_spc_outer_read_sized::<9>(ctx, address),
        _ => unreachable!(),
    }
}
unsafe fn write_width(ctx: *mut outer_context, address: u64, size: u64, value: u64) {
    match size {
        0 => temari_spc_outer_write_sized::<0>(ctx, address, value),
        1 => temari_spc_outer_write_sized::<1>(ctx, address, value),
        2 => temari_spc_outer_write_sized::<2>(ctx, address, value),
        3 => temari_spc_outer_write_sized::<3>(ctx, address, value),
        4 => temari_spc_outer_write_sized::<4>(ctx, address, value),
        5 => temari_spc_outer_write_sized::<5>(ctx, address, value),
        6 => temari_spc_outer_write_sized::<6>(ctx, address, value),
        7 => temari_spc_outer_write_sized::<7>(ctx, address, value),
        8 => temari_spc_outer_write_sized::<8>(ctx, address, value),
        9 => temari_spc_outer_write_sized::<9>(ctx, address, value),
        _ => unreachable!(),
    }
}

#[test]
fn whole_regions_preserve_partial_reads_writes_and_output_tracking() {
    let mut initial = workspace();
    let mut actual = workspace();
    let mut expected = workspace();
    macro_rules! populate {
        ($data:ident, $known:ident, $id:expr) => {
            for (i, byte) in initial.$data.iter_mut().enumerate() {
                *byte = (i * 37 + $id * 11) as u8;
            }
            for (i, flag) in initial.$known.iter_mut().enumerate() {
                *flag = if (i + $id) % 13 == 0 {
                    0
                } else if i % 3 == 0 {
                    255
                } else {
                    2
                };
            }
        };
    }
    populate!(stack, stack_initialized, 0);
    populate!(rw, rw_initialized, 1);
    populate!(pool, pool_initialized, 2);
    populate!(seed, seed_initialized, 3);
    populate!(heap, heap_initialized, 4);
    let regions = [
        (90159954329600u64, 200704u64),
        (4301705216, 170020),
        (101155606626304, 479),
        (102255118254080, 4),
        (100055826563072, 65536),
    ];
    let mut addresses = vec![
        0,
        u64::MAX,
        u64::MAX - 3,
        CORE,
        CORE + 900551,
        90159954400752,
        90159954400753,
        90159954400767,
        90159954400768,
    ];
    for (base, len) in regions {
        for offset in [0, 1, 3, 7, len - 1, len, len + 1] {
            addresses.push(base + offset);
        }
        addresses.push(base - 1);
    }
    for pc in [0, 0x213b20] {
        for count in [0, 1, 15, 16, u32::MAX] {
            initial.pc = pc;
            initial.output_count = count;
            initial.error = 0x55;
            for &address in &addresses {
                for size in 0..10 {
                    unsafe {
                        std::ptr::copy_nonoverlapping(&*initial, &mut *actual, 1);
                        std::ptr::copy_nonoverlapping(&*initial, &mut *expected, 1);
                        assert_eq!(
                            read_width(&mut *actual, address, size),
                            reference_temari_spc_outer_read(&mut *expected, address, size),
                            "read pc={pc:x} count={count} address={address:x} size={size}"
                        );
                        assert_eq!(actual.error, expected.error);
                        write_width(&mut *actual, address, size, 0xfedc_ba98_7654_3210);
                        reference_temari_spc_outer_write(
                            &mut *expected,
                            address,
                            size,
                            0xfedc_ba98_7654_3210,
                        );
                    }
                    assert_eq!(
                        actual.error, expected.error,
                        "write pc={pc:x} count={count} address={address:x} size={size}"
                    );
                    assert_eq!(actual.output_count, expected.output_count);
                    assert!(
                        actual.stack == expected.stack
                            && actual.stack_initialized == expected.stack_initialized
                    );
                    assert!(
                        actual.rw == expected.rw
                            && actual.rw_initialized == expected.rw_initialized
                    );
                    assert!(
                        actual.pool == expected.pool
                            && actual.pool_initialized == expected.pool_initialized
                    );
                    assert!(
                        actual.seed == expected.seed
                            && actual.seed_initialized == expected.seed_initialized
                    );
                    assert!(
                        actual.heap == expected.heap
                            && actual.heap_initialized == expected.heap_initialized
                    );
                }
            }
        }
    }
}

pub unsafe fn reference_temari_spc_outer_read(
    ctx: *mut outer_context,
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

pub unsafe fn reference_temari_spc_outer_write(
    ctx: *mut outer_context,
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
    if (*ctx).pc == 0x213b20 as u64
        && address >= 90159954400752 as u64
        && address.wrapping_sub(90159954400752 as u64) < 16 as u64
    {
        if size != 1 as u64
            || address != (90159954400752 as u64).wrapping_add((*ctx).output_count as u64)
        {
            (*ctx).error = 6 as u32;
        } else {
            (*ctx).output_count = (*ctx).output_count.wrapping_add(1);
        }
    }
}

// Keep the interpreter run small: the full differential matrix above is for
// native tests; this run checks provenance and bounds around the new raw slices.
#[cfg(miri)]
#[test]
fn whole_region_slices_have_valid_bounds_and_borrows() {
    let mut ctx = workspace();
    let value = 0xfedc_ba98_7654_3210;
    let regions = [
        (90159954329600, 200704),
        (4301705216, 170020),
        (101155606626304, 479),
        (102255118254080, 4),
        (100055826563072, 65536),
    ];
    for (base, length) in regions {
        unsafe {
            ctx.error = 0;
            temari_spc_outer_write_sized::<4>(&mut *ctx, base, value);
            assert_eq!(temari_spc_outer_read_sized::<4>(&mut *ctx, base), value & 0xffff_ffff);
            assert_eq!(ctx.error, 0);
            temari_spc_outer_write_sized::<1>(&mut *ctx, base + length - 1, value);
            assert_eq!(temari_spc_outer_read_sized::<1>(&mut *ctx, base + length - 1), value & 255);
            assert!(whole_region(&mut *ctx, base + length - 1, 8).is_none());
            temari_spc_outer_write_sized::<8>(&mut *ctx, base + length - 1, value);
            assert_eq!(ctx.error, 5);
        }
    }
    unsafe {
        assert!(whole_region(&mut *ctx, u64::MAX, 8).is_none());
        temari_spc_outer_read_sized::<8>(&mut *ctx, u64::MAX);
        assert_eq!(ctx.error, 3);
    }
}
