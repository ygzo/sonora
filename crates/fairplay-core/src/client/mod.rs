//! Native account, catalog and service clients, including session persistence.
//! HTTP is supplied by the caller or the optional `http` feature.
#[macro_use]
mod packed_program;
mod byte_memory;
mod account;
mod adi_anisette_headers;
mod adi_message_rounds;
mod adi_provisioning_end_result;
mod adi_provisioning_end_service;
mod adi_provisioning_generator;
mod adi_provisioning_maps;
mod adi_provisioning_scalar;
mod adi_provisioning_service;
mod adi_provisioning_service_response;
mod adi_provisioning_service_trailer;
mod adi_provisioning_source;
mod adi_provisioning_start_additional;
mod adi_provisioning_start_challenge;
mod adi_provisioning_start_digest;
mod adi_provisioning_start_inputs;
mod adi_provisioning_start_prefix;
mod adi_provisioning_start_processing;
mod adi_provisioning_start_rewrite;
mod adi_provisioning_start_session;
mod adi_provisioning_start_transform;
mod adi_provisioning_storage_body;
mod adi_provisioning_storage_file;
mod adi_provisioning_storage_inverse;
mod adi_provisioning_storage_material;
mod adi_provisioning_storage_material_transform;
mod adi_provisioning_storage_transform;
mod adi_provisioning_tables;
mod adi_retained_consumer;
mod adi_retained_material;
mod adi_stored_message_source;
#[cfg(feature = "protocol")]
mod adi_stored_retained_cipher;
mod anisette;
mod anisette_provisioning;
mod anonymous_provisioning_flow;
mod api;
mod api_token_signing;
mod authentication;
mod compatibility;
mod context_headers;
mod cookies;
mod device_configuration;
mod device_guid;
mod device_guid_f1;
mod fps;
mod lyrics;
mod message_authentication;
mod native_download;
mod native_video;
pub use native_download::*;
pub use native_video::{
    parse_native_video_download_assets, NativeDownloadVideoAsset, NativeVideoDiscoveryResponse,
};
mod native_assets;
mod plist;
mod subscription_body;
mod subscription_initial;
mod subscription_payload;
mod subscription_seed;
mod subscription_source;
mod subscription_status;
use temari_request_kernel::transition as sap_block_transition_generated;
use temari_setup_kernel as sap_block_initializer_generated;
mod sap_first_table_parameters;
mod sap_first_table_parameters_generated;
mod sap_initial_request_sources;
mod sap_limb_kernel;
mod sap_montgomery;
use temari_request_kernel::auxiliary as sap_request_auxiliary;
mod sap_request_body;
mod sap_request_parameter_mixer;
use temari_request_kernel::parameters as sap_request_parameters;
mod sap_request_pipeline;
mod sap_request_record;
mod sap_request_source;
mod sap_request_tables;
mod sap_session_generator;
mod sap_session_material;
use temari_session_kernel as sap_session_material_generated;
mod sap_session_reference;
mod sap_session_setup;
mod sap_session_source;
mod sap_setup_blocks;
mod sap_setup_first_block;
mod sap_setup_first_block_generated;
mod sap_setup_output;
mod sap_setup_payload;
mod sap_setup_pool;
mod sap_setup_seed_mixer;
mod sap_setup_tables;
mod sap_table_parameters;
use temari_table_kernel as sap_table_parameters_generated;
mod sap_word_tables;
mod storefronts;
mod token_cache;
#[cfg(feature = "http")]
mod transport;
mod url_bag;

