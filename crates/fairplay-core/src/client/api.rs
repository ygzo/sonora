use super::{check_api, json, line_timed_ttml, normalize_storefront, Error, MAX_RESPONSE_BYTES};
use serde_json::{json, Value};
use std::fmt;

const WEB_PLAYBACK: &str = "https://play.music.apple.com/WebObjects/MZPlay.woa/wa/webPlayback";
const LICENSE: &str =
    "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/acquireWebPlaybackLicense";
const WEB_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36";
const LYRICS_UA: &str = "Music/5.7 Android/10 model/Pixel6GR1YH build/1234 (dt:66)";

/// Caller-supplied tokens. Debug output redacts both credentials.
#[derive(Clone, PartialEq, Eq)]
pub struct Tokens {
    pub dev_token: String,
    pub music_token: String,
    pub storefront_id: String,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tokens")
            .field("dev_token", &"[redacted]")
            .field("music_token", &"[redacted]")
            .field("storefront_id", &self.storefront_id)
            .finish()
    }
}

impl Tokens {
    /// Scheduling hint only: JWT claims are not trusted for authorization.
    /// Refresh before the advertised expiry, and at least every four minutes
    /// when the service uses opaque tokens or changes their format.
    pub fn refresh_delay_seconds(&self, now: u64) -> u64 {
        use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
        self.dev_token
            .split('.')
            .nth(1)
            .and_then(|part| URL_SAFE_NO_PAD.decode(part).ok())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|value| value["exp"].as_u64())
            .map(|expiry| expiry.saturating_sub(now.saturating_add(30)).min(240))
            .unwrap_or(240)
    }
    /// Parse wrapper's token_cache.json contents. Reading/writing files is the
    /// caller's responsibility; this operation does not refresh credentials.
    pub fn from_cache_json(input: &[u8]) -> Result<Self, Error> {
        let value = json(input)?;
        let token = |name| {
            value
                .get(name)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or(Error::MissingField(name))
        };
        let tokens = Self {
            dev_token: token("dev_token")?,
            music_token: token("music_token")?,
            storefront_id: normalize_storefront(
                value
                    .get("storefront_id")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
            )
            .unwrap_or_default(),
        };
        tokens.validate()?;
        Ok(tokens)
    }

    pub fn to_cache_json(&self) -> Result<String, Error> {
        self.validate()?;
        Ok(
            json!({"dev_token":self.dev_token,"music_token":self.music_token,
            "storefront_id":self.storefront_id})
            .to_string(),
        )
    }

    pub(super) fn validate(&self) -> Result<(), Error> {
        for (name, value) in [
            ("dev_token", &self.dev_token),
            ("music_token", &self.music_token),
        ] {
            if value.trim().is_empty() || !value.bytes().all(|b| (32..127).contains(&b)) {
                return Err(Error::InvalidInput(name));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Get,
    Post,
}

/// Request ready for an HTTP adapter. Debug omits query/fragment, headers and body values.
#[derive(Clone, PartialEq, Eq)]
pub struct Request {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Request")
            .field("method", &self.method)
            .field("url", &self.url.split(['?', '#']).next().unwrap_or(""))
            .field("header_count", &self.headers.len())
            .field("body_bytes", &self.body.len())
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}
impl fmt::Debug for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Response")
            .field("status", &self.status)
            .field("body_bytes", &self.body.len())
            .finish()
    }
}

/// Response plus transport-supplied HTTP headers. Debug omits header values
/// and body bytes, including cookies and opaque Anisette challenge data.
#[derive(Clone, PartialEq, Eq)]
pub struct ResponseDetails {
    pub response: Response,
    pub headers: Vec<(String, String)>,
}
impl fmt::Debug for ResponseDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResponseDetails")
            .field("response", &self.response)
            .field("header_count", &self.headers.len())
            .finish()
    }
}

pub trait Transport {
    fn execute(&mut self, request: &Request) -> Result<Response, Error>;

