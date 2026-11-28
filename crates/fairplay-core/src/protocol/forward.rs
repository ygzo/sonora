//! Experimental recovered SPC/CKC units with explicit logical inputs.
//!
//! Built from the bulk LLVM path and immutable non-executable program tables.
//! It uses fresh local storage and needs no Android libraries, original process
//! addresses, account snapshot, or captured exchange state. The owned arithmetic
//! and workspace implementations are Rust.
//!
//! The forward transform returns an intermediate block, not the payload key.
//! The retained primitive and payload block consumer are exposed separately.
//! [`derive_spc_outer_key`] supplies the logical outer-envelope key from its
//! selected source-pool material, using independently initialized owned state.
//! Fresh exchange production, full validation and context creation remain open.
//! This API does not authenticate a CKC or create a decryption context.
//! Observed-path guards reject unsupported paths.

use super::{Error, ExchangeDigest};



/// Derive the observed20-byte identifier working field from its logical SHA-1.
///
/// This transforms the digest prefix16 using bundled arithmetic and fixed byte
/// bases, and preserves the tail4. It is the internal field consumed by the
/// temporary SPC material producer, not the raw certificate identifier. It
/// neither provisions the device seed nor constructs/authorizes an SPC.
/// The backend owns its workspace and needs no Android image or runtime address.
pub fn derive_spc_identifier_field(digest: &[u8; 20]) -> Result<[u8; 20], Error> {
    temari_protocol_kernels::identifier_field20(digest).map_err(|_| Error::InvalidMaterialProfile("unsupported SPC identifier-field execution"))
}

/// Process the encoded80-byte region of the supported B18E-neighbor field.
///
/// Input and output use the internal byte encoding at the block-operation
/// boundary. `parameter` is the encoded initial chaining-state input; `None`
/// selects the independently reconstructed compiled default. This is an
/// intermediate operation, not a constructor for the complete88-byte field.
/// It does not choose fresh field sources, authenticate CKC, or create a context.
/// The backend owns its state and uses bundled code/data without an Android
/// binary, captured exchange, original process address, LLVM or Python.
pub fn process_spc_field15_region(
    encoded: &[u8; 80],
    parameter: Option<&[u8; 16]>,
) -> Result<[u8; 80], Error> {
    temari_protocol_kernels::process_field80(encoded,parameter).map_err(|_| Error::InvalidMaterialProfile("unsupported field15 processing"))
}

/// Construct the supported88-byte82C2 field from its assembled logical80 bytes.
///
/// This adds the compiled headerBE32(2),BE32(80), applies the code-derived byte
/// adapter around the native region operation and uses its compiled initial
/// chaining parameter. Source assembly is explicit: this function does not
/// generate or choose the80input bytes and does not create a complete SPC.
/// No original addresses, captured field bytes or account snapshots are used.
pub fn encode_spc_field_82c2(logical: &[u8; 80]) -> Result<[u8; 88], Error> {
    let codec = include_bytes!("data/spc_field15_codec.bin");
    let mut encoded = [0; 80];
    for (index, byte) in encoded.iter_mut().enumerate() {
        *byte = logical[index] ^ codec[index % 16];
    }
    let result = process_spc_field15_region(&encoded, None);
    encoded.fill(0);
    let mut transformed = result?;
    let mut output = [0; 88];
    output[..4].copy_from_slice(&2u32.to_be_bytes());
    output[4..8].copy_from_slice(&80u32.to_be_bytes());
    for index in 0..80 {
        output[8 + index] = transformed[index] ^ codec[index % 16];
    }
    transformed.fill(0);
    Ok(output)
}

/// Derive the82C2 field from matching fresh source owners and certificate ID.
///
/// The32-byte material window starts at(4*shared[98])%500 and is processed by
/// the existing native material producer. The retained16bytes and certificate
/// identifier are copied unchanged; the three scalar words come from compiled
/// arguments in the supported32-byte route. The resulting80logical bytes feed
/// the complete field transform. This does not submit or authorize an SPC.
pub fn derive_spc_field_82c2(
    shared: &[u8; 587],
    retained_random: &[u8; 16],
    certificate_identifier: &[u8; 20],
) -> Result<[u8; 88], Error> {
    let offset = 4 * usize::from(shared[98]) % 500;
    let material: &[u8; 32] = shared[offset..offset + 32]
        .try_into()
        .expect("bounded field82C2 source");
    let mut processed = encrypt_spc_material(material)?;
    let mut logical = [0; 80];
    logical[..16].copy_from_slice(retained_random);
    logical[16..20].copy_from_slice(&0x0a0e0000u32.to_be_bytes());
    logical[20..24].copy_from_slice(&6u32.to_be_bytes());
    logical[24..44].copy_from_slice(certificate_identifier);
    logical[44..48].copy_from_slice(&32u32.to_be_bytes());
    logical[48..].copy_from_slice(&processed);
    processed.fill(0);
    let result = encode_spc_field_82c2(&logical);
    logical.fill(0);
    result
}