pub use account::*;
pub use adi_anisette_headers::format_adi_anisette_headers;
pub use adi_provisioning_end_result::check_adi_provisioning_service_result_fields;
pub use adi_provisioning_end_service::transform_adi_provisioning_service_response;
pub use adi_provisioning_generator::{
    advance_adi_provisioning_random_state, initialize_adi_provisioning_random_state,
    prepare_adi_provisioning_start_retained_source, AdiProvisioningRandomGenerator,
};
pub use adi_provisioning_service::{
    assemble_adi_provisioning_start_working_input, build_adi_provisioning_service_tables,
    derive_adi_provisioning_service_byte_maps, derive_adi_provisioning_service_scalar_parameters,
    derive_adi_provisioning_start_scalar_parameters, prepare_adi_provisioning_service_block,
    prepare_adi_provisioning_service_map_source, AdiProvisioningByteMap,
    AdiProvisioningServiceScalarParameters,
};
pub use adi_provisioning_service_response::{
    parse_adi_initial_provisioning_service_response, AdiInitialProvisioningServiceResponse,
};
pub use adi_provisioning_service_trailer::{
    check_adi_provisioning_service_trailer, compute_adi_provisioning_service_trailer,
};
pub use adi_provisioning_start_additional::derive_adi_provisioning_start_digest_material;
pub use adi_provisioning_start_challenge::{
    parse_adi_provisioning_start_challenge, prepare_adi_provisioning_start_from_challenge,
    AdiProvisioningStartChallenge,
};
pub use adi_provisioning_start_digest::{
    derive_adi_provisioning_start_digest, derive_adi_provisioning_start_digest_input,
};
pub use adi_provisioning_start_inputs::{
    assemble_adi_provisioning_start_client_data, assemble_adi_provisioning_start_client_prefix,
    assemble_adi_provisioning_start_digest_record, derive_adi_provisioning_start_client_data,
    derive_adi_provisioning_start_retained_material, prepare_adi_provisioning_start_material_input,
    prepare_adi_provisioning_start_working_input,
};
pub use adi_provisioning_start_prefix::derive_adi_provisioning_start_retained_prefix;
pub use adi_provisioning_start_processing::transform_adi_provisioning_start_working_input;
pub use adi_provisioning_start_rewrite::prepare_adi_provisioning_start_transform_input;
pub use adi_provisioning_start_session::{
    prepare_adi_provisioning_start_with_session, AdiProvisioningSessionMaterial,
    AdiProvisioningStartPrepared,
};
pub use adi_provisioning_start_transform::transform_adi_provisioning_start_material;
pub use adi_provisioning_storage_body::{
    assemble_adi_initial_provisioning_storage_body, decode_adi_provisioning_storage_body_basis,
    AdiProvisioningStoredMaterial,
};
pub use adi_provisioning_storage_file::{
    decode_adi_initial_provisioning_storage, encode_adi_initial_provisioning_storage,
};
pub use adi_provisioning_storage_inverse::inverse_transform_adi_provisioning_storage_body;
pub use adi_provisioning_storage_material::derive_adi_initial_provisioning_storage_material;
pub use adi_provisioning_storage_material_transform::{
    derive_adi_provisioning_storage_material_from_digest,
    transform_adi_provisioning_storage_processing_material,
};
pub use adi_provisioning_storage_transform::transform_adi_provisioning_storage_body;
pub use adi_retained_consumer::compute_adi_retained_consumer_suffix;
#[cfg(feature = "protocol")]
pub use adi_retained_consumer::compute_adi_stored_retained_suffix;
#[cfg(feature = "protocol")]
pub use adi_retained_material::decrypt_adi_retained_blocks;
pub use adi_retained_material::{
    advance_adi_retained_control, advance_adi_retained_second_message_seed,
    advance_adi_retained_third_part, assemble_adi_provisioning_storage_body,
    assemble_adi_retained_linked_message, assemble_adi_retained_message,
    assemble_adi_retained_message_from_blocks, assemble_adi_retained_message_from_context,
    assemble_adi_retained_message_from_initial_parts,
    assemble_adi_retained_message_from_logical_source, assemble_adi_retained_message_from_parts,
    assemble_adi_retained_message_from_prefixes,
    assemble_adi_retained_message_from_retained_context,
    assemble_adi_retained_message_from_retained_parts, assemble_adi_retained_result,
    build_adi_retained_substitution_table, compute_adi_retained_first_message_chunk,
    compute_adi_retained_second_message_chunk, compute_adi_retained_third_message_chunk,
    construct_adi_retained_third_part, decode_adi_retained_material,
    decode_adi_retained_message_source, decode_adi_retained_scratch, derive_adi_retained_cbc_iv,
    derive_adi_retained_context_word, derive_adi_retained_second_source_block,
    derive_adi_retained_table_parameters, encode_adi_retained_message_chunk,
    encode_adi_retained_result, encode_adi_retained_scratch,
    encode_adi_retained_scratch_from_word_bases, encode_adi_retained_second_message_chunk,
    expand_adi_retained_first_message_words, expand_adi_retained_second_message_words,
    expand_adi_retained_third_message_words, finish_adi_retained_first_message_chunk,
    finish_adi_retained_third_message_chunk, fold_adi_retained_material_lookup,
    fold_adi_retained_message_source_lookup, mix_adi_retained_group,
    prepare_adi_retained_consumer_prefix, prepare_adi_retained_consumer_state,
    prepare_adi_retained_message_block, prepare_adi_retained_message_prefix,
    prepare_adi_retained_third_part_initial, reencode_adi_retained_words,
    unmask_adi_retained_prefix, AdiRetainedTableParameters, ADI_RETAINED_CONSUMER_FRAME_OFFSETS,
};
pub use adi_stored_message_source::derive_adi_stored_message_source;
#[cfg(feature = "protocol")]
pub use adi_stored_retained_cipher::{
    decrypt_adi_stored_retained, prepare_adi_stored_retained_consumer_prefix,
};
pub use anisette::*;
pub use anisette_provisioning::*;
pub use anonymous_provisioning_flow::{
    complete_anonymous_provisioning, prepare_anonymous_provisioning_start,
};
pub use api::*;
pub use api_token_signing::*;
pub use authentication::*;
pub use compatibility::*;
pub use context_headers::*;
pub use cookies::*;
pub use device_configuration::*;
pub use device_guid::*;
pub use device_guid_f1::{
    derive_device_guid_field1, derive_device_guid_field1_intermediate,
    device_guid_field1_intermediate_length, finish_device_guid_field1,
    prepare_device_guid_field1_material,
};
pub use fps::*;
pub use lyrics::line_timed_ttml;
pub use native_assets::*;
pub use sap_first_table_parameters::derive_sap_first_setup_table_parameters;
pub use sap_limb_kernel::{compute_sap_limb_step, SapLimbStep};
pub use sap_montgomery::{
    compute_sap_montgomery_product, compute_sap_montgomery_square,
    derive_sap_montgomery_coefficient, SapMontgomeryProduct, SapMontgomerySquare,
};
pub use sap_request_body::{
    encode_sap_first_request_body, prepare_sap_first_request_body,
    prepare_sap_first_request_body_with_state, SapRequestBodyFeedbackState,
};
pub use sap_request_tables::{
    build_sap_request_first_table, build_sap_request_tables, SapRequestFirstTable, SapRequestTables,
};
pub use sap_session_generator::{
    advance_sap_session_random_state, draw_sap_session_random_word,
    initialize_sap_session_random_state, temper_sap_session_random_word, SapSessionRandomGenerator,
};
pub use sap_session_material::{derive_sap_setup_session_material, SapSetupSessionMaterial};
pub use sap_session_reference::SapSessionSourceReference;
pub use sap_session_setup::derive_sap_setup_session_words;
pub use sap_session_source::{
    generate_sap_action_nonce, generate_sap_retained_metadata_record,
    generate_sap_setup_session_source, import_sap_setup_session_source, SapSessionSourceEncoding,
};
pub use sap_setup_blocks::transform_sap_setup_prepared_payload;
pub use sap_setup_first_block::transform_sap_setup_first_block;
pub use sap_setup_output::{
    decode_sap_setup_payload_output, transform_sap_setup_prepared_payload_to_logical,
};
pub use sap_setup_payload::{
    decode_sap_setup_seed_material, prepare_sap_setup_payload,
    prepare_sap_setup_payload_with_state, SapSetupFeedbackState, SapSetupSeedMaterial,
};
pub use sap_setup_pool::{
    derive_sap_setup_retained_pool, derive_sap_setup_retained_pool_with_reference,
    extract_sap_setup_retained_pool, extract_sap_setup_retained_pool_with_reference,
    SapSetupRetainedPool,
};
pub use sap_setup_seed_mixer::{
    extend_sap_setup_seed_mixer, initialize_sap_setup_seed_mixer, mix_sap_setup_seed_material,
    SapSetupMixState,
};
pub use sap_setup_tables::{build_sap_setup_tables, SapSetupTables};
pub use sap_table_parameters::{derive_sap_setup_table_parameters, derive_sap_setup_tables};
pub use sap_word_tables::{
    build_sap_source_words, build_sap_word_tables, build_sap_word_tables_from_pool,
    derive_sap_source_basis, derive_sap_source_fillers, derive_sap_source_parameters,
    derive_sap_source_parameters_from_pool, SapSourceBasis, SapSourceFillers, SapSourceParameters,
    SapSourceWords, SapWordTables,
};
pub use subscription_body::{
    assemble_native_subscription_body, assemble_native_subscription_records,
    native_default_subscription_retained_buffer, NativeSubscriptionRecord,
};
pub use subscription_initial::{
    build_initial_native_subscription_exchange, build_initial_native_subscription_sync,
    NativeSubscriptionInitialExchange, NativeSubscriptionInitialInputs,
    NativeSubscriptionResponseContext,
};
pub use subscription_payload::{
    derive_native_subscription_payload_key, encrypt_native_subscription_blocks,
    encrypt_native_subscription_payload,
};
pub use subscription_seed::{
    build_native_subscription_first_table, build_native_subscription_table,
    derive_native_subscription_table_seed, NativeSubscriptionTableId,
};
pub use subscription_source::{
    collect_native_subscription_auxiliary, decode_native_subscription_auxiliary_counter,
    decode_native_subscription_status_record, native_default_subscription_status_record,
};
pub use subscription_status::*;
#[cfg(feature = "http")]
pub use transport::NativeHttps;
pub use url_bag::*;

