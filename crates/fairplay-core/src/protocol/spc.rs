//! Logical SPC records, SK_R1 and the observed version2 wire envelope.
use super::crypto::{cbc_encrypt, oaep_key};
use super::Error;
use num_bigint::BigUint;

pub use super::spc_certificate_material::derive_certificate_material;
pub use super::spc_certificate_profile::CertificateKeyProfile;
pub use super::spc_exchange_material::{
    select_exchange_material, SpcExchangeMaterial, SpcExchangePool,
};
pub use super::spc_key_profile::{
    derive_final_decrypt_key, derive_inverse_key, derive_middle_encrypt_key,
    FinalDecryptKeyProfile, InverseKeyProfile, MiddleEncryptKeyProfile,
};
pub use super::spc_material_profile::{
    compress_certificate_material, compress_material_words, MaterialCompressionProfile,
};
pub use super::spc_outer_key_pool::SpcOuterKeyPool;
pub use super::spc_prefix_profile::{derive_sk_r1_prefix, SkR1PrefixProfile};
pub use super::spc_retained_pool::CkcRetainedPool;
pub use super::spc_shared_pool::SpcMaterialPool;

#[cfg(feature = "protocol-forward-kernel")]
pub use super::spc_exchange_sources::PreparedSpcSkR1;
pub use super::spc_exchange_sources::SpcExchangeSources;

#[cfg(feature = "protocol-forward-kernel")]
pub use super::spc_request_sources::{PreparedSpcRequest, SealedSpcRequest};
pub use super::spc_request_sources::{
    SpcRequestSources, AR_SEED_TAG, CAPABILITIES_TAG, R2_TAG, REQUESTED_AUXILIARY_TAG,
    SK_R1_INTEGRITY_TAG, SK_R1_TAG, STREAMING_INDICATOR_TAG, TRANSACTION_ID_TAG,
};

pub const ENVELOPE_HEADER_LEN: usize = 304;
pub const SK_R1_LEN: usize = 112;

/// One bounded partition of the space after an opaque record's header.
/// The remaining count includes space for any subsequent record header.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpaqueRecordPartition {
    body_bytes: u32,
    remaining_blocks: u32,
}

impl OpaqueRecordPartition {
    pub fn body_bytes(self) -> u32 {
        self.body_bytes
    }
    pub fn remaining_blocks(self) -> u32 {
        self.remaining_blocks
    }
    pub fn total_record_bytes(self) -> u32 {
        self.body_bytes + 16
    }
}

/// Partition an explicit body-block budget using the observed raw seed byte.
///
/// This local construction rule consumes the full budget when ordinary
/// selection would leave one orphan block. Any remainder can therefore fit
/// another16-byte header and a positive body. `raw_seed_byte` is the original
/// initializer/header basis, not an arbitrary logical tag byte. Its portable
/// producer, the initial segment budget and complete record policy are separate;
/// this function supplies no captured seed, address or tag defaults.
pub fn partition_opaque_record(
    raw_seed_byte: u8,
    available_body_blocks: u32,
) -> Result<OpaqueRecordPartition, Error> {
    if !(1..=0x0fff_fffe).contains(&available_body_blocks) {
        return Err(Error::InvalidLength("SPC opaque record block budget"));
    }
    let remainder = u32::from(raw_seed_byte ^ 0x0e) % available_body_blocks;
    let selected = if available_body_blocks == remainder + 2 {
        available_body_blocks
    } else {
        remainder + 1
    };
    Ok(OpaqueRecordPartition {
        body_bytes: selected * 16,
        remaining_blocks: available_body_blocks - selected,
    })
}

#[cfg(test)]
mod opaque_record_partition_tests {
    #[test]
    fn opaque_record_partitions_match_independent_original_instruction_vectors() {
        let fixture = include_bytes!("fixtures/spc_opaque_record_partition_synthetic.bin");
        assert_eq!(fixture.len(), 3072 * 17);
        for row in fixture.chunks_exact(17) {
            let word = |start| u32::from_le_bytes(row[start..start + 4].try_into().unwrap());
            let partition = super::partition_opaque_record(row[0], word(1)).unwrap();
            assert_eq!(partition.body_bytes, word(5));
            assert_eq!(partition.remaining_blocks, word(9));
            assert_eq!(partition.total_record_bytes(), word(13));
            assert!(partition.body_bytes >= 16);
            assert!(partition.remaining_blocks == 0 || partition.remaining_blocks >= 2);
        }
    }

