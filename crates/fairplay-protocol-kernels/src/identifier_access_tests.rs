//! The old byte-wise readers/writers remain the fallback and test oracle.
use super::*;

struct Owned(*mut context);
impl Owned {
    unsafe fn new() -> Self {
        let p = calloc(1, std::mem::size_of::<context>()).cast::<context>();
        assert!(!p.is_null());
        Self(p)
    }
}
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { free(self.0.cast()) }
    }
}
struct ActiveGuard(*mut context);
impl Drop for ActiveGuard {
    fn drop(&mut self) {
        ACTIVE.with(|slot| slot.set(self.0));
    }
}

#[test]
fn accesses_preserve_initialized_bytes_errors_and_write_flags() {
    unsafe {
        let a = Owned::new();
        let b = Owned::new();
        let _guard = ActiveGuard(ACTIVE.with(|slot| slot.get()));
        for (i, byte) in (*a.0).frame.iter_mut().enumerate() {
            *byte = (i as u8).wrapping_mul(13);
        }
        for (i, byte) in (*a.0).source.iter_mut().enumerate() {
            *byte = (i as u8).wrapping_mul(29);
        }
        let mut addresses = vec![0, u64::MAX - 7, u64::MAX, 0x1_0000_0000];
        for (base, length) in [(FRAME_BASE, 139264), (SOURCE_BASE, 16)] {
            assert!(base.checked_add(length).is_some());
            addresses.extend([
                base - 9,
                base - 1,
                base,
                base + 1,
                base + 7,
                base + 8,
                base + length - 8,
                base + length - 1,
                base + length,
                base + length + 1,
            ]);
        }
        for page in &pages {
            let base = 0x1_0000_0000 + page.rva;
            addresses.extend([
                base - 1,
                base,
                base + 1,
                base + 4089,
                base + 4095,
                base + 4096,
            ]);
        }
        addresses.extend(slot_address.iter().flat_map(|&a| [a - 1, a, a + 1]));
        for initialized in [0, 1, 2, 128] {
            (*a.0).initialized.fill(initialized);
            for &address in &addresses {
                for size in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, u64::MAX] {
                    for write in [false, true] {
                        (*a.0).error = 19;
                        std::ptr::copy_nonoverlapping(a.0, b.0, 1);
                        ACTIVE.with(|slot| slot.set(a.0));
                        if write {
                            write_slow(address, size, 0xfedcba9876543210);
                        }
                        let expected = if write { 0 } else { read_slow(address, size) };
                        ACTIVE.with(|slot| slot.set(b.0));
                        if write {
                            temari_spc_identifier_write(address, size, 0xfedcba9876543210);
                        }
                        let actual = if write {
                            0
                        } else {
                            temari_spc_identifier_read(address, size)
                        };
                        assert_eq!(actual, expected, "address {address:x}, size {size}");
                        let length = std::mem::size_of::<context>();
                        assert!(
                            std::slice::from_raw_parts(a.0.cast::<u8>(), length)
                                == std::slice::from_raw_parts(b.0.cast::<u8>(), length),
                            "address {address:x}, size {size}, write {write}"
                        );
                    }
                }
            }
        }
        // Mixed initialization must preserve valid bytes beside an unreadable byte.
        for i in 0..8 {
            (*a.0).initialized[i] = if i % 3 == 0 { 0 } else { 128 };
        }
        std::ptr::copy_nonoverlapping(a.0, b.0, 1);
        ACTIVE.with(|slot| slot.set(a.0));
        let expected = read_slow(FRAME_BASE, 8);
        ACTIVE.with(|slot| slot.set(b.0));
        assert_eq!(temari_spc_identifier_read(FRAME_BASE, 8), expected);
        assert_eq!((*a.0).error, (*b.0).error);
    }
}

#[test]
fn constant_words_preserve_slots_pages_and_holes() {
    fn expected(address: u64, size: u64) -> Option<u64> {
        (0..size).try_fold(0, |word, i| {
            Some(word | (u64::from(constant_byte(address.checked_add(i)?)?) << (8 * i)))
        })
    }
    assert!(slot_address.windows(2).all(|p| p[0] < p[1]));
    for (run, &base) in slot_bases.iter().enumerate() {
        for offset in 0..8 {
            assert_eq!(slot_address[run * 8 + offset], base + offset as u64);
        }
    }
    for &address in &slot_address {
        assert!(address < FRAME_BASE && address < SOURCE_BASE);
        for address in [address - 1, address, address + 1] {
            for size in 1..=8 {
                if let Some(word) = constant_word(address, size) {
                    assert_eq!(Some(word), expected(address, size));
                }
            }
        }
    }
    let mut fast_words = 0;
    for page in &pages {
        let base = 0x1_0000_0000u64.checked_add(page.rva).unwrap();
        assert!(base.checked_add(4096).unwrap() < FRAME_BASE);
        assert!(base + 4096 < SOURCE_BASE);
        for address in base - 1..=base + 4096 {
            for size in [1, 2, 4, 8] {
                if let Some(word) = constant_word(address, size) {
                    assert_eq!(Some(word), expected(address, size));
                    fast_words += 1;
                }
            }
        }
    }
    assert!(fast_words > 290_000);
    for size in [0, 9, u64::MAX] {
        assert_eq!(constant_word(slot_address[0], size), None);
    }
    for address in [0, FRAME_BASE, SOURCE_BASE, u64::MAX - 1, u64::MAX] {
        for size in 1..=8 {
            assert_eq!(constant_word(address, size), None);
        }
    }
}
