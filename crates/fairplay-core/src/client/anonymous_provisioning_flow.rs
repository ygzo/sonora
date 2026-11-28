//! One explicit anonymous provisioning exchange using portable ADI producers.
use super::{
    AdiProvisioningRandomGenerator, AdiProvisioningStartPrepared, AdiProvisioningStoredMaterial,
    AnisetteAction, AnisetteOperation, AnisetteVersion, Error, SessionHeaders, Transport,
};

/// Validate an anonymous SP challenge and retain freshly generated start material.
/// The device identity and entropy-backed generator belong to the caller.
/// This does not fetch a challenge, send a request or persist an account.
pub fn prepare_anonymous_provisioning_start(
    random: &mut AdiProvisioningRandomGenerator,
    identity: &[u8; 16],
    clock_seconds: u64,
    action: &AnisetteAction,
    reseed: Option<(&[u32; 5], u32)>,
) -> Result<AdiProvisioningStartPrepared, Error> {
    if action.version() != AnisetteVersion::Anonymous
        || action.operation() != Some(AnisetteOperation::Provision)
    {
        return Err(Error::InvalidInput("anonymous provisioning action"));
    }
    let data = action
        .expose_data()
        .ok_or(Error::MissingField("provisioning challenge"))?;
    super::prepare_adi_provisioning_start_from_challenge(
        random,
        identity,
        u64::MAX,
        clock_seconds,
        data,
        reseed,
    )
    .ok_or(Error::InvalidInput(
        "provisioning challenge or generator state",
    ))
}

/// Send one finish request and return checked initial storage, without retrying.
///
/// `endpoint` must come from a trusted production URLBag. The caller supplies
/// origin-appropriate headers and the device identifier associated with identity.
/// Any nonempty optional keybag is passed to `import_keybag` before finishing ADI;
/// its failure aborts. No keybag import implementation is provided by this helper.
/// `clock_seconds` is called after the response and keybag import so the binding
/// check uses current seconds rather than a pre-request timestamp. Persistence,
/// subsequent request signing and live endpoint acceptance remain separate.
pub fn complete_anonymous_provisioning(
    transport: &mut impl Transport,
    endpoint: &str,
    device_identifier: &str,
    session_headers: &SessionHeaders,
    prepared: AdiProvisioningStartPrepared,
    mut clock_seconds: impl FnMut() -> u32,
    mut import_keybag: impl FnMut(&[u8]) -> Result<(), Error>,
) -> Result<AdiProvisioningStoredMaterial, Error> {
    let (client_data, session) = prepared.into_parts();
    let request = super::anonymous_provisioning_finish_request(
        endpoint,
        Some(&client_data),
        device_identifier,
        session_headers,
    )?;
    let details = transport.execute_with_headers(&request)?;
    if let Some(action) =
        super::parse_anisette_action(&details.headers, AnisetteVersion::Anonymous)?
    {
        if let Some(operation) = action.operation() {
            return Err(Error::AnisetteRequired {
                version: AnisetteVersion::Anonymous,
                operation,
            });
        }
    }
    if details.response.status != 200 {
        return Err(Error::HttpStatus(details.response.status));
    }
    let response = super::parse_anonymous_provisioning_finish(&details.response.body)?;
    let key: &[u8; 16] = response
        .expose_transport_key()
        .try_into()
        .map_err(|_| Error::InvalidInput("provisioning transport key length"))?;
    if let Some(keybag) = response.expose_keybag().filter(|v| !v.is_empty()) {
        import_keybag(keybag)?;
    }
    session
        .finish_initial_service_response(response.expose_setting_info(), key, clock_seconds())
        .ok_or(Error::ApiFailure)
}