    #[test]
    fn opaque_record_partition_rejects_zero_and_overflowing_budgets() {
        for budget in [0, 0x0fff_ffff, u32::MAX] {
            assert!(super::partition_opaque_record(0, budget).is_err());
        }
        let largest = super::partition_opaque_record(0xff, 0x0fff_fffe).unwrap();
        assert_eq!(
            largest.body_bytes / 16 + largest.remaining_blocks,
            0x0fff_fffe
        );
        assert_eq!(largest.total_record_bytes(), largest.body_bytes + 16);
    }
}

/// Capabilities field for the observed accepted default SDK profile.
/// The upper64 bits cancel to zero; compiled operands produce low64=95.
/// This supplies no capability negotiation or claim about other SDK profiles.
pub fn capabilities_for_default_profile() -> [u8; 16] {
    95u128.to_be_bytes()
}

/// Wire tag for the observed16-byte playback-state record.
pub const PLAYBACK_STATE_TAG: u64 = 0xeb8efdf2b25ab3a0;

/// Playback state for the observed default mode of the SPC entry API.
///
/// The clock field is low32(Unix seconds). The status marker is derived from
/// compiled default-mode producers. The trailing8 bytes transport movie_id.
/// That token must come from the matching certificate/version registration;
/// this helper does not generate/register it and supplies no snapshot default.
/// Other modes, full record policy and service acceptance are not established.
pub fn playback_state_for_default_profile(unix_seconds: u64, movie_id: u64) -> [u8; 16] {
    let mut body = [0u8; 16];
    body[..4].copy_from_slice(&playback_state_timestamp(unix_seconds));
    body[4..8].copy_from_slice(&0xf4dee5a2u32.to_be_bytes());
    body[8..].copy_from_slice(&movie_id.to_be_bytes());
    body
}

#[cfg(test)]
mod default_playback_record_tests {
    #[test]
    fn default_records_match_independent_native_field_vectors() {
        let cases = include_bytes!("fixtures/spc_default_playback_record_synthetic.bin");
        assert_eq!(cases.len(), 263 * 32);
        for row in cases.chunks_exact(32) {
            let seconds = u64::from_le_bytes(row[..8].try_into().unwrap());
            let movie = u64::from_le_bytes(row[8..16].try_into().unwrap());
            assert_eq!(
                super::playback_state_for_default_profile(seconds, movie).as_slice(),
                &row[16..]
            );
        }
    }
}

/// First four bytes of the observed playback-state record: the low32 bits of
/// Unix seconds in big-endian order. The caller supplies the request's clock
/// reading. This supplies neither the other12 bytes nor complete record policy.
/// Original initializer/serializer instructions and a universal64-bit proof
/// establish this producer; no captured timestamp is a runtime default.
pub fn playback_state_timestamp(unix_seconds: u64) -> [u8; 4] {
    (unix_seconds as u32).to_be_bytes()
}

#[cfg(test)]
mod playback_timestamp_tests {
    #[test]
    fn timestamps_match_original_initializer_and_serializer_at_fresh_coordinates() {
        let cases = include_bytes!("fixtures/spc_playback_timestamp_synthetic.bin");
        assert_eq!(cases.len(), 263 * 12);
        for row in cases.chunks_exact(12) {
            let seconds = u64::from_le_bytes(row[..8].try_into().unwrap());
            assert_eq!(
                super::playback_state_timestamp(seconds).as_slice(),
                &row[8..]
            );
        }
    }
}

/// Select the observed 32-byte R2 material window from a caller-owned pool.
/// The selector is at pool offset 359; the window starts at `(4*b) % 499`.
pub fn select_r2_material(pool: &[u8]) -> Result<&[u8; 32], Error> {
    let selector = *pool
        .get(359)
        .ok_or(Error::Truncated("R2 filler selector"))? as usize;
    let offset = (4 * selector) % 499;
    let selected = pool
        .get(offset..offset + 32)
        .ok_or(Error::Truncated("selected R2 material"))?;
    Ok(selected.try_into().expect("fixed selected window"))
}