    /// Optional response metadata. Existing transports remain valid and default
    /// to no response headers; override to expose service action challenges.
    fn execute_with_headers(&mut self, request: &Request) -> Result<ResponseDetails, Error> {
        self.execute(request).map(|response| ResponseDetails {
            response,
            headers: Vec::new(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrmSystem {
    Widevine,
    PlayReady,
    /// FairPlay Streaming, as used by the Apple Music web license route.
    FairPlay,
}
impl DrmSystem {
    pub fn from_wrapper_name(name: &str) -> Result<Self, Error> {
        match name {
            "" | "wv" => Ok(Self::Widevine),
            "pr" => Ok(Self::PlayReady),
            "fps" => Ok(Self::FairPlay),
            _ => Err(Error::InvalidInput("drm-type")),
        }
    }
    pub fn key_system(self) -> &'static str {
        match self {
            Self::Widevine => "com.widevine.alpha",
            Self::PlayReady => "com.microsoft.playready",
            Self::FairPlay => "com.apple.fps",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LyricsMode {
    Word,
    Line,
}
#[derive(Clone, Copy, Debug)]
pub struct LyricsOptions<'a> {
    pub language: &'a str,
    pub script: &'a str,
    pub mode: LyricsMode,
}
impl Default for LyricsOptions<'_> {
    fn default() -> Self {
        Self {
            language: "en",
            script: "en-Latn",
            mode: LyricsMode::Word,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct License {
    /// Encoded license response, unchanged; no CDM operation is performed.
    pub license: String,
    pub renew_after: u64,
}
impl fmt::Debug for License {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("License")
            .field("license", &"[redacted]")
            .field("renew_after", &self.renew_after)
            .finish()
    }
}

fn adam_id(id: &str) -> Result<(), Error> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::InvalidInput("adamId"));
    }
    Ok(())
}
fn nonempty(value: &str, name: &'static str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(Error::InvalidInput(name));
    }
    Ok(())
}
fn headers(tokens: &Tokens, user_header: &str) -> Result<Vec<(String, String)>, Error> {
    tokens.validate()?;
    Ok(vec![
        (
            "Authorization".into(),
            format!("Bearer {}", tokens.dev_token),
        ),
        (user_header.into(), tokens.music_token.clone()),
    ])
}

pub fn web_playback_request(adam: &str, tokens: &Tokens) -> Result<Request, Error> {
    adam_id(adam)?;
    let mut headers = headers(tokens, "X-Apple-Music-User-Token")?;
    headers.push(("Content-Type".into(), "application/json".into()));
    headers.push(("User-Agent".into(), WEB_UA.into()));
    Ok(Request {
        method: Method::Post,
        url: WEB_PLAYBACK.into(),
        headers,
        body: json!({"salableAdamId":adam}).to_string().into_bytes(),
    })
}

pub fn license_request(
    adam: &str,
    challenge: &str,
    uri: &str,
    drm: DrmSystem,
    tokens: &Tokens,
) -> Result<Request, Error> {
    adam_id(adam)?;
    nonempty(challenge, "challenge")?;
    nonempty(uri, "uri")?;
    let mut headers = headers(tokens, "X-Apple-Music-User-Token")?;
    headers.push(("Content-Type".into(), "application/json".into()));
    Ok(Request {
        method: Method::Post,
        url: LICENSE.into(),
        headers,
        body: json!({"challenge":challenge,"uri":uri,"key-system":drm.key_system(),
            "adamId":adam,"isLibrary":false,"user-initiated":true})
        .to_string()
        .into_bytes(),
    })
}

/// Percent-encode each UTF-8 query value so languages/scripts cannot add fields.
fn component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            write!(out, "%{byte:02X}").unwrap();
        }
    }
    out
}

pub fn lyrics_request(
    adam: &str,
    options: LyricsOptions<'_>,
    tokens: &Tokens,
) -> Result<Request, Error> {
    adam_id(adam)?;
    let region =
        normalize_storefront(&tokens.storefront_id).ok_or(Error::InvalidInput("storefront_id"))?;
    let language = if options.language.is_empty() {
        "en"
    } else {
        options.language
    };
    let script = if options.script.is_empty() {
        "en-Latn"
    } else {
        options.script
    };
    let mut headers = headers(tokens, "media-user-token")?;
    headers.push(("Origin".into(), "https://music.apple.com".into()));
    headers.push(("User-Agent".into(), LYRICS_UA.into()));
    Ok(Request { method: Method::Get,
        url: format!("https://amp-api.music.apple.com/v1/catalog/{region}/songs/{adam}/syllable-lyrics?l[lyrics]={}&extend=ttmlLocalizations&l[script]={}", component(language), component(script)),
        headers, body: Vec::new() })
}

/// AAC HLS renditions using the SAMPLE-AES route supported by the downloader.
/// CTR and legacy M4P assets require different processing and are not candidates.
pub struct WebPlaybackAacAsset {
    pub url: String,
    pub kbps: u32,
}

