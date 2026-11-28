//! XML-plist HTTP boundary of anonymous ADI provisioning. The caller must
//! supply the URLBag endpoint, device identifier and ADIProvisioningStart output.
//! This module neither generates ADI material nor commits provisioning state.
use super::plist::{xml_char, Value};
use super::{Error, Method, Request, SessionHeaders, MAX_RESPONSE_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fmt;

/// URLBag key used by the native anonymous provisioning request.
pub const ANONYMOUS_FINISH_PROVISIONING_URL_KEY: &str = "amd-finish-provisioning";

/// Build the HTTP portion of anonymous provisioning, using a trusted URLBag
/// result. `client_data` is the opaque ADIProvisioningStart output; `None`
/// omits the field, whereas `Some(&[])` emits an empty string. The identifier
/// is RequestContext's DeviceFPGUID, not the raw Android ID. Empty omits `guid`.
///
/// Session headers remain caller supplied. This does not start ADI, load the
/// URLBag, send HTTP, or establish a provisioned identity. NativeHttps's origin
/// allowlist still applies; this builder does not authorize additional origins.
pub fn anonymous_provisioning_finish_request(
    endpoint: &str,
    client_data: Option<&[u8]>,
    device_identifier: &str,
    session: &SessionHeaders,
) -> Result<Request, Error> {
    validate_endpoint(endpoint)?;
    if session
        .as_slice()
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
    {
        return Err(Error::InvalidInput("provisioning content-type header"));
    }
    // Conservative preflight bounds avoid allocating an oversized base64/XML body.
    if client_data.is_some_and(|v| v.len() > MAX_RESPONSE_BYTES / 2)
        || device_identifier.len() > MAX_RESPONSE_BYTES / 6
    {
        return Err(Error::InvalidInput("provisioning request size"));
    }
    if !device_identifier.chars().all(xml_char) {
        return Err(Error::InvalidInput("provisioning device identifier"));
    }
    let mut body = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>");
    if let Some(data) = client_data {
        body.push_str("<key>clientData</key><string>");
        body.push_str(&STANDARD.encode(data));
        body.push_str("</string>");
    }
    if !device_identifier.is_empty() {
        body.push_str("<key>guid</key><string>");
        body.push_str(&quick_xml::escape::escape(device_identifier));
        body.push_str("</string>");
    }
    body.push_str("</dict></plist>");
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::InvalidInput("provisioning request size"));
    }
    let mut headers = session.as_slice().to_vec();
    headers.push(("Content-Type".into(), "application/x-apple-plist".into()));
    Ok(Request {
        method: Method::Post,
        url: endpoint.into(),
        headers,
        body: body.into_bytes(),
    })
}

pub(super) fn validate_endpoint(url: &str) -> Result<(), Error> {
    let bad = Error::InvalidInput("provisioning endpoint");
    if url.len() > 8192
        || !url.is_ascii()
        || url.bytes().any(|b| b <= 32 || b == 127)
        || url.contains(['#', '\\'])
    {
        return Err(bad);
    }
    let rest = url.strip_prefix("https://").ok_or(bad)?;
    let authority = rest.split(['/', '?']).next().ok_or(bad)?;
    let mut parts = authority.split(':');
    let host = parts.next().ok_or(bad)?;
    if host.is_empty()
        || host.len() > 253
        || !host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
    {
        return Err(bad);
    }
    if let Some(port) = parts.next() {
        if port.is_empty()
            || !port.bytes().all(|b| b.is_ascii_digit())
            || port.parse::<u16>().ok().filter(|n| *n != 0).is_none()
        {
            return Err(bad);
        }
    }
    if parts.next().is_some() {
        return Err(bad);
    }
    Ok(())
}

