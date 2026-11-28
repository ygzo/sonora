//! First-segment opaque records from explicit initializer state and gap sizes.
use super::{spc, Error, SpcInitializationWords};
use std::fmt;

// Immutable program data: three byte-hash tables, the logical lane codec,
// and the decoded compiled reserved-byte bitset. No account/exchange values.
const ROM: &[u8; 816] = include_bytes!("data/spc_opaque_initialization.bin");

pub struct SpcOpaqueRecord {
    identifier: u64,
    declared_length: usize,
    body: Vec<u8>,
}
impl SpcOpaqueRecord {
    pub(crate) fn from_parts(
        identifier: u64,
        declared_length: usize,
        body: Vec<u8>,
    ) -> Result<Self, Error> {
        if declared_length > body.len() {
            return Err(Error::InvalidLength("SPC opaque declared body"));
        }
        Ok(Self {
            identifier,
            declared_length,
            body,
        })
    }
    pub fn as_record(&self) -> spc::Record<'_> {
        spc::Record {
            identifier: self.identifier,
            declared: &self.body[..self.declared_length],
            excess: &self.body[self.declared_length..],
        }
    }
}
impl fmt::Debug for SpcOpaqueRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcOpaqueRecord([redacted])")
    }
}

/// Owns the occupancy set shared across this first segment's opaque gaps.
/// Gap selection and placement remain explicit; this is not a complete SPC.
pub struct SpcOpaqueRecordGenerator {
    salt: u32,
    coordinate: u32,
    used: [u32; 8],
}
impl SpcOpaqueRecordGenerator {
    /// `coordinate` is an explicit initializer coordinate chosen by the caller;
    /// it need not be an original address. Complete coordinate/lifecycle policy
    /// and the separate tail-segment initializer are not supplied here.
    pub fn new(initialization: &SpcInitializationWords, coordinate: u32) -> Self {
        Self::from_initializer_salt(initialization.record_initializer_salt(), coordinate)
    }

    pub fn from_initializer_salt(salt: u32, coordinate: u32) -> Self {
        let used = std::array::from_fn(|i| {
            u32::from_le_bytes(ROM[784 + i * 4..788 + i * 4].try_into().unwrap())
        });
        Self {
            salt,
            coordinate,
            used,
        }
    }

    pub(crate) fn raw_byte(&self, offset: u32) -> u8 {
        let mut value = (self.coordinate.wrapping_add(offset) ^ self.salt) & 0x7fffffff;
        value = value.wrapping_mul(0xa57ed9a7);
        value = (value ^ (value >> 16)).wrapping_mul(0xa57ed9a7);
        let index = (value >> 24) as usize;
        (value
            ^ (index as u32 * 0x5d)
            ^ u32::from(ROM[index])
            ^ u32::from(ROM[256 + index])
            ^ u32::from(ROM[512 + index])) as u8
    }

    fn logical_byte(&self, offset: u32) -> u8 {
        self.raw_byte(offset) ^ ROM[768 + (offset & 15) as usize]
    }

    pub(crate) fn select_byte(used: &mut [u32; 8], start: u8) -> u8 {
        // The original checks only the first255 candidates. Its final fallback
        // is returned without checking or marking, including at exhaustion.
        for offset in 0..255u16 {
            let byte = start.wrapping_add(offset as u8);
            let mask = 1u32 << (byte & 31);
            let word = &mut used[usize::from(byte >> 5)];
            if *word & mask == 0 {
                *word |= mask;
                return byte;
            }
        }
        start.wrapping_sub(1)
    }

