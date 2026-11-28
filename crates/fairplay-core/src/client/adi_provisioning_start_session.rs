//! Owned logical material for the observed provisioning-start/end path.

use super::{
    assemble_adi_provisioning_start_working_input, derive_adi_provisioning_start_client_data,
    derive_adi_provisioning_start_retained_material,
    prepare_adi_provisioning_start_transform_input, transform_adi_provisioning_start_material,
    AdiProvisioningRandomGenerator,
};

/// Fresh logical inputs retained for the observed provisioning-end consumers.
///
/// This owns data rather than native object layouts, address masks or registry
/// handles. Checked response processing and file encoding use separate methods.
/// Keeping this value does not establish service acceptance.
pub struct AdiProvisioningSessionMaterial {
    payload: [u8; 240],
    material: [u8; 60],
    transform_source: [u8; 32],
    copied_source: [u8; 32],
    account_selector: u64,
}

impl core::fmt::Debug for AdiProvisioningSessionMaterial {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningSessionMaterial { .. }")
    }
}

impl AdiProvisioningSessionMaterial {
    pub fn payload(&self) -> &[u8; 240] {
        &self.payload
    }
    pub fn material(&self) -> &[u8; 60] {
        &self.material
    }
    /// Representation before the native address-dependent source32 mask.
    pub fn transform_source(&self) -> &[u8; 32] {
        &self.transform_source
    }
    pub fn copied_source(&self) -> &[u8; 32] {
        &self.copied_source
    }
    /// Transform explicit end-response fields using this session's retained payload.
    /// Enclosing integrity checks, metadata translation and persistence are separate.
    pub fn transform_service_response(
        &self,
        transport_key: &[u8; 16],
        header_span: &[u8; 16],
        cipher_payload: &[u8; 320],
    ) -> Option<[u8; 320]> {
        super::transform_adi_provisioning_service_response(
            &self.payload,
            transport_key,
            header_span,
            cipher_payload,
        )
    }

    /// Check the recovered intermediate fields against this session's copied32.
    /// Outer-envelope validation, persistence and completed provisioning are separate.
    pub fn check_service_response_fields(
        &self,
        result: &[u8; 320],
        clock_seconds: u32,
    ) -> Option<[u8; 272]> {
        super::check_adi_provisioning_service_result_fields(
            result,
            &self.copied_source,
            clock_seconds,
        )
    }

    /// Validate and process the supported response into owned initial storage fields.
    /// Checks the outer trailer, payload framing, session binding and local clock.
    /// No HTTP, keybag import, filesystem write or live acceptance occurs here.
    pub fn finish_initial_service_response(
        &self,
        setting_info: &[u8],
        transport_key: &[u8; 16],
        clock_seconds: u32,
    ) -> Option<super::AdiProvisioningStoredMaterial> {
        let response = super::parse_adi_initial_provisioning_service_response(setting_info)?;
        let result = self.transform_service_response(
            transport_key,
            response.header(),
            response.cipher_payload(),
        )?;
        let retained = self.check_service_response_fields(&result, clock_seconds)?;
        self.prepare_initial_stored_material(&retained)
    }

    /// Build the initial logical storage body from this session and retained result.
    /// Outer file encoding and completed provisioning are separate operations.
    pub fn prepare_initial_storage_body(&self, retained: &[u8; 272]) -> Option<[u8; 432]> {
        let derived = super::transform_adi_provisioning_start_material(&self.transform_source)?;
        Some(super::assemble_adi_initial_provisioning_storage_body(
            self.account_selector,
            &self.material,
            retained,
            &derived,
        ))
    }

    /// Own the checked initial storage fields produced by this session.
    /// Enclosing service checks and live provisioning acceptance are separate.
    pub fn prepare_initial_stored_material(
        &self,
        retained: &[u8; 272],
    ) -> Option<super::AdiProvisioningStoredMaterial> {
        super::AdiProvisioningStoredMaterial::from_logical_body(
            &self.prepare_initial_storage_body(retained)?,
        )
    }

    pub fn account_selector(&self) -> u64 {
        self.account_selector
    }
}

/// Complete client bytes together with owned logical material for later use.
pub struct AdiProvisioningStartPrepared {
    client_data: [u8; 260],
    working_input: [u8; 144],
    session: AdiProvisioningSessionMaterial,
}

