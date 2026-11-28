//! Guard and boundary comparison against the original byte-wise accessors.
use super::*;

fn workspace() -> Box<prefix_context> {
    let layout = std::alloc::Layout::new::<prefix_context>();
    let pointer = unsafe { std::alloc::alloc_zeroed(layout) }.cast::<prefix_context>();
    if pointer.is_null() {
        std::alloc::handle_alloc_error(layout);
    }
    // All fields are integer arrays or integers, so the zeroed value is valid.
    unsafe { Box::from_raw(pointer) }
}

#[test]
fn specialized_accesses_preserve_original_guards_and_writes() {
    let mut initial = workspace();
    let mut actual = workspace();
    let mut expected = workspace();
    for (i, byte) in initial.frame_bytes.iter_mut().enumerate() {
        *byte = i.wrapping_mul(37) as u8;
    }
    for (i, flag) in initial.frame_known.iter_mut().enumerate() {
        *flag = if i % 13 == 0 {
            0
        } else if i % 3 == 0 {
            255
        } else {
            2
        };
    }
    initial.rw_known.fill(1);
    initial.heap_known.fill(1);
    for scenario in 0..3 {
        initial.module = 0x1_0000_0000;
        initial.frame = if scenario == 1 {
            0x21fff
        } else {
            0x5200_4000_0000
        };
        let base = initial.frame.wrapping_sub(0x22000);
        initial.heap = if scenario == 2 {
            base.wrapping_add(64).wrapping_sub(0x20000)
        } else {
            0x5900_3000_0000
        };
        initial.error = 0x55;
        let mut addresses = vec![
            0,
            u64::MAX,
            initial.module,
            initial.module + 0x66d000,
            initial.module + 0x66d000 + 170019,
            initial.heap,
        ];
        for offset in [
            0, 1, 6, 7, 8, 12, 13, 63, 64, 65, 127, 128, 139512, 139513, 139519, 139520,
        ] {
            addresses.push(base.wrapping_add(offset));
        }
        for address in addresses {
            for size in [0, 1, 2, 3, 4, 5, 7, 8, 9] {
                unsafe {
                    std::ptr::copy_nonoverlapping(&*initial, &mut *actual, 1);
                    std::ptr::copy_nonoverlapping(&*initial, &mut *expected, 1);
                    let value = prefix_read(&mut *actual, address, size);
                    let reference = reference_prefix_read(&mut *expected, address, size);
                    assert_eq!(
                        value, reference,
                        "read scenario={scenario} address={address:x} size={size}"
                    );
                    assert_eq!(actual.error, expected.error);
                    prefix_write(&mut *actual, address, size, 0xfedc_ba98_7654_3210);
                    reference_prefix_write(&mut *expected, address, size, 0xfedc_ba98_7654_3210);
                }
                assert_eq!(
                    actual.error, expected.error,
                    "write scenario={scenario} address={address:x} size={size}"
                );
                assert_eq!(actual.output_written, expected.output_written);
                assert!(actual.frame_bytes == expected.frame_bytes);
                assert!(actual.frame_known == expected.frame_known);
                assert!(actual.rw_bytes == expected.rw_bytes);
                assert!(actual.rw_known == expected.rw_known);
                assert!(actual.heap_bytes == expected.heap_bytes);
                assert!(actual.heap_known == expected.heap_known);
            }
        }
    }
}

pub(crate) unsafe fn reference_prefix_read(
    ctx: *mut super::prefix_context,
    mut address: u64,
    mut size: u64,
) -> u64 {
    if size != 1 as u64 && size != 2 as u64 && size != 4 as u64 && size != 8 as u64 {
        (*ctx).error = 2 as u32;
        return 0 as u64;
    }
    let mut result: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut known: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut value: *mut u8 = prefix_locate(ctx, address.wrapping_add(i), &raw mut known);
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
            byte = prefix_rom_byte(ctx, address.wrapping_add(i).wrapping_sub((*ctx).module));
        }
        result |= (byte as u64) << (8 as u64).wrapping_mul(i);
        i = i.wrapping_add(1);
    }
    return result;
}

pub(crate) unsafe fn reference_prefix_write(
    ctx: *mut super::prefix_context,
    mut address: u64,
    mut size: u64,
    mut value: u64,
) {
    if size != 1 as u64 && size != 2 as u64 && size != 4 as u64 && size != 8 as u64 {
        (*ctx).error = 5 as u32;
        return;
    }
    let mut i: u64 = 0 as u64;
    while i < size {
        let mut known: *mut u8 = ::core::ptr::null_mut::<u8>();
        let mut target: *mut u8 = prefix_locate(ctx, address.wrapping_add(i), &raw mut known);
        if target.is_null() {
            (*ctx).error = 6 as u32;
            return;
        }
        *target = (value >> (8 as u64).wrapping_mul(i)) as u8;
        *known = 1 as u8;
        let mut output: u64 = (*ctx).heap.wrapping_add(0x20000 as u64);
        if address.wrapping_add(i) >= output
            && address.wrapping_add(i).wrapping_sub(output) < 128 as u64
        {
            (*ctx).output_written[address.wrapping_add(i).wrapping_sub(output) as usize] = 1 as u8;
        }
        i = i.wrapping_add(1);
    }
}