/// Maximum accepted JSON/XML response size, including custom transports.
pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;

/// Errors carry field names/status only, never tokens, license data or bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput(&'static str),
    InvalidJson,
    InvalidXml,
    InvalidBase64(&'static str),
    MissingField(&'static str),
    ApiFailure,
    AccountSessionExpired,
    AccountDeviceLimit,
    CatalogAuthorizationExpired,
    HttpStatus(u16),
    ResponseTooLarge,
    Transport,
    AccountDatabase,
    TokenCache,
    AmbiguousActiveAccount,
    AnisetteRequired {
        version: AnisetteVersion,
        operation: AnisetteOperation,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(s) => write!(f, "invalid input: {s}"),
            Self::InvalidJson => f.write_str("invalid JSON response"),
            Self::InvalidXml => f.write_str("invalid TTML"),
            Self::InvalidBase64(s) => write!(f, "invalid base64: {s}"),
            Self::MissingField(s) => write!(f, "missing or invalid field: {s}"),
            Self::ApiFailure => f.write_str("service rejected the request"),
            Self::AccountSessionExpired => f.write_str("Apple Music sign-in expired or was revoked. Sign in again with the saved device."),
            Self::AccountDeviceLimit => f.write_str("Apple Music device limit reached; remove an unused device in Music > Account > Account Settings > Manage Devices, then retry"),
            Self::CatalogAuthorizationExpired => f.write_str("Apple Music catalog authorization expired or was rejected; retry to refresh request tokens"),
            Self::HttpStatus(s) => write!(f, "HTTP status {s}"),
            Self::ResponseTooLarge => f.write_str("response exceeds size limit"),
            Self::Transport => f.write_str("HTTP transport failed"),
            Self::TokenCache => f.write_str("token cache unavailable or incompatible"),
            Self::AccountDatabase => f.write_str("account database unavailable or incompatible"),
            Self::AnisetteRequired { version, operation } => {
                let version = match version {
                    AnisetteVersion::Account => "account",
                    AnisetteVersion::Anonymous => "anonymous",
                };
                let operation = match operation {
                    AnisetteOperation::Provision => "provisioning",
                    AnisetteOperation::SyncMachine => "machine sync",
                    AnisetteOperation::ResetProvisioning => "provisioning reset",
                };
                write!(f, "service requires {version} Anisette {operation}")
            }
            Self::AmbiguousActiveAccount => f.write_str("multiple active accounts in snapshot"),
        }
    }
}
impl std::error::Error for Error {}

