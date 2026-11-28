//! Compare fast accessors with the preserved byte-wise implementations.
use super::{material_runtime as material, memory, retained_runtime as retained};
struct Owned<T>(*mut T);
impl<T> Owned<T> {
    unsafe fn new() -> Self {
        let p = memory::calloc(1, std::mem::size_of::<T>()).cast::<T>();
        assert!(!p.is_null());
        Self(p)
    }
}
impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        unsafe { memory::free(self.0.cast()) }
    }
}
macro_rules! compare_profile {
    ($name:ident,$module:ident,$context:ident,$read:ident,$write:ident,$count:ident,$sizes:ident,$parameter:ident,$input_len:expr,$output_len:expr) => {
        #[test]
        fn $name() {
            unsafe {
                let before = Owned::<$module::$context>::new();
                let after = Owned::<$module::$context>::new();
                let a = before.0;
                let b = after.0;
                std::ptr::write_bytes((&raw mut (*a).stack).cast::<u8>(), 0x11, 266240);
                std::ptr::write_bytes((&raw mut (*a).rw).cast::<u8>(), 0x22, 170020);
                std::ptr::write_bytes((&raw mut (*a).record).cast::<u8>(), 0x33, 40);
                std::ptr::write_bytes((&raw mut (*a).input).cast::<u8>(), 0x44, $input_len);
                std::ptr::write_bytes((&raw mut (*a).$parameter).cast::<u8>(), 0x55, 16);
                std::ptr::write_bytes((&raw mut (*a).output).cast::<u8>(), 0x66, $output_len);
                std::ptr::write_bytes((&raw mut (*a).heap).cast::<u8>(), 0x77, 1048576);
                (*a).$count = 3;
                (*a).allocations[0] = $module::HEAP;
                (*a).$sizes[0] = 4;
                (*a).allocations[1] = $module::HEAP + 4;
                (*a).$sizes[1] = 4;
                (*a).allocations[2] = $module::HEAP + 16;
                (*a).$sizes[2] = 17;
                let regions = [
                    (90160758521864u64, 266240u64),
                    (4301705216, 170020),
                    (93458756796416, 40),
                    (94558268424192, $input_len),
                    (94558268489728, 16),
                    (94558268555264, $output_len),
                    ($module::HEAP, 8),
                    ($module::HEAP + 16, 17),
                    ($module::CORE, 900552),
                ];
                let mut addresses = vec![
                    0,
                    u64::MAX,
                    u64::MAX - 3,
                    $module::HEAP + 8,
                    $module::HEAP + 15,
                ];
                for (base, length) in regions {
                    for delta in [0, 1, 2, 3, 4, 7, length - 8, length - 4, length - 1, length] {
                        addresses.push(base + delta);
                    }
                    addresses.push(base - 1);
                }
                for address in addresses {
                    for size in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 16] {
                        for write in [false, true] {
                            (*a).error = 19;
                            std::ptr::copy_nonoverlapping(a, b, 1);
                            if write {
                                $module::write_slow(a, address, size, 0xfedcba9876543210);
                                $module::$write(b, address, size, 0xfedcba9876543210);
                            } else {
                                let expected = $module::read_slow(a, address, size);
                                let actual = $module::$read(b, address, size);
                                assert_eq!(actual, expected, "address {address:x} size {size}");
                            }
                            let length = std::mem::size_of::<$module::$context>();
                            assert!(
                                std::slice::from_raw_parts(a.cast::<u8>(), length)
                                    == std::slice::from_raw_parts(b.cast::<u8>(), length),
                                "address {address:x} size {size} write {write}"
                            );
                        }
                    }
                }
                // Freed allocation slots and byte-wise mapping of adjacent slots.
                (*a).$sizes[0] = 0;
                (*a).error = 23;
                std::ptr::copy_nonoverlapping(a, b, 1);
                assert_eq!(
                    $module::read_slow(a, $module::HEAP, 8),
                    $module::$read(b, $module::HEAP, 8)
                );
                assert_eq!((*a).error, (*b).error);
                // An oversized registry entry must not make the fast path touch bookkeeping.
                (*a).allocations[0] = $module::HEAP;
                (*a).$sizes[0] = 1048576 + 8;
                assert!($module::whole_region(a, $module::HEAP + 1048576, 8).is_none());
                // Zero-width operations retain the original null-context behavior.
                assert_eq!($module::$read(std::ptr::null_mut(), u64::MAX, 0), 0);
                $module::$write(std::ptr::null_mut(), u64::MAX, 0, 0);
            }
        }
    };
}
compare_profile!(
    material_accesses_match_bytewise,
    material,
    material_context,
    temari_spc_material_read,
    temari_spc_material_write,
    allocated,
    sizes,
    parameter,
    48,
    48
);
compare_profile!(
    retained_accesses_match_bytewise,
    retained,
    retained_context,
    temari_retained_read,
    temari_retained_write,
    allocation_count,
    allocation_sizes,
    constant,
    16,
    16
);
