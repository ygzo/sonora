//! App-source simplified FairPlay HTTP framing. Cryptographic acceptance is separate.
use super::{Error, Method, Request, SessionHeaders, MAX_RESPONSE_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::fmt;

pub const SIMPLIFIED_FPS_URL: &str =
    "https://play.itunes.apple.com/WebObjects/MZPlay.woa/music/fps";

/// Build the app's simplified request. The caller attaches account context and
/// executes it separately; this neither signs in nor validates an SPC.
/// Offline is the literal string"true" when requested and otherwise omitted,
/// matching the app route. This is distinct from the nested streaming protocol
/// and from the web acquireWebPlaybackLicense endpoint.
pub fn simplified_fps_request(
    adam_id: &str,
    key_uri: &str,
    spc: &[u8],
    device_guid: &str,
    offline_slot: bool,
) -> Result<Request, Error> {
    if adam_id.is_empty() || !adam_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidInput("FPS adamId"));
    }
    if !key_uri.starts_with("skd://") || key_uri.len() <= 6 || key_uri.chars().any(char::is_control)
    {
        return Err(Error::InvalidInput("FPS key URI"));
    }
    if device_guid.is_empty() || device_guid.chars().any(char::is_control) {
        return Err(Error::InvalidInput("FPS device GUID"));
    }
    if spc.is_empty() || spc.len() > MAX_RESPONSE_BYTES / 2 {
        return Err(Error::InvalidInput("FPS SPC length"));
    }
    let mut value =
        json!({"guid":device_guid,"adamId":adam_id,"spc":STANDARD.encode(spc),"keyUri":key_uri});
    if offline_slot {
        value["offline"] = Value::String("true".into());
    }
    let body = value.to_string().into_bytes();
    if body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let headers = SessionHeaders::new(vec![("Content-Type".into(), "application/json".into())])?;
    Ok(Request {
        method: Method::Post,
        url: SIMPLIFIED_FPS_URL.into(),
        headers: headers.as_slice().to_vec(),
        body,
    })
}

/// Service status plus optional CKCbytes; neither implies cryptographic validity.
/// A successful status requires a nonempty strict-base64 CKC. Failed statuses
/// are retained for explicit caller handling, including the app's offline-slot
/// fallback(-1004); this parser never retries or treats failure as success.
pub struct SimplifiedFpsResponse {
    status: i64,
    ckc: Option<Vec<u8>>,
}
impl SimplifiedFpsResponse {
    pub fn status(&self) -> i64 {
        self.status
    }
    pub fn ckc(&self) -> Option<&[u8]> {
        self.ckc.as_deref()
    }
}
impl fmt::Debug for SimplifiedFpsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SimplifiedFpsResponse")
            .field("status", &self.status)
            .field("ckc", &"[redacted]")
            .finish()
    }
}
pub fn parse_simplified_fps_response(input: &[u8]) -> Result<SimplifiedFpsResponse, Error> {
    if input.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let root: Value =
        serde_json::from_slice(input).map_err(|_| Error::InvalidInput("FPS response JSON"))?;
    let status = root
        .get("status")
        .and_then(Value::as_i64)
        .ok_or(Error::MissingField("FPS status"))?;
    if status != 0 {
        return Ok(SimplifiedFpsResponse { status, ckc: None });
    }
    let encoded = root
        .get("ckc")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(Error::MissingField("FPS ckc"))?;
    let ckc = STANDARD
        .decode(encoded)
        .map_err(|_| Error::InvalidBase64("FPS ckc"))?;
    if ckc.is_empty() {
        return Err(Error::MissingField("FPS ckc"));
    }
    Ok(SimplifiedFpsResponse {
        status,
        ckc: Some(ckc),
    })
}
