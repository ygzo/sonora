//! Tail opaque gaps from one initialization owner and explicit coordinates.
use super::spc_tail_initialization::{partition_spc_tail_opaque_record, raw_tail_byte};
use super::{Error, SpcInitializationWords, SpcOpaqueRecord, SpcOpaqueRecordGenerator};
use std::fmt;

// File-derived logical lane codec followed by the decoded reserved-byte set.
const ROM: &[u8; 48] = include_bytes!("data/spc_tail_opaque.bin");

pub struct SpcTailOpaqueRecordGenerator {
    salt: u32,
    coordinate: u32,
    used: [u32; 8],
}
impl SpcTailOpaqueRecordGenerator {
    /// Consume no further source words. Complete tail placement and known
    /// fields remain separate; `coordinate` is an explicit logical coordinate.
    pub fn new(initialization: &SpcInitializationWords, coordinate: u32) -> Self {
        Self::from_initializer_salt(initialization.words()[56], coordinate)
    }

    pub fn from_initializer_salt(salt: u32, coordinate: u32) -> Self {
        let used = std::array::from_fn(|i| {
            u32::from_le_bytes(ROM[16 + i * 4..20 + i * 4].try_into().unwrap())
        });
        Self {
            salt,
            coordinate,
            used,
        }
    }

    fn raw_byte(&self, offset: u32) -> u8 {
        raw_tail_byte(self.salt, self.coordinate, offset)
    }
    fn logical_byte(&self, offset: u32) -> u8 {
        self.raw_byte(offset) ^ ROM[(offset & 15) as usize]
    }

    /// Fill a gap of total16-byte blocks, including all record headers.
    /// The same initialized first-header byte supplies every partition and
    /// declared length. Errors preserve occupancy state.
    pub fn generate_gap(
        &mut self,
        offset: u32,
        total_blocks: u32,
    ) -> Result<Vec<SpcOpaqueRecord>, Error> {
        if offset & 15 != 0 || total_blocks == 1 || total_blocks > 0x0fffffff {
            return Err(Error::InvalidLength("SPC tail opaque gap"));
        }
        let bytes = total_blocks.checked_mul(16).ok_or(Error::LengthOverflow)?;
        offset.checked_add(bytes).ok_or(Error::LengthOverflow)?;
        let seed = self.raw_byte(offset);
        let mut used = self.used;
        let mut records = Vec::new();
        let mut cursor = offset;
        let mut remaining = total_blocks;
        while remaining != 0 {
            let part = partition_spc_tail_opaque_record(seed, remaining - 1)?;
            let mut identifier =
                std::array::from_fn::<_, 8, _>(|i| self.logical_byte(cursor + i as u32));
            identifier[7] = SpcOpaqueRecordGenerator::select_byte(&mut used, identifier[7]);
            let length = part.body_bytes() as usize;
            let mut body = Vec::new();
            body.try_reserve_exact(length)
                .map_err(|_| Error::LengthOverflow)?;
            body.extend((0..part.body_bytes()).map(|i| self.logical_byte(cursor + 16 + i)));
            records.try_reserve(1).map_err(|_| Error::LengthOverflow)?;
            records.push(SpcOpaqueRecord::from_parts(
                u64::from_be_bytes(identifier),
                usize::from(seed ^ 0xef) % length,
                body,
            )?);
            cursor += part.total_record_bytes();
            remaining = part.remaining_blocks();
        }
        self.used = used;
        Ok(records)
    }
}
impl fmt::Debug for SpcTailOpaqueRecordGenerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcTailOpaqueRecordGenerator([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wire(records: &[SpcOpaqueRecord]) -> Vec<u8> {
        if records.is_empty() {
            return Vec::new();
        }
        super::super::spc::serialize_records(
            &records
                .iter()
                .map(SpcOpaqueRecord::as_record)
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }
    #[test]
    fn tail_gaps_match_independent_models_with_shared_occupancy() {
        let fixture = include_bytes!("fixtures/spc_tail_opaque_gaps_synthetic.bin");
        let mut cursor = 0;
        for _ in 0..32 {
            let input: Vec<u32> = fixture[cursor..cursor + 32]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            cursor += 32;
            let mut generator =
                SpcTailOpaqueRecordGenerator::from_initializer_salt(input[0], input[1]);
            for (offset, blocks, length) in [
                (input[2], input[3], input[6]),
                (input[4], input[5], input[7]),
            ] {
                let actual = wire(&generator.generate_gap(offset, blocks).unwrap());
                assert_eq!(actual.len(), blocks as usize * 16);
                assert_eq!(actual, fixture[cursor..cursor + length as usize]);
                cursor += length as usize;
            }
        }
        assert_eq!(cursor, fixture.len());
    }
    #[test]
    fn tail_gap_errors_preserve_occupancy_and_debug_redacts() {
        let mut generator = SpcTailOpaqueRecordGenerator::from_initializer_salt(0x12345678, 0);
        let before = generator.used;
        for (offset, blocks) in [(1, 2), (0, 1), (0, u32::MAX), (0xfffffff0, 2)] {
            assert!(generator.generate_gap(offset, blocks).is_err());
            assert_eq!(generator.used, before);
        }
        assert!(generator.generate_gap(0, 0).unwrap().is_empty());
        assert_eq!(
            format!("{generator:?}"),
            "SpcTailOpaqueRecordGenerator([redacted])"
        );
    }
}
