//! Source-backed account material extraction and owned private persistence.
use super::{
    plist::{self, Value},
    Error, ResponseDetails, SessionHeaders, MAX_RESPONSE_BYTES,
};
use std::{collections::BTreeMap, fmt};
type Fields = BTreeMap<String, Value>;

/// Account material from a structurally checked create-account response profile.
/// Parsing/persistence does not prove credential freshness or endpoint acceptance.
/// The caller supplies the exact GUID used for the login exchange. No password,
/// original native object, runtime address or captured default is retained.
pub struct AndroidAccountSessionCandidate {
    dsid: i64,
    account_identifier: String,
    x_token: String,
    device_guid: String,
}
impl fmt::Debug for AndroidAccountSessionCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AndroidAccountSessionCandidate([redacted])")
    }
}
/// Inputs for an account-bound music token request. Cookies must already be
/// selected by the transport's cookie jar for this HTTPS endpoint, account and
/// current time. In particular, retain sign-in HTTP Set-Cookie state as well as
/// any plist cookie actions. No cookie values are inferred from token sizes.
pub struct AndroidAccountMusicParameters<'a> {
    pub assertion: &'a str,
    pub storefront: &'a str,
    pub tcc_acceptance_ms: u64,
    pub session_headers: &'a SessionHeaders,
    pub selected_cookies: &'a str,
    pub language: &'a str,
    pub user_agent: &'a str,
}
impl fmt::Debug for AndroidAccountMusicParameters<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AndroidAccountMusicParameters([redacted])")
    }
}
impl AndroidAccountSessionCandidate {
    fn checked(
        dsid: i64,
        account_identifier: String,
        x_token: String,
        device_guid: String,
    ) -> Result<Self, Error> {
        if dsid == 0
            || account_identifier.is_empty()
            || device_guid.is_empty()
            || [&account_identifier, &x_token, &device_guid]
                .iter()
                .any(|v| v.len() > MAX_RESPONSE_BYTES / 6 || v.chars().any(char::is_control))
            || x_token.is_empty()
        {
            return Err(Error::InvalidInput("account session material"));
        }
        SessionHeaders::new(vec![("X-Token".into(), x_token.clone())])?;
        Ok(Self {
            dsid,
            account_identifier,
            x_token,
            device_guid,
        })
    }
    pub fn dsid(&self) -> i64 {
        self.dsid
    }
    pub fn account_identifier(&self) -> &str {
        &self.account_identifier
    }
    pub fn device_guid(&self) -> &str {
        &self.device_guid
    }
    /// Expose the account authorization credential explicitly; Debug is redacted.
    pub fn expose_x_token(&self) -> &str {
        &self.x_token
    }
    /// Return only account DSID/XToken headers. Caller supplies origin-bound
    /// cookies, storefront, device configuration and any machine-data headers.
    pub fn account_headers(&self) -> SessionHeaders {
        SessionHeaders::new(vec![
            ("X-Dsid".into(), self.dsid.to_string()),
            ("X-Token".into(), self.x_token.clone()),
        ])
        .expect("checked account fields")
    }
    /// Build a music-token POST using this account's saved GUID, DSID and token.
    /// Cookie selection/expiry and HTTP execution remain transport responsibilities.
    /// A built request or parsed account does not establish live acceptance.
    pub fn music_token_request(
        &self,
        p: &AndroidAccountMusicParameters<'_>,
    ) -> Result<super::Request, Error> {
        if p.session_headers.as_slice().iter().any(|(k, _)| {
            ["X-Dsid", "X-Token", "Cookie"]
                .iter()
                .any(|name| k.eq_ignore_ascii_case(name))
        }) {
            return Err(Error::InvalidInput(
                "conflicting account authorization header",
            ));
        }
        let request = super::create_music_token_request(&super::MusicTokenParameters {
            guid: &self.device_guid,
            assertion: p.assertion,
            storefront_header: p.storefront,
            tcc_acceptance_ms: p.tcc_acceptance_ms,
            session_headers: p.session_headers,
        })?;
        super::apply_request_context_headers(
            &request,
            &super::RequestContextHeaders {
                origin: "https://play.itunes.apple.com",
                account_dsid: Some(self.dsid),
                preferred_dsid: None,
                account_token: &self.x_token,
                storefront: p.storefront,
                selected_cookies: p.selected_cookies,
                content_encoding: "",
                language: p.language,
                user_agent: p.user_agent,
            },
            Default::default(),
        )
    }
    /// Serialize owned account material, without passwords or Android layouts.
    /// This is a private plaintext format, not authentication/integrity proof.
    /// The caller owns file permissions, atomic writes and credential lifecycle.
    pub fn to_private_json(&self) -> String {
        serde_json::json!({"schema":1,"dsid":self.dsid,"account_identifier":self.account_identifier,
            "x_token":self.x_token,"device_guid":self.device_guid})
        .to_string()
    }
    /// Reload schema 1 and require the expected device GUID. Validation is not
    /// server authentication or tamper resistance; it catches accidental mixing.
    pub fn from_private_json(input: &[u8], expected_device_guid: &str) -> Result<Self, Error> {
        if input.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        let value: serde_json::Value = serde_json::from_slice(input)
            .map_err(|_| Error::InvalidInput("account session JSON"))?;
        let object = value
            .as_object()
            .ok_or(Error::InvalidInput("account session JSON"))?;
        if object.len() != 5
            || value["schema"] != 1
            || value["device_guid"].as_str() != Some(expected_device_guid)
        {
            return Err(Error::InvalidInput(
                "account session schema or device binding",
            ));
        }
        let text = |k: &str| {
            value[k]
                .as_str()
                .map(str::to_owned)
                .ok_or(Error::InvalidInput("account session field"))
        };
        Self::checked(
            value["dsid"]
                .as_i64()
                .ok_or(Error::InvalidInput("account DSID"))?,
            text("account_identifier")?,
            text("x_token")?,
            text("device_guid")?,
        )
    }
}
fn dictionary<'a>(fields: &'a Fields, key: &str) -> Option<&'a Fields> {
    match fields.get(key) {
        Some(Value::Dictionary(v)) => Some(v),
        _ => None,
    }
}
fn first_string(fields: &Fields, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| match fields.get(*key) {
        Some(Value::String(v)) if !v.is_empty() => Some(v.clone()),
        _ => None,
    })
}
fn dsid(fields: &Fields) -> Result<i64, Error> {
    match fields.get("dsPersonId") {
        None => Ok(0),
        Some(Value::String(v) | Value::Integer(v)) => v
            .trim()
            .parse()
            .map_err(|_| Error::InvalidInput("account DSID")),
        _ => Err(Error::InvalidInput("account DSID")),
    }
}

