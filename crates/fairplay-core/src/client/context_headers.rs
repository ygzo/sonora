//! Logical URLRequestAddHeaders boundary from libstoreservicescore.so.
//! Account/cookie retrieval and machine-data signatures are separate producers.
use super::{Error, Request, SessionHeaders};
use std::fmt;

/// Already-resolved RequestContext properties for one exact HTTPS origin.
/// Empty optional values reproduce the native no-write behavior. Cookies must
/// already be selected for the URL/account; this is not a cookie jar.
pub struct RequestContextHeaders<'a> {
    pub origin: &'a str,
    pub account_dsid: Option<i64>,
    pub preferred_dsid: Option<i64>,
    pub account_token: &'a str,
    pub storefront: &'a str,
    pub selected_cookies: &'a str,
    pub content_encoding: &'a str,
    pub language: &'a str,
    pub user_agent: &'a str,
}
impl fmt::Debug for RequestContextHeaders<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestContextHeaders")
            .field("origin", &self.origin)
            .field("values", &"[redacted]")
            .finish()
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct ContextHeaderOptions<'a> {
    pub skip_cookies: bool,
    /// Applied last, matching URLRequestAddHeaders's removal set.
    pub remove: &'a [&'a str],
}

fn origin(url: &str) -> Result<&str, Error> {
    let rest = url
        .strip_prefix("https://")
        .ok_or(Error::InvalidInput("context HTTPS origin"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty()
        || !authority
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b))
    {
        return Err(Error::InvalidInput("context HTTPS origin"));
    }
    Ok(&url[..8 + end])
}
fn set(headers: &mut Vec<(String, String)>, name: &str, value: &str) {
    if let Some((_, old)) = headers
        .iter_mut()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
    {
        *old = value.into();
    } else {
        headers.push((name.into(), value.into()));
    }
}