pub fn parse_web_playback_aac_assets(
    input: &[u8],
    adam: &str,
) -> Result<Vec<WebPlaybackAacAsset>, Error> {
    adam_id(adam)?;
    let value = json(input)?;
    check_api(&value)?;
    let songs = value["songList"]
        .as_array()
        .ok_or(Error::MissingField("songList"))?;
    let mut matching = songs.iter().filter(|song| match &song["songId"] {
        Value::String(id) => id == adam,
        Value::Number(id) => id.to_string() == adam,
        _ => false,
    });
    let song = matching
        .next()
        .ok_or(Error::MissingField("requested playback song"))?;
    if matching.next().is_some() {
        return Err(Error::InvalidInput("ambiguous playback song"));
    }
    let assets = song["assets"]
        .as_array()
        .ok_or(Error::MissingField("playback assets"))?;
    if assets.len() > 64 {
        return Err(Error::InvalidInput("too many playback assets"));
    }
    let mut result = Vec::new();
    for asset in assets {
        let kbps = match asset["flavor"].as_str() {
            Some("30:cbcp256") => 256,
            Some("34:cbcp64") => 64,
            _ => continue,
        };
        let url = asset["URL"]
            .as_str()
            .ok_or(Error::MissingField("playback asset URL"))?;
        super::anisette_provisioning::validate_endpoint(url)?;
        if !url.split('?').next().is_some_and(|p| p.ends_with(".m3u8")) {
            return Err(Error::InvalidInput("playback asset playlist"));
        }
        if result.iter().any(|a: &WebPlaybackAacAsset| a.kbps == kbps) {
            return Err(Error::InvalidInput("ambiguous playback rendition"));
        }
        result.push(WebPlaybackAacAsset {
            url: url.into(),
            kbps,
        });
    }
    result.sort_by_key(|a| std::cmp::Reverse(a.kbps));
    if result.is_empty() {
        return Err(Error::MissingField("supported AAC playback assets"));
    }
    Ok(result)
}

pub fn parse_web_playback(input: &[u8]) -> Result<String, Error> {
    let value = json(input)?;
    check_api(&value)?;
    let first = value
        .get("songList")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .ok_or(Error::MissingField("songList[0]"))?;
    if let Some(url) = first
        .get("hls-playlist-url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        return Ok(url.into());
    }
    if let Some(assets) = first.get("assets").and_then(Value::as_array) {
        for asset in assets {
            if asset.get("flavor").and_then(Value::as_str) == Some("28:ctrp256") {
                if let Some(url) = asset
                    .get("URL")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    return Ok(url.into());
                }
            }
        }
    }
    Err(Error::MissingField("hls-playlist-url/28:ctrp256 asset"))
}

/// Parse the web FairPlay license response only after the caller has checked
/// HTTP success. Require explicit service status0 and strict nonempty base64.
/// This validates service framing, not the CKC cryptographic authentication.
pub fn parse_web_fps_license(input: &[u8]) -> Result<Vec<u8>, Error> {
    let value = json(input)?;
    check_api(&value)?;
    match value.get("status").and_then(Value::as_i64) {
        Some(0) => (),
        Some(_) => return Err(Error::ApiFailure),
        None => return Err(Error::MissingField("FPS status")),
    }
    let license = value
        .get("license")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(Error::MissingField("FPS license"))?;
    let decoded = super::decode_base64(license)?;
    if decoded.is_empty() {
        return Err(Error::MissingField("FPS license"));
    }
    Ok(decoded)
}

pub fn parse_license(input: &[u8]) -> Result<License, Error> {
    let value = json(input)?;
    check_api(&value)?;
    let license = value
        .get("license")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or(Error::MissingField("license"))?
        .to_owned();
    let renew_after = match value.get("renew-after") {
        None | Some(Value::Null) => 0,
        Some(n) => n.as_u64().ok_or(Error::MissingField("renew-after"))?,
    };
    Ok(License {
        license,
        renew_after,
    })
}

pub fn parse_lyrics(input: &[u8], mode: LyricsMode) -> Result<String, Error> {
    let value = json(input)?;
    check_api(&value)?;
    let attrs = value
        .get("data")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|v| v.get("attributes"))
        .ok_or(Error::MissingField("data[0].attributes"))?;
    if let Some(ttml) = attrs
        .get("ttmlLocalizations")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        return match mode {
            LyricsMode::Word => Ok(ttml.into()),
            LyricsMode::Line => line_timed_ttml(ttml),
        };
    }
    if mode == LyricsMode::Line {
        if let Some(text) = attrs
            .get("text")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            return Ok(text.into());
        }
    }
    Err(Error::MissingField("ttmlLocalizations"))
}