fn json(input: &[u8]) -> Result<serde_json::Value, Error> {
    if input.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    serde_json::from_slice(input).map_err(|_| Error::InvalidJson)
}

fn check_api(value: &serde_json::Value) -> Result<(), Error> {
    if !value.is_object() {
        return Err(Error::InvalidJson);
    }
    if let Some(errors) = value.get("errors") {
        if !errors.is_null() && !errors.as_array().is_some_and(|a| a.is_empty()) {
            return Err(Error::ApiFailure);
        }
    }
    if value.get("failureType").is_some_and(|v| !v.is_null()) {
        return Err(Error::ApiFailure);
    }
    Ok(())
}

#[cfg(test)]
mod account_tests;
#[cfg(test)]
mod tests;

pub use sap_request_parameter_mixer::mix_sap_request_parameter_state;

pub use sap_request_parameters::derive_sap_request_table_parameters;

pub use sap_request_auxiliary::derive_sap_request_auxiliary_words;
pub use sap_request_pipeline::{
    derive_sap_request_table_parameters_from_sources, derive_sap_request_tables_from_sources,
    prepare_sap_request_parameter_material,
};

pub use sap_request_pipeline::{
    build_sap_first_request_body_from_sources, transform_sap_first_request_body_from_sources,
};

pub use sap_request_source::{generate_sap_request_body_sources, SapRequestBodySources};