/// Logical inputs for the observed temporary128-byte SPC prefix material.
///
/// Every field is already in its logical, decoded representation. The caller
/// retains the complete matching exchange separately; only the first44 R1 bytes
/// are consumed here. This borrowed view has no debug implementation for its
/// private material. It does not provision any source, authorize a license or
/// describe a registered kdContext.
#[derive(Clone, Copy)]
pub struct SpcPrefixMaterialInputs<'a> {
    pub modulus: &'a [u8; 256],
    pub certificate_suffix: &'a [u8; 32],
    pub r1_prefix: &'a [u8; 44],
    pub r2_prefix: &'a [u8; 21],
    pub integrity: &'a [u8; 16],
    pub identifier: &'a [u8; 20],
    pub processed_working: &'a [u8; 16],
}
impl<'a> SpcPrefixMaterialInputs<'a>{
 fn kernel_inputs(&self)->temari_protocol_kernels::PrefixInputs<'a>{temari_protocol_kernels::PrefixInputs{modulus:self.modulus,certificate_suffix:self.certificate_suffix,r1_prefix:self.r1_prefix,r2_prefix:self.r2_prefix,integrity:self.integrity,identifier:self.identifier,processed_working:self.processed_working}}
}


/// Produce the bounded temporary128-byte SPC material with owned native state.
///
/// The backend constructs its frame, descriptors, allocator and byte encodings.
/// It requires an odd2048-bit modulus and uses bundled integer code/data, with
/// no Android image, original runtime addresses, captured context or Python.
/// Guards reject unsupported paths. This is an intermediate material operation,
/// not complete SPC construction, CKC authentication or context registration.
pub fn derive_spc_prefix_material(
    inputs: &SpcPrefixMaterialInputs<'_>,
) -> Result<[u8; 128], Error> {
    temari_protocol_kernels::prefix_material128(&inputs.kernel_inputs()).map_err(|_| Error::InvalidMaterialProfile("unsupported native SPC prefix-material execution"))
}

/// Produce the first16 logical SK_R1 prefix bytes with owned native state.
///
/// This includes the temporary material128 producer, seed mixing, codec setup,
/// prefix assembly and logical decoding. Inputs are the same already-transformed
/// values used by `derive_spc_prefix_material`; no algorithm profile is supplied.
/// It neither generates fresh sources nor constructs a complete SPC/exchange,
/// validates a CKC or registers a kdContext. Guards reject unsupported execution.
pub fn derive_spc_sk_r1_prefix(inputs: &SpcPrefixMaterialInputs<'_>) -> Result<[u8; 16], Error> {
    temari_protocol_kernels::sk_r1_prefix16(&inputs.kernel_inputs()).map_err(|_| Error::InvalidMaterialProfile("unsupported native SK_R1 prefix execution"))
}

/// Process the complete selected64-byte source before prefix construction.
///
/// The caller retains the original selected material with the exchange. This
/// operation constructs its own workspace and tables; no transform profile or
/// Android image is needed. It does not generate source entropy or an SPC.
pub fn process_spc_selected_material(selected: &[u8; 64]) -> Result<[u8; 64], Error> {
    temari_protocol_kernels::process_source64(selected).map_err(|_| Error::InvalidMaterialProfile("unsupported SPC retained-source processing"))
}

