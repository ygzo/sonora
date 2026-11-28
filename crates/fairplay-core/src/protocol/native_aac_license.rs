//! Structural SINF2 parsing. This does not verify the CMS signature or acquire keys.
use std::fmt;

const SIGNED_DATA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 7, 2];
const DATA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 1, 7, 1];
const MAX_LICENSE_BYTES: usize = 1024 * 1024;
const MAX_RECORDS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LicenseError(&'static str);
impl fmt::Display for LicenseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid native AAC license: {}", self.0)
    }
}
impl std::error::Error for LicenseError {}

/// Borrowed records from an unverified CMS data envelope inside a SINF2 UUID box.
pub struct NativeAacLicense<'a> {
    records: Vec<NativeAacLicenseRecord<'a>>,
}

/// A typed record whose payload remains opaque until its consumer is known.
pub struct NativeAacLicenseRecord<'a> {
    kind: u32,
    version: u32,
    payload: &'a [u8],
}

/// Processing fields of the observed kind-10/version-1 348-byte record.
/// This is a structural view; obtaining it does not authenticate the license.
pub struct NativeAacProcessingRecord<'a> {
    selector: u64,
    header: &'a [u8; 16],
    payload: &'a [u8],
}

impl NativeAacProcessingRecord<'_> {
    pub fn selector(&self) -> u64 {
        self.selector
    }

    pub fn header(&self) -> &[u8; 16] {
        self.header
    }

    pub fn payload(&self) -> &[u8] {
        self.payload
    }
}

impl<'a> NativeAacLicense<'a> {
    /// Parse framing and record boundaries only; success is not authentication.
    pub fn parse_sinf2(bytes: &'a [u8]) -> Result<Self, LicenseError> {
        if bytes.len() < 24 || bytes.len() > MAX_LICENSE_BYTES {
            return Err(LicenseError("box size"));
        }
        let size = u32::from_be_bytes(bytes[..4].try_into().unwrap()) as usize;
        if size != bytes.len() || &bytes[4..8] != b"UUID" {
            return Err(LicenseError("UUID framing"));
        }
        let mut envelope = Reader::single(&bytes[24..], 0x30)?;
        if envelope.take(0x06)? != SIGNED_DATA {
            return Err(LicenseError("content type"));
        }
        let explicit = envelope.take(0xa0)?;
        envelope.finish()?;
        let mut signed = Reader::single(explicit, 0x30)?;
        signed.integer()?;
        signed.take(0x31)?; // digestAlgorithms; no cryptographic validation here.
        let mut content = Reader(signed.take(0x30)?);
        if content.take(0x06)? != DATA {
            return Err(LicenseError("encapsulated content type"));
        }
        let mut explicit = Reader(content.take(0xa0)?);
        let payload = explicit.take(0x04)?;
        explicit.finish()?;
        content.finish()?;
        // Optional certificates and revocations precede the required signer set.
        if signed.0.first() == Some(&0xa0) {
            signed.take(0xa0)?;
        }
        if signed.0.first() == Some(&0xa1) {
            signed.take(0xa1)?;
        }
        signed.take(0x31)?;
        signed.finish()?;
        let mut set = Reader::single(payload, 0x31)?;
        let mut records = Vec::new();
        while !set.0.is_empty() {
            if records.len() == MAX_RECORDS {
                return Err(LicenseError("record count"));
            }
            let mut record = Reader(set.take(0x30)?);
            let kind = record.integer()?;
            let version = record.integer()?;
            let payload = record.take(0x04)?;
            record.finish()?;
            records.push(NativeAacLicenseRecord {
                kind,
                version,
                payload,
            });
        }
        if records.is_empty() {
            return Err(LicenseError("empty record set"));
        }
        Ok(Self { records })
    }

    pub fn records(&self) -> &[NativeAacLicenseRecord<'a>] {
        &self.records
    }