/// Select the observed16-byte SK_R1 integrity material from an owned pool.
/// The selector is pool[55]; the window starts at `(4 * selector) % 496`.
/// Fresh coherent pool construction and profile acquisition remain caller-owned.
pub fn select_integrity_material(pool: &[u8]) -> Result<&[u8; 16], Error> {
    let selector = *pool
        .get(55)
        .ok_or(Error::Truncated("integrity filler selector"))? as usize;
    let offset = (4 * selector) % 496;
    let selected = pool
        .get(offset..offset + 16)
        .ok_or(Error::Truncated("selected integrity material"))?;
    Ok(selected.try_into().expect("fixed selected window"))
}

/// Produce the observed SK_R1 integrity value from explicit material/key/IV.
/// This is one AES-128-CBC block without padding. The observed path shares the
/// R1 transform's key/IV profile; this API does not supply that profile or entropy.
pub fn integrity_from_material(material: &[u8; 16], key: &[u8; 16], iv: &[u8; 16]) -> [u8; 16] {
    cbc_encrypt(material, key, iv)
        .expect("fixed one-block input")
        .try_into()
        .expect("fixed one-block output")
}

/// Produce the observed 21-byte R2 value from an explicit 32-byte material span.
/// The value is the prefix of AES-128-CBC encryption with no added padding.
/// Fresh material and the profile key/IV must be supplied by the caller.
pub fn r2_from_material(material: &[u8; 32], key: &[u8; 16], iv: &[u8; 16]) -> [u8; 21] {
    let encrypted = cbc_encrypt(material, key, iv).expect("fixed two-block input");
    encrypted[..21].try_into().expect("fixed 21-byte prefix")
}

/// Construct the observed 48-byte SK_R1 key-input material from a caller's
/// 21-byte R2 record. Byte 21 is 0x80; the suffix uses position arithmetic,
/// rather than SHA padding or random filler. Fresh R2 production is separate.
pub fn key_input_from_r2(r2: &[u8; 21]) -> [u8; 48] {
    let mut input = [0u8; 48];
    input[..21].copy_from_slice(r2);
    input[21] = 0x80;
    for (i, byte) in input.iter_mut().enumerate().skip(22) {
        let i = i as u32;
        let factor = (2 * i + 0x19).wrapping_sub((4 * i) & 0x30) as u8 ^ 0x19;
        *byte = ((i + 15) * u32::from(factor) + 17 * i + 1) as u8;
    }
    input
}

/// SHA-1 over the 48 logical bytes consumed by the observed SPC SK_R1 key-input
/// stage. Its first 16 digest bytes feed an AES block transform; they are not
/// directly the final SK_R1 encryption key. The source-material producer and
/// profile parameters remain caller-owned. This differs from the CKC route's
/// 44-byte exchange digest and from the retained R1 value.
pub fn key_input_digest(logical_material: &[u8; 48]) -> [u8; 20] {
    use sha1::{Digest, Sha1};
    Sha1::digest(logical_material).into()
}

/// Logical reduction profile. Its permutation and initial states must be
/// obtained independently; no captured profile is bundled with this API.
pub struct KeyReductionProfile<'a> {
    pub permutation: &'a [u8; 256],
    pub initial_states: &'a [u8; 16],
}

// Fixed logical algorithm states derived from compiled table-read operands in
// Core SHA256 1c8e1b64f7e966c2f78ba2582a1ec30a0aff8ad7ef8221117853f34d9b7faa3b.
// These are not captured account/exchange state; see the code-derivation report.
const OBSERVED_REDUCTION_INITIAL_STATES: [u8; 16] = [
    0x05, 0x06, 0x89, 0x9e, 0xdf, 0xbe, 0x48, 0x1c, 0x97, 0x4f, 0x0a, 0xdd, 0x1b, 0x18, 0x72, 0xa5,
];