/// Produce the complete112-byte SK_R1 IV+ciphertext body natively.
///
/// The IV is an explicit logical input, never an inferred zero workspace.
/// Certificate/key setup and all six cipher blocks use bundled native code;
/// no AES key or algorithm profile is supplied by the caller. Other logical
/// inputs must belong to the matching exchange. This does not construct the
/// complete SPC, authenticate a CKC or allocate a kdContext.
pub fn encrypt_spc_sk_r1(
    inputs: &SpcPrefixMaterialInputs<'_>,
    iv: &[u8; 16],
) -> Result<[u8; 112], Error> {
    temari_protocol_kernels::sk_r1_wire112(&inputs.kernel_inputs(), iv).map_err(|_| Error::InvalidMaterialProfile("unsupported native SK_R1 wire execution"))
}

fn encrypt_spc_material<const N: usize>(material: &[u8; N]) -> Result<[u8; N], Error> {
    temari_protocol_kernels::transform_material(material).map_err(|_| Error::InvalidMaterialProfile("unsupported SPC material execution"))
}

/// Produce all48 retained R1 bytes from selected source material.
/// The recovered native unit initializes its own algorithm state; callers
/// supply no key/IV profile. Fresh source generation remains separate.
pub fn derive_spc_r1(material: &[u8; 48]) -> Result<super::RetainedR1, Error> {
    Ok(super::RetainedR1::from_logical_bytes(encrypt_spc_material(
        material,
    )?))
}

/// Produce the observed21-byte R2 from its selected32-byte source span.
pub fn derive_spc_r2(material: &[u8; 32]) -> Result<[u8; 21], Error> {
    let output = encrypt_spc_material(material)?;
    Ok(output[..21].try_into().expect("fixed R2 prefix"))
}

/// Produce the16-byte SK_R1 integrity field from selected source material.
/// This field transformation does not authenticate a CKC or complete an SPC.
pub fn derive_spc_integrity(material: &[u8; 16]) -> Result<[u8; 16], Error> {
    encrypt_spc_material(material)
}

/// Derive the logical SPC outer-envelope key from the selected pool material.
///
/// This recovered unit uses owned scratch storage and immutable program tables.
/// It does not generate exchange entropy or construct/authorize an SPC. Guards
/// reject execution outside the recovered path.
pub fn derive_spc_outer_key(selected_material: &[u8; 16]) -> Result<[u8; 16], Error> {
    temari_protocol_kernels::outer_key16(selected_material).map_err(|_| Error::InvalidKeyProfile("unsupported SPC outer-key execution"))
}

/// Process a logical exchange digest and the retained-record transform result.
///
/// Only the digest's first sixteen bytes are consumed. Inputs and output are
/// ordinary owned Rust bytes; internal storage is fresh for every call.
pub fn transform(
    digest: &ExchangeDigest,
    retained_transform: &[u8; 16],
) -> Result<[u8; 16], Error> {
    temari_protocol_kernels::forward16(&digest.prefix16(),retained_transform).map_err(|_| Error::InvalidCkc("unsupported forward-stage execution"))
}

// Recovered from immutable library data at RVAs c00, 210, 30a0, 4410,
// 5ab0 and 2a30 through the caller's shuffle/byte arithmetic. This is a
// program constant, not account or captured exchange material.
const RETAINED_CONSTANT: [u8; 16] = [
    0x2b, 0x16, 0xc9, 0x7e, 0xda, 0xaf, 0x54, 0x64, 0x7d, 0x92, 0xa9, 0x26, 0x31, 0xe0, 0xa4, 0x48,
];

const SPC_AR_SEED_OUTPUT_XOR: [u8; 16] = [
    0x7b, 0xd0, 0x4b, 0x61, 0x2e, 0x87, 0x7d, 0x4, 0x48, 0x3f, 0x88, 0x11, 0xc8, 0xa5, 0xb1, 0xa5,
];

/// Derive the logical AR_SEED record from the selected retained-pool window.
/// The fixed output basis is reconstructed from immutable program tables;
/// it is shared with the verified material primitive and is not exchange state.
pub fn derive_spc_ar_seed(selected: &[u8; 16]) -> Result<[u8; 16], Error> {
    let mut output = transform_retained(selected)?;
    for (byte, mask) in output.iter_mut().zip(SPC_AR_SEED_OUTPUT_XOR) {
        *byte ^= mask;
    }
    Ok(output)
}

