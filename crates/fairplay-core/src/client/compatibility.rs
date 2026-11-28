use super::{check_api, json, storefronts::builtin_storefront, Error};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;

/// Map wrapper's numeric storefront (e.g. 143462-1,31) to a country code.
/// Two ASCII letters are accepted and lowercased. Unknown IDs stay unknown.
/// The numeric mapping is the wrapper snapshot, not a live service catalog.
pub fn normalize_storefront(raw: &str) -> Option<String> {
    // Native sign-in can return the single storefront in a parenthesized
    // collection representation, e.g. "( 143441-1,29 )". Keep the stored
    // response unchanged and normalize only for country-based web APIs.
    let raw = raw.trim();
    let raw = if raw.starts_with('(') {
        let inner = raw.strip_prefix('(')?.strip_suffix(')')?.trim();
        if inner
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b == b'(' || b == b')')
        {
            return None;
        }
        inner
    } else {
        raw
    };
    if raw.contains(['(', ')']) {
        return None;
    }
    if raw.len() == 2 && raw.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Some(raw.to_ascii_lowercase());
    }
    builtin_storefront(raw.split('-').next().unwrap_or("")).map(str::to_owned)
}

/// Reproduce wrapper's stable Android ID hash over the username's UTF-8 bytes.
/// Its offset constant is 1469598103934665603 (one digit shorter than standard
/// FNV-1a); preserving it is required for compatibility. No files are written.
pub fn android_id(username: &str) -> String {
    let mut hash = 1469598103934665603u64;
    for byte in username.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
    format!("{hash:016x}")
}

/// Reproduce wrapper's default device string from an explicit Android ID.
/// Use a persisted ID or `android_id(username)` as selected by the caller.
pub fn device_info(android_id: &str) -> Result<String, Error> {
    if android_id.len() != 16 || !android_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Error::InvalidInput("android_id"));
    }
    Ok(format!(
        "Music/5.0.2/Android/10/Pixel 8/7663314/en-US/en-US/{android_id}"
    ))
}

pub fn encode_base64(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}
pub fn decode_base64(input: &str) -> Result<Vec<u8>, Error> {
    STANDARD
        .decode(input)
        .map_err(|_| Error::InvalidBase64("input"))
}

/// Decode the app response's known fairplay-streaming-response /
/// streaming-keys[0] / ckc path. This is JSON/base64 parsing only; exchange
/// state, authenticated CKC processing and kdContext construction are separate.
pub fn ckc_from_fps_response(input: &[u8]) -> Result<Vec<u8>, Error> {
    let root = json(input)?;
    check_api(&root)?;
    let response = root
        .get("fairplay-streaming-response")
        .ok_or(Error::MissingField("fairplay-streaming-response"))?;
    check_api(response)?;
    let ckc = response
        .get("streaming-keys")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|key| key.get("ckc"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(Error::MissingField("streaming-keys[0].ckc"))?;
    STANDARD
        .decode(ckc)
        .map_err(|_| Error::InvalidBase64("ckc"))
}

#[cfg(test)]
mod native_storefront_tests {
    use super::normalize_storefront;
    #[test]
    fn native_single_storefront_collection_normalizes_without_guessing() {
        assert_eq!(
            normalize_storefront("( 143441-1,29 )").as_deref(),
            Some("us")
        );
        assert_eq!(normalize_storefront("143441-1,29").as_deref(), Some("us"));
        for bad in [
            "(143441-1,29",
            "143441-1,29)",
            "(143441-1,29 143444-1,29)",
            "((143441-1,29))",
        ] {
            assert!(normalize_storefront(bad).is_none(), "{bad}");
        }
    }
}