// Logical algorithm table reconstructed from static binary bytes and compiled
// immediates for the same identified Core profile. No snapshot values are used.
const OBSERVED_REDUCTION_PERMUTATION: [u8; 256] = [
    0xfd, 0x64, 0x21, 0x0e, 0xba, 0x8c, 0xbf, 0xd7, 0xee, 0x79, 0x86, 0x63, 0x16, 0x2b, 0xcd, 0x7a,
    0xf5, 0x25, 0xc0, 0x14, 0xa5, 0x80, 0x52, 0x0b, 0xdc, 0xd8, 0xb7, 0x13, 0x7e, 0xc1, 0x2f, 0x2a,
    0x56, 0x04, 0x1b, 0x4c, 0xf8, 0x54, 0x2e, 0xce, 0x3b, 0xa8, 0xe8, 0xf1, 0x03, 0x6b, 0xed, 0xfe,
    0x58, 0x37, 0x87, 0xda, 0x93, 0xb6, 0xc9, 0x50, 0x0f, 0xa1, 0x35, 0x60, 0x66, 0x72, 0x6a, 0xdf,
    0x32, 0x94, 0x42, 0xe3, 0x78, 0xe5, 0x5f, 0xb0, 0x19, 0xd9, 0xf0, 0x15, 0x17, 0xb1, 0xea, 0xa9,
    0x71, 0x73, 0x0d, 0x77, 0x31, 0x92, 0xcc, 0x44, 0xe2, 0xf9, 0x7c, 0x05, 0x9e, 0x97, 0x9d, 0xc8,
    0xc3, 0x06, 0x5d, 0x43, 0x5c, 0x85, 0x6f, 0xbc, 0x3d, 0xf3, 0xd2, 0xab, 0x09, 0x00, 0x5b, 0x51,
    0x1c, 0xb8, 0x5a, 0xe4, 0x83, 0x38, 0xc2, 0xd3, 0xa7, 0x26, 0x8e, 0x70, 0xc7, 0x18, 0xcb, 0xbd,
    0x74, 0x2d, 0xbe, 0x7f, 0xef, 0x57, 0xd1, 0x99, 0xe6, 0x6d, 0xe9, 0xd0, 0x9b, 0x40, 0xa3, 0xdd,
    0xcf, 0x90, 0x69, 0xca, 0x48, 0xd4, 0xa6, 0xb9, 0x11, 0x8f, 0xb4, 0xac, 0x7b, 0xd5, 0x59, 0xb2,
    0x84, 0x55, 0x67, 0x65, 0x91, 0x1e, 0x3f, 0x82, 0x1f, 0x1d, 0x07, 0x9f, 0x45, 0x8d, 0x34, 0xeb,
    0xe7, 0xc6, 0x88, 0x68, 0x36, 0x75, 0x53, 0x46, 0xae, 0x89, 0xf7, 0x02, 0xf4, 0x41, 0x33, 0x98,
    0xc5, 0x12, 0xa4, 0xa2, 0xad, 0x0a, 0x4d, 0x10, 0xb5, 0xfb, 0x08, 0xe0, 0x01, 0x95, 0x22, 0x3c,
    0xaf, 0x3e, 0x96, 0x29, 0x23, 0xff, 0x49, 0xf6, 0xbb, 0xfa, 0xec, 0x24, 0x9a, 0x0c, 0xe1, 0x20,
    0x6c, 0x61, 0x28, 0x9c, 0x2c, 0x76, 0xfc, 0xd6, 0x4e, 0xc4, 0x8b, 0xf2, 0x4f, 0x47, 0xdb, 0x4b,
    0x27, 0x4a, 0xde, 0x30, 0x8a, 0xaa, 0x6e, 0xb3, 0x5e, 0x3a, 0xa0, 0x81, 0x39, 0x62, 0x7d, 0x1a,
];

impl KeyReductionProfile<'static> {
    /// Complete logical reduction profile for the identified Core binary.
    /// Constants come from compiled operands/static data, not account state.
    /// Other SDK/profile versions require separate verification.
    pub fn observed() -> Self {
        Self {
            permutation: &OBSERVED_REDUCTION_PERMUTATION,
            initial_states: &OBSERVED_REDUCTION_INITIAL_STATES,
        }
    }
}

impl<'a> KeyReductionProfile<'a> {
    /// Use the fixed initial states proved for the identified Core profile.
    /// The caller still supplies its independently obtained permutation.
    /// Compatibility with other SDK profiles is not established.
    pub fn for_observed_profile(permutation: &'a [u8; 256]) -> Self {
        Self {
            permutation,
            initial_states: &OBSERVED_REDUCTION_INITIAL_STATES,
        }
    }
}

