//! Recovered credential POST construction; login response/actions remain separate.
use super::{
    anisette_provisioning::validate_endpoint, plist::xml_char, Error, Method, Request,
    SapSetupSessionCandidate, SessionHeaders, MAX_RESPONSE_BYTES,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fmt;

/// Explicit matching-device inputs to AuthenticateRequest::_makeMessage.
/// Empty credentials/GUID are omitted, as in the observed native builder.
/// Debug redacts credentials, GUID, endpoint and session headers.
pub struct AndroidAuthenticateParameters<'a> {
    pub endpoint: &'a str,
    pub user_name: &'a str,
    pub password: &'a str,
    pub guid: &'a str,
    pub attempt_number: i32,
    pub session_headers: &'a SessionHeaders,
}
impl fmt::Debug for AndroidAuthenticateParameters<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AndroidAuthenticateParameters([redacted])")
    }
}

/// Resolve authenticateAccount from a caller-trusted production XML URLBag.
/// Fetch the bag using the same Android User-Agent, language and storefront
/// context as sign-in; the service can select a different authentication route
/// for a generic client. Do not replace the returned endpoint with a guess.
/// HTTPS syntax validation does not establish bag authenticity or origin trust.
pub fn android_authenticate_endpoint_from_bag(input: &[u8]) -> Result<String, Error> {
    super::url_bag::endpoint_from_bag(input, "authenticateAccount")
}

/// Build the observed credential plist POST without sending, retrying or saving.
/// All fields are strings, including attempt, rmp and createSession. The caller
/// manages account/device identity, origin-appropriate headers, signing and 2FA.
/// XML-invalid characters and oversized input are stricter local API rejections.
pub fn android_authenticate_request(
    p: &AndroidAuthenticateParameters<'_>,
) -> Result<Request, Error> {
    validate_endpoint(p.endpoint)?;
    if p.session_headers
        .as_slice()
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("Content-Type"))
    {
        return Err(Error::InvalidInput("authentication content-type header"));
    }
    let values = [p.user_name, p.password, p.guid];
    if values
        .iter()
        .any(|v| v.len() > MAX_RESPONSE_BYTES / 6 || !v.chars().all(xml_char))
    {
        return Err(Error::InvalidInput("authentication plist field"));
    }
    let mut body =
        String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>");
    let mut field = |key: &str, value: &str| {
        body.push_str("<key>");
        body.push_str(key);
        body.push_str("</key><string>");
        body.push_str(&quick_xml::escape::escape(value));
        body.push_str("</string>");
    };
    field("attempt", &p.attempt_number.to_string());
    if !p.password.is_empty() {
        field("password", p.password);
    }
    if !p.user_name.is_empty() {
        field("appleId", p.user_name);
    }
    field("rmp", "0");
    field("createSession", "true");
    field("why", "signIn");
    if !p.guid.is_empty() {
        field("guid", p.guid);
    }
    body.push_str("</dict></plist>");
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::InvalidInput("authentication request size"));
    }
    let mut headers = p.session_headers.as_slice().to_vec();
    headers.push(("Content-Type".into(), "application/x-apple-plist".into()));
    Ok(Request {
        method: Method::Post,
        url: p.endpoint.into(),
        headers,
        body: body.into_bytes(),
    })
}

/// Sign the exact serialized credential body with a matching fresh SAP session.
/// The recovered URLBag/POST path signs body bytes, rather than the developer
/// endpoint's clientId string. No HTTP call, account creation, response parsing,
/// implicit login retry or credential persistence occurs here.
pub fn signed_android_authenticate_request(
    p: &AndroidAuthenticateParameters<'_>,
    session: &SapSetupSessionCandidate,
    retained_metadata: &[u8; 29],
    nonce: &[u8; 16],
) -> Result<Request, Error> {
    let mut request = android_authenticate_request(p)?;
    if request
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("X-Apple-ActionSignature"))
    {
        return Err(Error::InvalidInput("authentication signature header"));
    }
    let signature = session
        .build_fallback_action_signature(retained_metadata, nonce, &request.body)
        .ok_or(Error::InvalidInput("authentication signing session"))?;
    request
        .headers
        .push(("X-Apple-ActionSignature".into(), STANDARD.encode(signature)));
    Ok(request)
}

