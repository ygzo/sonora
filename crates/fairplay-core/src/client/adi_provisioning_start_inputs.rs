//! Fresh logical material and the complete provisioning-start working record.

use super::{
    assemble_adi_provisioning_start_working_input, derive_adi_provisioning_start_digest,
    derive_adi_provisioning_start_digest_material, derive_adi_provisioning_start_retained_prefix,
    prepare_adi_provisioning_start_transform_input, transform_adi_provisioning_start_material,
    transform_adi_provisioning_start_working_input, AdiProvisioningRandomGenerator,
};

/// Serialize the observed 24-byte clientData prefix for this start format.
///
/// It contains the format word 4, the second random16 source unchanged and the
/// working-input length 144, with both words in big-endian order. This returns
/// only the prefix; the remaining clientData body and session state are separate.
pub fn assemble_adi_provisioning_start_client_prefix(clear_source: &[u8; 16]) -> [u8; 24] {
    let mut result = [0; 24];
    result[..4].copy_from_slice(&4u32.to_be_bytes());
    result[4..20].copy_from_slice(clear_source);
    result[20..].copy_from_slice(&144u32.to_be_bytes());
    result
}

/// Prepare incoming action-data bytes 248..264 for the next material transform.
///
/// This reduces the retained-copy XOR and ordinal-dependent byte transfer to
/// immutable algorithm masks. The result is the next transform's input; it is
/// not the final sixteen-byte SHA-256 material field. Envelope validation and
/// that subsequent transform remain separate. No account snapshot is loaded.
#[must_use]
pub fn prepare_adi_provisioning_start_material_input(incoming: &[u8; 16]) -> [u8; 16] {
    const MASKS: [u8; 16] = [
        0x4b, 0x7e, 0x58, 0x32, 0x80, 0x3c, 0x5f, 0x8a, 0x7c, 0x81, 0xf0, 0x36, 0x69, 0x8e, 0x8e,
        0x23,
    ];
    core::array::from_fn(|i| incoming[i] ^ MASKS[i])
}

/// Assemble the 176-byte intermediate and its SHA-256 suffix.
///
/// `processed` is the preceding block operation's output, not the 144-byte
/// working input. `material` is the separately produced sixteen-byte digest
/// field; its producer remains separate from this assembly. The digest covers
/// processed bytes, material and a fixed immutable 24-byte algorithm trailer.
/// This returns an intermediate record; wire encoding and session creation
/// remain separate. No captured account values or native addresses are loaded.
#[must_use]
pub fn assemble_adi_provisioning_start_digest_record(
    processed: &[u8; 144],
    material: &[u8; 16],
) -> [u8; 176] {
    use sha2::{Digest, Sha256};
    const TRAILER: [u8; 24] = [
        0x37, 0x95, 0x02, 0x0c, 0x05, 0xf7, 0x70, 0x09, 0xcb, 0xfe, 0xaa, 0x78, 0xa5, 0xbc, 0xb3,
        0x17, 0x5b, 0xad, 0x60, 0xb9, 0xde, 0xaa, 0xaa, 0x8d,
    ];
    let mut digest = Sha256::new();
    digest.update(processed);
    digest.update(material);
    digest.update(TRAILER);
    let mut result = [0; 176];
    result[..144].copy_from_slice(processed);
    result[144..].copy_from_slice(&digest.finalize());
    result
}

/// Serialize the complete observed 260-byte provisioning-start clientData format.
///
/// `opaque_tail` is copied unchanged from actionData bytes 268..320. The final
/// word is a fixed value derived from immutable serializer instructions. This
/// serializes explicit prepared fields; envelope validation, the source/record
/// producers and session registration are separate operations.
#[must_use]
pub fn assemble_adi_provisioning_start_client_data(
    clear_span: &[u8; 16],
    record: &[u8; 176],
    opaque_tail: &[u8; 52],
) -> [u8; 260] {
    let mut result = [0; 260];
    result[..24].copy_from_slice(&assemble_adi_provisioning_start_client_prefix(clear_span));
    result[24..200].copy_from_slice(record);
    result[200..204].copy_from_slice(&52u32.to_be_bytes());
    result[204..256].copy_from_slice(opaque_tail);
    result[256..].copy_from_slice(&0xed92_81d8u32.to_be_bytes());
    result
}

/// Build all clientData bytes from explicit fresh provisioning-start inputs.
///
/// `payload` is actionData bytes 8..248, `incoming_material` is bytes 248..264,
/// and `opaque_tail` is bytes 268..320. The caller supplies its freshly produced
/// working input and second random16 span. This composes all block processing,
/// material derivation, SHA-256 and wire serialization without an original
/// binary, native address or captured account snapshot. Unknown/unsupported
/// processing returns None. Complete envelope authentication, fresh native
/// initialization, session registration and provisioning end remain separate.
pub fn derive_adi_provisioning_start_client_data(
    payload: &[u8; 240],
    working: &[u8; 144],
    clear_span: &[u8; 16],
    incoming_material: &[u8; 16],
    opaque_tail: &[u8; 52],
) -> Option<[u8; 260]> {
    let processed = transform_adi_provisioning_start_working_input(payload, working, clear_span)?;
    let material = derive_adi_provisioning_start_digest_material(incoming_material)?;
    let record = assemble_adi_provisioning_start_digest_record(&processed, &material);
    Some(assemble_adi_provisioning_start_client_data(
        clear_span,
        &record,
        opaque_tail,
    ))
}

