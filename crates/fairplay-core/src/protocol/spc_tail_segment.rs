//! Complete supported tail layout from owned initialization and logical fields.
use super::spc_request_sources::{R2_TAG, SK_R1_INTEGRITY_TAG, SK_R1_TAG};
use super::spc_tail_initialization::{generate_tail_excess_explicit, raw_tail_byte};
use super::{
    spc, Error, KnownRecordExcessMode, SpcInitializationWords, SpcOpaqueRecordLocation,
    SpcTailOpaqueRecordGenerator,
};
use std::fmt;

// Derived from original header instructions, with exhaustive block-input
// comparisons. These are compiled program constants, not captured filler.
const MIDDLE_CODEC: &[u8; 16] = include_bytes!("data/spc_tail_middle_codec.bin");

pub struct SpcTailSegment {
    bytes: Vec<u8>,
    known_offsets: [u32; 3],
    opaque: Vec<SpcOpaqueRecordLocation>,
}
impl SpcTailSegment {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn known_record_offsets(&self) -> &[u32; 3] {
        &self.known_offsets
    }
    pub fn opaque_record_locations(&self) -> &[SpcOpaqueRecordLocation] {
        &self.opaque
    }
}
impl fmt::Debug for SpcTailSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcTailSegment([redacted])")
    }
}

/// Build integrity16, SK_R1wire112 and R2prefix21 with all padding and opaque
/// gaps. Coordinates and initialization lifecycle remain explicit. This does
/// not construct the first segment, submit an SPC or establish acceptance.
pub fn assemble_spc_tail(
    initialization: &SpcInitializationWords,
    coordinate: u32,
    integrity: &[u8; 16],
    wire: &[u8; 112],
    r2: &[u8; 21],
) -> Result<SpcTailSegment, Error> {
    assemble_explicit_tail(
        initialization.words()[56],
        initialization.words()[49],
        coordinate,
        initialization.tail_opaque_gap_total_blocks(),
        initialization.tail_known_record_padding_blocks(),
        integrity,
        wire,
        r2,
    )
}