/// A bounded response observation, never an assertion of successful sign-in.
/// Native success depends on create-account protocol actions, still separate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidAuthenticateResponseState {
    RateLimited {
        retry_after_seconds: Option<u64>,
    },
    Hsa2VerificationRequired,
    ServiceDiagnostics {
        failure_type: Option<i64>,
        error_code: Option<i64>,
        status: Option<i64>,
    },
    Unclassified,
}

/// Password-plus-verification-code value for a confirmed native HSA2 challenge.
/// Debug is redacted; expose only for constructing the next credential request.
pub struct AndroidHsa2Password(String);
impl fmt::Debug for AndroidHsa2Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AndroidHsa2Password([redacted])")
    }
}
impl AndroidHsa2Password {
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// Compose the next request password only after an actual HSA2 response state.
/// The wrapper appends the verification code to the original password. This
/// API requires six ASCII digits and preserves the complete password, avoiding
/// the wrapper's fixed 64-byte temporary-buffer truncation. It does not modify
/// stored credentials, prompt, send or retry. No challenge or code is guessed.
pub fn compose_android_hsa2_password(
    state: AndroidAuthenticateResponseState,
    password: &str,
    code: &str,
) -> Result<AndroidHsa2Password, Error> {
    if state != AndroidAuthenticateResponseState::Hsa2VerificationRequired {
        return Err(Error::InvalidInput("HSA2 challenge state"));
    }
    if password.is_empty()
        || password.len() > MAX_RESPONSE_BYTES / 6
        || !password.chars().all(xml_char)
        || code.len() != 6
        || !code.bytes().all(|v| v.is_ascii_digit())
    {
        return Err(Error::InvalidInput("HSA2 password or verification code"));
    }
    let mut combined = String::with_capacity(password.len() + 6);
    combined.push_str(password);
    combined.push_str(code);
    Ok(AndroidHsa2Password(combined))
}

/// Inspect transport/provisioning requirements and native failure diagnostics.
/// HTTP 429 is handled before parsing its possibly non-plist body. Retry-After
/// supports one decimal seconds value; dates, duplicates and overflow remain
/// None. No automatic retry is performed. HSA2 recognition uses the recovered
/// exact pair failureType=-5000 and errorCode=-22947. Unclassified is not success.
pub fn inspect_android_authenticate_response(
    response: &super::ResponseDetails,
) -> Result<AndroidAuthenticateResponseState, Error> {
    use AndroidAuthenticateResponseState::*;
    if response.response.status == 429 {
        let values: Vec<_> = response
            .headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case("Retry-After"))
            .collect();
        let retry_after_seconds = if values.len() == 1 {
            let text = values[0].1.trim();
            if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) {
                text.parse().ok()
            } else {
                None
            }
        } else {
            None
        };
        return Ok(RateLimited {
            retry_after_seconds,
        });
    }
    for version in [
        super::AnisetteVersion::Anonymous,
        super::AnisetteVersion::Account,
    ] {
        if let Some(action) = super::parse_anisette_action(&response.headers, version)? {
            if let Some(operation) = action.operation() {
                return Err(Error::AnisetteRequired { version, operation });
            }
        }
    }
    if response.response.status != 200 {
        return Err(Error::HttpStatus(response.response.status));
    }
    let fields = super::plist::dictionary(&response.response.body)?;
    let number = |key: &str| -> Result<Option<i64>, Error> {
        match fields.get(key) {
            None => Ok(None),
            Some(super::plist::Value::String(v) | super::plist::Value::Integer(v)) => v
                .trim()
                .parse()
                .map(Some)
                .map_err(|_| Error::InvalidInput("authentication numeric response field")),
            _ => Err(Error::InvalidInput("authentication numeric response field")),
        }
    };
    let failure_type = number("failureType")?;
    let error_code = number("errorCode")?;
    let status = number("status")?;
    if failure_type == Some(-5000) && error_code == Some(-22947) {
        return Ok(Hsa2VerificationRequired);
    }
    if failure_type.is_some() || error_code.is_some() || status.is_some() {
        return Ok(ServiceDiagnostics {
            failure_type,
            error_code,
            status,
        });
    }
    Ok(Unclassified)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credential_post_matches_independent_python_plist_values_and_string_types() {
        let h = SessionHeaders::default();
        let p = AndroidAuthenticateParameters {
            endpoint: "https://auth.itunes.apple.com/auth/v1/native/fast",
            user_name: "synthetic<&>雪",
            password: " secret<&>\"' ",
            guid: "synthetic.device",
            attempt_number: -7,
            session_headers: &h,
        };
        let request = android_authenticate_request(&p).unwrap();
        let actual = super::super::plist::dictionary(&request.body).unwrap();
        let expected = super::super::plist::dictionary(include_bytes!(
            "fixtures/android_authenticate_request.plist"
        ))
        .unwrap();
        assert_eq!(actual.len(), expected.len());
        for (key, value) in expected {
            let super::super::plist::Value::String(value) = value else {
                panic!("fixture string type")
            };
            let Some(super::super::plist::Value::String(actual)) = actual.get(&key) else {
                panic!("request string type")
            };
            assert_eq!(actual, &value);
        }
        assert_eq!(request.method, Method::Post);
        assert_eq!(
            request.headers,
            vec![("Content-Type".into(), "application/x-apple-plist".into())]
        );
        assert!(!format!("{p:?}").contains("secret"));
        assert!(!format!("{request:?}").contains("secret"));
    }
    #[test]
    fn initial_request_omits_empty_credentials_and_guid() {
        let h = SessionHeaders::default();
        let p = AndroidAuthenticateParameters {
            endpoint: "https://auth.itunes.apple.com/",
            user_name: "",
            password: "",
            guid: "",
            attempt_number: 0,
            session_headers: &h,
        };
        let fields =
            super::super::plist::dictionary(&android_authenticate_request(&p).unwrap().body)
                .unwrap();
        assert_eq!(fields.len(), 4);
        assert!(!fields.contains_key("password"));
        assert!(!fields.contains_key("appleId"));
        assert!(!fields.contains_key("guid"));
    }
    #[test]
    fn rejects_invalid_endpoint_xml_framing_and_content_type_collision() {
        let h = SessionHeaders::default();
        let mut p = AndroidAuthenticateParameters {
            endpoint: "http://example.test/",
            user_name: "u",
            password: "p",
            guid: "g",
            attempt_number: 0,
            session_headers: &h,
        };
        assert!(android_authenticate_request(&p).is_err());
        p.endpoint = "https://example.test/";
        p.password = "bad\0secret";
        assert!(android_authenticate_request(&p).is_err());
        p.password = "p";
        let collision =
            SessionHeaders::new(vec![("content-type".into(), "custom".into())]).unwrap();
        p.session_headers = &collision;
        assert!(android_authenticate_request(&p).is_err());
    }
    #[test]
    fn authenticate_endpoint_lookup_requires_direct_trusted_bag_field() {
        assert_eq!(android_authenticate_endpoint_from_bag(b"<plist><dict><key>authenticateAccount</key><string>https://auth.itunes.apple.com/auth/v1/native/fast</string></dict></plist>").unwrap(),"https://auth.itunes.apple.com/auth/v1/native/fast");
        for b in [b"<plist><dict><key>nested</key><dict><key>authenticateAccount</key><string>https://auth.itunes.apple.com/</string></dict></dict></plist>".as_slice(),b"<plist><dict><key>authenticateAccount</key><string>http://example.test/</string></dict></plist>"] {assert!(android_authenticate_endpoint_from_bag(b).is_err());}
    }
    fn response(
        status: u16,
        body: &[u8],
        headers: Vec<(String, String)>,
    ) -> super::super::ResponseDetails {
        super::super::ResponseDetails {
            response: super::super::Response {
                status,
                body: body.to_vec(),
            },
            headers,
        }
    }
    #[test]
    fn hsa2_requires_exact_native_failure_pair_and_accepts_integer_or_string() {
        for tag in ["integer", "string"] {
            let body=format!("<plist><dict><key>failureType</key><{tag}>-5000</{tag}><key>errorCode</key><{tag}>-22947</{tag}></dict></plist>");
            assert_eq!(
                inspect_android_authenticate_response(&response(200, body.as_bytes(), vec![]))
                    .unwrap(),
                AndroidAuthenticateResponseState::Hsa2VerificationRequired
            );
        }
        assert!(matches!(inspect_android_authenticate_response(&response(200,b"<plist><dict><key>failureType</key><string>-5000</string><key>errorCode</key><integer>-1</integer></dict></plist>",vec![])).unwrap(),AndroidAuthenticateResponseState::ServiceDiagnostics{..}));
        assert_eq!(
            inspect_android_authenticate_response(&response(
                200,
                b"<plist><dict/></plist>",
                vec![]
            ))
            .unwrap(),
            AndroidAuthenticateResponseState::Unclassified
        );
    }
    #[test]
    fn throttle_does_not_parse_html_and_retry_interval_is_conservative() {
        use AndroidAuthenticateResponseState::RateLimited;
        for (values, expected) in [
            (vec!["19"], Some(19)),
            (vec!["+19"], None),
            (vec!["19", "20"], None),
            (vec!["18446744073709551616"], None),
            (vec!["Wed, 01 Jan 2030 00:00:00 GMT"], None),
        ] {
            let headers = values
                .into_iter()
                .map(|v| ("retry-after".into(), v.into()))
                .collect();
            assert_eq!(
                inspect_android_authenticate_response(&response(
                    429,
                    b"private unparsed HTML",
                    headers
                ))
                .unwrap(),
                RateLimited {
                    retry_after_seconds: expected
                }
            );
        }
    }
    #[test]
    fn provisioning_actions_precede_failure_plist_and_http_status_handling() {
        let details = response(
            200,
            b"not a plist",
            vec![("X-Apple-AMD-Action".into(), "SP".into())],
        );
        assert!(matches!(
            inspect_android_authenticate_response(&details),
            Err(Error::AnisetteRequired { .. })
        ));
        assert_eq!(
            inspect_android_authenticate_response(&response(401, b"private body", vec![])),
            Err(Error::HttpStatus(401))
        );
    }
    #[test]
    fn malformed_duplicate_and_wrong_type_failure_codes_are_rejected() {
        for body in [b"<plist><dict><key>failureType</key><integer>nonnumeric</integer></dict></plist>".as_slice(),b"<plist><dict><key>failureType</key><data>AQ==</data></dict></plist>",b"<plist><dict><key>failureType</key><integer>1</integer><key>failureType</key><integer>2</integer></dict></plist>"] {
            assert!(inspect_android_authenticate_response(&response(200,body,vec![])).is_err());
        }
    }
    #[test]
    fn hsa2_composition_requires_confirmed_challenge_and_keeps_full_password() {
        use AndroidAuthenticateResponseState::*;
        for state in [
            Unclassified,
            RateLimited {
                retry_after_seconds: Some(19),
            },
            ServiceDiagnostics {
                failure_type: Some(-5000),
                error_code: Some(-1),
                status: None,
            },
        ] {
            assert!(compose_android_hsa2_password(state, "synthetic-password", "123456").is_err());
        }
        let original = "synthetic<&>雪 ".repeat(8);
        let combined =
            compose_android_hsa2_password(Hsa2VerificationRequired, &original, "123456").unwrap();
        assert_eq!(combined.expose(), format!("{original}123456"));
        assert!(!format!("{combined:?}").contains("synthetic"));
        assert!(!format!("{combined:?}").contains("123456"));
        assert!(combined.expose().len() > 64);
    }
    #[test]
    fn hsa2_rejects_invalid_codes_without_exposing_values_in_errors() {
        for code in ["", "12345", "1234567", "12x456", "12345\n", "１２３４５６"] {
            let error = compose_android_hsa2_password(
                AndroidAuthenticateResponseState::Hsa2VerificationRequired,
                "private-password",
                code,
            )
            .err()
            .unwrap();
            assert!(!error.to_string().contains("private-password"));
        }
        assert!(compose_android_hsa2_password(
            AndroidAuthenticateResponseState::Hsa2VerificationRequired,
            "bad\0password",
            "123456"
        )
        .is_err());
    }
}