/// Reduce the logical 48-byte message to the observed 16-byte key contribution.
/// The last byte is XORed without a final permutation application.
pub fn reduce_key_input(
    message: &[u8; 48],
    profile: &KeyReductionProfile<'_>,
) -> Result<[u8; 16], Error> {
    let mut seen = [false; 256];
    for &byte in profile.permutation {
        if seen[byte as usize] {
            return Err(Error::InvalidPermutation);
        }
        seen[byte as usize] = true;
    }
    let mut state = *profile.initial_states;
    for &byte in &message[..47] {
        for value in &mut state {
            *value = profile.permutation[(*value ^ byte) as usize];
        }
    }
    for value in &mut state {
        *value ^= message[47];
    }
    Ok(state)
}

/// Explicit operands for the final inverse-AES/digest-encryption boundary.
/// Their fresh/profile-independent production remains separate from this API.
pub struct SkR1KeyProfile<'a> {
    pub inverse_aes_key: &'a [u8; 16],
    pub inverse_aes_input: &'a [u8; 16],
    pub reduction: KeyReductionProfile<'a>,
}

/// Explicit keys for the observed decrypt/encrypt/decrypt block chain.
/// Their producers and the input material remain caller-owned; this type
/// contains no captured account state or default key values.
pub struct DigestKeyParameters<'a> {
    pub first_decrypt_key: &'a [u8; 16],
    pub encrypt_key: &'a [u8; 16],
    pub final_decrypt_key: &'a [u8; 16],
}

/// Recover the AES key used on the SPC key-input digest prefix.
/// This is three single-block AES-128 operations: decrypt, encrypt, decrypt.
/// It supplies no padding or IV and does not produce its own keys/material.
pub fn derive_digest_key(material: &[u8; 16], p: &DigestKeyParameters<'_>) -> [u8; 16] {
    use aes::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
    use aes::Aes128;
    let mut block = Array::from(*material);
    Aes128::new_from_slice(p.first_decrypt_key)
        .expect("AES-128 key")
        .decrypt_block(&mut block);
    Aes128::new_from_slice(p.encrypt_key)
        .expect("AES-128 key")
        .encrypt_block(&mut block);
    Aes128::new_from_slice(p.final_decrypt_key)
        .expect("AES-128 key")
        .decrypt_block(&mut block);
    block.into()
}

/// Run the digest-key chain with a compiled profile for its final decrypt key.
/// The earlier two keys and fresh material remain explicit caller inputs.
pub fn derive_digest_key_with_final_profile(
    material: &[u8; 16],
    first_decrypt_key: &[u8; 16],
    encrypt_key: &[u8; 16],
    final_profile: &FinalDecryptKeyProfile<'_>,
) -> Result<[u8; 16], Error> {
    let final_decrypt_key = derive_final_decrypt_key(final_profile)?;
    Ok(derive_digest_key(
        material,
        &DigestKeyParameters {
            first_decrypt_key,
            encrypt_key,
            final_decrypt_key: &final_decrypt_key,
        },
    ))
}

/// Run the D/E/D chain with logical profiles for both inverse-stage keys.
/// Fresh material and the middle encryption key remain caller inputs.
pub fn derive_digest_key_with_inverse_profiles(
    material: &[u8; 16],
    first_profile: &InverseKeyProfile<'_>,
    encrypt_key: &[u8; 16],
    final_profile: &InverseKeyProfile<'_>,
) -> Result<[u8; 16], Error> {
    let first_decrypt_key = derive_inverse_key(first_profile)?;
    let final_decrypt_key = derive_inverse_key(final_profile)?;
    Ok(derive_digest_key(
        material,
        &DigestKeyParameters {
            first_decrypt_key: &first_decrypt_key,
            encrypt_key,
            final_decrypt_key: &final_decrypt_key,
        },
    ))
}

/// Run the D/E/D chain with caller-owned logical profiles for all three keys.
/// Fresh material, account/exchange state and licensing transport remain separate.
pub fn derive_digest_key_with_profiles(
    material: &[u8; 16],
    first_profile: &InverseKeyProfile<'_>,
    middle_profile: &MiddleEncryptKeyProfile<'_>,
    final_profile: &InverseKeyProfile<'_>,
) -> Result<[u8; 16], Error> {
    let middle = derive_middle_encrypt_key(middle_profile)?;
    derive_digest_key_with_inverse_profiles(material, first_profile, &middle, final_profile)
}