/// Apply the recovered header policy to a copy, leaving the original unchanged
/// on error. HTTPS and an exact origin match are mandatory here, even though
/// native code also has an HTTP path. Values are not derived or authenticated.
pub fn apply_request_context_headers(
    request: &Request,
    context: &RequestContextHeaders<'_>,
    options: ContextHeaderOptions<'_>,
) -> Result<Request, Error> {
    if origin(&request.url)? != context.origin || origin(context.origin)? != context.origin {
        return Err(Error::InvalidInput("context origin mismatch"));
    }
    // Validate framing, duplicate names and values before changing anything.
    SessionHeaders::new(request.headers.clone())?;
    let mut result = request.clone();
    let dsid = context
        .account_dsid
        .filter(|id| *id != 0)
        .or(context.preferred_dsid.filter(|id| *id != 0));
    if let Some(dsid) = dsid {
        set(&mut result.headers, "X-Dsid", &dsid.to_string());
    }
    if !options.skip_cookies && !context.selected_cookies.is_empty() {
        let existing = result
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("Cookie"))
            .map(|(_, value)| value.trim());
        let cookies = match existing {
            None => context.selected_cookies.into(),
            Some(existing) => format!("{existing}; {}", context.selected_cookies),
        };
        set(&mut result.headers, "Cookie", &cookies);
    }
    for (name, value) in [
        ("X-Apple-Store-Front", context.storefront),
        ("X-Token", context.account_token),
        ("Accept-Encoding", context.content_encoding),
        ("Accept-Language", context.language),
    ] {
        if !value.is_empty() {
            set(&mut result.headers, name, value);
        }
    }
    // Native always calls setHeader for User-Agent, including empty strings.
    set(&mut result.headers, "User-Agent", context.user_agent);
    // Validate before removal too: invalid values cannot hide in removal sets.
    SessionHeaders::new(result.headers.clone())?;
    for name in options.remove {
        SessionHeaders::new(vec![(name.to_string(), String::new())])?;
        result
            .headers
            .retain(|(key, _)| !key.eq_ignore_ascii_case(name));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Method;
    fn request() -> Request {
        Request {
            method: Method::Post,
            url: "https://play.itunes.apple.com/path?x=1".into(),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: b"{}".to_vec(),
        }
    }
    fn context() -> RequestContextHeaders<'static> {
        RequestContextHeaders {
            origin: "https://play.itunes.apple.com",
            account_dsid: Some(123),
            preferred_dsid: Some(456),
            account_token: "synthetic-token",
            storefront: "143462-1,31",
            selected_cookies: "session=synthetic",
            content_encoding: "gzip",
            language: "ja-JP",
            user_agent: "synthetic-agent",
        }
    }
    fn value<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
        request
            .headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
    #[test]
    fn recovered_header_names_and_values_are_applied_without_changing_payload() {
        let original = request();
        let output =
            apply_request_context_headers(&original, &context(), Default::default()).unwrap();
        for (name, expected) in [
            ("X-Dsid", "123"),
            ("X-Token", "synthetic-token"),
            ("X-Apple-Store-Front", "143462-1,31"),
            ("Cookie", "session=synthetic"),
            ("Accept-Encoding", "gzip"),
            ("Accept-Language", "ja-JP"),
            ("User-Agent", "synthetic-agent"),
        ] {
            assert_eq!(value(&output, name), Some(expected));
        }
        assert_eq!(output.body, original.body);
        assert_eq!(output.url, original.url);
        assert_eq!(original.headers.len(), 1);
    }
    #[test]
    fn dsid_falls_back_only_if_account_id_is_zero_or_missing() {
        for id in [None, Some(0)] {
            let mut c = context();
            c.account_dsid = id;
            assert_eq!(
                value(
                    &apply_request_context_headers(&request(), &c, Default::default()).unwrap(),
                    "X-Dsid"
                ),
                Some("456")
            );
        }
        let mut c = context();
        c.account_dsid = Some(0);
        c.preferred_dsid = Some(0);
        assert_eq!(
            value(
                &apply_request_context_headers(&request(), &c, Default::default()).unwrap(),
                "X-Dsid"
            ),
            None
        );
    }
    #[test]
    fn existing_cookie_is_trimmed_and_prepended_and_skip_keeps_it_unchanged() {
        let mut r = request();
        r.headers.push(("cookie".into(), "  old=1  ".into()));
        assert_eq!(
            value(
                &apply_request_context_headers(&r, &context(), Default::default()).unwrap(),
                "Cookie"
            ),
            Some("old=1; session=synthetic")
        );
        assert_eq!(
            value(
                &apply_request_context_headers(
                    &r,
                    &context(),
                    ContextHeaderOptions {
                        skip_cookies: true,
                        ..Default::default()
                    }
                )
                .unwrap(),
                "Cookie"
            ),
            Some("  old=1  ")
        );
        r.headers
            .retain(|(name, _)| !name.eq_ignore_ascii_case("Cookie"));
        r.headers.push(("Cookie".into(), "   ".into()));
        assert_eq!(
            value(
                &apply_request_context_headers(&r, &context(), Default::default()).unwrap(),
                "Cookie"
            ),
            Some("; session=synthetic")
        );
        let mut c = context();
        c.selected_cookies = "";
        assert_eq!(
            value(
                &apply_request_context_headers(&r, &c, Default::default()).unwrap(),
                "Cookie"
            ),
            Some("   ")
        );
    }
    #[test]
    fn empty_optional_values_do_not_erase_headers_but_useragent_is_always_written() {
        let mut r = request();
        r.headers.push(("x-token".into(), "old".into()));
        r.headers.push(("user-agent".into(), "old-agent".into()));
        let mut c = context();
        c.account_token = "";
        c.user_agent = "";
        let output = apply_request_context_headers(&r, &c, Default::default()).unwrap();
        assert_eq!(value(&output, "X-Token"), Some("old"));
        assert_eq!(value(&output, "User-Agent"), Some(""));
        assert_eq!(
            output
                .headers
                .iter()
                .filter(|(key, _)| key.eq_ignore_ascii_case("X-Token"))
                .count(),
            1
        );
    }
    #[test]
    fn removal_is_case_insensitive_and_runs_after_all_additions() {
        let output = apply_request_context_headers(
            &request(),
            &context(),
            ContextHeaderOptions {
                remove: &["x-token", "COOKIE", "user-agent"],
                ..Default::default()
            },
        )
        .unwrap();
        for name in ["X-Token", "Cookie", "User-Agent"] {
            assert_eq!(value(&output, name), None);
        }
        assert_eq!(value(&output, "X-Dsid"), Some("123"));
    }
    #[test]
    fn origins_are_bound_and_injection_is_rejected_atomically() {
        let original = request();
        for url in [
            "http://play.itunes.apple.com/path",
            "https://evil.test/path",
            "https://play.itunes.apple.com@evil.test/path",
        ] {
            let mut r = original.clone();
            r.url = url.into();
            assert!(apply_request_context_headers(&r, &context(), Default::default()).is_err());
        }
        let mut c = context();
        c.account_token = "x\r\nInjected: yes";
        assert!(apply_request_context_headers(&original, &c, Default::default()).is_err());
        assert_eq!(original.headers.len(), 1);
        let debug = format!("{c:?}");
        assert!(!debug.contains("Injected"));
        assert!(!debug.contains("123"));
    }
}
