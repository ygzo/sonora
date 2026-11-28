//! Native response payload/reference processing and opaque ticket retention.
use super::{SapFirstRequestEncodedMaterial, SapSessionSourceReference, SapSetupRetainedPool};
use std::ops::Range;
const MAX_RESPONSE: usize = 128 * 1024;

/// Structurally checked ticket retained and later echoed by the original client.
/// The twenty-byte field and body remain opaque; this type does not verify a MAC.
#[derive(Clone)]
pub struct SapSetupTicket(Vec<u8>);
impl std::fmt::Debug for SapSetupTicket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapSetupTicket([redacted])")
    }
}
impl SapSetupTicket {
    /// Require type 1 or 2 and an exact BE32 payload length following opaque20.
    /// The exact-consumption rule is this API's stricter framing contract.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 25 || bytes.len() > MAX_RESPONSE || !matches!(bytes[0], 1 | 2) {
            return None;
        }
        let length = u32::from_be_bytes(bytes[21..25].try_into().ok()?) as usize;
        if length.checked_add(25)? != bytes.len() {
            return None;
        }
        Some(Self(bytes.to_vec()))
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
    pub fn ticket_type(&self) -> u8 {
        self.0[0]
    }
    pub fn opaque20(&self) -> &[u8; 20] {
        self.0[1..21].try_into().unwrap()
    }
    pub fn payload(&self) -> &[u8] {
        &self.0[25..]
    }
}

/// Decoded fields, checked client reference, signing pool and retained ticket.
/// This is a session candidate, not a completed or authenticated signing session.
/// The outer version, remaining field policies and complete signer are separate.
#[derive(Clone)]
pub struct SapSetupSessionCandidate {
    version: u8,
    logical: Vec<u8>,
    fields: [Range<usize>; 6],
    ticket: SapSetupTicket,
    pool: SapSetupRetainedPool,
}
impl std::fmt::Debug for SapSetupSessionCandidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapSetupSessionCandidate([redacted])")
    }
}
impl SapSetupSessionCandidate {
    /// Preserve the outer byte without assigning or validating a guessed meaning.
    pub fn outer_version(&self) -> u8 {
        self.version
    }
    pub fn field(&self, index: usize) -> Option<&[u8]> {
        Some(&self.logical[self.fields.get(index)?.clone()])
    }
    /// Remaining logical bytes are preserved; a padding rule is not assumed.
    pub fn record_tail(&self) -> &[u8] {
        &self.logical[self.fields[5].end..]
    }
    pub fn ticket(&self) -> &SapSetupTicket {
        &self.ticket
    }
    pub fn retained_pool(&self) -> &SapSetupRetainedPool {
        &self.pool
    }
    pub fn logical_record(&self) -> &[u8] {
        &self.logical
    }
    /// Sign using the recovered kind-3 empty-cache profile and matching setup state.
    ///
    /// The retained metadata must have been generated for this exchange. The
    /// caller supplies a fresh nonce and the endpoint's canonical message.
    /// Derives the effective key from the retained pool and the metadata key
    /// from response field 2; no captured keys or runtime addresses are inputs.
    /// This does not establish full account provisioning or validate every
    /// original setup-response acceptance policy.
    pub fn build_fallback_action_signature(
        &self,
        retained_metadata: &[u8; 29],
        nonce: &[u8; 16],
        message: &[u8],
    ) -> Option<Vec<u8>> {
        let key = super::recover_sap_action_signing_key(self.pool.expose())?;
        let metadata_key: &[u8; 16] = self.field(2)?.try_into().ok()?;
        let metadata = super::derive_sap_action_metadata_record(retained_metadata, metadata_key);
        super::build_sap_action_fallback_signature_v3(message, nonce, &key, &metadata, &self.ticket)
    }
}
fn candidate(
    version: u8,
    logical: Vec<u8>,
    ticket: SapSetupTicket,
    reference: &SapSessionSourceReference,
) -> Option<SapSetupSessionCandidate> {
    let pool = super::extract_sap_setup_retained_pool_with_reference(&logical, reference)?;
    let mut cursor = 0usize;
    let mut fields: [Range<usize>; 6] = std::array::from_fn(|_| 0..0);
    for field in &mut fields {
        let header_end = cursor.checked_add(4)?;
        let length = u32::from_be_bytes(logical.get(cursor..header_end)?.try_into().ok()?) as usize;
        cursor = header_end;
        let end = cursor.checked_add(length)?;
        logical.get(cursor..end)?;
        *field = cursor..end;
        cursor = end;
    }
    Some(SapSetupSessionCandidate {
        version,
        logical,
        fields,
        ticket,
        pool,
    })
}