    /// Sample CBC IV from kind-1/version-1 metadata's final OCTET STRING.
    /// The preceding DER attribute set varies in size. Missing, duplicate,
    /// malformed or unsupported metadata is rejected. This does not authenticate
    /// the CMS envelope or assign meanings to the other metadata attributes.
    pub fn sample_iv(&self) -> Result<&'a [u8; 16], LicenseError> {
        let mut metadata = self.records.iter().filter(|record| record.kind == 1);
        let record = metadata
            .next()
            .ok_or(LicenseError("sample metadata missing"))?;
        if metadata.next().is_some() {
            return Err(LicenseError("ambiguous sample metadata"));
        }
        if record.version != 1 {
            return Err(LicenseError("unsupported sample metadata"));
        }
        let mut metadata = Reader::single(record.payload, 0x30)?;
        metadata.integer64()?;
        metadata.integer64()?;
        std::str::from_utf8(metadata.take(0x0c)?).map_err(|_| LicenseError("metadata text"))?;
        let mut attributes = Reader(metadata.take(0x31)?);
        let mut count = 0;
        while !attributes.0.is_empty() {
            count += 1;
            if count > MAX_RECORDS {
                return Err(LicenseError("metadata attribute count"));
            }
            let mut attribute = Reader(attributes.take(0x30)?);
            attribute.integer()?;
            attribute.take(0x04)?;
            attribute.finish()?;
        }
        let iv = metadata
            .take(0x04)?
            .try_into()
            .map_err(|_| LicenseError("sample IV length"))?;
        metadata.finish()?;
        Ok(iv)
    }

    /// Select one supported processing record by its logical account-key selector.
    /// Duplicate matching records are ambiguous and rejected. This does not
    /// establish that the selector belongs to the authenticated account.
    pub fn processing_record(
        &self,
        selector: u64,
    ) -> Result<NativeAacProcessingRecord<'a>, LicenseError> {
        let mut found = None;
        for record in &self.records {
            if let Some(fields) = record.processing_inputs() {
                if fields.selector == selector {
                    if found.is_some() {
                        return Err(LicenseError("ambiguous processing selector"));
                    }
                    found = Some(fields);
                }
            }
        }
        found.ok_or(LicenseError("unsupported processing selector"))
    }
}

impl<'a> NativeAacLicenseRecord<'a> {
    /// Split the exact record shape observed at the native preparation call.
    /// The initial four bytes remain uninterpreted. Other shapes stay opaque.
    pub fn processing_inputs(&self) -> Option<NativeAacProcessingRecord<'a>> {
        if (self.kind, self.version, self.payload.len()) != (10, 1, 348) {
            return None;
        }
        Some(NativeAacProcessingRecord {
            selector: u64::from_be_bytes(self.payload[4..12].try_into().ok()?),
            header: self.payload[12..28].try_into().ok()?,
            payload: &self.payload[28..],
        })
    }

    pub fn kind(&self) -> u32 {
        self.kind
    }
    pub fn version(&self) -> u32 {
        self.version
    }
    pub fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// Observed big-endian selector for retained-object lookup, without SDK encoding.
    /// Other record kinds remain opaque. For kind 10/version 1, native lookup is
    /// verified for the 332- and 348-byte payloads; other shapes stay opaque.
    /// This does not resolve or authenticate the retained object.
    pub fn lookup_selector(&self) -> Option<u64> {
        let offset = match (self.kind, self.version) {
            (3, 3) | (6, 2) => 0,
            (10, 1) if matches!(self.payload.len(), 332 | 348) => 4,
            _ => return None,
        };
        Some(u64::from_be_bytes(
            self.payload.get(offset..offset + 8)?.try_into().ok()?,
        ))
    }
}

impl fmt::Debug for NativeAacLicense<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeAacLicense")
            .field("records", &self.records.len())
            .finish()
    }
}
impl fmt::Debug for NativeAacLicenseRecord<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeAacLicenseRecord")
            .field("kind", &self.kind)
            .field("version", &self.version)
            .field("payload_bytes", &self.payload.len())
            .finish_non_exhaustive()
    }
}

