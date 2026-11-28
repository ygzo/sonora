//! Native ports of the token HTTP operations in wrapper/lite/tokens.cpp.
//! Any headers/cookies added by Android RequestContext remain explicit inputs.
use super::{
    check_api, json, normalize_storefront, parse_anisette_action, AnisetteVersion, Error, Method,
    Request, Tokens, Transport, MAX_RESPONSE_BYTES,
};
use serde_json::json;
use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

/// Headers from an existing account request context, supplied by the caller.
/// This module neither acquires account cookies nor derives device signatures.
/// Debug output redacts header values. Names are case-insensitively unique.
#[derive(Clone, Default)]
pub struct SessionHeaders(Vec<(String, String)>);

fn header_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}
fn header_value(value: &str) -> bool {
    value.bytes().all(|b| (32..127).contains(&b))
}
fn token_value(value: &str, field: &'static str) -> Result<(), Error> {
    if value.is_empty() || !value.bytes().all(|b| (33..127).contains(&b)) {
        return Err(Error::InvalidInput(field));
    }
    Ok(())
}

impl SessionHeaders {
    pub fn new(headers: Vec<(String, String)>) -> Result<Self, Error> {
        for (i, (name, value)) in headers.iter().enumerate() {
            if !header_name(name) || !header_value(value) {
                return Err(Error::InvalidInput("session header"));
            }
            // Request framing/origin belongs to the transport, not session data.
            if [
                "host",
                "content-length",
                "transfer-encoding",
                "connection",
                "trailer",
                "upgrade",
            ]
            .iter()
            .any(|reserved| name.eq_ignore_ascii_case(reserved))
            {
                return Err(Error::InvalidInput("session framing header"));
            }
            if headers[..i]
                .iter()
                .any(|(other, _)| name.eq_ignore_ascii_case(other))
            {
                return Err(Error::InvalidInput("duplicate session header"));
            }
        }
        Ok(Self(headers))
    }
    pub fn as_slice(&self) -> &[(String, String)] {
        &self.0
    }
}
impl fmt::Debug for SessionHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionHeaders")
            .field("count", &self.0.len())
            .finish()
    }
}

/// The Android service token and the browser's scraped AMPWebPlay token are
/// different credentials. Debug redacts the value; reveal only when needed.
#[derive(Clone, PartialEq, Eq)]
pub struct AccountToken(String);
impl AccountToken {
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for AccountToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccountToken([redacted])")
    }
}

/// Parameters set by get_dev_token_impl. GET request parameters are serialized
/// as query fields; Android RequestContext's extra headers can be supplied.
pub fn android_developer_token_request(session: &SessionHeaders) -> Request {
    Request {
        method: Method::Get,
        url:
            "https://sf-api-token-service.itunes.apple.com/apiToken?clientId=musicAndroid&version=1"
                .into(),
        headers: session.0.clone(),
        body: vec![],
    }
}

// Process known header challenges before attempting JSON parsing, including
// HTTP 200 plist rejection bodies. Never execute provisioning/sync/reset here.
fn send_token(transport: &mut impl Transport, request: Request) -> Result<Vec<u8>, Error> {
    let detailed = transport.execute_with_headers(&request)?;
    let mut challenge = None;
    for version in [AnisetteVersion::Account, AnisetteVersion::Anonymous] {
        if let Some(action) = parse_anisette_action(&detailed.headers, version)? {
            if let Some(operation) = action.operation() {
                if challenge.is_some() {
                    return Err(Error::InvalidInput("ambiguous Anisette challenge"));
                }
                challenge = Some(Error::AnisetteRequired { version, operation });
            }
        }
    }
    if let Some(error) = challenge {
        return Err(error);
    }
    let response = detailed.response;
    if response.status != 200 {
        return Err(Error::HttpStatus(response.status));
    }
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    Ok(response.body)
}

