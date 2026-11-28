//! First-segment composition over explicit known-record bodies and modes.
use super::{
    generate_known_record_excess, spc, Error, KnownRecordExcessMode, SpcInitializationWords,
    SpcOpaqueRecordGenerator,
};
use std::fmt;

/// A known record in caller-supplied first-segment order. Declared bodies,
/// return-request references and per-tag modes remain caller responsibilities.
pub struct SpcKnownRecord<'a> {
    pub identifier: u64,
    pub declared: &'a [u8],
    pub excess_mode: KnownRecordExcessMode,
}

pub struct SpcOpaqueRecordLocation {
    pub gap: u8,
    pub ordinal: u16,
    pub offset: u32,
    pub identifier: u64,
}

pub struct SpcFirstSegment {
    bytes: Vec<u8>,
    known_offsets: [u32; 16],
    opaque: Vec<SpcOpaqueRecordLocation>,
}
impl SpcFirstSegment {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn known_record_offsets(&self) -> &[u32; 16] {
        &self.known_offsets
    }
    pub fn opaque_record_locations(&self) -> &[SpcOpaqueRecordLocation] {
        &self.opaque
    }

    /// Build the observed return request: three caller-selected known tags,
    /// followed by the first five construction-ordered odd opaque tags.
    pub fn build_return_request_body(
        &self,
        known_references: [usize; 3],
    ) -> Result<Vec<u8>, Error> {
        if known_references.iter().any(|&i| i >= 16) {
            return Err(Error::InvalidLength("SPC return-request known reference"));
        }
        let mut body = Vec::with_capacity(64);
        for i in known_references {
            let offset = self.known_offsets[i] as usize;
            body.extend_from_slice(&self.bytes[offset..offset + 8]);
        }
        for record in self.opaque.iter().filter(|r| r.identifier & 1 != 0).take(5) {
            body.extend_from_slice(&record.identifier.to_be_bytes());
        }
        Ok(body)
    }

    /// Bind references without changing layout. The request's declared size
    /// must already match the generated body; otherwise the caller must
    /// reconstruct the segment with the correct declared length. On rejection
    /// no bytes change. This does not choose the request or known-tag indices.
    pub fn bind_return_request(
        &mut self,
        request_index: usize,
        known_references: [usize; 3],
    ) -> Result<(), Error> {
        if request_index >= 16 {
            return Err(Error::InvalidLength("SPC return-request index"));
        }
        let body = self.build_return_request_body(known_references)?;
        let offset = self.known_offsets[request_index] as usize;
        let declared =
            u32::from_be_bytes(self.bytes[offset + 12..offset + 16].try_into().unwrap()) as usize;
        if declared != body.len() {
            return Err(Error::InvalidLength("SPC return-request declared body"));
        }
        self.bytes[offset + 16..offset + 16 + body.len()].copy_from_slice(&body);
        Ok(())
    }
}
impl fmt::Debug for SpcFirstSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcFirstSegment([redacted])")
    }
}

