//! Explicit-input protocol operations recovered independently of sample decryption.
//!
//! These APIs operate on logical bytes through native operations or explicit profiles.
//! They do not import captured addresses, generate exchange entropy,
//! authenticate a CKC, or construct a sample
//! contexts from supplied logical protocol inputs. See `PROTOCOL.md`.

pub mod cbcs;
pub mod cbcs_fragment;
pub mod ckc;
mod crypto;
#[cfg(feature = "protocol-forward-kernel")]
pub mod forward;
pub mod native_aac;
pub mod native_aac_account;
mod native_aac_content_stage;
mod native_aac_key_stage;
pub mod native_aac_license;
pub mod native_aac_material;
mod native_aac_seed_stage;
pub mod native_aac_sinf;
pub mod native_aac_subscription;
pub mod native_subscription_response;
mod native_subscription_response_decoder;
mod native_subscription_response_material;
mod native_subscription_response_mixer;
mod native_subscription_response_prefix;
pub mod native_video;
pub mod native_video_sinf;
pub mod spc;
mod spc_certificate_material;
mod spc_certificate_profile;
mod spc_exchange_material;
mod spc_exchange_sources;
mod spc_first_segment;
#[cfg(feature = "protocol-forward-kernel")]
mod spc_first_segment_builder;
mod spc_initialization_words;
mod spc_key_profile;
mod spc_known_record_excess;
mod spc_material_profile;
mod spc_opaque_records;
mod spc_outer_key_pool;
mod spc_prefix_profile;
mod spc_request_sources;
mod spc_retained_pool;
mod spc_shared_pool;
mod spc_word_pool;
#[cfg(feature = "protocol-forward-kernel")]
pub use spc_first_segment_builder::{SpcFirstField, SpcFirstSegmentPolicy};
mod spc_default_fields;
pub use spc_default_fields::{
    default_field_90ac, default_field_a8f4, default_field_d43f, default_protocol_version_used,
    default_protocol_versions_supported, stable_global_field_b18e, FIELD_90AC_TAG, FIELD_A8F4_TAG,
    FIELD_B18E_TAG, FIELD_D43F_TAG, PROTOCOL_VERSIONS_SUPPORTED_TAG, PROTOCOL_VERSION_USED_TAG,
};
mod spc_tail_initialization;
mod spc_tail_opaque_records;
mod spc_tail_segment;
pub use spc_tail_opaque_records::SpcTailOpaqueRecordGenerator;
pub use spc_tail_segment::{assemble_spc_tail, SpcTailSegment};

#[cfg(test)]
mod tests;

pub use crypto::{exchange_digest, select_r1_material, transform_r1, ExchangeDigest, RetainedR1};
pub use spc_first_segment::{
    assemble_spc_first_segment, SpcFirstSegment, SpcKnownRecord, SpcOpaqueRecordLocation,
};
pub use spc_initialization_words::SpcInitializationWords;
pub use spc_known_record_excess::{generate_known_record_excess, KnownRecordExcessMode};
pub use spc_opaque_records::{SpcOpaqueRecord, SpcOpaqueRecordGenerator};
pub use spc_tail_initialization::{generate_spc_tail_excess, partition_spc_tail_opaque_record};
pub use spc_word_pool::{SpcColdInputs, SpcWordPool};

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Truncated(&'static str),
    InvalidLength(&'static str),
    UnsupportedVersion,
    LengthOverflow,
    InvalidModulus,
    RepresentativeOutOfRange,
    InvalidPermutation,
    InvalidKeyProfile(&'static str),
    InvalidMaterialProfile(&'static str),
    InvalidCkc(&'static str),
    ExchangeMismatch,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated(field) => write!(f, "truncated {field}"),
            Self::InvalidLength(field) => write!(f, "invalid {field} length"),
            Self::UnsupportedVersion => f.write_str("unsupported observed envelope version"),
            Self::LengthOverflow => f.write_str("protocol length overflow"),
            Self::InvalidModulus => f.write_str("expected an odd 2048-bit public modulus"),
            Self::RepresentativeOutOfRange => f.write_str("RSA representative exceeds modulus"),
            Self::InvalidKeyProfile(field) => write!(f, "invalid key profile {field}"),
            Self::InvalidMaterialProfile(field) => write!(f, "invalid material profile {field}"),
            Self::InvalidCkc(field) => write!(f, "invalid CKC {field}"),
            Self::ExchangeMismatch => f.write_str("protocol data does not match the exchange"),
            Self::InvalidPermutation => {
                f.write_str("expected a permutation of all 256 byte values")
            }
        }
    }
}

impl std::error::Error for Error {}

pub use spc_request_sources::{FIELD_7796_TAG, FIELD_82C2_TAG};