/// Transform a selected sixteen-byte retained-record window.
///
/// The matching constant is reconstructed from immutable program data and is
/// supplied internally as the primitive's first argument. The selected window
/// is its second argument. This function does not construct the retained record
/// or validate its exchange. The result feeds [`transform`], not a payload key.
pub fn transform_retained(selected: &[u8; 16]) -> Result<[u8; 16], Error> {
    transform_retained_pair(&RETAINED_CONSTANT, selected)
}

fn transform_retained_pair(first: &[u8; 16], second: &[u8; 16]) -> Result<[u8; 16], Error> {
    temari_protocol_kernels::retained_pair16(first,second).map_err(|_| Error::InvalidCkc("unsupported retained-stage execution"))
}

/// Decrypt one payload block using logical exchange inputs, without an explicit key.
///
/// `retained_transform` is the output of [`transform_retained`]. This recovered
/// consumer does not authenticate the CKC, validate the exchange, or create a
/// registered context. Unsupported execution paths return an error.
pub fn decrypt_payload_block(
    digest: &ExchangeDigest,
    retained_transform: &[u8; 16],
    iv: &[u8; 16],
    ciphertext: &[u8; 16],
) -> Result<[u8; 16], Error> {
    temari_protocol_kernels::payload16(&digest.prefix16(),retained_transform,iv,ciphertext).map_err(|_| Error::InvalidCkc("unsupported payload-stage execution"))
}