fn parse_token(input: &[u8], field: &'static str) -> Result<AccountToken, Error> {
    let value = json(input)?;
    check_api(&value)?;
    let token = value
        .get(field)
        .and_then(|v| v.as_str())
        .ok_or(Error::MissingField(field))?;
    token_value(token, field)?;
    Ok(AccountToken(token.into()))
}
pub fn parse_android_developer_token(input: &[u8]) -> Result<AccountToken, Error> {
    parse_token(input, "token")
}
pub fn parse_music_user_token(input: &[u8]) -> Result<AccountToken, Error> {
    parse_token(input, "music_token")
}
pub fn fetch_android_developer_token(
    transport: &mut impl Transport,
    session: &SessionHeaders,
) -> Result<AccountToken, Error> {
    parse_android_developer_token(&send_token(
        transport,
        android_developer_token_request(session),
    )?)
}

/// Inputs previously obtained from DeviceGUID, RequestContext and the clock.
/// `storefront_header` is the exact raw X-Apple-Store-Front value for this
/// account (e.g. 143462-1,31), not a filesystem base directory.
pub struct MusicTokenParameters<'a> {
    pub guid: &'a str,
    pub assertion: &'a str,
    pub storefront_header: &'a str,
    pub tcc_acceptance_ms: u64,
    pub session_headers: &'a SessionHeaders,
}
impl fmt::Debug for MusicTokenParameters<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MusicTokenParameters")
            .field("guid", &"[redacted]")
            .field("assertion", &"[redacted]")
            .field("storefront_header", &"[redacted]")
            .field("tcc_acceptance_ms", &self.tcc_acceptance_ms)
            .field("session_headers", &self.session_headers)
            .finish()
    }
}

pub fn create_music_token_request(p: &MusicTokenParameters<'_>) -> Result<Request, Error> {
    token_value(p.assertion, "assertion")?;
    let headers = music_headers(p.guid, p.storefront_header, p.session_headers)?;
    Ok(Request {
        method: Method::Post,
        url: "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/createMusicToken".into(),
        headers,
        body: json!({"guid":p.guid,"assertion":p.assertion,
            "tcc-acceptance-date":p.tcc_acceptance_ms.to_string()})
        .to_string()
        .into_bytes(),
    })
}

fn music_headers(
    guid: &str,
    storefront: &str,
    session: &SessionHeaders,
) -> Result<Vec<(String, String)>, Error> {
    if guid.trim().is_empty() || guid.chars().any(char::is_control) {
        return Err(Error::InvalidInput("guid"));
    }
    if storefront.trim().is_empty() || !header_value(storefront) {
        return Err(Error::InvalidInput("storefront_header"));
    }
    let mut headers: Vec<(String, String)> = vec![
        (
            "Content-Type".into(),
            "application/json; charset=UTF-8".into(),
        ),
        ("Expect".into(), "".into()),
        (
            "X-Apple-Requesting-Bundle-Id".into(),
            "com.apple.android.music".into(),
        ),
        (
            "X-Apple-Requesting-Bundle-Version".into(),
            "Music/4.9 Android/10 model/Samsung S9 build/7663313 (dt:66)".into(),
        ),
        ("X-Apple-Store-Front".into(), storefront.into()),
    ];
    for (name, value) in &session.0 {
        if headers
            .iter()
            .any(|(other, _)| name.eq_ignore_ascii_case(other))
        {
            return Err(Error::InvalidInput("conflicting session header"));
        }
        headers.push((name.clone(), value.clone()));
    }
    Ok(headers)
}

pub fn create_music_user_token(
    transport: &mut impl Transport,
    p: &MusicTokenParameters<'_>,
) -> Result<AccountToken, Error> {
    parse_music_user_token(&send_token(transport, create_music_token_request(p)?)?)
}

/// Native HTTP half of refresh_tokens. GUID, raw account storefront and any
/// Android-added session headers must already be available. No disk writes or
/// implicit fallback to stale music tokens. Only returns after both succeed.
pub fn refresh_android_tokens(
    transport: &mut impl Transport,
    guid: &str,
    storefront_header: &str,
    tcc_acceptance_ms: u64,
    session: &AndroidTokenSession<'_>,
) -> Result<Tokens, Error> {
    refresh_android_tokens_with_cached_music(
        transport,
        guid,
        storefront_header,
        tcc_acceptance_ms,
        session,
        None,
    )
    .map(|result| result.tokens)
}