/// Decode one setup response using this exchange's fresh generated material.
///
/// Bounds-check the payload beginning at 21 with BE32 length at 17, import its
/// sixteen-byte seed, apply native preparation/block/output processing, require
/// the matching sixth-field reference and 576-byte fifth-field pool, and retain
/// all six fields plus the opaque ticket. Reject malformed ticket framing before
/// expensive payload processing. No original executable or runtime state is used.
///
/// This does not validate the outer version or every remaining record policy,
/// authenticate the opaque ticket, register a session or complete provisioning.
pub fn decode_sap_setup_response(
    response: &[u8],
    material: &SapFirstRequestEncodedMaterial,
) -> Option<SapSetupSessionCandidate> {
    if response.len() < 46 || response.len() > MAX_RESPONSE {
        return None;
    }
    let n = u32::from_be_bytes(response[17..21].try_into().ok()?) as usize;
    if n == 0 || n % 16 != 0 {
        return None;
    }
    let end = 21usize.checked_add(n)?;
    let incoming = response.get(21..end)?;
    let ticket = SapSetupTicket::from_bytes(response.get(end..)?)?;
    let seed = super::decode_sap_setup_seed_material(response[1..17].try_into().ok()?);
    let mut logical = incoming.to_vec();
    let feedback = super::prepare_sap_setup_payload_with_state(&mut logical);
    let sources = material.initial_material().sources();
    super::transform_sap_setup_prepared_payload_to_logical(
        &feedback,
        &sources.setup_import_source(),
        &seed,
        &mut logical,
    )?;
    candidate(response[0], logical, ticket, &sources.setup_reference())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ticket(kind: u8, length: u32) -> Vec<u8> {
        let mut out = vec![kind];
        out.extend_from_slice(&[0x39; 20]);
        out.extend_from_slice(&length.to_be_bytes());
        out.resize(25 + length as usize, 0x57);
        out
    }
    #[test]
    fn ticket_preserves_all_fields_and_rejects_invalid_types_lengths_and_surplus() {
        for kind in [1, 2] {
            for n in [0, 1, 20, 134, 256] {
                let raw = ticket(kind, n);
                let value = SapSetupTicket::from_bytes(&raw).unwrap();
                assert_eq!(value.as_bytes(), raw);
                assert_eq!(value.ticket_type(), kind);
                assert_eq!(value.opaque20(), &[0x39; 20]);
                assert_eq!(value.payload(), vec![0x57; n as usize]);
                assert_eq!(format!("{:?}", value), "SapSetupTicket([redacted])");
                let mut bad = raw.clone();
                bad.push(0);
                assert!(SapSetupTicket::from_bytes(&bad).is_none());
                assert!(SapSetupTicket::from_bytes(&raw[..raw.len() - 1]).is_none());
            }
        }
        for kind in [0, 3, 255] {
            assert!(SapSetupTicket::from_bytes(&ticket(kind, 134)).is_none());
        }
        assert!(SapSetupTicket::from_bytes(&[]).is_none());
        let mut bad = ticket(1, 0);
        bad[21..25].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(SapSetupTicket::from_bytes(&bad).is_none());
    }
    #[test]
    fn candidate_owns_six_fields_pool_ticket_and_uninterpreted_trailing_bytes() {
        let fields = [
            vec![3; 16],
            vec![5; 16],
            vec![7; 16],
            vec![11; 37],
            vec![13; 576],
            vec![17; 16],
        ];
        let mut logical = Vec::new();
        for field in &fields {
            logical.extend_from_slice(&(field.len() as u32).to_be_bytes());
            logical.extend_from_slice(field);
        }
        logical.extend_from_slice(&[0x91; 8]);
        let reference = SapSessionSourceReference::from_generated_source(&[17; 16]);
        let value = candidate(
            9,
            logical.clone(),
            SapSetupTicket::from_bytes(&ticket(1, 134)).unwrap(),
            &reference,
        )
        .unwrap();
        assert_eq!(value.outer_version(), 9);
        for (i, expected) in fields.iter().enumerate() {
            assert_eq!(value.field(i).unwrap(), expected);
        }
        assert!(value.field(6).is_none());
        assert_eq!(value.record_tail(), &[0x91; 8]);
        assert_eq!(value.logical_record(), logical);
        assert_eq!(value.retained_pool().expose(), &[13; 576]);
        assert_eq!(value.ticket().payload().len(), 134);
        assert_eq!(
            format!("{:?}", value),
            "SapSetupSessionCandidate([redacted])"
        );
        let wrong = SapSessionSourceReference::from_generated_source(&[18; 16]);
        assert!(candidate(
            9,
            logical,
            SapSetupTicket::from_bytes(&ticket(1, 134)).unwrap(),
            &wrong
        )
        .is_none());
    }
    #[test]
    fn bad_response_framing_rejects_before_native_block_processing() {
        let mut random = super::super::SapSessionRandomGenerator::from_fresh_inputs(
            &[1, 2, 3],
            4,
            5,
            &[6, 7, 8, 9],
        );
        let policy =
            super::super::SapFirstRequestSourcePolicy::from_virtual_constructor(0, 2).unwrap();
        let material =
            super::super::generate_sap_first_request_encoded_material(&mut random, &policy, 3)
                .unwrap();
        for n in [0, 1, 20, 21, 45, MAX_RESPONSE + 1] {
            assert!(decode_sap_setup_response(&vec![0; n], &material).is_none());
        }
        let mut response = vec![0; 21];
        response[17..21].copy_from_slice(&16u32.to_be_bytes());
        response.extend_from_slice(&[0; 16]);
        response.extend_from_slice(&ticket(3, 0));
        assert!(decode_sap_setup_response(&response, &material).is_none());
        response[17..21].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(decode_sap_setup_response(&response, &material).is_none());
    }
}
