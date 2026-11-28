//! Production URLBag request serialization and anonymous provisioning lookup.
//! Request-context signing, bag signature verification and cache policy are
//! separate dependencies; these helpers do not implement those native layers.
use super::{
    anisette_provisioning::validate_endpoint, plist, Error, Method, Request, SessionHeaders,
    ANONYMOUS_FINISH_PROVISIONING_URL_KEY,
};

/// Production endpoint selected by URLBagCacheKey::URL for bag type 0.
pub const ANDROID_URL_BAG_ENDPOINT: &str = "https://init.itunes.apple.com/bag.xml?ix=6";

/// Build the native production bag GET from explicit resolved context fields.
/// A nonzero DSID is appended to the query and replaces any supplied X-DSID
/// header, matching native setHeader behavior. Zero omits the query field and
/// preserves caller headers. Empty locale is omitted. Locale is restricted to
/// ASCII URL-unreserved bytes (at most 128) as local input validation, because
/// the native builder appends it without percent encoding.
///
/// This returns only the HTTP message. Native MachineData/Mescal processing,
/// action handling, signature validation, bag caching and sandbox HTTP behavior
/// are not implemented. Supply already resolved headers through `session`.
pub fn android_url_bag_request(
    account_dsid: i64,
    locale: &str,
    custom_bag: bool,
    session: &SessionHeaders,
) -> Result<Request, Error> {
    if locale.len() > 128
        || !locale
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
    {
        return Err(Error::InvalidInput("URLBag locale"));
    }
    let mut url = ANDROID_URL_BAG_ENDPOINT.to_owned();
    let mut headers = session.as_slice().to_vec();
    if account_dsid != 0 {
        let dsid = account_dsid.to_string();
        url.push_str("&dsid=");
        url.push_str(&dsid);
        headers.retain(|(name, _)| !name.eq_ignore_ascii_case("x-dsid"));
        headers.push(("X-DSID".into(), dsid));
    }
    if !locale.is_empty() {
        url.push_str("&locale=");
        url.push_str(locale);
    }
    if custom_bag {
        url.push_str("&custombag=true");
    }
    Ok(Request {
        method: Method::Get,
        url,
        headers,
        body: Vec::new(),
    })
}

/// Extract the direct CFString-equivalent anonymous finish endpoint from a
/// caller-supplied, trusted bag dictionary encoded as an XML plist. This is a
/// lookup plus local HTTPS validation, not verification of bag authenticity.
/// Nested lookalike keys and wrong types do not satisfy the lookup. The caller
/// must establish trust and apply transport origin policy before sending any
/// ADI-generated material to the returned endpoint.
pub fn anonymous_provisioning_endpoint_from_bag(input: &[u8]) -> Result<String, Error> {
    endpoint_from_bag(input, ANONYMOUS_FINISH_PROVISIONING_URL_KEY)
}

pub(super) fn endpoint_from_bag(input: &[u8], key: &'static str) -> Result<String, Error> {
    let fields = plist::dictionary(input)?;
    if fields.contains_key("failureType") {
        return Err(Error::ApiFailure);
    }
    let endpoint = match fields.get(key) {
        Some(plist::Value::String(value)) => value,
        _ => return Err(Error::MissingField(key)),
    };
    validate_endpoint(endpoint)?;
    Ok(endpoint.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bag(value: &str) -> Vec<u8> {
        format!("<plist><dict><key>amd-finish-provisioning</key>{value}</dict></plist>")
            .into_bytes()
    }
    #[test]
    fn production_request_matches_native_order_and_header_override() {
        let headers = SessionHeaders::new(vec![
            ("x-dsid".into(), "old".into()),
            ("User-Agent".into(), "synthetic".into()),
        ])
        .unwrap();
        let request = android_url_bag_request(123, "en_US", true, &headers).unwrap();
        assert_eq!(request.method, Method::Get);
        assert_eq!(
            request.url,
            "https://init.itunes.apple.com/bag.xml?ix=6&dsid=123&locale=en_US&custombag=true"
        );
        assert_eq!(
            request.headers,
            [
                ("User-Agent".into(), "synthetic".into()),
                ("X-DSID".into(), "123".into())
            ]
        );
        assert!(request.body.is_empty());
        assert!(!format!("{request:?}").contains("dsid=123"));
        assert!(!format!("{request:?}").contains("locale="));
        assert_eq!(headers.as_slice()[0].1, "old");
    }
    #[test]
    fn zero_account_and_empty_locale_omit_query_fields() {
        let headers = SessionHeaders::new(vec![("X-DSID".into(), "explicit".into())]).unwrap();
        let request = android_url_bag_request(0, "", false, &headers).unwrap();
        assert_eq!(request.url, ANDROID_URL_BAG_ENDPOINT);
        assert_eq!(request.headers, headers.as_slice());
        assert!(
            android_url_bag_request(i64::MIN, "", false, &SessionHeaders::default())
                .unwrap()
                .url
                .ends_with("&dsid=-9223372036854775808")
        );
    }
    #[test]
    fn locale_validation_prevents_unescaped_query_injection() {
        for locale in [
            "en&dsid=1",
            "en#fragment",
            "en US",
            "en\r\n",
            "雪",
            "en%26",
            &"x".repeat(129),
        ] {
            assert!(android_url_bag_request(0, locale, false, &SessionHeaders::default()).is_err());
        }
    }
    #[test]
    fn endpoint_lookup_uses_independent_python_plist_fixture() {
        let endpoint = anonymous_provisioning_endpoint_from_bag(include_bytes!(
            "fixtures/anonymous_provisioning_bag.plist"
        ))
        .unwrap();
        assert_eq!(endpoint, "https://example.test/finish?a=1&b=2");
        let request = super::super::anonymous_provisioning_finish_request(
            &endpoint,
            Some(&[1, 2]),
            "synthetic",
            &SessionHeaders::default(),
        )
        .unwrap();
        assert_eq!(request.url, endpoint);
    }
    #[test]
    fn endpoint_lookup_requires_direct_string_and_https() {
        for value in ["<data>aHR0cHM6Ly9leGFtcGxlLnRlc3Q=</data>", "<string/>", "<string>http://example.test/finish</string>", "<dict><key>amd-finish-provisioning</key><string>https://example.test/finish</string></dict>", "<string>https://user@example.test/finish</string>"] {
            assert!(anonymous_provisioning_endpoint_from_bag(&bag(value)).is_err());
        }
        assert!(anonymous_provisioning_endpoint_from_bag(b"<plist><dict><key>x</key><dict><key>amd-finish-provisioning</key><string>https://example.test/finish</string></dict></dict></plist>").is_err());
    }
    #[test]
    fn endpoint_lookup_rejects_duplicate_keys_and_service_failure() {
        let xml = b"<plist><dict><key>amd-finish-provisioning</key><string>https://a.test</string><key>amd-finish-provisioning</key><string>https://b.test</string></dict></plist>";
        assert!(anonymous_provisioning_endpoint_from_bag(xml).is_err());
        assert_eq!(
            anonymous_provisioning_endpoint_from_bag(
                b"<plist><dict><key>failureType</key><string/></dict></plist>"
            ),
            Err(Error::ApiFailure)
        );
    }
}