// Bounded, non-recursive DER framing for the exact structures traversed above.
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn single(bytes: &'a [u8], tag: u8) -> Result<Self, LicenseError> {
        let mut reader = Self(bytes);
        let body = reader.take(tag)?;
        reader.finish()?;
        Ok(Self(body))
    }
    fn take(&mut self, tag: u8) -> Result<&'a [u8], LicenseError> {
        if self.0.first() != Some(&tag) {
            return Err(LicenseError("DER tag"));
        }
        let first = *self.0.get(1).ok_or(LicenseError("DER length"))?;
        let (header, length) = if first < 128 {
            (2, first as usize)
        } else {
            let count = (first & 127) as usize;
            if count == 0 || count > 4 {
                return Err(LicenseError("DER length width"));
            }
            let encoded = self.0.get(2..2 + count).ok_or(LicenseError("DER length"))?;
            if encoded[0] == 0 {
                return Err(LicenseError("nonminimal DER length"));
            }
            let length = encoded.iter().fold(0u64, |n, b| (n << 8) | u64::from(*b));
            if length < 128 || length > MAX_LICENSE_BYTES as u64 {
                return Err(LicenseError("DER length range"));
            }
            (2 + count, length as usize)
        };
        let end = header
            .checked_add(length)
            .ok_or(LicenseError("DER length overflow"))?;
        let body = self.0.get(header..end).ok_or(LicenseError("DER body"))?;
        self.0 = &self.0[end..];
        Ok(body)
    }
    fn integer(&mut self) -> Result<u32, LicenseError> {
        u32::try_from(self.integer64()?).map_err(|_| LicenseError("integer range"))
    }
    fn integer64(&mut self) -> Result<u64, LicenseError> {
        let bytes = self.take(0x02)?;
        if bytes.is_empty()
            || bytes.len() > 9
            || (bytes.len() == 9 && bytes[0] != 0)
            || bytes[0] & 128 != 0
            || (bytes.len() > 1 && bytes[0] == 0 && bytes[1] & 128 == 0)
        {
            return Err(LicenseError("DER integer"));
        }
        let n = bytes.iter().fold(0u64, |n, b| (n << 8) | u64::from(*b));
        Ok(n)
    }
    fn finish(self) -> Result<(), LicenseError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(LicenseError("trailing DER fields"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        if body.len() < 128 {
            out.push(body.len() as u8);
        } else if body.len() < 256 {
            out.extend([0x81, body.len() as u8]);
        } else {
            out.extend([0x82, (body.len() >> 8) as u8, body.len() as u8]);
        }
        out.extend(body);
        out
    }
    fn record(kind: u8, version: u8, payload: &[u8]) -> Vec<u8> {
        tlv(
            0x30,
            &[tlv(2, &[kind]), tlv(2, &[version]), tlv(4, payload)].concat(),
        )
    }
    fn envelope(records: &[u8]) -> Vec<u8> {
        let content = tlv(
            0x30,
            &[tlv(6, DATA), tlv(0xa0, &tlv(4, &tlv(0x31, records)))].concat(),
        );
        let signed = tlv(
            0x30,
            &[tlv(2, &[1]), tlv(0x31, &[]), content, tlv(0x31, &[])].concat(),
        );
        // Empty signature sets deliberately prove parsing is not authentication.
        let cms = tlv(0x30, &[tlv(6, SIGNED_DATA), tlv(0xa0, &signed)].concat());
        let mut out = ((24 + cms.len()) as u32).to_be_bytes().to_vec();
        out.extend(b"UUID");
        out.extend([0x5a; 16]);
        out.extend(cms);
        out
    }
    #[test]
    fn variable_der_lengths_preserve_payloads_and_decode_selectors() {
        let selector = 0x0102030405060708u64;
        for padding in [1, 200, 400] {
            let mut payload = vec![0, 0, 0, 36];
            payload.extend(selector.to_be_bytes());
            payload.extend([0x9a; 336]);
            let bytes = envelope(
                &[
                    record(1, 1, &vec![0x7b; padding]),
                    record(3, 3, &selector.to_be_bytes()),
                    record(6, 2, &selector.to_be_bytes()),
                    record(10, 1, &payload),
                ]
                .concat(),
            );
            let license = NativeAacLicense::parse_sinf2(&bytes).unwrap();
            assert_eq!(license.records().len(), 4);
            assert_eq!(license.records()[0].lookup_selector(), None);
            for r in &license.records()[1..] {
                assert_eq!(r.lookup_selector(), Some(selector));
            }
            assert_eq!(license.records()[3].payload(), payload);
            assert!(!format!("{:?}", license.records()[3]).contains(&selector.to_string()));
            assert!(format!("{license:?}").contains("records: 4"));
        }
    }
    #[test]
    fn processing_selection_binds_header_and_payload_and_rejects_ambiguity() {
        let selector = 0x0102030405060708u64;
        let mut payload = vec![0; 348];
        payload[4..12].copy_from_slice(&selector.to_be_bytes());
        payload[12..28].copy_from_slice(&[0x17; 16]);
        payload[28..].fill(0x93);
        let bytes = envelope(&record(10, 1, &payload));
        let license = NativeAacLicense::parse_sinf2(&bytes).unwrap();
        let selected = license.processing_record(selector).unwrap();
        assert_eq!(selected.selector(), selector);
        assert_eq!(selected.header(), &[0x17; 16]);
        assert_eq!(selected.payload(), &[0x93; 320]);
        assert!(license.processing_record(selector + 1).is_err());

        let duplicate = envelope(&record(10, 1, &payload).repeat(2));
        let license = NativeAacLicense::parse_sinf2(&duplicate).unwrap();
        assert!(license.processing_record(selector).is_err());
        for (kind, version, size) in [(10, 1, 332), (10, 2, 348), (6, 1, 348)] {
            let bytes = envelope(&record(kind, version, &payload[..size]));
            let license = NativeAacLicense::parse_sinf2(&bytes).unwrap();
            assert!(license.records()[0].processing_inputs().is_none());
            assert!(license.processing_record(selector).is_err());
        }
    }
    #[test]
    fn sample_iv_is_selected_by_metadata_shape_and_rejects_ambiguity() {
        let iv = std::array::from_fn(|i| (i as u8).wrapping_mul(17).wrapping_add(3));
        let metadata = |extra: bool, iv: &[u8]| {
            let mut attributes = Vec::new();
            for i in 0..21 {
                attributes.extend(tlv(0x30, &[tlv(2, &[i]), tlv(4, &[0x73; 4])].concat()));
            }
            if extra {
                attributes.extend(tlv(0x30, &[tlv(2, &[21]), tlv(4, &[0x73; 8])].concat()));
            }
            tlv(
                0x30,
                &[
                    tlv(2, &[1, 2, 3, 4]),
                    tlv(2, &[0, 128, 0, 0, 1]),
                    tlv(0x0c, b"synthetic label"),
                    tlv(0x31, &attributes),
                    tlv(4, iv),
                ]
                .concat(),
            )
        };
        let payload = metadata(true, &iv);
        assert_eq!(payload.len(), 301);
        assert_eq!(&payload[285..], &iv);
        let shorter = metadata(false, &iv);
        assert_eq!(shorter.len(), 286);
        for payload in [&payload, &shorter] {
            let bytes = envelope(&record(1, 1, payload));
            assert_eq!(
                NativeAacLicense::parse_sinf2(&bytes)
                    .unwrap()
                    .sample_iv()
                    .unwrap(),
                &iv
            );
        }
        let bytes = envelope(&[record(10, 1, &[0x93; 348]), record(1, 1, &payload)].concat());
        let license = NativeAacLicense::parse_sinf2(&bytes).unwrap();
        assert_eq!(license.sample_iv().unwrap(), &iv);
        for bad in [
            record(10, 1, &payload),
            record(1, 2, &payload),
            record(1, 1, &payload[..300]),
            record(1, 1, &[0; 302]),
            record(1, 1, &metadata(false, &[0; 15])),
            record(1, 1, &metadata(false, &[0; 17])),
            record(1, 1, &payload).repeat(2),
            [record(1, 1, &payload), record(1, 2, &[0; 8])].concat(),
        ] {
            let bytes = envelope(&bad);
            assert!(NativeAacLicense::parse_sinf2(&bytes)
                .unwrap()
                .sample_iv()
                .is_err());
        }
    }
    #[test]
    fn truncated_and_malformed_records_are_rejected_without_panicking() {
        let opaque = envelope(&record(10, 1, &[0x39; 540]));
        let parsed = NativeAacLicense::parse_sinf2(&opaque).unwrap();
        assert_eq!(parsed.records()[0].lookup_selector(), None);
        assert_eq!(parsed.records()[0].payload(), &[0x39; 540]);
        let bytes = envelope(&record(3, 3, &[0x39; 24]));
        for length in 0..bytes.len() {
            let mut truncated = bytes[..length].to_vec();
            if length >= 4 {
                truncated[..4].copy_from_slice(&(length as u32).to_be_bytes());
            }
            assert!(NativeAacLicense::parse_sinf2(&truncated).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        let n = trailing.len() as u32;
        trailing[..4].copy_from_slice(&n.to_be_bytes());
        assert!(NativeAacLicense::parse_sinf2(&trailing).is_err());
        for record in [
            vec![0x30, 0x80, 0, 0], // indefinite length
            vec![0x30, 0x81, 0],    // nonminimal length
            tlv(0x30, &[tlv(2, &[0xff]), tlv(2, &[1]), tlv(4, &[])].concat()),
            tlv(0x30, &[tlv(2, &[0, 1]), tlv(2, &[1]), tlv(4, &[])].concat()),
            tlv(
                0x30,
                &[tlv(2, &[1]), tlv(2, &[1]), tlv(4, &[]), tlv(5, &[])].concat(),
            ),
        ] {
            assert!(NativeAacLicense::parse_sinf2(&envelope(&record)).is_err());
        }
        assert!(NativeAacLicense::parse_sinf2(&envelope(&[])).is_err());
        let too_many = record(1, 1, &[]).repeat(MAX_RECORDS + 1);
        assert!(NativeAacLicense::parse_sinf2(&envelope(&too_many)).is_err());
    }
}
