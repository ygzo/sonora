//! Owned fresh-login state, including transport HTTP cookies. No Android state.
use super::{
    AndroidAccountMusicParameters, AndroidAccountSessionCandidate, Error, ResponseDetails,
    SessionHeaders, MAX_RESPONSE_BYTES,
};
use cookie_store::CookieStore;
use std::fmt;
use url::Url;

/// Account material plus its cookie jar and returned storefront. Presence alone
/// is not proof of authentication; verify the resulting request at the service.
/// This is private plaintext persistence. Callers own secure/atomic file I/O.
/// Session cookies are deliberately retained across process reload, matching
/// this client's explicit saved-login lifecycle. Expired cookies are not sent.
pub struct AndroidLoginSession {
    account: AndroidAccountSessionCandidate,
    cookies: CookieStore,
    storefront: String,
}
impl fmt::Debug for AndroidLoginSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AndroidLoginSession([redacted])")
    }
}
fn https_url(value: &str) -> Result<Url, Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidInput("session HTTPS URL"))?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.port_or_known_default() != Some(443)
    {
        return Err(Error::InvalidInput("session HTTPS URL"));
    }
    Ok(url)
}
fn absorb(jar: &mut CookieStore, url: &str, headers: &[(String, String)]) -> Result<(), Error> {
    let url = https_url(url)?;
    let mut size = 0usize;
    for (k, v) in headers {
        size = size
            .checked_add(k.len())
            .and_then(|n| n.checked_add(v.len()))
            .ok_or(Error::ResponseTooLarge)?;
        if size > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        if k.eq_ignore_ascii_case("Set-Cookie") {
            if v.chars().any(|c| c.is_control()) {
                return Err(Error::InvalidInput("session cookie framing"));
            }
            // Invalid/unrelated-domain cookies are ignored as by an HTTP client.
            // Each duplicate Set-Cookie is processed separately, in wire order.
            let _ = jar.parse(v, &url);
        }
    }
    Ok(())
}
impl AndroidLoginSession {
    /// Import a caller-trusted login response with the exact request URL/GUID.
    /// HTTP Set-Cookie is retained in addition to the account fields; plist
    /// cookie actions are not an alternative source of the HTTP session jar.
    /// No network execution, automatic retries or account-activation claim.
    pub fn from_authenticate_response(
        response: &ResponseDetails,
        request_url: &str,
        guid: &str,
    ) -> Result<Option<Self>, Error> {
        let Some(account) = super::extract_android_account_session_candidate(response, guid)?
        else {
            return Ok(None);
        };
        let fields = super::plist::dictionary(&response.response.body)?;
        // The plist request header can echo the bootstrap region (including
        // CFArray description parentheses). The HTTP set header names the
        // account's actual region and takes precedence.
        let returned: Vec<_> = response
            .headers
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case("x-set-apple-store-front"))
            .map(|(_, value)| value.trim())
            .collect();
        if returned.windows(2).any(|pair| pair[0] != pair[1]) {
            return Err(Error::InvalidInput("conflicting account storefront"));
        }
        let storefront = returned
            .first()
            .map(|value| value.to_string())
            .or_else(|| match fields.get("headers") {
                Some(super::plist::Value::Dictionary(h)) => h.iter().find_map(|(k, v)| {
                    if k.eq_ignore_ascii_case("x-apple-request-store-front") {
                        if let super::plist::Value::String(s) = v {
                            return Some(s.clone());
                        }
                    }
                    None
                }),
                _ => None,
            })
            .ok_or(Error::MissingField("account storefront"))?;
        if storefront.trim().is_empty() {
            return Err(Error::InvalidInput("account storefront"));
        }
        SessionHeaders::new(vec![("X-Apple-Store-Front".into(), storefront.clone())])?;
        let mut cookies = CookieStore::default();
        absorb(&mut cookies, request_url, &response.headers)?;
        Ok(Some(Self {
            account,
            cookies,
            storefront,
        }))
    }
    pub fn account(&self) -> &AndroidAccountSessionCandidate {
        &self.account
    }
    /// Exact storefront returned by the fresh account sign-in response.
    pub fn storefront(&self) -> &str {
        &self.storefront
    }
    /// Apply the URL bag's presentation suffix to the account region once.
    pub(crate) fn apply_storefront_suffix(&mut self, suffix: &str) -> Result<(), Error> {
        if !suffix.is_empty() && !self.storefront.ends_with(suffix) {
            self.storefront = super::resolve_storefront_header(&self.storefront, "", "", suffix)?;
        }
        Ok(())
    }
    /// Apply returned HTTP cookies after a caller-trusted request. The caller
    /// establishes URL/response provenance and persists the updated session.
    pub fn update_http_cookies(
        &mut self,
        request_url: &str,
        response: &ResponseDetails,
    ) -> Result<(), Error> {
        let mut cookies = self.cookies.clone();
        absorb(&mut cookies, request_url, &response.headers)?;
        self.cookies = cookies;
        Ok(())
    }
    /// Resolve cookies for one HTTPS URL using domain/path/secure/expiry rules.
    pub fn selected_cookie_header(&self, request_url: &str) -> Result<String, Error> {
        let url = https_url(request_url)?;
        let mut values: Vec<_> = self
            .cookies
            .get_request_values(&url)
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        values.sort();
        let value = values.join("; ");
        if value.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        SessionHeaders::new(vec![("Cookie".into(), value.clone())])?;
        Ok(value)
    }
    pub fn music_token_request(
        &self,
        assertion: &str,
        tcc_acceptance_ms: u64,
        machine_headers: &SessionHeaders,
        language: &str,
        user_agent: &str,
    ) -> Result<super::Request, Error> {
        let cookies = self.selected_cookie_header(
            "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/createMusicToken",
        )?;
        self.account
            .music_token_request(&AndroidAccountMusicParameters {
                assertion,
                storefront: &self.storefront,
                tcc_acceptance_ms,
                session_headers: machine_headers,
                selected_cookies: &cookies,
                language,
                user_agent,
            })
    }
    pub fn to_private_json(&self) -> Result<Vec<u8>, Error> {
        let mut cookies = Vec::new();
        cookie_store::serde::json::save_incl_expired_and_nonpersistent(&self.cookies, &mut cookies)
            .map_err(|_| Error::InvalidInput("session cookie serialization"))?;
        let account: serde_json::Value = serde_json::from_str(&self.account.to_private_json())
            .map_err(|_| Error::InvalidInput("session account JSON"))?;
        let cookies: serde_json::Value = serde_json::from_slice(&cookies)
            .map_err(|_| Error::InvalidInput("session cookie JSON"))?;
        let bytes = serde_json::to_vec(&serde_json::json!({"schema":1,"account":account,"storefront":self.storefront,"cookies":cookies})).map_err(|_| Error::InvalidInput("login session JSON"))?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        Ok(bytes)
    }
    pub fn from_private_json(input: &[u8], expected_guid: &str) -> Result<Self, Error> {
        if input.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        let v: serde_json::Value =
            serde_json::from_slice(input).map_err(|_| Error::InvalidInput("login session JSON"))?;
        if v.as_object().map(|o| o.len()) != Some(4) || v["schema"] != 1 {
            return Err(Error::InvalidInput("login session schema"));
        }
        let account = AndroidAccountSessionCandidate::from_private_json(
            v["account"].to_string().as_bytes(),
            expected_guid,
        )?;
        let storefront = v["storefront"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or(Error::InvalidInput("account storefront"))?
            .to_owned();
        SessionHeaders::new(vec![("X-Apple-Store-Front".into(), storefront.clone())])?;
        let cookie_bytes = v["cookies"].to_string();
        let cookies =
            cookie_store::serde::json::load(std::io::Cursor::new(cookie_bytes.as_bytes()))
                .map_err(|_| Error::InvalidInput("session cookie JSON"))?;
        Ok(Self {
            account,
            cookies,
            storefront,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const AUTH: &str = "https://auth.itunes.apple.com/auth/v1/native";
    const MUSIC: &str = "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/createMusicToken";
    fn response(cookies: &[&str]) -> ResponseDetails {
        let fixture = include_str!("fixtures/android_account_material.plist");
        let (prefix, tail) = fixture.rsplit_once("</dict>").unwrap();
        let body = format!("{prefix}<key>headers</key><dict><key>x-apple-request-store-front</key><string>143441-1,29</string></dict></dict>{tail}");
        ResponseDetails {
            response: super::super::Response {
                status: 200,
                body: body.into_bytes(),
            },
            headers: cookies
                .iter()
                .map(|v| ("Set-Cookie".into(), v.to_string()))
                .collect(),
        }
    }
    fn session(cookies: &[&str]) -> AndroidLoginSession {
        AndroidLoginSession::from_authenticate_response(&response(cookies), AUTH, "synthetic.guid")
            .unwrap()
            .unwrap()
    }
    #[test]
    fn account_region_overrides_echoed_request_region_and_survives_reload() {
        let mut response = response(&[]);
        response
            .headers
            .push(("X-Set-Apple-Store-Front".into(), "143480-2,31".into()));
        let mut login =
            AndroidLoginSession::from_authenticate_response(&response, AUTH, "synthetic.guid")
                .unwrap()
                .unwrap();
        assert_eq!(login.storefront(), "143480-2,31");
        login.apply_storefront_suffix(" t:music31").unwrap();
        login.apply_storefront_suffix(" t:music31").unwrap();
        assert_eq!(login.storefront(), "143480-2,31 t:music31");
        let reloaded = AndroidLoginSession::from_private_json(
            &login.to_private_json().unwrap(),
            "synthetic.guid",
        )
        .unwrap();
        assert_eq!(reloaded.storefront(), login.storefront());
    }
    #[test]
    fn conflicting_or_empty_returned_region_does_not_fall_back_to_bootstrap() {
        for values in [
            vec![""],
            vec!["143480-2,31", "143441-1,29"],
            vec!["143480\r\nInjected: yes"],
        ] {
            let mut response = response(&[]);
            for value in values {
                response
                    .headers
                    .push(("x-set-apple-store-front".into(), value.into()));
            }
            assert!(AndroidLoginSession::from_authenticate_response(
                &response,
                AUTH,
                "synthetic.guid"
            )
            .is_err());
        }
    }
    #[test]
    fn jar_selects_origin_path_secure_expiry_and_keeps_wire_replacement_order() {
        let s = session(&[
            "shared=old; Domain=.apple.com; Path=/; Secure; HttpOnly",
            "shared=new; Domain=.apple.com; Path=/; Secure; HttpOnly",
            "hostonly=private; Path=/",
            "pathonly=private; Domain=.apple.com; Path=/else",
            "stale=private; Domain=.apple.com; Path=/; Expires=Sat, 01 Jan 2000 00:00:00 GMT",
            "wrong=private; Domain=.example.com; Path=/",
        ]);
        assert_eq!(s.selected_cookie_header(MUSIC).unwrap(), "shared=new");
        assert_eq!(
            s.selected_cookie_header(AUTH).unwrap(),
            "hostonly=private; shared=new"
        );
        assert_eq!(
            s.selected_cookie_header("https://evilapple.com/").unwrap(),
            ""
        );
        assert!(s
            .selected_cookie_header("http://play.itunes.apple.com/")
            .is_err());
        assert!(!format!("{s:?}").contains("synthetic"));
    }
    #[test]
    fn persistent_and_session_cookies_survive_owned_reload_and_deletion() {
        let s = session(&[
            "session=private; Domain=.apple.com; Path=/; Secure",
            "persistent=private; Domain=.apple.com; Path=/; Max-Age=600",
        ]);
        let bytes = s.to_private_json().unwrap();
        let mut reloaded =
            AndroidLoginSession::from_private_json(&bytes, "synthetic.guid").unwrap();
        assert_eq!(
            reloaded.selected_cookie_header(MUSIC).unwrap(),
            "persistent=private; session=private"
        );
        reloaded
            .update_http_cookies(
                AUTH,
                &response(&["session=; Domain=.apple.com; Path=/; Max-Age=0"]),
            )
            .unwrap();
        assert_eq!(
            reloaded.selected_cookie_header(MUSIC).unwrap(),
            "persistent=private"
        );
        assert_eq!(
            s.selected_cookie_header(MUSIC).unwrap(),
            "persistent=private; session=private"
        );
        assert!(AndroidLoginSession::from_private_json(&bytes, "different.guid").is_err());
        let mut bad: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        bad["cookies"] = serde_json::json!({"unsupported":true});
        assert!(AndroidLoginSession::from_private_json(
            bad.to_string().as_bytes(),
            "synthetic.guid"
        )
        .is_err());
    }
    #[test]
    fn reloaded_session_builds_account_bound_request_without_caller_cookie_injection() {
        let s = session(&["ssl=private; Domain=.apple.com; Path=/; Secure"]);
        let s =
            AndroidLoginSession::from_private_json(&s.to_private_json().unwrap(), "synthetic.guid")
                .unwrap();
        let request = s
            .music_token_request(
                "fresh-developer",
                123,
                &SessionHeaders::default(),
                "en-US",
                "native-test",
            )
            .unwrap();
        for (key, value) in [
            ("Cookie", "ssl=private"),
            ("X-Token", "synthetic-xtoken"),
            ("X-Dsid", "1234567890123"),
            ("X-Apple-Store-Front", "143441-1,29"),
        ] {
            assert_eq!(
                request
                    .headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(key))
                    .unwrap()
                    .1,
                value
            );
        }
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&request.body).unwrap()["guid"],
            "synthetic.guid"
        );
    }
    #[test]
    fn challenge_and_bad_cookie_input_cannot_create_or_partially_mutate_session() {
        let mut r = response(&[]);
        r.response.status = 429;
        assert!(
            AndroidLoginSession::from_authenticate_response(&r, AUTH, "synthetic.guid").is_err()
        );
        let mut s = session(&["session=original; Domain=.apple.com; Path=/"]);
        let r = response(&[
            "session=changed; Domain=.apple.com; Path=/",
            "bad=x\r\nInjected: y",
        ]);
        assert!(s.update_http_cookies(AUTH, &r).is_err());
        assert_eq!(s.selected_cookie_header(MUSIC).unwrap(), "session=original");
    }
}
