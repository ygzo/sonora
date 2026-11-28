//! Authenticated native asset-discovery framing. Authorization generation is separate.
use super::{
    plist, url_bag::endpoint_from_bag, Error, Method, Request, SessionHeaders, MAX_RESPONSE_BYTES,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fmt;

/// Read the native asset endpoint from an already trusted account URL bag.
pub fn native_asset_endpoint_from_bag(bag: &[u8]) -> Result<String, Error> {
    let endpoint = endpoint_from_bag(bag, "subDownload")?;
    asset_origin(&endpoint)?;
    Ok(endpoint)
}

fn asset_origin(endpoint: &str) -> Result<(), Error> {
    super::anisette_provisioning::validate_endpoint(endpoint)?;
    if !endpoint.starts_with("https://play.itunes.apple.com/") {
        return Err(Error::InvalidInput("native asset origin"));
    }
    Ok(())
}

/// Manifest candidates from the requested purchase item. Their quality still
/// needs to be read from the playlists; array order does not establish quality.
pub struct NativeAssetManifestCandidates(Vec<String>);

impl NativeAssetManifestCandidates {
    pub fn urls(&self) -> &[String] {
        &self.0
    }
}

impl fmt::Debug for NativeAssetManifestCandidates {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeAssetManifestCandidates")
            .field("count", &self.0.len())
            .finish()
    }
}

/// An opaque account-state update returned alongside native metadata. Parsing
/// preserves the bytes; it does not authenticate, import or apply the update.
pub struct NativeAssetAccountUpdate {
    field: &'static str,
    bytes: Vec<u8>,
}

impl NativeAssetAccountUpdate {
    pub fn field(&self) -> &'static str {
        self.field
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl fmt::Debug for NativeAssetAccountUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeAssetAccountUpdate")
            .field("field", &self.field)
            .field("bytes", &"[redacted]")
            .finish()
    }
}

/// Metadata and pending account updates from the same successful response.
/// A caller that uses this interface owns preservation and authenticated import
/// of the updates. They must not be treated as already applied subscription state.
pub struct NativeAssetDiscoveryResponse {
    manifests: NativeAssetManifestCandidates,
    account_updates: Vec<NativeAssetAccountUpdate>,
}

impl NativeAssetDiscoveryResponse {
    pub fn manifests(&self) -> &NativeAssetManifestCandidates {
        &self.manifests
    }

    pub fn account_updates(&self) -> &[NativeAssetAccountUpdate] {
        &self.account_updates
    }
}

impl fmt::Debug for NativeAssetDiscoveryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeAssetDiscoveryResponse")
            .field("manifests", &self.manifests)
            .field("pending_account_updates", &self.account_updates.len())
            .finish()
    }
}

/// Decode the purchase-style response contract. HTTP success alone does not
/// establish API success. Account-state updates require a separate importer;
/// this metadata reader refuses them rather than silently losing that state.
pub fn parse_native_asset_manifest_candidates(
    input: &[u8],
    adam_id: &str,
) -> Result<NativeAssetManifestCandidates, Error> {
    Ok(parse_asset_response(input, adam_id, false)?.manifests)
}

/// Decode successful native metadata while retaining accompanying account
/// updates. This is for callers with a separate state-preservation/import path;
/// the metadata-only convenience parser continues to reject those responses.
pub fn parse_native_asset_discovery_response(
    input: &[u8],
    adam_id: &str,
) -> Result<NativeAssetDiscoveryResponse, Error> {
    parse_asset_response(input, adam_id, true)
}

pub(super) fn parse_native_item(
    input: &[u8],
    adam_id: &str,
    preserve_updates: bool,
) -> Result<
    (
        std::collections::BTreeMap<String, plist::Value>,
        Vec<NativeAssetAccountUpdate>,
    ),
    Error,