/// Decrypt the advertised CKC payload from owned exchange material.
///
/// This computes SHA-1 and the retained primitive internally, then chains the
/// recovered block consumer. No explicit payload key or captured state is
/// required. No padding is removed. Header trailing bytes and message
/// authentication remain unvalidated; inspect/validate records separately.
/// Fresh construction of `material` and `selected` remains the caller's duty.
pub fn decrypt_payload_candidate(
    ckc: &[u8],
    material: &[u8; 44],
    selected: &[u8; 16],
) -> Result<Vec<u8>, Error> {
    let header = super::ckc::inspect_header(ckc)?;
    if header.payload.is_empty() || header.payload.len() % 16 != 0 {
        return Err(Error::InvalidLength("unpadded CBC input"));
    }
    let digest = super::exchange_digest(material);
    let retained = transform_retained(selected)?;
    let mut previous = *header.header_block;
    let mut plaintext = Vec::with_capacity(header.payload.len());
    for chunk in header.payload.chunks_exact(16) {
        let block: &[u8; 16] = chunk.try_into().expect("complete cipher block");
        plaintext.extend_from_slice(&decrypt_payload_block(
            &digest, &retained, &previous, block,
        )?);
        previous = *block;
    }
    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify_vectors() {
        let bytes = include_bytes!("fixtures/ckc_forward_synthetic.bin");
        assert_eq!(bytes.len() % 76, 0);
        assert_eq!(bytes.len() / 76, 32);
        for record in bytes.chunks_exact(76) {
            let material: &[u8; 44] = record[..44].try_into().unwrap();
            let retained: &[u8; 16] = record[44..60].try_into().unwrap();
            let digest = crate::protocol::exchange_digest(material);
            assert_eq!(
                transform(&digest, retained).unwrap().as_slice(),
                &record[60..]
            );
        }
    }

    #[test]
    fn synthetic_forward_vectors_match_standalone_backend() {
        verify_vectors();
    }

    #[test]
    fn concurrent_calls_keep_scratch_state_separate() {
        let threads: Vec<_> = (0..4).map(|_| std::thread::spawn(verify_vectors)).collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }
    fn verify_retained_vectors() {
        let bytes = include_bytes!("fixtures/ckc_retained_synthetic.bin");
        assert_eq!(bytes.len(), 35 * 48);
        for record in bytes.chunks_exact(48) {
            let first: &[u8; 16] = record[..16].try_into().unwrap();
            let second: &[u8; 16] = record[16..32].try_into().unwrap();
            assert_eq!(
                transform_retained_pair(first, second).unwrap().as_slice(),
                &record[32..]
            );
        }
    }

    #[test]
    fn logical_ar_seed_and_owned_selection_match_original_x86_and_static_basis() {
        let fixture = include_bytes!("fixtures/spc_ar_seed_synthetic.bin");
        assert_eq!(fixture.len(), 35 * 32);
        for row in fixture.chunks_exact(32) {
            let selected = row[..16].try_into().unwrap();
            assert_eq!(derive_spc_ar_seed(selected).unwrap().as_slice(), &row[16..]);
            let mut bytes = [0x5b; 53];
            bytes[5] = 22;
            bytes[22..38].copy_from_slice(selected);
            let pool = super::super::spc::CkcRetainedPool::from_logical_bytes(bytes);
            assert_eq!(pool.derive_ar_seed().unwrap().as_slice(), &row[16..]);
        }
    }

    #[test]
    fn retained_program_constant_and_argument_order_match_x86() {
        let bytes = include_bytes!("fixtures/ckc_retained_constant_synthetic.bin");
        assert_eq!(bytes.len(), 35 * 48);
        for record in bytes.chunks_exact(48) {
            assert_eq!(&record[..16], &RETAINED_CONSTANT);
            let selected: &[u8; 16] = record[16..32].try_into().unwrap();
            assert_eq!(
                transform_retained(selected).unwrap().as_slice(),
                &record[32..]
            );
        }
    }

    #[test]
    fn retained_vectors_match_independent_x86() {
        verify_retained_vectors();
    }

    #[test]
    fn concurrent_retained_calls_keep_scratch_state_separate() {
        let threads: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(verify_retained_vectors))
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }

    fn verify_payload_vectors() {
        let bytes = include_bytes!("fixtures/ckc_owned_consumer_synthetic.bin");
        assert_eq!(bytes.len(), 35 * 140);
        for record in bytes.chunks_exact(140) {
            let material: &[u8; 44] = record[..44].try_into().unwrap();
            let selected: &[u8; 16] = record[44..60].try_into().unwrap();
            let digest = crate::protocol::exchange_digest(material);
            assert_eq!(digest.prefix16().as_slice(), &record[60..76]);
            let retained = transform_retained(selected).unwrap();
            assert_eq!(retained.as_slice(), &record[76..92]);
            let iv = record[92..108].try_into().unwrap();
            let cipher = record[108..124].try_into().unwrap();
            assert_eq!(
                decrypt_payload_block(&digest, &retained, iv, cipher)
                    .unwrap()
                    .as_slice(),
                &record[124..140]
            );
        }
    }

    #[test]
    fn owned_payload_consumer_matches_independent_x86() {
        verify_payload_vectors();
    }

    #[test]
    fn concurrent_payload_calls_keep_scratch_state_separate() {
        let threads: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(verify_payload_vectors))
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }

    #[test]
    fn owned_payload_candidate_matches_independent_cbc_chains() {
        let bytes = include_bytes!("fixtures/ckc_owned_consumer_chains.bin");
        assert_eq!(bytes.len(), 8 * 4 * 140);
        for exchange in bytes.chunks_exact(4 * 140) {
            let first = &exchange[..140];
            let material = first[..44].try_into().unwrap();
            let selected = first[44..60].try_into().unwrap();
            let mut envelope = Vec::from(1u32.to_be_bytes());
            envelope.extend_from_slice(&0u32.to_be_bytes());
            envelope.extend_from_slice(&first[92..108]);
            envelope.extend_from_slice(&64u32.to_be_bytes());
            let mut expected = Vec::new();
            let mut previous = &first[92..108];
            for record in exchange.chunks_exact(140) {
                assert_eq!(&record[..60], &first[..60]);
                assert_eq!(&record[92..108], previous);
                envelope.extend_from_slice(&record[108..124]);
                expected.extend_from_slice(&record[124..140]);
                previous = &record[108..124];
            }
            envelope.extend_from_slice(&[1, 2, 3]);
            assert_eq!(
                decrypt_payload_candidate(&envelope, material, selected).unwrap(),
                expected
            );
        }
    }
}

#[cfg(test)]
mod identifier_field_tests {
    use super::derive_spc_identifier_field;

    #[test]
    fn native_identifier_field_matches_independent_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/spc_identifier_field_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMSPIF1\0");
        let count = u32::from_le_bytes(vectors[8..12].try_into().unwrap()) as usize;
        assert_eq!(count, 19);
        assert_eq!(vectors.len(), 12 + count * 40);
        for row in vectors[12..].chunks_exact(40) {
            let digest = row[..20].try_into().unwrap();
            let actual = derive_spc_identifier_field(digest).unwrap();
            assert_eq!(actual.as_slice(), &row[20..]);
            assert_eq!(&actual[16..], &digest[16..]);
        }
    }
}