/// Build the observed16-known-record first-segment layout. All gap and padding
/// counts derive from this initialization owner, with one shared occupancy set.
/// This does not choose known record order/modes, populate declared fields,
/// repair return-request references, construct the tail or submit an SPC.
pub fn assemble_spc_first_segment(
    initialization: &SpcInitializationWords,
    coordinate: u32,
    records: &[SpcKnownRecord<'_>; 16],
) -> Result<SpcFirstSegment, Error> {
    assemble_explicit_first_segment(
        initialization.record_initializer_salt(),
        initialization.words()[49],
        coordinate,
        initialization.first_segment_opaque_gap_total_blocks(),
        initialization.first_segment_known_record_padding_blocks(),
        records,
    )
}

// Internal explicit-source composition also serves the private native oracle.
// No captured values or loading mechanism are part of the runtime API.
pub(crate) fn assemble_explicit_first_segment(
    initializer_salt: u32,
    decoder_salt: u32,
    coordinate: u32,
    gaps: [u32; 16],
    padding: [u32; 16],
    records: &[SpcKnownRecord<'_>; 16],
) -> Result<SpcFirstSegment, Error> {
    let mut lengths = [0u32; 16];
    let mut total = 0u32;
    for i in 0..16 {
        if !(1..=12).contains(&padding[i]) || (gaps[i] != 0 && !(2..=24).contains(&gaps[i])) {
            return Err(Error::InvalidLength("SPC first-segment layout"));
        }
        let declared =
            u32::try_from(records[i].declared.len()).map_err(|_| Error::LengthOverflow)?;
        lengths[i] = (declared / 16)
            .checked_add(padding[i])
            .and_then(|n| n.checked_mul(16))
            .ok_or(Error::LengthOverflow)?;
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
    let mut generator =
        SpcOpaqueRecordGenerator::from_initializer_salt(initializer_salt, coordinate);
    let mut opaque = Vec::new();
    let mut known_offsets = [0; 16];
    for i in 0..16 {
        known_offsets[i] = bytes.len() as u32;
        let declared_length = records[i].declared.len() as u32;
        let excess_offset = known_offsets[i] + 16 + declared_length;
        let excess = generate_known_record_excess(
            initializer_salt,
            decoder_salt,
            coordinate,
            excess_offset,
            lengths[i] - declared_length,
            records[i].excess_mode,
        )?;
        bytes.extend_from_slice(&records[i].identifier.to_be_bytes());
        bytes.extend_from_slice(&lengths[i].to_be_bytes());
        bytes.extend_from_slice(&declared_length.to_be_bytes());
        bytes.extend_from_slice(records[i].declared);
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
        return Err(Error::InvalidLength("SPC first-segment result"));
    }
    Ok(SpcFirstSegment {
        bytes,
        known_offsets,
        opaque,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composed_first_segments_match_independent_synthetic_layouts() {
        let fixture = include_bytes!("fixtures/spc_first_segment_synthetic.bin");
        let mut cursor = 0;
        let read = |cursor: &mut usize| {
            let value = u32::from_le_bytes(fixture[*cursor..*cursor + 4].try_into().unwrap());
            *cursor += 4;
            value
        };
        for _ in 0..8 {
            let initializer = read(&mut cursor);
            let decoder = read(&mut cursor);
            let coordinate = read(&mut cursor);
            let gaps = std::array::from_fn(|_| read(&mut cursor));
            let padding = std::array::from_fn(|_| read(&mut cursor));
            let records = std::array::from_fn(|_| {
                let identifier =
                    u64::from_le_bytes(fixture[cursor..cursor + 8].try_into().unwrap());
                cursor += 8;
                let length = read(&mut cursor) as usize;
                let mode = read(&mut cursor);
                let declared = &fixture[cursor..cursor + length];
                cursor += length;
                SpcKnownRecord {
                    identifier,
                    declared,
                    excess_mode: match mode {
                        0 => KnownRecordExcessMode::InitializerOnly,
                        1 => KnownRecordExcessMode::DirectCoordinateHash,
                        2 => KnownRecordExcessMode::OffsetCoordinateHash,
                        _ => panic!("fixture mode"),
                    },
                }
            });
            let length = read(&mut cursor) as usize;
            let result = assemble_explicit_first_segment(
                initializer,
                decoder,
                coordinate,
                gaps,
                padding,
                &records,
            )
            .unwrap();
            assert_eq!(result.as_bytes(), &fixture[cursor..cursor + length]);
            cursor += length;
            let parsed = spc::parse_records(result.as_bytes()).unwrap();
            assert_eq!(parsed.len(), 16 + result.opaque_record_locations().len());
            assert_eq!(format!("{result:?}"), "SpcFirstSegment([redacted])");
        }
        assert_eq!(cursor, fixture.len());
    }
    #[test]
    fn first_segment_rejects_invalid_explicit_layouts() {
        let records = std::array::from_fn(|i| SpcKnownRecord {
            identifier: i as u64,
            declared: &[],
            excess_mode: KnownRecordExcessMode::InitializerOnly,
        });
        for (gap, pad) in [(1, 1), (25, 1), (0, 0), (0, 13)] {
            assert!(
                assemble_explicit_first_segment(0, 0, 0, [gap; 16], [pad; 16], &records).is_err()
            );
        }
    }
    #[test]
    fn return_request_binding_uses_generated_ids_and_rejection_is_atomic() {
        let declared = [0u8; 64];
        let records = std::array::from_fn(|i| SpcKnownRecord {
            identifier: 0x1000 + i as u64,
            declared: if i == 8 {
                &declared[..]
            } else {
                &declared[..4]
            },
            excess_mode: KnownRecordExcessMode::InitializerOnly,
        });
        let mut segment =
            assemble_explicit_first_segment(0x1234, 0, 0, [2; 16], [1; 16], &records).unwrap();
        let body = segment.build_return_request_body([2, 3, 12]).unwrap();
        assert_eq!(body.len(), 64);
        let before = segment.as_bytes().to_vec();
        assert!(segment.bind_return_request(0, [2, 3, 12]).is_err());
        assert!(segment.bind_return_request(8, [2, 3, 16]).is_err());
        assert_eq!(segment.as_bytes(), before);
        segment.bind_return_request(8, [2, 3, 12]).unwrap();
        let parsed = spc::parse_records(segment.as_bytes()).unwrap();
        let request = parsed.iter().find(|r| r.identifier == 0x1008).unwrap();
        assert_eq!(request.declared, &body);
        for reference in body[24..].chunks_exact(8) {
            let id = u64::from_be_bytes(reference.try_into().unwrap());
            assert_eq!(id & 1, 1);
            assert!(segment
                .opaque_record_locations()
                .iter()
                .any(|r| r.identifier == id));
        }
    }
}