fn finish_sk_r1_key(message: &[u8; 48], digest_key: &[u8; 16], contribution: [u8; 16]) -> [u8; 16] {
    use aes::cipher::{Array, BlockCipherEncrypt, KeyInit};
    use aes::Aes128;
    let digest = key_input_digest(message);
    let mut block = Array::try_from(&digest[..16]).expect("complete AES block");
    Aes128::new_from_slice(digest_key)
        .expect("AES-128 key")
        .encrypt_block(&mut block);
    let mut key: [u8; 16] = block.into();
    for (byte, contribution) in key.iter_mut().zip(contribution) {
        *byte ^= contribution;
    }
    key
}

/// Complete the R2-based SK_R1 key derivation with an already derived digest key.
/// Fresh exchange generation and CKC authentication remain separate operations.
pub fn derive_sk_r1_key_with_digest_key(
    r2: &[u8; 21],
    digest_key: &[u8; 16],
    reduction: &KeyReductionProfile<'_>,
) -> Result<[u8; 16], Error> {
    let message = key_input_from_r2(r2);
    let contribution = reduce_key_input(&message, reduction)?;
    Ok(finish_sk_r1_key(&message, digest_key, contribution))
}

/// Derive the SK_R1 payload AES key from R2 and explicitly supplied profile data.
/// This does not generate R2, register an exchange, authenticate a CKC, or imply
/// that these profile operands have been verified across SDK/account versions.
pub fn derive_sk_r1_key(r2: &[u8; 21], profile: &SkR1KeyProfile<'_>) -> Result<[u8; 16], Error> {
    use aes::cipher::{Array, BlockCipherDecrypt, KeyInit};
    use aes::Aes128;
    let message = key_input_from_r2(r2);
    let contribution = reduce_key_input(&message, &profile.reduction)?;
    let mut intermediate = Array::from(*profile.inverse_aes_input);
    Aes128::new_from_slice(profile.inverse_aes_key)
        .expect("AES-128 key")
        .decrypt_block(&mut intermediate);
    Ok(finish_sk_r1_key(
        &message,
        &intermediate.into(),
        contribution,
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record<'a> {
    pub identifier: u64,
    pub declared: &'a [u8],
    /// Explicit excess bytes, preserved for unknown tags and native fillers.
    pub excess: &'a [u8],
}

pub fn serialize_records(records: &[Record<'_>]) -> Result<Vec<u8>, Error> {
    if records.is_empty() {
        return Err(Error::InvalidLength("record stream"));
    }
    let mut out = Vec::new();
    for r in records {
        let size = r
            .declared
            .len()
            .checked_add(r.excess.len())
            .ok_or(Error::LengthOverflow)?;
        let body_len = u32::try_from(size).map_err(|_| Error::LengthOverflow)?;
        if size % 16 != 0 {
            return Err(Error::InvalidLength("explicit record body"));
        }
        let end = out
            .len()
            .checked_add(16)
            .and_then(|n| n.checked_add(size))
            .ok_or(Error::LengthOverflow)?;
        u32::try_from(end).map_err(|_| Error::LengthOverflow)?;
        out.extend_from_slice(&r.identifier.to_be_bytes());
        out.extend_from_slice(&body_len.to_be_bytes());
        out.extend_from_slice(&(r.declared.len() as u32).to_be_bytes());
        out.extend_from_slice(r.declared);
        out.extend_from_slice(r.excess);
    }
    Ok(out)
}

pub fn parse_records(mut input: &[u8]) -> Result<Vec<Record<'_>>, Error> {
    let mut out = Vec::new();
    while !input.is_empty() {
        if input.len() < 16 {
            return Err(Error::Truncated("record header"));
        }
        let identifier = u64::from_be_bytes(input[..8].try_into().unwrap());
        let body = u32::from_be_bytes(input[8..12].try_into().unwrap()) as usize;
        let declared = u32::from_be_bytes(input[12..16].try_into().unwrap()) as usize;
        if body % 16 != 0 || declared > body {
            return Err(Error::InvalidLength("record body"));
        }
        let end = 16usize.checked_add(body).ok_or(Error::LengthOverflow)?;
        let content = input.get(16..end).ok_or(Error::Truncated("record body"))?;
        out.push(Record {
            identifier,
            declared: &content[..declared],
            excess: &content[declared..],
        });
        input = &input[end..];
    }
    Ok(out)
}

/// Combined16-byte prefix and20-byte identifier, followed by R1 and integrity.
/// The first16 bytes have an explicit-profile producer; the identifier has an
/// explicit-seed constructor on the wrapper certificate profile. Fresh profile,
/// entropy and exchange ownership remain separate.
#[derive(Clone, PartialEq, Eq)]
pub struct SkR1Input {
    pub prefix: [u8; 36],
    pub r1: [u8; 44],
    pub integrity: [u8; 16],
}

impl SkR1Input {
    pub fn to_bytes(&self) -> [u8; 96] {
        let mut out = [0; 96];
        out[..36].copy_from_slice(&self.prefix);
        out[36..80].copy_from_slice(&self.r1);
        out[80..].copy_from_slice(&self.integrity);
        out
    }

    /// Return serialized IV + six ciphertext blocks. No padding is added.
    pub fn encrypt(&self, key: &[u8; 16], iv: &[u8; 16]) -> [u8; SK_R1_LEN] {
        let ciphertext = cbc_encrypt(&self.to_bytes(), key, iv).expect("fixed SK_R1 input");
        let mut out = [0; SK_R1_LEN];
        out[..16].copy_from_slice(iv);
        out[16..].copy_from_slice(&ciphertext);
        out
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Envelope<'a> {
    pub iv: &'a [u8; 16],
    pub wrapped_key: &'a [u8; 256],
    pub opaque20: &'a [u8; 20],
    pub ciphertext: &'a [u8],
}

/// Strict local version2 framing check, not native/server authentication.
pub fn inspect_envelope(packet: &[u8]) -> Result<Envelope<'_>, Error> {
    if packet.len() < ENVELOPE_HEADER_LEN {
        return Err(Error::Truncated("SPC envelope"));
    }
    if packet[..8] != [0, 0, 0, 2, 0, 0, 0, 0] {
        return Err(Error::UnsupportedVersion);
    }
    let size = u32::from_be_bytes(packet[300..304].try_into().unwrap()) as usize;
    if size == 0 || size % 16 != 0 {
        return Err(Error::InvalidLength("SPC ciphertext"));
    }
    let end = ENVELOPE_HEADER_LEN
        .checked_add(size)
        .ok_or(Error::LengthOverflow)?;
    if end != packet.len() {
        return Err(Error::InvalidLength("SPC envelope"));
    }
    Ok(Envelope {
        iv: packet[8..24].try_into().unwrap(),
        wrapped_key: packet[24..280].try_into().unwrap(),
        opaque20: packet[280..300].try_into().unwrap(),
        ciphertext: &packet[304..],
    })
}

/// All unrecovered inputs stay explicit. This is not a session/SPC generator.
pub struct EnvelopeParameters<'a> {
    pub payload_key: &'a [u8; 16],
    pub iv: &'a [u8; 16],
    pub oaep_seed: &'a [u8; 32],
    pub modulus: &'a [u8; 256],
    pub opaque20: &'a [u8; 20],
}

pub fn encode_envelope(clear_records: &[u8], p: &EnvelopeParameters<'_>) -> Result<Vec<u8>, Error> {
    let length = u32::try_from(clear_records.len()).map_err(|_| Error::LengthOverflow)?;
    if length == 0 || length % 16 != 0 {
        return Err(Error::InvalidLength("clear SPC payload"));
    }
    parse_records(clear_records)?;
    if p.modulus[0] & 0x80 == 0 || p.modulus[255] & 1 == 0 {
        return Err(Error::InvalidModulus);
    }
    let representative = oaep_key(p.payload_key, p.oaep_seed);
    let message = BigUint::from_bytes_be(&representative);
    let modulus = BigUint::from_bytes_be(p.modulus);
    if message >= modulus {
        return Err(Error::RepresentativeOutOfRange);
    }
    let wrapped = message
        .modpow(&BigUint::from(65537u32), &modulus)
        .to_bytes_be();
    let mut out = vec![0u8; ENVELOPE_HEADER_LEN];
    out[..4].copy_from_slice(&2u32.to_be_bytes());
    out[8..24].copy_from_slice(p.iv);
    out[280 - wrapped.len()..280].copy_from_slice(&wrapped);
    out[280..300].copy_from_slice(p.opaque20);
    out[300..304].copy_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&cbc_encrypt(clear_records, p.payload_key, p.iv)?);
    Ok(out)
}