pub use sap_initial_request_sources::{generate_sap_first_request_sources, SapFirstRequestSources};
pub use sap_request_record::build_sap_first_request_raw_record;

mod sap_first_request_material;
pub use sap_first_request_material::{
    build_sap_request_component_data_block, compute_sap_first_request_trailer,
    derive_sap_request_component_data_mask, generate_sap_first_request_material,
    SapFirstRequestMaterial, SapFirstRequestSourcePolicy,
};

mod sap_request_encoding;
pub use sap_request_encoding::{
    build_sap_first_request_envelope, encode_sap_request_component_message,
    encrypt_sap_request_component_message, generate_sap_first_request_encoded_material,
    SapFirstRequestEncodedMaterial,
};

mod sap_setup_certificate;
pub use sap_setup_certificate::{
    verify_sap_setup_certificate_chain, SapCertificateTimePolicy, SapSetupCertificate,
    SapSetupCertificateError,
};

mod sap_setup_response;
pub use sap_setup_response::{decode_sap_setup_response, SapSetupSessionCandidate, SapSetupTicket};

mod sap_action_signature;
pub use sap_action_signature::{
    build_sap_action_fallback_component256, build_sap_action_fallback_signature_v3,
    compute_sap_action_signature_tag, derive_sap_action_base_table,
    derive_sap_action_base_table_length, derive_sap_action_byte_encoding_operands,
    derive_sap_action_descriptors, derive_sap_action_generic_word_operands,
    derive_sap_action_initial_byte_encoding_operands, derive_sap_action_initial_word_operands,
    derive_sap_action_metadata_record, derive_sap_action_raw_descriptors,
    derive_sap_action_second_word_operands, derive_sap_action_source_selector,
    derive_sap_action_specialized_source_selectors, derive_sap_action_substitution_base_table,
    encode_sap_action_consumer_table, encode_sap_action_metadata_component,
    encode_sap_action_payload_v3, encode_sap_action_signature_envelope,
    prepare_sap_action_signature_digest, recover_sap_action_key_from_initial_curves,
    recover_sap_action_signing_key, transform_sap_action_block, SapActionBaseTable,
    SapActionByteLookup,
};

mod account_authentication;
pub use account_authentication::{
    android_authenticate_endpoint_from_bag, android_authenticate_request,
    compose_android_hsa2_password, inspect_android_authenticate_response,
    signed_android_authenticate_request, AndroidAuthenticateParameters,
    AndroidAuthenticateResponseState, AndroidHsa2Password,
};

mod account_session;
pub use account_session::{
    extract_android_account_session_candidate, AndroidAccountMusicParameters,
    AndroidAccountSessionCandidate,
};

#[cfg(feature = "cookies")]
mod login_session;
#[cfg(feature = "cookies")]
pub use login_session::AndroidLoginSession;

#[cfg(feature = "native-account")]
mod native_account;
#[cfg(feature = "native-account")]
pub use native_account::{
    NativeAccountClient, NativeAccountConfiguration, NativeAudioAssets, NativeAuthenticationOutcome,
};

mod fps_certificate;
pub use fps_certificate::{
    apple_music_fps_certificate_profile, fps_profile_from_trusted_certificates,
    FpsCertificateProfile,
};
