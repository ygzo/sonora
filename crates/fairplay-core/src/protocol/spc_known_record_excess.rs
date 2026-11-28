//! Known-record excess construction over explicit salts/coordinates/modes.
use super::{Error, SpcOpaqueRecordGenerator};

const TABLES: &[u8; 768] = include_bytes!("data/spc_known_record_decoder.bin");

/// Modes matched to the observed first-segment known-record copy paths.
/// Complete per-tag selection and tail-segment policy are not supplied here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KnownRecordExcessMode {
    InitializerOnly,
    DirectCoordinateHash,
    OffsetCoordinateHash,
}

pub(crate) fn decode_known_body_byte(
    mut byte: u8,
    coordinate: u32,
    decoder_salt: u32,
    mode: KnownRecordExcessMode,
) -> u8 {
    let bias = match mode {
        KnownRecordExcessMode::InitializerOnly => return byte,
        KnownRecordExcessMode::DirectCoordinateHash => 0,
        KnownRecordExcessMode::OffsetCoordinateHash => 0x20e51110,
    };
    let mut value = (coordinate.wrapping_add(bias) ^ decoder_salt) & 0x7fffffff;
    value = value.wrapping_mul(0xa57ed9a7);
    value = (value ^ (value >> 16)).wrapping_mul(0xa57ed9a7);
    let index = (value >> 24) as usize;
    byte ^= (value ^ (index as u32 * 0x4b)) as u8
        ^ TABLES[index]
        ^ TABLES[256 + index]
        ^ TABLES[512 + index];
    byte
}

/// Produce the excess span starting at `coordinate + excess_offset`.
/// `initializer_salt` and `decoder_salt` come from initialization bank words
/// 21 and49 respectively. This consumes no source words. Coordinates may be
/// chosen by the caller; they need not be original process addresses.
/// This does not choose record modes, construct declared bodies or validate
/// a complete SPC. Output contains private exchange material.
pub fn generate_known_record_excess(
    initializer_salt: u32,
    decoder_salt: u32,
    coordinate: u32,
    excess_offset: u32,
    excess_length: u32,
    mode: KnownRecordExcessMode,
) -> Result<Vec<u8>, Error> {
    excess_offset
        .checked_add(excess_length)
        .ok_or(Error::LengthOverflow)?;
    let length = usize::try_from(excess_length).map_err(|_| Error::LengthOverflow)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(length)
        .map_err(|_| Error::LengthOverflow)?;
    let initializer = SpcOpaqueRecordGenerator::from_initializer_salt(initializer_salt, coordinate);
    for i in 0..excess_length {
        let offset = excess_offset + i;
        output.push(decode_known_body_byte(
            initializer.raw_byte(offset),
            coordinate.wrapping_add(offset),
            decoder_salt,
            mode,
        ));
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_record_excess_matches_independent_synthetic_profiles() {
        let data = include_bytes!("fixtures/spc_known_excess_synthetic.bin");
        let mut cursor = 0;
        for _ in 0..32 {
            let words: Vec<u32> = data[cursor..cursor + 20]
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
                .collect();
            cursor += 20;
            for mode in [
                KnownRecordExcessMode::InitializerOnly,
                KnownRecordExcessMode::DirectCoordinateHash,
                KnownRecordExcessMode::OffsetCoordinateHash,
            ] {
                let actual = generate_known_record_excess(
                    words[0], words[1], words[2], words[3], words[4], mode,
                )
                .unwrap();
                assert_eq!(actual, data[cursor..cursor + words[4] as usize]);
                cursor += words[4] as usize;
            }
        }
        assert_eq!(cursor, data.len());
    }
    #[test]
    fn known_record_excess_checks_range_before_allocation() {
        for mode in [
            KnownRecordExcessMode::InitializerOnly,
            KnownRecordExcessMode::DirectCoordinateHash,
            KnownRecordExcessMode::OffsetCoordinateHash,
        ] {
            assert!(generate_known_record_excess(0, 0, 0, u32::MAX, 1, mode).is_err());
            assert!(generate_known_record_excess(0, 0, u32::MAX, 0, 0, mode)
                .unwrap()
                .is_empty());
        }
    }
}
