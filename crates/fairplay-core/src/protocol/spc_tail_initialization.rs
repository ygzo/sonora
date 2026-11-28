//! Tail initializer and explicit excess modes; not a complete tail builder.
use super::spc_known_record_excess::decode_known_body_byte;
use super::{Error, KnownRecordExcessMode, SpcInitializationWords};

const TABLES: &[u8; 768] = include_bytes!("data/spc_tail_initialization.bin");

/// Tail opaque partitioning uses raw XOR EF instead of the first segment's
/// raw XOR0E. Convert that basis explicitly and reuse the verified partition
/// rule. Initial gap sizing, identifiers and logical body decoding are separate.
pub fn partition_spc_tail_opaque_record(
    raw_seed: u8,
    available_body_blocks: u32,
) -> Result<super::spc::OpaqueRecordPartition, Error> {
    super::spc::partition_opaque_record(raw_seed ^ 0xe1, available_body_blocks)
}

/// Generate a tail span from this source owner's bank words56/49. The caller
/// selects coordinate, range and mode. The separate tail batch rewrite,
/// record policy and declared-body construction are not performed here.
pub fn generate_spc_tail_excess(
    initialization: &SpcInitializationWords,
    coordinate: u32,
    offset: u32,
    length: u32,
    mode: KnownRecordExcessMode,
) -> Result<Vec<u8>, Error> {
    generate_tail_excess_explicit(
        initialization.words()[56],
        initialization.words()[49],
        coordinate,
        offset,
        length,
        mode,
    )
}

pub(crate) fn generate_tail_excess_explicit(
    initializer_salt: u32,
    decoder_salt: u32,
    coordinate: u32,
    offset: u32,
    length: u32,
    mode: KnownRecordExcessMode,
) -> Result<Vec<u8>, Error> {
    offset.checked_add(length).ok_or(Error::LengthOverflow)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(usize::try_from(length).map_err(|_| Error::LengthOverflow)?)
        .map_err(|_| Error::LengthOverflow)?;
    for i in 0..length {
        let address = coordinate.wrapping_add(offset + i);
        let raw = raw_tail_byte(initializer_salt, coordinate, offset + i);
        output.push(decode_known_body_byte(raw, address, decoder_salt, mode));
    }
    Ok(output)
}

pub(crate) fn raw_tail_byte(initializer_salt: u32, coordinate: u32, offset: u32) -> u8 {
    let mut value = (coordinate.wrapping_add(offset) ^ initializer_salt) & 0x7fffffff;
    value = value.wrapping_mul(0xa57ed9a7);
    value = (value ^ (value >> 16)).wrapping_mul(0xa57ed9a7);
    let index = (value >> 24) as usize;
    (value ^ (index as u32 * 41)) as u8 ^ TABLES[index] ^ TABLES[256 + index] ^ TABLES[512 + index]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tail_partitions_match_independent_original_instruction_vectors() {
        let fixture = include_bytes!("fixtures/spc_tail_partition_synthetic.bin");
        assert_eq!(fixture.len(), 3072 * 17);
        for row in fixture.chunks_exact(17) {
            let word = |offset| u32::from_le_bytes(row[offset..offset + 4].try_into().unwrap());
            let part = partition_spc_tail_opaque_record(row[0], word(1)).unwrap();
            assert_eq!(part.body_bytes(), word(5));
            assert_eq!(part.remaining_blocks(), word(9));
            assert_eq!(part.total_record_bytes(), word(13));
        }
        assert!(partition_spc_tail_opaque_record(0, 0).is_err());
        assert!(partition_spc_tail_opaque_record(0, u32::MAX).is_err());
    }
    #[test]
    fn tail_initialization_and_excess_match_independent_synthetic_profiles() {
        let fixture = include_bytes!("fixtures/spc_tail_excess_synthetic.bin");
        let mut cursor = 0;
        for _ in 0..32 {
            let words: Vec<u32> = fixture[cursor..cursor + 20]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            cursor += 20;
            for mode in [
                KnownRecordExcessMode::InitializerOnly,
                KnownRecordExcessMode::DirectCoordinateHash,
                KnownRecordExcessMode::OffsetCoordinateHash,
            ] {
                let actual = generate_tail_excess_explicit(
                    words[0], words[1], words[2], words[3], words[4], mode,
                )
                .unwrap();
                assert_eq!(actual, fixture[cursor..cursor + words[4] as usize]);
                cursor += words[4] as usize;
            }
        }
        assert_eq!(cursor, fixture.len());
    }
    #[test]
    fn tail_initialization_rejects_overflow_before_allocation() {
        assert!(generate_tail_excess_explicit(
            0,
            0,
            0,
            u32::MAX,
            1,
            KnownRecordExcessMode::InitializerOnly
        )
        .is_err());
        assert!(generate_tail_excess_explicit(
            0,
            0,
            u32::MAX,
            0,
            0,
            KnownRecordExcessMode::DirectCoordinateHash
        )
        .unwrap()
        .is_empty());
    }
}