/// Construct all sixty logical retained-material bytes from explicit fresh inputs.
///
/// `source16` is the source accepted by the digest producer. `random_fields`
/// contains the two consecutive random20 spans following the source32 pair.
/// The digest prefix is rewritten before assembly; the digest tail is copied
/// unchanged. No original binary, runtime address or account snapshot is loaded.
pub fn derive_adi_provisioning_start_retained_material(
    source16: &[u8; 16],
    random_fields: &[[u8; 20]; 2],
) -> Option<[u8; 60]> {
    let digest = derive_adi_provisioning_start_digest(source16)?;
    let prefix = derive_adi_provisioning_start_retained_prefix(digest[..16].try_into().ok()?)?;
    let mut result = [0; 60];
    result[..16].copy_from_slice(&prefix);
    result[16..20].copy_from_slice(&digest[16..]);
    result[20..40].copy_from_slice(&random_fields[0]);
    result[40..].copy_from_slice(&random_fields[1]);
    Some(result)
}

/// Build the complete 144-byte input to provisioning-start scalar/table processing.
///
/// Fresh generator state, source16, account selector and clock seconds are caller
/// supplied. All source generation and deterministic transformations commit
/// together: missing reseed entropy or a rejected transform leaves the generator
/// unchanged. A supplied reseed packet is consumed at most once across all spans.
/// The returned owned array is a working input; subsequent client-data creation,
/// provisioning end and context persistence remain separate.
pub fn prepare_adi_provisioning_start_working_input(
    random: &mut AdiProvisioningRandomGenerator,
    source16: &[u8; 16],
    selector: u64,
    clock_seconds: u64,
    reseed: Option<(&[u32; 5], u32)>,
) -> Option<[u8; 144]> {
    let mut pending = random.clone();
    let (sources32, random20) = pending.next_start_source_material(reseed)?;
    let pre_mask = prepare_adi_provisioning_start_transform_input(&sources32[0])?;
    let transformed = transform_adi_provisioning_start_material(&pre_mask)?;
    let retained = derive_adi_provisioning_start_retained_material(source16, &random20)?;
    let result = assemble_adi_provisioning_start_working_input(
        &transformed,
        &sources32[1],
        &retained,
        selector,
        clock_seconds,
    );
    *random = pending;
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_fresh_input_matches_complete_native_working_record() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        let actual = prepare_adi_provisioning_start_working_input(
            &mut generator,
            &[b'0'; 16],
            u64::MAX,
            1,
            None,
        );
        assert_eq!(
            actual,
            Some([
                0x00, 0x00, 0x00, 0x20, 0xc9, 0xdd, 0xdc, 0xc3, 0xe4, 0xca, 0x9c, 0xe4, 0x2e, 0xa0,
                0x2a, 0x18, 0x21, 0x2f, 0x1c, 0xb5, 0x31, 0xf5, 0x97, 0x0f, 0x6a, 0x3c, 0xa1, 0x3f,
                0xb6, 0x91, 0x82, 0x51, 0x4e, 0x5f, 0x12, 0x03, 0x00, 0x00, 0x00, 0x20, 0x26, 0x4e,
                0x45, 0x3a, 0x28, 0x1c, 0xff, 0xf8, 0xbf, 0x54, 0x12, 0xd2, 0xc6, 0x30, 0xae, 0x68,
                0xe5, 0x44, 0xd3, 0xfc, 0xa4, 0x70, 0x08, 0xe1, 0x98, 0xa6, 0x95, 0xba, 0xad, 0xe7,
                0xf2, 0x77, 0x5a, 0x55, 0xad, 0x1a, 0xe8, 0x23, 0x74, 0xad, 0xfa, 0x61, 0x5e, 0xa9,
                0x48, 0xaf, 0x19, 0xb8, 0xc5, 0xe6, 0x86, 0x4f, 0x18, 0x35, 0x84, 0xdc, 0xc8, 0x27,
                0x39, 0xf9, 0x43, 0x85, 0xd7, 0x53, 0x7c, 0x02, 0x1e, 0xcb, 0x46, 0x47, 0xa9, 0xec,
                0x83, 0xa6, 0x07, 0x4e, 0x40, 0x3f, 0x82, 0xe6, 0x22, 0xa0, 0xcd, 0xb0, 0x66, 0x4a,
                0xd5, 0x92, 0x37, 0x44, 0x40, 0xb3, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
                0x00, 0x00, 0x00, 0x01
            ])
        );
    }
}
