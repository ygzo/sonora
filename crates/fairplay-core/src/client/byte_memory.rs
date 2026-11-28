//! Sparse interpreter overlay. Presence is separate from per-bit knownness:
//! storing an unknown byte must still shadow the immutable backing memory.
use std::collections::BTreeMap;

const PAGE_BITS: u32 = 8;
const PAGE_SIZE: usize = 1 << PAGE_BITS;

#[derive(Clone)]
struct Page {
    cells: [(u8, u8); PAGE_SIZE],
    present: [u64; PAGE_SIZE / 64],
    used: u16,
}

impl Page {
    fn new() -> Self {
        Self {
            cells: [(0, 0); PAGE_SIZE],
            present: [0; PAGE_SIZE / 64],
            used: 0,
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct ByteMemory {
    pages: BTreeMap<u64, Box<Page>>,
}

impl ByteMemory {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn get(&self, address: &u64) -> Option<&(u8, u8)> {
        let offset = *address as usize & (PAGE_SIZE - 1);
        let page = self.pages.get(&(*address >> PAGE_BITS))?;
        if page.present[offset / 64] & (1 << (offset % 64)) == 0 {
            None
        } else {
            Some(&page.cells[offset])
        }
    }

    pub(super) fn insert(&mut self, address: u64, value: (u8, u8)) -> Option<(u8, u8)> {
        let offset = address as usize & (PAGE_SIZE - 1);
        let page = self
            .pages
            .entry(address >> PAGE_BITS)
            .or_insert_with(|| Box::new(Page::new()));
        let bit = 1 << (offset % 64);
        let word = &mut page.present[offset / 64];
        let previous = if *word & bit != 0 {
            Some(page.cells[offset])
        } else {
            *word |= bit;
            page.used += 1;
            None
        };
        page.cells[offset] = value;
        previous
    }

    pub(super) fn remove(&mut self, address: &u64) -> Option<(u8, u8)> {
        let key = *address >> PAGE_BITS;
        let offset = *address as usize & (PAGE_SIZE - 1);
        let page = self.pages.get_mut(&key)?;
        let bit = 1 << (offset % 64);
        let word = &mut page.present[offset / 64];
        if *word & bit == 0 {
            return None;
        }
        let previous = page.cells[offset];
        *word &= !bit;
        page.used -= 1;
        if page.used == 0 {
            self.pages.remove(&key);
        }
        Some(previous)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_unknown_partial_and_removed_bytes_remain_distinct() {
        let mut memory = ByteMemory::new();
        let backing = (91, 255);
        assert_eq!(memory.get(&255).copied().unwrap_or(backing), backing);
        assert_eq!(memory.insert(255, (0, 0)), None);
        assert_eq!(memory.get(&255), Some(&(0, 0)));
        assert_eq!(memory.get(&256), None);
        assert_eq!(memory.insert(255, (19, 0x0f)), Some((0, 0)));
        assert_eq!(memory.get(&255), Some(&(19, 0x0f)));
        assert_eq!(memory.remove(&255), Some((19, 0x0f)));
        assert_eq!(memory.get(&255).copied().unwrap_or(backing), backing);
        assert!(memory.pages.is_empty());
    }

    #[test]
    fn every_page_slot_and_clone_are_independent() {
        let mut memory = ByteMemory::new();
        for index in 0..PAGE_SIZE {
            assert_eq!(memory.insert(index as u64, (index as u8, 255)), None);
        }
        assert_eq!(memory.pages[&0].used as usize, PAGE_SIZE);
        let copy = memory.clone();
        for index in 0..PAGE_SIZE {
            assert_eq!(memory.remove(&(index as u64)), Some((index as u8, 255)));
            assert_eq!(copy.get(&(index as u64)), Some(&(index as u8, 255)));
        }
        assert!(memory.pages.is_empty());
    }

    #[test]
    fn sparse_operations_match_byte_tree_at_boundaries_and_full_width_addresses() {
        let mut memory = ByteMemory::new();
        let mut original = BTreeMap::new();
        let edges = [
            0,
            1,
            63,
            64,
            127,
            128,
            254,
            255,
            256,
            257,
            511,
            512,
            u64::MAX,
            u64::MAX - 255,
        ];
        let mut random = 0x6745_2301_efcd_ab89u64;
        for index in 0..30_000 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let address = match random & 3 {
                0 => edges[index % edges.len()],
                1 => random & 0xffff,
                2 => 0x5200_0000_0000 + (random & 0x3ffff),
                _ => random,
            };
            let value = ((random >> 8) as u8, (random >> 16) as u8);
            match (random >> 32) % 3 {
                0 => assert_eq!(
                    memory.insert(address, value),
                    original.insert(address, value)
                ),
                1 => assert_eq!(memory.remove(&address), original.remove(&address)),
                _ => assert_eq!(memory.get(&address), original.get(&address)),
            }
            assert_eq!(memory.get(&address), original.get(&address));
        }
        for (address, value) in original {
            assert_eq!(memory.get(&address), Some(&value));
        }
    }
}