#[cfg(test)]
mod prefix_material_tests {
    use super::{derive_spc_prefix_material, SpcPrefixMaterialInputs};

    #[test]
    fn native_prefix_material_matches_original_x86_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/spc_prefix_material_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMSPPF1\0");
        assert_eq!(u32::from_le_bytes(vectors[8..12].try_into().unwrap()), 8);
        assert_eq!(vectors.len(), 12 + 8 * 533);
        for row in vectors[12..].chunks_exact(533) {
            let inputs = SpcPrefixMaterialInputs {
                modulus: row[..256].try_into().unwrap(),
                certificate_suffix: row[256..288].try_into().unwrap(),
                r1_prefix: row[288..332].try_into().unwrap(),
                r2_prefix: row[332..353].try_into().unwrap(),
                integrity: row[353..369].try_into().unwrap(),
                identifier: row[369..389].try_into().unwrap(),
                processed_working: row[389..405].try_into().unwrap(),
            };
            assert_eq!(
                derive_spc_prefix_material(&inputs).unwrap().as_slice(),
                &row[405..]
            );
            let mut invalid = *inputs.modulus;
            invalid[0] = 0;
            assert!(derive_spc_prefix_material(&SpcPrefixMaterialInputs {
                modulus: &invalid,
                ..inputs
            })
            .is_err());
        }
    }
}

#[cfg(test)]
mod native_sk_r1_prefix_tests {
    use super::{derive_spc_sk_r1_prefix, SpcPrefixMaterialInputs};

    #[test]
    fn native_sk_r1_prefix_matches_original_x86_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/spc_sk_r1_prefix_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMSKPF1\0");
        assert_eq!(u32::from_le_bytes(vectors[8..12].try_into().unwrap()), 8);
        assert_eq!(vectors.len(), 12 + 8 * 421);
        for row in vectors[12..].chunks_exact(421) {
            let inputs = SpcPrefixMaterialInputs {
                modulus: row[..256].try_into().unwrap(),
                certificate_suffix: row[256..288].try_into().unwrap(),
                r1_prefix: row[288..332].try_into().unwrap(),
                r2_prefix: row[332..353].try_into().unwrap(),
                integrity: row[353..369].try_into().unwrap(),
                identifier: row[369..389].try_into().unwrap(),
                processed_working: row[389..405].try_into().unwrap(),
            };
            assert_eq!(
                derive_spc_sk_r1_prefix(&inputs).unwrap().as_slice(),
                &row[405..]
            );
        }
    }
}

#[cfg(test)]
mod native_source64_tests {
    #[test]
    fn retained_source_processing_matches_original_x86_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/spc_source64_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMSRC641");
        assert_eq!(u32::from_le_bytes(vectors[8..12].try_into().unwrap()), 32);
        assert_eq!(vectors.len(), 12 + 32 * 128);
        for row in vectors[12..].chunks_exact(128) {
            let selected: [u8; 64] = row[..64].try_into().unwrap();
            let owner = crate::protocol::spc::SpcExchangeMaterial::from_selected(selected);
            assert_eq!(owner.process_native().unwrap().as_slice(), &row[64..]);
            assert_eq!(owner.expose_bytes(), &selected);
        }
    }
}

#[cfg(test)]
mod native_sk_r1_wire_tests {
    #[test]
    fn complete_wire_bodies_match_original_x86_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/spc_sk_r1_wire_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMSKW1\0\0");
        assert_eq!(u32::from_le_bytes(vectors[8..12].try_into().unwrap()), 8);
        assert_eq!(vectors.len(), 12 + 8 * 533);
        for row in vectors[12..].chunks_exact(533) {
            let inputs = super::SpcPrefixMaterialInputs {
                modulus: row[..256].try_into().unwrap(),
                certificate_suffix: row[256..288].try_into().unwrap(),
                r1_prefix: row[288..332].try_into().unwrap(),
                r2_prefix: row[332..353].try_into().unwrap(),
                integrity: row[353..369].try_into().unwrap(),
                identifier: row[369..389].try_into().unwrap(),
                processed_working: row[389..405].try_into().unwrap(),
            };
            assert_eq!(
                super::encrypt_spc_sk_r1(&inputs, row[405..421].try_into().unwrap())
                    .unwrap()
                    .as_slice(),
                &row[421..]
            );
        }
    }
}