> {
    use plist::Value;
    let requested = adam_id
        .parse::<u64>()
        .ok()
        .filter(|&n| n > 0 && adam_id.len() <= 20 && adam_id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Error::InvalidInput("native asset adamId"))?;
    let mut fields = plist::dictionary(input)?;
    if matches!(fields.get("failureType"), Some(Value::String(v) | Value::Integer(v)) if v == "3058")
    {
        return Err(Error::AccountDeviceLimit);
    }
    match fields.get("cancel-purchase-batch") {
        Some(Value::Boolean(true)) => return Err(Error::ApiFailure),
        Some(Value::Boolean(false)) | None => (),
        _ => return Err(Error::InvalidInput("native asset cancellation")),
    }
    match fields.get("failureType") {
        Some(Value::String(v)) if v.is_empty() => (),
        Some(Value::String(v) | Value::Integer(v)) => {
            if v.parse::<i64>()
                .map_err(|_| Error::InvalidInput("native asset failureType"))?
                != 0
            {
                return Err(Error::ApiFailure);
            }
        }
        None => (),
        _ => return Err(Error::InvalidInput("native asset failureType")),
    }
    match fields.get("status") {
        Some(Value::String(v) | Value::Integer(v)) if v.parse::<i64>() == Ok(0) => (),
        Some(Value::String(v) | Value::Integer(v)) if v.parse::<i64>().is_ok() => {
            return Err(Error::ApiFailure);
        }
        None => (),
        _ => return Err(Error::InvalidInput("native asset status")),
    }
    let mut account_updates = Vec::new();
    for field in ["keybag", "subKeyBag", "sbKeyBag"] {
        if let Some(value) = fields.remove(field) {
            if !preserve_updates {
                return Err(Error::InvalidInput(
                    "native asset account state update unsupported",
                ));
            }
            let Value::Data(bytes) = value else {
                return Err(Error::InvalidInput("native asset account state update"));
            };
            if bytes.is_empty() {
                return Err(Error::InvalidInput("native asset account state update"));
            }
            account_updates.push(NativeAssetAccountUpdate { field, bytes });
        }
    }
    // The reference's first-value helper prioritizes items over songList.
    let Some(Value::Array(items)) = fields.remove("items").or_else(|| fields.remove("songList"))
    else {
        return Err(Error::MissingField("native asset items"));
    };
    let mut matched = None;
    for item in items {
        let Value::Dictionary(item) = item else {
            return Err(Error::InvalidInput("native asset item"));
        };
        let id = item
            .get("itemId")
            .or_else(|| item.get("item-id"))
            .or_else(|| item.get("songId"));
        let id = match id {
            Some(Value::String(v) | Value::Integer(v)) => v.parse::<u64>().ok(),
            _ => None,
        }
        .ok_or(Error::MissingField("native asset item identifier"))?;
        if id == requested && matched.replace(item).is_some() {
            return Err(Error::InvalidInput("ambiguous native asset item"));
        }
    }
    Ok((
        matched.ok_or(Error::MissingField("requested native asset item"))?,
        account_updates,
    ))
}

fn parse_asset_response(
    input: &[u8],
    adam_id: &str,
    preserve_updates: bool,
) -> Result<NativeAssetDiscoveryResponse, Error> {
    use plist::Value;
    let (item, account_updates) = parse_native_item(input, adam_id, preserve_updates)?;
    // In the live native response the master is a sibling of assets. Those
    // assets are AAC .m4p files. The SDK synthesizes a final PurchaseAsset from
    // hls-playlist-url; blindly reading assets/URL would select the wrong data.
    if let Some(value) = item.get("hls-playlist-url") {
        let Value::String(url) = value else {
            return Err(Error::InvalidInput("native HLS playlist URL"));
        };
        super::anisette_provisioning::validate_endpoint(url)?;
        return Ok(NativeAssetDiscoveryResponse {
            manifests: NativeAssetManifestCandidates(vec![url.clone()]),
            account_updates,
        });
    }
    let mut urls = Vec::new();
    let mut add = |asset: &std::collections::BTreeMap<String, Value>| -> Result<(), Error> {
        let Some(Value::String(url)) = asset.get("URL") else {
            return Err(Error::MissingField("native asset URL"));
        };
        super::anisette_provisioning::validate_endpoint(url)?;
        // Legacy asset records are candidates only if they name an HLS file.
        // Contents must still be parsed as a master by the playlist consumer.
        if url
            .split('?')
            .next()
            .is_some_and(|path| path.ends_with(".m3u8"))
            && !urls.contains(url)
        {
            urls.push(url.clone());
        }
        Ok(())
    };
    match item.get("assets") {
        Some(Value::Array(assets)) => {
            for asset in assets {
                let Value::Dictionary(asset) = asset else {
                    return Err(Error::InvalidInput("native asset"));
                };
                add(asset)?;
            }
        }
        None => add(&item)?,
        _ => return Err(Error::InvalidInput("native assets")),
    }
    if urls.is_empty() {
        return Err(Error::MissingField("native asset URL"));
    }
    Ok(NativeAssetDiscoveryResponse {
        manifests: NativeAssetManifestCandidates(urls),
        account_updates,
    })
}