/// Opaque service outputs for ADIProvisioningEnd, plus an optional FairPlay
/// keybag. A nonempty keybag must be imported by the appropriate backend before
/// ending provisioning, as in the native sequence. Parsing is not provisioning
/// success. No keybag import, ADI execution or state persistence occurs here.
#[derive(Clone, PartialEq, Eq)]
pub struct AnonymousProvisioningFinish {
    setting_info: Vec<u8>,
    transport_key: Vec<u8>,
    keybag: Option<Vec<u8>>,
}
impl AnonymousProvisioningFinish {
    pub fn expose_setting_info(&self) -> &[u8] {
        &self.setting_info
    }
    pub fn expose_transport_key(&self) -> &[u8] {
        &self.transport_key
    }
    pub fn expose_keybag(&self) -> Option<&[u8]> {
        self.keybag.as_deref()
    }
}
impl fmt::Debug for AnonymousProvisioningFinish {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnonymousProvisioningFinish([redacted])")
    }
}

/// Parse an XML property-list response. Required fields are base64 strings;
/// empty strings count as present, matching native typed dictionary lookup.
/// Optional `keybag` is accepted only as plist data; other types are ignored.
///
/// Local validation rejects duplicate dictionary keys, unsupported plist tags,
/// excessive depth/nodes, invalid XML and malformed base64. Binary plists are
/// not supported. Whitespace is permitted in plist data, not base64 strings.
pub fn parse_anonymous_provisioning_finish(
    input: &[u8],
) -> Result<AnonymousProvisioningFinish, Error> {
    let fields = super::plist::dictionary(input)?;
    if fields.contains_key("failureType") {
        return Err(Error::ApiFailure);
    }
    let required = |name: &'static str| match fields.get(name) {
        Some(Value::String(value)) => STANDARD
            .decode(value)
            .map_err(|_| Error::InvalidBase64(name)),
        _ => Err(Error::MissingField(name)),
    };
    Ok(AnonymousProvisioningFinish {
        setting_info: required("settingInfo")?,
        transport_key: required("transportKey")?,
        keybag: match fields.get("keybag") {
            Some(Value::Data(bytes)) => Some(bytes.clone()),
            _ => None,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plist(fields: &str) -> Vec<u8> {
        format!("<plist version=\"1.0\"><dict>{fields}</dict></plist>").into_bytes()
    }
    const FIELDS: &str =
        "<key>settingInfo</key><string>AQID</string><key>transportKey</key><string>BAU=</string>";

    #[test]
    fn request_uses_strings_escapes_guid_and_omits_account_fields() {
        let request = anonymous_provisioning_finish_request(
            "https://example.test/finish?x=1",
            Some(&[0, 255]),
            "device<&\"'",
            &SessionHeaders::default(),
        )
        .unwrap();
        assert_eq!(request.method, Method::Post);
        assert_eq!(
            request.headers,
            [("Content-Type".into(), "application/x-apple-plist".into())]
        );
        let xml = String::from_utf8(request.body).unwrap();
        assert!(xml.contains("<key>clientData</key><string>AP8=</string>"));
        assert!(xml.contains("device&lt;&amp;&quot;&apos;"));
        for absent in ["<key>dsID</key>", "<key>kbsync</key>", "<data>"] {
            assert!(!xml.contains(absent));
        }
    }
    #[test]
    fn request_distinguishes_absent_from_empty_client_data() {
        for (data, present) in [(None, false), (Some(&[][..]), true)] {
            let r = anonymous_provisioning_finish_request(
                "https://example.test",
                data,
                "",
                &SessionHeaders::default(),
            )
            .unwrap();
            let xml = String::from_utf8(r.body).unwrap();
            assert_eq!(
                xml.contains("<key>clientData</key><string></string>"),
                present
            );
            assert!(!xml.contains("<key>guid</key>"));
        }
    }
    #[test]
    fn request_rejects_bad_urls_conflicting_headers_and_xml_controls() {
        for url in [
            "http://example.test",
            "https://user@example.test",
            "https://example.test#fragment",
            "https://example.test:0/",
            "https://example.test:65536",
            "https://a..test",
            "https://example.test\\evil",
            "https://example.test/\n",
        ] {
            assert!(anonymous_provisioning_finish_request(
                url,
                None,
                "",
                &SessionHeaders::default()
            )
            .is_err());
        }
        let headers = SessionHeaders::new(vec![("content-TYPE".into(), "x".into())]).unwrap();
        assert!(
            anonymous_provisioning_finish_request("https://example.test", None, "", &headers)
                .is_err()
        );
        assert!(anonymous_provisioning_finish_request(
            "https://example.test",
            None,
            "x\0",
            &SessionHeaders::default()
        )
        .is_err());
    }
    #[test]
    fn parses_independent_python_plist_fixture() {
        let output = parse_anonymous_provisioning_finish(include_bytes!(
            "fixtures/anonymous_provisioning_finish.plist"
        ))
        .unwrap();
        assert_eq!(output.expose_setting_info(), &[0, 1, 2, 250, 255]);
        assert_eq!(output.expose_transport_key(), &[16, 32, 48, 64]);
        assert_eq!(output.expose_keybag(), Some(&[0, 255, 17][..]));
        assert_eq!(
            format!("{output:?}"),
            "AnonymousProvisioningFinish([redacted])"
        );
    }
    #[test]
    fn response_preserves_empty_strings_and_ignores_wrong_keybag_type() {
        let output = parse_anonymous_provisioning_finish(&plist("<key>settingInfo</key><string/><key>transportKey</key><string></string><key>keybag</key><string>ignored</string>")).unwrap();
        assert!(output.expose_setting_info().is_empty());
        assert!(output.expose_transport_key().is_empty());
        assert_eq!(output.expose_keybag(), None);
        let output = parse_anonymous_provisioning_finish(&plist(&format!(
            "{FIELDS}<key>keybag</key><data> AP8=\n </data>"
        )))
        .unwrap();
        assert_eq!(output.expose_keybag(), Some(&[0, 255][..]));
    }
    #[test]
    fn response_rejects_wrong_required_types_and_bad_base64() {
        assert_eq!(
            parse_anonymous_provisioning_finish(&plist("<key>settingInfo</key><data>AQ==</data>")),
            Err(Error::MissingField("settingInfo"))
        );
        assert_eq!(
            parse_anonymous_provisioning_finish(&plist(
                "<key>settingInfo</key><string> A Q== </string>"
            )),
            Err(Error::InvalidBase64("settingInfo"))
        );
        assert_eq!(
            parse_anonymous_provisioning_finish(&plist("<key>failureType</key><string/>")),
            Err(Error::ApiFailure)
        );
    }
    #[test]
    fn response_rejects_duplicate_keys_truncation_and_nested_spoofing() {
        for fields in [
            format!("{FIELDS}<key>settingInfo</key><string/>"),
            "<key>x</key>".into(),
            "<key>x</key><dict><key>settingInfo</key><string>AQ==</string></dict>".into(),
        ] {
            assert!(parse_anonymous_provisioning_finish(&plist(&fields)).is_err());
        }
        let xml = plist(FIELDS);
        for end in 0..xml.len() {
            assert!(
                parse_anonymous_provisioning_finish(&xml[..end]).is_err(),
                "prefix {end}"
            );
        }
        let mut two = xml.clone();
        two.extend_from_slice(&xml);
        assert!(parse_anonymous_provisioning_finish(&two).is_err());
        assert!(parse_anonymous_provisioning_finish(&plist(&format!(
            "{FIELDS}<key>x</key><string>&#0;</string>"
        )))
        .is_err());
    }
    #[test]
    fn response_caps_depth_size_and_rejects_external_entities() {
        let deep = format!(
            "{FIELDS}<key>x</key>{}<string/>{}",
            "<array>".repeat(65),
            "</array>".repeat(65)
        );
        assert!(parse_anonymous_provisioning_finish(&plist(&deep)).is_err());
        assert_eq!(
            parse_anonymous_provisioning_finish(&vec![b' '; MAX_RESPONSE_BYTES + 1]),
            Err(Error::ResponseTooLarge)
        );
        let xml = format!("<!DOCTYPE plist [<!ENTITY x SYSTEM 'file:///etc/passwd'>]><plist><dict><key>settingInfo</key><string>&x;</string></dict></plist>");
        assert!(parse_anonymous_provisioning_finish(xml.as_bytes()).is_err());
    }
}