impl core::fmt::Debug for AdiProvisioningStartPrepared {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningStartPrepared { .. }")
    }
}

impl AdiProvisioningStartPrepared {
    pub fn client_data(&self) -> &[u8; 260] {
        &self.client_data
    }
    pub fn working_input(&self) -> &[u8; 144] {
        &self.working_input
    }
    pub fn session_material(&self) -> &AdiProvisioningSessionMaterial {
        &self.session
    }
    pub fn into_parts(self) -> ([u8; 260], AdiProvisioningSessionMaterial) {
        (self.client_data, self.session)
    }
}

/// Prepare clientData and retain its freshly generated logical session fields.
///
/// Service fields are explicit inputs to the observed format, not an assertion
/// that a complete envelope has been authenticated. All six random spans share
/// at most one reseed packet. Generator changes commit only after every producer
/// succeeds. No native binary, runtime address, handle or account snapshot is
/// required. Session registration, provisioning end and persistence are separate.
pub fn prepare_adi_provisioning_start_with_session(
    random: &mut AdiProvisioningRandomGenerator,
    source16: &[u8; 16],
    selector: u64,
    clock_seconds: u64,
    payload: &[u8; 240],
    incoming_material: &[u8; 16],
    opaque_tail: &[u8; 52],
    reseed: Option<(&[u32; 5], u32)>,
) -> Option<AdiProvisioningStartPrepared> {
    let mut pending = random.clone();
    let (sources32, random20, client_sources) =
        pending.next_start_session_source_material(reseed)?;
    let transform_source = prepare_adi_provisioning_start_transform_input(&sources32[0])?;
    let transformed = transform_adi_provisioning_start_material(&transform_source)?;
    let material = derive_adi_provisioning_start_retained_material(source16, &random20)?;
    let working_input = assemble_adi_provisioning_start_working_input(
        &transformed,
        &sources32[1],
        &material,
        selector,
        clock_seconds,
    );
    let client_data = derive_adi_provisioning_start_client_data(
        payload,
        &working_input,
        &client_sources[1],
        incoming_material,
        opaque_tail,
    )?;
    let session = AdiProvisioningSessionMaterial {
        payload: *payload,
        material,
        transform_source,
        copied_source: sources32[1],
        account_selector: selector,
    };
    *random = pending;
    Some(AdiProvisioningStartPrepared {
        client_data,
        working_input,
        session,
    })
}

#[cfg(test)]
pub(super) fn prepared_for_http_failure_tests() -> AdiProvisioningStartPrepared {
    AdiProvisioningStartPrepared {
        client_data: [0; 260],
        working_input: [0; 144],
        session: AdiProvisioningSessionMaterial {
            payload: [0; 240],
            material: [0; 60],
            transform_source: [0; 32],
            copied_source: [0; 32],
            account_selector: u64::MAX,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_client_processing_preserves_generator() {
        let mut random = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        let mut expected = random.clone();
        assert!(prepare_adi_provisioning_start_with_session(
            &mut random,
            &[b'0'; 16],
            u64::MAX,
            1,
            &[0; 240],
            &[0; 16],
            &[0; 52],
            None,
        )
        .is_none());
        assert_eq!(random.next_source32(None), expected.next_source32(None));
        assert_eq!(
            random.remaining_words_before_reseed(),
            expected.remaining_words_before_reseed()
        );
    }

    #[test]
    fn debug_output_redacts_retained_material() {
        let session = AdiProvisioningSessionMaterial {
            payload: [42; 240],
            material: [43; 60],
            transform_source: [44; 32],
            copied_source: [45; 32],
            account_selector: u64::MAX,
        };
        assert_eq!(
            format!("{session:?}"),
            "AdiProvisioningSessionMaterial { .. }"
        );
        let prepared = AdiProvisioningStartPrepared {
            client_data: [46; 260],
            working_input: [47; 144],
            session,
        };
        assert_eq!(
            format!("{prepared:?}"),
            "AdiProvisioningStartPrepared { .. }"
        );
        let (client, session) = prepared.into_parts();
        assert_eq!(client, [46; 260]);
        assert_eq!(session.material(), &[43; 60]);
    }
}