/// Finalize the observed selector-302 subscription-sync profile with HMAC-SHA1.
///
/// The caller must construct the fresh 688-byte body and supply its matching
/// logical twenty-byte key. This implements only the measured final operation;
/// it does not generate those inputs, establish entitlement, or send a request.
/// Internal reference-client byte encodings are not part of this interface.
pub fn finalize_native_subscription_sync(body: &[u8; 688], key: &[u8; 20]) -> [u8; 708] {
    let mut result = [0u8; 708];
    result[..688].copy_from_slice(body);
    result[688..].copy_from_slice(&super::message_authentication::hmac_sha1(body, key));
    result
}

/// Append the MAC to an account-dependent subscription-sync body.
/// The body includes its sixteen-byte header and a nonempty whole-block payload.
/// This checks framing only; fresh account data and entitlement remain separate.
pub fn finalize_native_subscription_message(body: &[u8], key: &[u8; 20]) -> Result<Vec<u8>, Error> {
    if body.len() <= 16 || body.len() % 16 != 0 {
        return Err(Error::InvalidInput("native subscription body length"));
    }
    if body.len() > MAX_RESPONSE_BYTES - 20 {
        return Err(Error::ResponseTooLarge);
    }
    let mut result = Vec::with_capacity(body.len() + 20);
    result.extend_from_slice(body);
    result.extend_from_slice(&super::message_authentication::hmac_sha1(body, key));
    Ok(result)
}

/// Derive the observed subscription-sync MAC key from logical inputs.
///
/// The native message is profile bytes, device GUID F1, the big-endian DSID,
/// then twelve header bytes. The profile and header must come from the matching
/// fresh proof construction; this function does not generate them or establish
/// entitlement. No native storage encoding or process address is needed.
pub fn derive_native_subscription_sync_mac_key(
    profile: &[u8; 4],
    device_f1: &[u8; 18],
    dsid: u64,
    header: &[u8; 12],
) -> [u8; 20] {
    use sha1::{Digest, Sha1};
    // Logical SHA-1 output remask, CoreFP build cc75fb416f3f...,
    // immutable image offset 0x101530 XOR 0x6d. See native-subscription-body-analysis.json.
    const MASK: [u8; 20] = [
        0x29, 0x8b, 0x81, 0xfb, 0xf2, 0x21, 0x8c, 0xfd, 0xf4, 0xda, 0xfd, 0x4f, 0x09, 0x99, 0x0e,
        0xa5, 0xc6, 0x7a, 0x26, 0xc1,
    ];
    let mut hash = Sha1::new();
    hash.update(profile);
    hash.update(device_f1);
    hash.update(dsid.to_be_bytes());
    hash.update(header);
    let mut key: [u8; 20] = hash.finalize().into();
    for (byte, mask) in key.iter_mut().zip(MASK) {
        *byte ^= mask;
    }
    key
}

/// Fresh account authorization must come from the matching subscription context.
/// These fields are not developer/music tokens or a simplified FPS exchange.
/// This builder does not generate, refresh, replay or establish acceptance of them.
pub struct NativeAssetRequestParameters<'a> {
    pub adam_id: &'a str,
    pub guid: &'a str,
    /// Omit when unavailable, as the SDK does. The observed authenticated
    /// metadata request succeeds with subscription sync and no keybag sync.
    pub keybag_sync: Option<&'a [u8]>,
    pub subscription_sync: &'a str,
    pub account_headers: &'a SessionHeaders,
}

impl fmt::Debug for NativeAssetRequestParameters<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NativeAssetRequestParameters([redacted])")
    }
}