pub(crate) fn assemble_explicit_tail(
    initializer_salt: u32,
    decoder_salt: u32,
    coordinate: u32,
    gaps: [u32; 3],
    padding: [u32; 3],
    integrity: &[u8; 16],
    wire: &[u8; 112],
    r2: &[u8; 21],
) -> Result<SpcTailSegment, Error> {
    let fields: [(u64, &[u8]); 3] = [
        (SK_R1_INTEGRITY_TAG, integrity),
        (SK_R1_TAG, wire),
        (R2_TAG, r2),
    ];
    let mut lengths = [0u32; 3];
    let mut total = 0u32;
    for i in 0..3 {
        if !(1..=12).contains(&padding[i]) || (gaps[i] != 0 && !(2..=24).contains(&gaps[i])) {
            return Err(Error::InvalidLength("SPC tail layout"));
        }
        lengths[i] = (fields[i].1.len() as u32 / 16 + padding[i]) * 16;
        total = total
            .checked_add(16)
            .and_then(|n| n.checked_add(lengths[i]))
            .and_then(|n| n.checked_add(gaps[i] * 16))
            .ok_or(Error::LengthOverflow)?;
    }
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(total as usize)
        .map_err(|_| Error::LengthOverflow)?;
    let mut known_offsets = [0; 3];
    let mut opaque = Vec::new();
    let mut generator =
        SpcTailOpaqueRecordGenerator::from_initializer_salt(initializer_salt, coordinate);
    for (i, (identifier, declared)) in fields.into_iter().enumerate() {
        known_offsets[i] = bytes.len() as u32;
        let offset = known_offsets[i] + 16 + declared.len() as u32;
        let length = lengths[i] - declared.len() as u32;
        let excess = if i == 1 {
            (0..length)
                .map(|j| {
                    raw_tail_byte(initializer_salt, coordinate, offset + j)
                        ^ MIDDLE_CODEC[((offset + j) & 15) as usize]
                })
                .collect::<Vec<_>>()
        } else {
            generate_tail_excess_explicit(
                initializer_salt,
                decoder_salt,
                coordinate,
                offset,
                length,
                KnownRecordExcessMode::DirectCoordinateHash,
            )?
        };
        bytes.extend_from_slice(&identifier.to_be_bytes());
        bytes.extend_from_slice(&lengths[i].to_be_bytes());
        bytes.extend_from_slice(&(declared.len() as u32).to_be_bytes());
        bytes.extend_from_slice(declared);
        bytes.extend_from_slice(&excess);
        let generated = generator.generate_gap(bytes.len() as u32, gaps[i])?;
        opaque
            .try_reserve(generated.len())
            .map_err(|_| Error::LengthOverflow)?;
        for (ordinal, record) in generated.iter().enumerate() {
            let record = record.as_record();
            opaque.push(SpcOpaqueRecordLocation {
                gap: i as u8,
                ordinal: ordinal as u16,
                offset: bytes.len() as u32,
                identifier: record.identifier,
            });
            bytes.extend_from_slice(&spc::serialize_records(&[record])?);
        }
    }
    if bytes.len() != total as usize {
        return Err(Error::InvalidLength("SPC tail result"));
    }
    Ok(SpcTailSegment {
        bytes,
        known_offsets,
        opaque,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_tails_match_independent_synthetic_vectors() {
        let fixture = include_bytes!("fixtures/spc_tail_segment_synthetic.bin");
        let mut cursor = 0;
        for _ in 0..8 {
            let words: Vec<u32> = fixture[cursor..cursor + 40]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            cursor += 40;
            let mut source =
                super::super::SpcWordPool::from_cold_inputs(super::super::SpcColdInputs {
                    seed: words[0],
                    working: words[1..5].try_into().unwrap(),
                    feedback: words[5..9].try_into().unwrap(),
                });
            let initialization = SpcInitializationWords::generate(&mut source);
            let integrity = &fixture[cursor..cursor + 16];
            cursor += 16;
            let wire = &fixture[cursor..cursor + 112];
            cursor += 112;
            let r2 = &fixture[cursor..cursor + 21];
            cursor += 21;
            let length =
                u32::from_le_bytes(fixture[cursor..cursor + 4].try_into().unwrap()) as usize;
            cursor += 4;
            let tail = assemble_spc_tail(
                &initialization,
                words[9],
                integrity.try_into().unwrap(),
                wire.try_into().unwrap(),
                r2.try_into().unwrap(),
            )
            .unwrap();
            assert_eq!(tail.as_bytes(), &fixture[cursor..cursor + length]);
            cursor += length;
            let records = spc::parse_records(tail.as_bytes()).unwrap();
            for (i, (tag, data)) in [
                (SK_R1_INTEGRITY_TAG, integrity),
                (SK_R1_TAG, wire),
                (R2_TAG, r2),
            ]
            .into_iter()
            .enumerate()
            {
                let record = records.iter().find(|r| r.identifier == tag).unwrap();
                assert_eq!(record.declared, data);
                assert_eq!(
                    u64::from_be_bytes(
                        tail.as_bytes()
                            [tail.known_offsets[i] as usize..tail.known_offsets[i] as usize + 8]
                            .try_into()
                            .unwrap()
                    ),
                    tag
                );
            }
            assert_eq!(format!("{tail:?}"), "SpcTailSegment([redacted])");
        }
        assert_eq!(cursor, fixture.len());
    }
    #[test]
    fn invalid_tail_layout_rejects_before_construction() {
        for (gaps, padding) in [
            ([1, 0, 0], [1, 1, 1]),
            ([25, 0, 0], [1, 1, 1]),
            ([0, 0, 0], [0, 1, 1]),
            ([0, 0, 0], [1, 13, 1]),
        ] {
            assert!(
                assemble_explicit_tail(0, 0, 0, gaps, padding, &[0; 16], &[0; 112], &[0; 21])
                    .is_err()
            );
        }
    }
}