#[cfg(test)]
mod tests {
    use super::super::{parse_anisette_action, Request, Response, ResponseDetails};
    use super::*;
    struct Fake {
        status: u16,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
        calls: usize,
    }
    impl Transport for Fake {
        fn execute(&mut self, _: &Request) -> Result<Response, Error> {
            unreachable!()
        }
        fn execute_with_headers(&mut self, request: &Request) -> Result<ResponseDetails, Error> {
            self.calls += 1;
            assert_eq!(request.method, super::super::Method::Post);
            Ok(ResponseDetails {
                response: Response {
                    status: self.status,
                    body: self.body.clone(),
                },
                headers: self.headers.clone(),
            })
        }
    }
    fn action(version: AnisetteVersion, operation: &str, data: Option<&[u8]>) -> AnisetteAction {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let prefix = if version == AnisetteVersion::Anonymous {
            "X-Apple-AMD"
        } else {
            "X-Apple-MD"
        };
        let mut headers = vec![(format!("{prefix}-Action"), operation.into())];
        if let Some(data) = data {
            headers.push((format!("{prefix}-Data"), STANDARD.encode(data)));
        }
        parse_anisette_action(&headers, version).unwrap().unwrap()
    }
    fn prepared() -> AdiProvisioningStartPrepared {
        super::super::adi_provisioning_start_session::prepared_for_http_failure_tests()
    }
    #[test]
    fn wrong_actions_and_invalid_challenges_leave_generator_unchanged() {
        let mut random = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        let mut original = random.clone();
        for (version, op, data) in [
            (AnisetteVersion::Account, "SP", Some(&[0u8; 1][..])),
            (AnisetteVersion::Anonymous, "SM", None),
            (AnisetteVersion::Anonymous, "RP", None),
            (AnisetteVersion::Anonymous, "SP", None),
            (AnisetteVersion::Anonymous, "SP", Some(&[0u8; 1][..])),
        ] {
            assert!(prepare_anonymous_provisioning_start(
                &mut random,
                b"0123456789abcdef",
                1000,
                &action(version, op, data),
                None
            )
            .is_err());
        }
        assert_eq!(
            random.next_start_client_sources(None),
            original.next_start_client_sources(None)
        );
    }
    #[test]
    fn transport_status_and_new_challenge_abort_before_import_or_clock() {
        for (status, headers, expected) in [
            (503, vec![], Error::HttpStatus(503)),
            (
                200,
                vec![("X-Apple-AMD-Action".into(), "SP".into())],
                Error::AnisetteRequired {
                    version: AnisetteVersion::Anonymous,
                    operation: AnisetteOperation::Provision,
                },
            ),
        ] {
            let mut fake = Fake {
                status,
                headers,
                body: b"invalid plist".to_vec(),
                calls: 0,
            };
            let result = complete_anonymous_provisioning(
                &mut fake,
                "https://example.test/finish",
                "synthetic-device",
                &SessionHeaders::default(),
                prepared(),
                || panic!("clock called"),
                |_| panic!("keybag import called"),
            );
            assert_eq!(result.unwrap_err(), expected);
            assert_eq!(fake.calls, 1);
        }
    }
    #[test]
    fn failed_keybag_import_aborts_before_clock_and_adi_end() {
        let body=b"<plist><dict><key>settingInfo</key><string/><key>transportKey</key><string>AAAAAAAAAAAAAAAAAAAAAA==</string><key>keybag</key><data>AQID</data></dict></plist>".to_vec();
        let mut fake = Fake {
            status: 200,
            headers: vec![],
            body,
            calls: 0,
        };
        let mut imports = 0;
        let result = complete_anonymous_provisioning(
            &mut fake,
            "https://example.test/finish",
            "synthetic-device",
            &SessionHeaders::default(),
            prepared(),
            || panic!("clock called"),
            |data| {
                assert_eq!(data, &[1, 2, 3]);
                imports += 1;
                Err(Error::Transport)
            },
        );
        assert_eq!(result.unwrap_err(), Error::Transport);
        assert_eq!(imports, 1);
        assert_eq!(fake.calls, 1);
    }
    #[test]
    fn malformed_transport_key_does_not_trigger_keybag_import() {
        let body=b"<plist><dict><key>settingInfo</key><string/><key>transportKey</key><string>AQID</string><key>keybag</key><data>AQID</data></dict></plist>".to_vec();
        let mut fake = Fake {
            status: 200,
            headers: vec![],
            body,
            calls: 0,
        };
        let result = complete_anonymous_provisioning(
            &mut fake,
            "https://example.test/finish",
            "synthetic-device",
            &SessionHeaders::default(),
            prepared(),
            || panic!("clock called"),
            |_| panic!("keybag import called"),
        );
        assert_eq!(
            result.unwrap_err(),
            Error::InvalidInput("provisioning transport key length")
        );
        assert_eq!(fake.calls, 1);
    }
}