/// Build the observed native XML subscription-asset lookup without sending HTTP.
/// No captured values are supplied as defaults. Successful serialization does not
/// establish authentication, entitlement, or that a manifest has been resolved.
pub fn native_asset_discovery_request(
    endpoint: &str,
    p: &NativeAssetRequestParameters<'_>,
) -> Result<Request, Error> {
    asset_origin(endpoint)?;
    if p.adam_id.is_empty()
        || p.adam_id.len() > 20
        || !p.adam_id.bytes().all(|b| b.is_ascii_digit())
        || p.adam_id.parse::<u64>().ok().filter(|&n| n > 0).is_none()
    {
        return Err(Error::InvalidInput("native asset adamId"));
    }
    if p.guid.is_empty() || p.guid.len() > 128 || !p.guid.chars().all(plist::xml_char) {
        return Err(Error::InvalidInput("native asset GUID"));
    }
    if p.keybag_sync
        .is_some_and(|v| v.is_empty() || v.len() > MAX_RESPONSE_BYTES / 8)
        || p.subscription_sync.is_empty()
        || p.subscription_sync.len() > MAX_RESPONSE_BYTES / 4
        || STANDARD
            .decode(p.subscription_sync)
            .ok()
            .filter(|v| !v.is_empty())
            .is_none()
    {
        return Err(Error::InvalidInput("native asset authorization"));
    }
    for required in [
        "X-Dsid",
        "X-Token",
        "X-Apple-Store-Front",
        "X-Apple-AMD",
        "X-Apple-AMD-M",
    ] {
        if !p
            .account_headers
            .as_slice()
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case(required) && !v.is_empty())
        {
            return Err(Error::InvalidInput("native asset account headers"));
        }
    }
    let mut headers = p.account_headers.as_slice().to_vec();
    headers.retain(|(k, _)| !k.eq_ignore_ascii_case("Content-Type"));
    headers.push(("Content-Type".into(), "application/x-apple-plist".into()));
    let guid = quick_xml::escape::escape(p.guid);
    let keybag = p.keybag_sync.map_or_else(String::new, |data| {
        format!("<key>kbsync</key><data>{}</data>", STANDARD.encode(data))
    });
    let subscription = quick_xml::escape::escape(p.subscription_sync);
    let body = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>guid</key><string>{guid}</string>{keybag}<key>price</key><string>0</string><key>pricingParameters</key><string>SUBS</string><key>productType</key><string>S</string><key>salableAdamId</key><string>{}</string><key>sbsync</key><string>{subscription}</string></dict></plist>", p.adam_id).into_bytes();
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    Ok(Request {
        method: Method::Post,
        url: endpoint.to_owned(),
        headers,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscription_mac_key_matches_two_synthetic_native_executions() {
        // Original native producer, isolated from the network, with only its
        // buffered 42-byte digest input replaced. These are not account values
        // or service-accepted proofs. Expected results are decoded native output.
        for (descending, expected) in [
            (
                false,
                [
                    0xef, 0xac, 0x45, 0xb2, 0x2c, 0xde, 0x98, 0x53, 0x8a, 0x02, 0xfa, 0x66, 0x34,
                    0xa9, 0x8a, 0xca, 0xc0, 0x67, 0x83, 0x79,
                ],
            ),
            (
                true,
                [
                    0x1d, 0x48, 0x24, 0xf4, 0x76, 0x46, 0x73, 0xe0, 0x79, 0x64, 0xf0, 0xac, 0xfa,
                    0x89, 0x2d, 0xfa, 0x6b, 0xb4, 0xf4, 0x9d,
                ],
            ),
        ] {
            let message: [u8; 42] =
                std::array::from_fn(|i| if descending { 255 - i as u8 } else { i as u8 });
            let result = derive_native_subscription_sync_mac_key(
                message[..4].try_into().unwrap(),
                message[4..22].try_into().unwrap(),
                u64::from_be_bytes(message[22..30].try_into().unwrap()),
                message[30..42].try_into().unwrap(),
            );
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn subscription_sync_finalizer_matches_synthetic_native_execution() {
        // Original CoreFP, network-isolated, with explicitly synthetic inputs.
        // Provenance: docs/native-authorization-offline-analysis.json.
        let body = std::array::from_fn(|i| (i % 251) as u8);
        let result = finalize_native_subscription_sync(&body, &[0x0b; 20]);
        assert_eq!(result[..688], body);
        assert_eq!(
            result[688..],
            [
                0x83, 0x34, 0xf4, 0xd1, 0xe6, 0x96, 0xb9, 0xc9, 0x22, 0xe2, 0xf9, 0x4d, 0x79, 0xa6,
                0x3a, 0x5e, 0xcf, 0x32, 0xff, 0xb9
            ],
        );
    }

    const ENDPOINT: &str =
        "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/subPlaybackDispatch";
    fn headers() -> SessionHeaders {
        SessionHeaders::new(
            [
                "X-Dsid",
                "X-Token",
                "X-Apple-Store-Front",
                "X-Apple-AMD",
                "X-Apple-AMD-M",
            ]
            .into_iter()
            .map(|k| (k.into(), "synthetic-private-value".into()))
            .collect(),
        )
        .unwrap()
    }
    fn parameters(headers: &SessionHeaders) -> NativeAssetRequestParameters<'_> {
        NativeAssetRequestParameters {
            adam_id: "123",
            guid: "synthetic<&guid",
            keybag_sync: Some(&[1, 2, 3]),
            subscription_sync: "BAUG",
            account_headers: headers,
        }
    }
    #[test]
    fn observed_contract_preserves_plist_types_and_owned_content_type() {
        let mut h = headers().as_slice().to_vec();
        h.push(("content-type".into(), "incorrect".into()));
        let h = SessionHeaders::new(h).unwrap();
        let r = native_asset_discovery_request(ENDPOINT, &parameters(&h)).unwrap();
        assert_eq!(r.method, Method::Post);
        assert_eq!(
            r.headers
                .iter()
                .filter(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                .count(),
            1
        );
        assert_eq!(r.headers.last().unwrap().1, "application/x-apple-plist");
        let v = plist::dictionary(&r.body).unwrap();
        assert_eq!(v.len(), 7);
        assert!(matches!(v.get("kbsync"), Some(plist::Value::Data(v)) if v==&[1,2,3]));
        for (key, expected) in [
            ("guid", "synthetic<&guid"),
            ("price", "0"),
            ("pricingParameters", "SUBS"),
            ("productType", "S"),
            ("salableAdamId", "123"),
            ("sbsync", "BAUG"),
        ] {
            assert!(matches!(v.get(key), Some(plist::Value::String(v)) if v==expected));
        }
    }
    #[test]
    fn absent_or_malformed_authorization_is_not_fabricated() {
        let h = headers();
        let mut p = parameters(&h);
        p.keybag_sync = Some(&[]);
        assert!(native_asset_discovery_request(ENDPOINT, &p).is_err());
        p.keybag_sync = Some(&[1]);
        for s in ["", "not base64!", "BAUG\r\n"] {
            p.subscription_sync = s;
            assert!(native_asset_discovery_request(ENDPOINT, &p).is_err());
        }
        let empty = SessionHeaders::default();
        p = parameters(&empty);
        assert!(native_asset_discovery_request(ENDPOINT, &p).is_err());
    }
    #[test]
    fn unavailable_keybag_is_omitted_while_subscription_authorization_remains_required() {
        let h = headers();
        let mut p = parameters(&h);
        p.keybag_sync = None;
        let request = native_asset_discovery_request(ENDPOINT, &p).unwrap();
        let fields = plist::dictionary(&request.body).unwrap();
        assert!(!fields.contains_key("kbsync"));
        assert_eq!(fields.len(), 6);
        assert!(matches!(fields.get("sbsync"), Some(plist::Value::String(v)) if v=="BAUG"));
        for (name, value) in h.as_slice() {
            assert!(request.headers.contains(&(name.clone(), value.clone())));
        }
        p.subscription_sync = "";
        assert!(native_asset_discovery_request(ENDPOINT, &p).is_err());
        p.subscription_sync = "not base64!";
        assert!(native_asset_discovery_request(ENDPOINT, &p).is_err());
    }
    #[test]
    fn credentials_are_origin_bound_and_debug_redacted() {
        let h = headers();
        let p = parameters(&h);
        for endpoint in [
            "http://play.itunes.apple.com/a",
            "https://play.itunes.apple.com.evil.test/a",
            "https://example.test/a",
            "https://user@play.itunes.apple.com/a",
        ] {
            assert!(native_asset_discovery_request(endpoint, &p).is_err());
        }
        let r = native_asset_discovery_request(ENDPOINT, &p).unwrap();
        for text in [format!("{p:?}"), format!("{r:?}")] {
            for private in ["synthetic-private-value", "synthetic<&guid", "BAUG"] {
                assert!(!text.contains(private));
            }
        }
    }
    #[test]
    fn endpoint_requires_direct_trusted_bag_field() {
        let b = format!(
            "<plist><dict><key>subDownload</key><string>{ENDPOINT}</string></dict></plist>"
        );
        assert_eq!(
            native_asset_endpoint_from_bag(b.as_bytes()).unwrap(),
            ENDPOINT
        );
        let b=format!("<plist><dict><key>nested</key><dict><key>subDownload</key><string>{ENDPOINT}</string></dict></dict></plist>");
        assert!(native_asset_endpoint_from_bag(b.as_bytes()).is_err());
    }

    fn envelope(fields: &str) -> Vec<u8> {
        format!("<plist><dict>{fields}</dict></plist>").into_bytes()
    }

    #[test]
    fn observed_http_200_cancellation_is_not_asset_success() {
        // Sanitized live response: account cookies, headers and pings removed.
        let body = include_bytes!("fixtures/native-asset-token-rejection.plist");
        assert_eq!(
            parse_native_asset_manifest_candidates(body, "1730003791").unwrap_err(),
            Error::ApiFailure
        );
        // A URL elsewhere in an error dictionary cannot override cancellation.
        let body = envelope("<key>cancel-purchase-batch</key><true/><key>items</key><array><dict><key>itemId</key><integer>123</integer><key>URL</key><string>https://example.test/private.m3u8</string></dict></array>");
        assert_eq!(
            parse_native_asset_manifest_candidates(&body, "123").unwrap_err(),
            Error::ApiFailure
        );
        for failure in ["<integer>9</integer>", "<string>-1</string>"] {
            let body = envelope(&format!("<key>failureType</key>{failure}"));
            assert_eq!(
                parse_native_asset_manifest_candidates(&body, "123").unwrap_err(),
                Error::ApiFailure
            );
        }
    }

    #[test]
    fn device_limit_is_reported_before_generic_cancellation() {
        for code in ["<string>3058</string>", "<integer>3058</integer>"] {
            let body = envelope(&format!(
                "<key>failureType</key>{code}<key>cancel-purchase-batch</key><true/>"
            ));
            assert_eq!(
                parse_native_asset_manifest_candidates(&body, "123").unwrap_err(),
                Error::AccountDeviceLimit
            );
            assert_eq!(
                super::super::parse_native_download_assets(&body, "123").unwrap_err(),
                Error::AccountDeviceLimit
            );
        }
    }

    #[test]
    fn live_shape_prefers_sibling_hls_master_over_aac_files() {
        let body = include_bytes!("fixtures/native-asset-hls-success.plist");
        let candidates = parse_native_asset_manifest_candidates(body, "123").unwrap();
        assert_eq!(candidates.urls(), &["https://example.test/native.m3u8"]);
        for field in [
            "<key>cancel-purchase-batch</key><true/>",
            "<key>status</key><integer>7</integer>",
        ] {
            let body = envelope(&format!("{field}<key>songList</key><array><dict><key>songId</key><integer>123</integer><key>hls-playlist-url</key><string>https://example.test/native.m3u8</string></dict></array>"));
            assert_eq!(
                parse_native_asset_manifest_candidates(&body, "123").unwrap_err(),
                Error::ApiFailure
            );
        }
        for fields in [
            "<key>songList</key><array><dict><key>songId</key><integer>123</integer><key>assets</key><array><dict><key>URL</key><string>https://example.test/audio.m4p</string></dict></array></dict></array>",
            "<key>status</key><string>invalid</string>",
            "<key>songList</key><array><dict><key>songId</key><integer>123</integer><key>hls-playlist-url</key><true/></dict></array>",
        ] {
            assert!(parse_native_asset_manifest_candidates(&envelope(fields),"123").is_err());
        }
    }

    #[test]
    fn rust_only_response_preserves_pending_state_and_native_manifest() {
        let body = include_bytes!("fixtures/native-asset-hls-with-update.plist");
        let response = parse_native_asset_discovery_response(body, "123").unwrap();
        assert_eq!(
            response.manifests().urls(),
            &["https://example.test/native-private.m3u8"]
        );
        assert_eq!(response.account_updates().len(), 1);
        let update = &response.account_updates()[0];
        assert_eq!(update.field(), "subKeyBag");
        assert_eq!(update.bytes(), &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(!format!("{response:?} {update:?}").contains("private"));
        assert!(!format!("{update:?}").contains("1, 2, 3"));
        assert_eq!(
            parse_native_asset_manifest_candidates(body, "123").unwrap_err(),
            Error::InvalidInput("native asset account state update unsupported")
        );
        assert!(parse_native_asset_discovery_response(body, "456").is_err());
        let failed = String::from_utf8(body.to_vec())
            .unwrap()
            .replace("<integer>0</integer>", "<integer>7</integer>");
        assert_eq!(
            parse_native_asset_discovery_response(failed.as_bytes(), "123").unwrap_err(),
            Error::ApiFailure
        );
    }

    #[test]
    fn pending_updates_require_nonempty_plist_data_and_keep_each_field() {
        let base = include_str!("fixtures/native-asset-hls-success.plist");
        for data in ["<string>AQID</string>", "<data/>", "<integer>1</integer>"] {
            let body = base.replacen("<dict>", &format!("<dict><key>subKeyBag</key>{data}"), 1);
            assert_eq!(
                parse_native_asset_discovery_response(body.as_bytes(), "123").unwrap_err(),
                Error::InvalidInput("native asset account state update")
            );
        }
        let body = base.replacen(
            "<dict>",
            "<dict><key>keybag</key><data>AQ==</data><key>subKeyBag</key><data>Ag==</data><key>sbKeyBag</key><data>Aw==</data>",
            1,
        );
        let response = parse_native_asset_discovery_response(body.as_bytes(), "123").unwrap();
        let updates = response.account_updates();
        assert_eq!(updates.len(), 3);
        for ((name, value), update) in [("keybag", 1), ("subKeyBag", 2), ("sbKeyBag", 3)]
            .into_iter()
            .zip(updates)
        {
            assert_eq!(update.field(), name);
            assert_eq!(update.bytes(), &[value]);
        }
    }

    #[test]
    fn candidates_match_requested_item_and_redact_urls() {
        let body = envelope("<key>cancel-purchase-batch</key><false/><key>failureType</key><integer>0</integer><key>items</key><array><dict><key>itemId</key><integer>999</integer><key>URL</key><string>https://example.test/other.m3u8</string></dict><dict><key>item-id</key><string>123</string><key>assets</key><array><dict><key>URL</key><string>https://example.test/private-one.m3u8</string></dict><dict><key>URL</key><string>https://example.test/private-two.m3u8</string></dict></array></dict></array>");
        let c = parse_native_asset_manifest_candidates(&body, "123").unwrap();
        assert_eq!(
            c.urls(),
            &[
                "https://example.test/private-one.m3u8",
                "https://example.test/private-two.m3u8"
            ]
        );
        assert!(!format!("{c:?}").contains("private"));
        assert!(parse_native_asset_manifest_candidates(&body, "456").is_err());
        let body = envelope("<key>failureType</key><string/><key>songList</key><array><dict><key>songId</key><integer>123</integer><key>URL</key><string>https://example.test/legacy.m3u8</string></dict></array>");
        assert_eq!(
            parse_native_asset_manifest_candidates(&body, "123")
                .unwrap()
                .urls()
                .len(),
            1
        );
    }

    #[test]
    fn unsupported_state_and_malformed_or_ambiguous_items_fail_closed() {
        for key in ["keybag", "subKeyBag", "sbKeyBag"] {
            let body = envelope(&format!("<key>{key}</key><data/>"));
            assert_eq!(
                parse_native_asset_manifest_candidates(&body, "123").unwrap_err(),
                Error::InvalidInput("native asset account state update unsupported")
            );
        }
        for fields in [
            "<key>cancel-purchase-batch</key><string>false</string>",
            "<key>cancel-purchase-batch</key><true>bad</true>",
            "<key>failureType</key><string>invalid</string>",
            "<key>items</key><array/>",
            "<key>items</key><array><string>bad</string></array>",
            "<key>items</key><array><dict><key>itemId</key><integer>123</integer><key>assets</key><array/></dict></array>",
            "<key>items</key><array><dict><key>itemId</key><integer>123</integer></dict><dict><key>itemId</key><integer>123</integer></dict></array>",
            "<key>items</key><array/><key>songList</key><array><dict><key>songId</key><integer>123</integer><key>URL</key><string>https://example.test/legacy.m3u8</string></dict></array>",
        ] {
            assert!(parse_native_asset_manifest_candidates(&envelope(fields),"123").is_err());
        }
        for url in [
            "http://example.test/a",
            "https://user:secret@example.test/a",
            "file:///private/a",
        ] {
            let body=envelope(&format!("<key>items</key><array><dict><key>itemId</key><integer>123</integer><key>URL</key><string>{url}</string></dict></array>"));
            assert!(parse_native_asset_manifest_candidates(&body, "123").is_err());
        }
    }
}