    /// Fill a supplied gap of16-byte blocks, including record headers.
    /// Zero omits the gap; one block cannot fit a header and positive body.
    /// On an error, this generator's occupancy state is preserved.
    pub fn generate_gap(
        &mut self,
        offset: u32,
        total_blocks: u32,
    ) -> Result<Vec<SpcOpaqueRecord>, Error> {
        if offset & 15 != 0 || total_blocks == 1 || total_blocks > 0x0fffffff {
            return Err(Error::InvalidLength("SPC opaque gap"));
        }
        let bytes = total_blocks.checked_mul(16).ok_or(Error::LengthOverflow)?;
        offset.checked_add(bytes).ok_or(Error::LengthOverflow)?;
        let seed = self.raw_byte(offset);
        let mut used = self.used;
        let mut records = Vec::new();
        let mut cursor = offset;
        let mut remaining = total_blocks;
        while remaining != 0 {
            let part = spc::partition_opaque_record(seed, remaining - 1)?;
            let mut identifier =
                std::array::from_fn::<_, 8, _>(|i| self.logical_byte(cursor + i as u32));
            identifier[7] = Self::select_byte(&mut used, identifier[7]);
            let length = part.body_bytes() as usize;
            let mut body = Vec::new();
            body.try_reserve_exact(length)
                .map_err(|_| Error::LengthOverflow)?;
            body.extend((0..part.body_bytes()).map(|i| self.logical_byte(cursor + 16 + i)));
            records.try_reserve(1).map_err(|_| Error::LengthOverflow)?;
            records.push(SpcOpaqueRecord {
                identifier: u64::from_be_bytes(identifier),
                declared_length: usize::from(seed ^ 0x0e) % length,
                body,
            });
            cursor += part.total_record_bytes();
            remaining = part.remaining_blocks();
        }
        self.used = used;
        Ok(records)
    }
}
impl fmt::Debug for SpcOpaqueRecordGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcOpaqueRecordGenerator([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wire(records: &[SpcOpaqueRecord]) -> Vec<u8> {
        if records.is_empty() {
            return Vec::new();
        }
        spc::serialize_records(
            &records
                .iter()
                .map(SpcOpaqueRecord::as_record)
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }
    #[test]
    fn opaque_gaps_match_independent_models_with_shared_occupancy() {
        let data = include_bytes!("fixtures/spc_opaque_gaps_synthetic.bin");
        let mut cursor = 0;
        for _ in 0..32 {
            let input: Vec<u32> = data[cursor..cursor + 32]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            cursor += 32;
            let mut generator = SpcOpaqueRecordGenerator::from_initializer_salt(input[0], input[1]);
            for (offset, blocks, length) in [
                (input[2], input[3], input[6]),
                (input[4], input[5], input[7]),
            ] {
                let actual = wire(&generator.generate_gap(offset, blocks).unwrap());
                assert_eq!(actual.len(), blocks as usize * 16);
                assert_eq!(actual, data[cursor..cursor + length as usize]);
                cursor += length as usize;
            }
        }
        assert_eq!(cursor, data.len());
    }
    #[test]
    fn opaque_gap_rejection_preserves_state_and_debug_redacts() {
        let mut generator = SpcOpaqueRecordGenerator::from_initializer_salt(0x12345678, 0);
        let before = generator.used;
        for (offset, blocks) in [(1, 2), (0, 1), (0, u32::MAX), (0xfffffff0, 2)] {
            assert!(generator.generate_gap(offset, blocks).is_err());
            assert_eq!(generator.used, before);
        }
        assert!(generator.generate_gap(0, 0).unwrap().is_empty());
        assert_eq!(
            format!("{generator:?}"),
            "SpcOpaqueRecordGenerator([redacted])"
        );
        let record = generator.generate_gap(0, 2).unwrap().remove(0);
        assert_eq!(format!("{record:?}"), "SpcOpaqueRecord([redacted])");
    }
    #[test]
    fn identifier_selection_matches_native_last_candidate_fallback() {
        for start in 0..=255u8 {
            let mut used = [u32::MAX; 8];
            let last = start.wrapping_sub(1);
            used[usize::from(last >> 5)] &= !(1u32 << (last & 31));
            let before = used;
            assert_eq!(
                SpcOpaqueRecordGenerator::select_byte(&mut used, start),
                last
            );
            assert_eq!(used, before);
            used = [u32::MAX; 8];
            assert_eq!(
                SpcOpaqueRecordGenerator::select_byte(&mut used, start),
                last
            );
            assert_eq!(used, [u32::MAX; 8]);
        }
    }
}