/// Provenance of the music credential returned by an explicit refresh attempt.
/// Cached credentials have not been checked for freshness or service validity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MusicTokenSource {
    Fresh,
    CachedAfterFailure(Error),
}

/// Both credentials plus explicit music-token provenance. Debug redacts tokens.
#[derive(Debug)]
pub struct AndroidTokenRefresh {
    pub tokens: Tokens,
    pub music_source: MusicTokenSource,
}

/// Port refresh_tokens' optional cached MUSIC_TOKEN recovery, without disk
/// writes. The cached token must belong to the same account/context; ownership
/// and freshness cannot be inferred from a token string. None preserves strict
/// behavior. Invalid inputs and developer-token failures never use the cache.
/// A failed music request is returned in provenance when fallback is used.
pub fn refresh_android_tokens_with_cached_music(
    transport: &mut impl Transport,
    guid: &str,
    storefront_header: &str,
    tcc_acceptance_ms: u64,
    session: &AndroidTokenSession<'_>,
    cached_music_token: Option<&str>,
) -> Result<AndroidTokenRefresh, Error> {
    let region =
        normalize_storefront(storefront_header).ok_or(Error::InvalidInput("storefront_header"))?;
    music_headers(guid, storefront_header, session.music_headers)?;
    if let Some(cached) = cached_music_token {
        token_value(cached, "cached music token")?;
    }
    let dev_token = fetch_android_developer_token(transport, session.developer_headers)?;
    let result = create_music_user_token(
        transport,
        &MusicTokenParameters {
            guid,
            assertion: dev_token.expose(),
            storefront_header,
            tcc_acceptance_ms,
            session_headers: session.music_headers,
        },
    );
    let (music_token, music_source) = match (result, cached_music_token) {
        (Ok(token), _) => (token.0, MusicTokenSource::Fresh),
        (Err(error), Some(cached)) => (
            cached.to_owned(),
            MusicTokenSource::CachedAfterFailure(error),
        ),
        (Err(error), None) => return Err(error),
    };
    Ok(AndroidTokenRefresh {
        tokens: Tokens {
            dev_token: dev_token.0,
            music_token,
            storefront_id: region,
        },
        music_source,
    })
}

/// Per-origin context headers stay separate, matching a domain-scoped cookie
/// jar rather than forwarding account cookies to the public token service.
#[derive(Debug)]
pub struct AndroidTokenSession<'a> {
    pub developer_headers: &'a SessionHeaders,
    pub music_headers: &'a SessionHeaders,
}

/// Milliseconds since Unix epoch; can instead be passed explicitly for replay.
pub fn current_time_millis() -> Result<u64, Error> {
    unix_time_millis(SystemTime::now())
}
pub fn unix_time_millis(time: SystemTime) -> Result<u64, Error> {
    let duration = time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::InvalidInput("time before Unix epoch"))?;
    u64::try_from(duration.as_millis()).map_err(|_| Error::InvalidInput("timestamp overflow"))
}

/// Port of offline_available_impl's decision over getSubscriptionStatus's
/// returned states. Obtaining the actual account states remains separate.
pub fn subscription_supports_offline(states: &[i32]) -> bool {
    matches!(states.get(1), Some(2 | 3))
}

/// Bounded decoder for the wrapper's observed little-endian 16-byte status
/// entries (state i32 at +8). Contains no Android pointers/allocations.
pub fn subscription_supports_offline_bytes(records: &[u8]) -> Result<bool, Error> {
    if records.len() % 16 != 0 {
        return Err(Error::InvalidInput("subscription status records"));
    }
    if records.len() < 32 {
        return Ok(false);
    }
    let state = i32::from_le_bytes(records[24..28].try_into().unwrap());
    Ok(matches!(state, 2 | 3))
}
