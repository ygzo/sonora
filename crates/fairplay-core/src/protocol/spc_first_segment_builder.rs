//! Source-owned first-segment fields with explicit, unverified request policy.
use super::{
    Error, KnownRecordExcessMode, SpcFirstSegment, SpcInitializationWords, SpcKnownRecord,
};

/// The16known fields supported by the currently recovered SDK profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum SpcFirstField {
    StableGlobal,
    ArSeed,
    AssetId,
    Transaction,
    VersionUsed,
    SupportedVersions,
    Lookup90ac,
    Field82c2,
    ReturnRequest,
    StreamingIndicator,
    FieldA8f4,
    PlaybackState,
    RequestedAuxiliary,
    Field7796,
    Capabilities,
    FieldD43f,
}
impl SpcFirstField {
    pub fn identifier(self) -> u64 {
        match self {
            Self::StableGlobal => super::FIELD_B18E_TAG,
            Self::ArSeed => super::spc::AR_SEED_TAG,
            Self::AssetId => 0x1bf7f53f5d5d5a1f,
            Self::Transaction => super::spc::TRANSACTION_ID_TAG,
            Self::VersionUsed => super::PROTOCOL_VERSION_USED_TAG,
            Self::SupportedVersions => super::PROTOCOL_VERSIONS_SUPPORTED_TAG,
            Self::Lookup90ac => super::FIELD_90AC_TAG,
            Self::Field82c2 => super::FIELD_82C2_TAG,
            Self::ReturnRequest => 0x19f9d4e5ab7609cb,
            Self::StreamingIndicator => super::spc::STREAMING_INDICATOR_TAG,
            Self::FieldA8f4 => super::FIELD_A8F4_TAG,
            Self::PlaybackState => super::spc::PLAYBACK_STATE_TAG,
            Self::RequestedAuxiliary => super::spc::REQUESTED_AUXILIARY_TAG,
            Self::Field7796 => super::FIELD_7796_TAG,
            Self::Capabilities => super::spc::CAPABILITIES_TAG,
            Self::FieldD43f => super::FIELD_D43F_TAG,
        }
    }
}

/// Explicit caller choices; no default policy or service-acceptance claim.
///
/// Each supported field must occur exactly once. Modes refer to the16positions,
/// not enum discriminants. Reference tags are specified by field identity so
/// reordering cannot silently select different known fields. Initialization
/// timing and coordinates are supplied separately by the caller.
pub struct SpcFirstSegmentPolicy {
    pub order: [SpcFirstField; 16],
    pub excess_modes: [KnownRecordExcessMode; 16],
    pub return_known_references: [SpcFirstField; 3],
}
impl SpcFirstSegmentPolicy {
    fn validate(&self) -> Result<(), Error> {
        let mut seen = 0u16;
        for field in self.order {
            let bit = 1u16 << field as u8;
            if seen & bit != 0 {
                return Err(Error::InvalidLength("duplicate SPC first-segment field"));
            }
            seen |= bit;
        }
        if seen != u16::MAX {
            return Err(Error::InvalidLength(
                "incomplete SPC first-segment field set",
            ));
        }
        let references = self.return_known_references;
        if references[0] == references[1]
            || references[0] == references[2]
            || references[1] == references[2]
        {
            return Err(Error::InvalidLength(
                "duplicate SPC return-request reference",
            ));
        }
        Ok(())
    }
}

impl super::spc::PreparedSpcRequest {
    /// Generate every known body from this prepared owner and explicit content
    /// inputs, then compose all gaps/padding and return-request references.
    ///
    /// `asset_id` is copied byte-for-byte, including any terminator chosen by
    /// the caller. `playback_state` is an explicit16-byte logical field. This
    /// function does not choose policy, initialize/reseed a word source, infer
    /// addresses, send HTTP, authenticate CKC or establish service acceptance.
    /// Body producers use the supported default SDK/stable-global profile.
    pub fn build_first_segment(
        &self,
        initialization: &SpcInitializationWords,
        coordinate: u32,
        asset_id: &[u8],
        playback_state: &[u8; 16],
        policy: &SpcFirstSegmentPolicy,
    ) -> Result<SpcFirstSegment, Error> {
        policy.validate()?;
        let field82 = self.field_82c2()?;
        let mut bodies: [Vec<u8>; 16] = std::array::from_fn(|_| Vec::new());
        use SpcFirstField as F;
        bodies[F::StableGlobal as usize] = super::stable_global_field_b18e().to_vec();
        bodies[F::ArSeed as usize] = self.ar_seed().to_vec();
        bodies[F::AssetId as usize] = asset_id.to_vec();
        bodies[F::Transaction as usize] = self.transaction_id().to_vec();
        bodies[F::VersionUsed as usize] = super::default_protocol_version_used().to_vec();
        bodies[F::SupportedVersions as usize] =
            super::default_protocol_versions_supported().to_vec();
        bodies[F::Lookup90ac as usize] = super::default_field_90ac().to_vec();
        bodies[F::Field82c2 as usize] = field82.to_vec();
        bodies[F::StreamingIndicator as usize] = self.streaming_indicator().to_vec();
        bodies[F::FieldA8f4 as usize] = super::default_field_a8f4().to_vec();
        bodies[F::PlaybackState as usize] = playback_state.to_vec();
        bodies[F::RequestedAuxiliary as usize] = self.requested_auxiliary().to_vec();
        bodies[F::Field7796 as usize] = self.field_7796().to_vec();
        bodies[F::Capabilities as usize] = super::spc::capabilities_for_default_profile().to_vec();
        bodies[F::FieldD43f as usize] = super::default_field_d43f().to_vec();
        let request_index = policy
            .order
            .iter()
            .position(|f| *f == F::ReturnRequest)
            .unwrap();
        let references = policy
            .return_known_references
            .map(|field| policy.order.iter().position(|f| *f == field).unwrap());
        // Up to5odd opaque references may exist. Their actual count determines
        // the declared size, which can alter subsequent layout/identifiers.
        // Rebuild to a stable size; reject a cycle rather than publish stale
        // references. No source words or prepared ownership are consumed here.
        let mut request_length = 64;
        let mut tried = 0u8;
        loop {
            let slot = (request_length - 24) / 8;
            if tried & (1u8 << slot) != 0 {
                return Err(Error::InvalidLength("SPC return-request layout cycle"));
            }
            tried |= 1u8 << slot;
            bodies[F::ReturnRequest as usize].resize(request_length, 0);
            let records = std::array::from_fn(|index| {
                let field = policy.order[index];
                SpcKnownRecord {
                    identifier: field.identifier(),
                    declared: &bodies[field as usize],
                    excess_mode: policy.excess_modes[index],
                }
            });
            let mut segment =
                super::assemble_spc_first_segment(initialization, coordinate, &records)?;
            let actual_length = segment.build_return_request_body(references)?.len();
            if actual_length == request_length {
                segment.bind_return_request(request_index, references)?;
                return Ok(segment);
            }
            if !(24..=64).contains(&actual_length) || (actual_length - 24) % 8 != 0 {
                return Err(Error::InvalidLength("SPC return-request reference count"));
            }
            request_length = actual_length;
        }
    }
}