/// Reuses supplied credentials; no implicit login, token refresh or file access.
pub struct Client<T> {
    transport: T,
    tokens: Tokens,
}
impl<T: Transport> Client<T> {
    pub fn new(transport: T, tokens: Tokens) -> Result<Self, Error> {
        tokens.validate()?;
        Ok(Self { transport, tokens })
    }
    pub fn into_transport(self) -> T {
        self.transport
    }
    /// Fetch the public web developer token using wrapper's HTML -> JS route.
    /// Updates this client only after both fetches and extraction succeed.
    /// Does not log in, mint tokens or refresh the music-user token.
    pub fn refresh_developer_token(&mut self) -> Result<(), Error> {
        self.tokens.dev_token = fetch_developer_token(&mut self.transport)?;
        Ok(())
    }
    fn send(&mut self, request: Request) -> Result<Vec<u8>, Error> {
        send(&mut self.transport, request)
    }
    pub fn web_playback(&mut self, adam: &str) -> Result<String, Error> {
        let body = self.send(web_playback_request(adam, &self.tokens)?)?;
        parse_web_playback(&body)
    }
    pub fn lyrics(&mut self, adam: &str, options: LyricsOptions<'_>) -> Result<String, Error> {
        let body = self.send(lyrics_request(adam, options, &self.tokens)?)?;
        parse_lyrics(&body, options.mode)
    }
    pub fn license(
        &mut self,
        adam: &str,
        challenge: &str,
        uri: &str,
        drm: DrmSystem,
    ) -> Result<License, Error> {
        let body = self.send(license_request(adam, challenge, uri, drm, &self.tokens)?)?;
        parse_license(&body)
    }
}

pub(super) fn send(transport: &mut impl Transport, request: Request) -> Result<Vec<u8>, Error> {
    let response = transport.execute(&request)?;
    // Native HTTP supplies a real status; status zero is not success.
    if response.status != 200 {
        return Err(Error::HttpStatus(response.status));
    }
    if response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    Ok(response.body)
}

/// Fetch public HTML and its JavaScript asset. No account tokens are sent.
/// Layout changes may make this snapshot-specific scraping rule fail.
pub fn fetch_developer_token(transport: &mut impl Transport) -> Result<String, Error> {
    let html = send(transport, public_get("https://music.apple.com"))?;
    let html = std::str::from_utf8(&html).map_err(|_| Error::InvalidInput("developer HTML"))?;
    let url = developer_script_url(html)?;
    let script = send(transport, public_get(&url))?;
    let script =
        std::str::from_utf8(&script).map_err(|_| Error::InvalidInput("developer JavaScript"))?;
    developer_token_from_script(script)
}

fn public_get(url: &str) -> Request {
    Request {
        method: Method::Get,
        url: url.into(),
        headers: vec![("User-Agent".into(), WEB_UA.into())],
        body: vec![],
    }
}

/// Extract wrapper's /assets/index~*.js path from supplied HTML. This is a
/// snapshot-specific scraper, not a supported Apple authentication API.
pub fn developer_script_url(html: &str) -> Result<String, Error> {
    if html.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let marker = "/assets/index~";
    for (offset, _) in html.match_indices(marker) {
        let tail = &html[offset + marker.len()..];
        let path: String = tail
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || "-_.~".contains(*c))
            .collect();
        if let Some(end) = path.find(".js") {
            if end > 0 {
                return Ok(format!(
                    "https://music.apple.com{marker}{}",
                    &path[..end + 3]
                ));
            }
        }
    }
    Err(Error::MissingField("developer JavaScript asset"))
}

/// Extract the first three-segment eyJ... token using wrapper's script rule.
/// Does not validate its signature, issuer, expiry or service acceptance.
pub fn developer_token_from_script(script: &str) -> Result<String, Error> {
    if script.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    for (offset, _) in script.match_indices("eyJ") {
        let candidate = script[offset..]
            .split(|c: char| !(c.is_ascii_alphanumeric() || "-_=.".contains(c)))
            .next()
            .unwrap_or("");
        let mut parts = candidate.split('.');
        if matches!((parts.next(),parts.next(),parts.next(),parts.next()),
            (Some(a),Some(b),Some(c),None) if a.len() > 3 && !b.is_empty() && !c.is_empty())
        {
            return Ok(candidate.into());
        }
    }
    Err(Error::MissingField("developer token"))
}