/// Extract a usable account-material candidate from a trusted HTTP-200 plist.
/// Native selection prefers top-level accountInfo, otherwise set-current-user's
/// accountInfo; appleId then accountName, dsPersonId in account/root/wrapper order,
/// and xToken then passwordToken at root followed by the selected wrapper.
/// A nonzero DSID and nonempty identifier are native account-construction gates.
/// This API additionally requires a usable nonempty XToken and valid GUID/header
/// framing, and uses strict decimal integer parsing rather than strtoull prefix
/// acceptance. It returns None for absent/unsupported account material or known
/// native failure dispositions. It neither performs protocol actions nor proves
/// authentication, and does not import address/profile/flags/cookies/storefront.
pub fn extract_android_account_session_candidate(
    response: &ResponseDetails,
    device_guid: &str,
) -> Result<Option<AndroidAccountSessionCandidate>, Error> {
    use super::AndroidAuthenticateResponseState::*;
    match super::inspect_android_authenticate_response(response)? {
        RateLimited { .. } => return Err(Error::HttpStatus(429)),
        Hsa2VerificationRequired => return Ok(None),
        ServiceDiagnostics {
            failure_type: Some(-5000 | -128 | 9008 | 9009),
            ..
        } => return Ok(None),
        _ => (),
    }
    let fields = plist::dictionary(&response.response.body)?;
    // A present top-level value suppresses fallback even if it is not a dict.
    let wrapper = if fields.contains_key("accountInfo") {
        None
    } else {
        dictionary(&fields, "set-current-user")
    };
    let account = if fields.contains_key("accountInfo") {
        dictionary(&fields, "accountInfo")
    } else {
        wrapper.and_then(|v| dictionary(v, "accountInfo"))
    };
    let Some(account) = account else {
        return Ok(None);
    };
    let Some(identifier) = first_string(account, &["appleId", "accountName"]) else {
        return Ok(None);
    };
    let mut id = dsid(account)?;
    if id == 0 {
        id = dsid(&fields)?;
    }
    if id == 0 {
        if let Some(wrapper) = wrapper {
            id = dsid(wrapper)?;
        }
    }
    if id == 0 {
        return Ok(None);
    }
    let token = first_string(&fields, &["xToken", "passwordToken"])
        .or_else(|| wrapper.and_then(|v| first_string(v, &["xToken", "passwordToken"])));
    let Some(token) = token else { return Ok(None) };
    Ok(Some(AndroidAccountSessionCandidate::checked(
        id,
        identifier,
        token,
        device_guid.to_owned(),
    )?))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn response(body: &[u8]) -> ResponseDetails {
        ResponseDetails {
            response: super::super::Response {
                status: 200,
                body: body.to_vec(),
            },
            headers: vec![],
        }
    }
    fn fixture() -> AndroidAccountSessionCandidate {
        extract_android_account_session_candidate(
            &response(include_bytes!("fixtures/android_account_material.plist")),
            "fresh.synthetic.guid",
        )
        .unwrap()
        .unwrap()
    }
    #[test]
    fn saved_account_music_request_keeps_cookie_and_account_authorization_together() {
        let account = fixture();
        let headers =
            SessionHeaders::new(vec![("X-Apple-AMD".into(), "fresh-machine".into())]).unwrap();
        let mut p = AndroidAccountMusicParameters {
            assertion: "fresh-developer",
            storefront: "143441-1,29",
            tcc_acceptance_ms: 123,
            session_headers: &headers,
            selected_cookies: "ssl=private-session",
            language: "en-US",
            user_agent: "native-test",
        };
        let request = account.music_token_request(&p).unwrap();
        for (k, v) in [
            ("X-Dsid", "1234567890123"),
            ("X-Token", "synthetic-xtoken"),
            ("Cookie", "ssl=private-session"),
            ("X-Apple-AMD", "fresh-machine"),
        ] {
            assert_eq!(
                request
                    .headers
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(k))
                    .unwrap()
                    .1,
                v
            );
        }
        let body: serde_json::Value = serde_json::from_slice(&request.body).unwrap();
        assert_eq!(body["guid"], account.device_guid());
        assert_eq!(body["assertion"], "fresh-developer");
        assert_eq!(body["tcc-acceptance-date"], "123");
        assert!(!format!("{p:?} {request:?}").contains("private-session"));
        p.selected_cookies = "session=x\r\nX-Evil: 1";
        assert!(account.music_token_request(&p).is_err());
        p.selected_cookies = "";
        for name in ["cookie", "x-token", "X-DSID"] {
            let conflicts =
                SessionHeaders::new(vec![(name.into(), "other-account".into())]).unwrap();
            let conflict_parameters = AndroidAccountMusicParameters {
                session_headers: &conflicts,
                ..p
            };
            assert!(account.music_token_request(&conflict_parameters).is_err());
        }
    }
    #[test]
    fn independent_plist_account_profile_yields_exact_owned_material_and_headers() {
        let account = fixture();
        assert_eq!(account.dsid(), 1234567890123);
        assert_eq!(account.account_identifier(), "fixture@example.invalid");
        assert_eq!(account.expose_x_token(), "synthetic-xtoken");
        assert_eq!(
            account.account_headers().as_slice(),
            &[
                ("X-Dsid".into(), "1234567890123".into()),
                ("X-Token".into(), "synthetic-xtoken".into())
            ]
        );
        for value in [
            "1234567890123",
            "fixture@example.invalid",
            "synthetic-xtoken",
            "fresh.synthetic.guid",
        ] {
            assert!(!format!("{account:?}").contains(value));
        }
    }
    #[test]
    fn wrapper_and_empty_string_fallbacks_follow_native_priority() {
        let body=b"<plist><dict><key>set-current-user</key><dict><key>accountInfo</key><dict><key>appleId</key><string/><key>accountName</key><string>fallback-name</string><key>dsPersonId</key><integer>0</integer></dict><key>dsPersonId</key><string>44</string><key>passwordToken</key><string>nested-token</string></dict><key>xToken</key><string/></dict></plist>";
        let c = extract_android_account_session_candidate(&response(body), "g")
            .unwrap()
            .unwrap();
        assert_eq!(c.dsid(), 44);
        assert_eq!(c.account_identifier(), "fallback-name");
        assert_eq!(c.expose_x_token(), "nested-token");
        let top=b"<plist><dict><key>accountInfo</key><string>unsupported</string><key>set-current-user</key><dict><key>accountInfo</key><dict><key>appleId</key><string>x</string><key>dsPersonId</key><integer>8</integer></dict><key>xToken</key><string>t</string></dict></dict></plist>";
        assert!(
            extract_android_account_session_candidate(&response(top), "g")
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn absent_incomplete_or_known_failure_profiles_do_not_yield_account_material() {
        for body in [b"<plist><dict/></plist>".as_slice(),b"<plist><dict><key>accountInfo</key><dict><key>appleId</key><string>n</string><key>dsPersonId</key><integer>0</integer></dict><key>xToken</key><string>t</string></dict></plist>",b"<plist><dict><key>accountInfo</key><dict><key>appleId</key><string>n</string><key>dsPersonId</key><integer>8</integer></dict></dict></plist>"] {
            assert!(extract_android_account_session_candidate(&response(body),"g").unwrap().is_none());
        }
        let text=String::from_utf8(include_bytes!("fixtures/android_account_material.plist").to_vec()).unwrap().replacen("<dict>","<dict><key>failureType</key><integer>-5000</integer><key>errorCode</key><integer>-22947</integer>",1);
        assert!(
            extract_android_account_session_candidate(&response(text.as_bytes()), "g")
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn persistence_roundtrip_requires_matching_device_and_preserves_exact_token() {
        let a = fixture();
        let saved = a.to_private_json();
        let b =
            AndroidAccountSessionCandidate::from_private_json(saved.as_bytes(), a.device_guid())
                .unwrap();
        assert_eq!(
            a.account_headers().as_slice(),
            b.account_headers().as_slice()
        );
        assert_eq!(a.account_identifier(), b.account_identifier());
        assert!(AndroidAccountSessionCandidate::from_private_json(
            saved.as_bytes(),
            "wrong-device"
        )
        .is_err());
        assert!(!saved.contains("password"));
        for invalid in ["{}", "[]", "not json"] {
            assert!(
                AndroidAccountSessionCandidate::from_private_json(invalid.as_bytes(), "g").is_err()
            );
        }
        let mut value: serde_json::Value = serde_json::from_str(&saved).unwrap();
        value["schema"] = 2.into();
        assert!(AndroidAccountSessionCandidate::from_private_json(
            value.to_string().as_bytes(),
            a.device_guid()
        )
        .is_err());
    }
    #[test]
    fn numeric_bounds_header_framing_and_device_validation_are_stricter_local_checks() {
        let original =
            String::from_utf8(include_bytes!("fixtures/android_account_material.plist").to_vec())
                .unwrap();
        for value in ["9223372036854775808", "123junk"] {
            let body = original.replace("1234567890123", value);
            assert!(
                extract_android_account_session_candidate(&response(body.as_bytes()), "g").is_err()
            );
        }
        assert!(
            extract_android_account_session_candidate(&response(original.as_bytes()), "").is_err()
        );
        let body = original.replace("synthetic-xtoken", "bad&#10;injection");
        assert!(
            extract_android_account_session_candidate(&response(body.as_bytes()), "g").is_err()
        );
    }
    #[test]
    fn http_failure_and_provisioning_requirements_do_not_parse_account_fields() {
        let mut r = response(b"not a plist");
        r.response.status = 401;
        assert!(matches!(
            extract_android_account_session_candidate(&r, "g"),
            Err(Error::HttpStatus(401))
        ));
        r.response.status = 429;
        assert!(matches!(
            extract_android_account_session_candidate(&r, "g"),
            Err(Error::HttpStatus(429))
        ));
        r.response.status = 200;
        r.headers.push(("X-Apple-MD-Action".into(), "SP".into()));
        assert!(matches!(
            extract_android_account_session_candidate(&r, "g"),
            Err(Error::AnisetteRequired { .. })
        ));
    }
}
