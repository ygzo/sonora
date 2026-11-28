//! Native Apple Music account and FairPlay audio playback.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::native_stream::{CEILING as MEDIA_LIMIT, Clear, ClearSource, Fairplay};
use anyhow::{Context as _, Result, bail};
use fairplay::client::{
    NativeAccountClient, NativeAccountConfiguration, NativeAudioAssets,
    NativeAuthenticationOutcome, NativeHttps, SapCertificateTimePolicy,
};
use fairplay::{audio, license};
use music::{Encoding, Offer, Quality, credentials, vault::Shelf};
use ring::rand::{SecureRandom as _, SystemRandom};

/// Playlist responses should be small even for a long track.
const PLAYLIST_LIMIT: usize = 4 * 1024 * 1024;
/// Stereo renditions provided by the native Apple Music account.
pub const QUALITIES: &[Offer] = &[
    Offer {
        quality: Quality::HiRes,
        encoding: Encoding::Alac { depth: 24 },
        up_to: true,
    },
    Offer {
        quality: Quality::Lossless,
        encoding: Encoding::Alac { depth: 24 },
        up_to: true,
    },
    Offer {
        quality: Quality::High,
        encoding: Encoding::Aac { kbps: 256 },
        up_to: true,
    },
];
/// Native sessions are mutated by discovery and must be saved in order.
static ACCOUNT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
/// Serializes short account-file writes with sign-out.
static ACCOUNT_FILE_LOCK: Mutex<()> = Mutex::new(());
/// Invalidates in-flight operations when the native account is replaced.
static ACCOUNT_GENERATION: AtomicU64 = AtomicU64::new(0);

/// A provisioned native login awaiting an Apple verification code.
pub struct PendingLogin {
    account: NativeAccountClient,
    transport: NativeHttps,
    username: String,
    password: String,
}

/// The outcome of submitting an Apple ID and password.
pub enum Login {
    Verified(Authenticated),
    VerificationRequired(PendingLogin),
}

/// A native session ready to be persisted once the account has been checked.
pub struct Authenticated {
    account: NativeAccountClient,
    pub token: String,
}

impl Authenticated {
    /// Saves the session after its corresponding catalog account was accepted.
    pub fn save(self) -> Result<()> {
        let _guard = ACCOUNT_FILE_LOCK
            .lock()
            .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
        save_account(&self.account)?;
        ACCOUNT_GENERATION.fetch_add(1, Ordering::AcqRel);
        credentials::remove(&device_file());
        Ok(())
    }
}

/// Provisions an Apple Music device and submits the listener's credentials.
pub fn sign_in(username: String, password: String) -> Result<Login> {
    let mut transport = NativeHttps::default();
    let generation = ACCOUNT_GENERATION.load(Ordering::Acquire);
    let mut account = if available() {
        load_account()?
    } else if device_file().is_file() {
        load_private(&device_file())?
    } else {
        let account = NativeAccountClient::provision(
            &mut transport,
            NativeAccountConfiguration {
                user_agent: "Music/5.0.2 Android/10 model/Pixel 8 build/7663314 (dt:66)".into(),
                language: "en-US".into(),
                storefront: "143441-1,29".into(),
                locale: "en_US".into(),
            },
            SapCertificateTimePolicy::HistoricalProtocol,
            entropy,
            || now().map_err(|_| fairplay::client::Error::InvalidInput("system clock")),
        )?;
        let _guard = ACCOUNT_FILE_LOCK
            .lock()
            .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
        if ACCOUNT_GENERATION.load(Ordering::Acquire) != generation {
            bail!("native apple account changed during provisioning");
        }
        credentials::write(&device_file(), &account.to_device_private_json()?)?;
        account
    };
    account.clear_account_session();
    let mut nonce = [0; 16];
    entropy(&mut nonce)?;
    match account.authenticate(&mut transport, &username, &password, None, &nonce, now()?)? {
        NativeAuthenticationOutcome::SessionMaterialReady => {
            Ok(Login::Verified(finish_login(&mut account, &mut transport)?))
        }
        NativeAuthenticationOutcome::Hsa2Required => {
            Ok(Login::VerificationRequired(PendingLogin {
                account,
                transport,
                username,
                password,
            }))
        }
        NativeAuthenticationOutcome::Rejected(_) => bail!("apple rejected the credentials"),
    }
}

impl PendingLogin {
    /// Completes the pending account challenge with the code sent by Apple.
    pub fn verify(mut self, code: &str) -> Result<Authenticated> {
        let mut nonce = [0; 16];
        entropy(&mut nonce)?;
        match self.account.authenticate(
            &mut self.transport,
            &self.username,
            &self.password,
            Some(code),
            &nonce,
            now()?,
        )? {
            NativeAuthenticationOutcome::SessionMaterialReady => {
                finish_login(&mut self.account, &mut self.transport)
            }
            _ => bail!("apple rejected the verification code"),
        }
    }
}

fn finish_login(
    account: &mut NativeAccountClient,
    transport: &mut NativeHttps,
) -> Result<Authenticated> {
    let mut nonce = [0; 16];
    entropy(&mut nonce)?;
    let tokens = account.refresh_tokens(transport, &nonce, now()?)?;
    let bytes = account.to_private_json()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    let guid = value
        .get("guid")
        .and_then(serde_json::Value::as_str)
        .context("native apple account has no device id")?;
    let account = NativeAccountClient::from_private_json(&bytes, guid)?;
    Ok(Authenticated {
        account,
        token: tokens.music_token,
    })
}

/// Information needed to reopen a clear track.
#[derive(serde::Serialize, serde::Deserialize)]
struct Facts {
    playlist: String,
    playlist_url: String,
    depth: u8,
    #[serde(default)]
    encoding: Option<Encoding>,
}

/// Converts one legacy FairPlay-protected download to a clear audio file.
pub async fn migrate_download(
    old: &Shelf,
    new: &Shelf,
    song: &str,
    label: Option<String>,
) -> Result<()> {
    use sound::stream::{Source as _, Stream};

    let kept = old
        .find(song, "")
        .await
        .context("cannot open the old apple download")?;
    let facts: Facts = serde_json::from_slice(&kept.facts)?;
    let playlist = audio::playlist(&facts.playlist, &facts.playlist_url, MEDIA_LIMIT)
        .map_err(|error| anyhow::anyhow!("cannot read kept apple playlist: {error}"))?;
    if kept.length != playlist.size as u64 {
        bail!("the kept apple lossless track is incomplete");
    }
    let contexts = licenses(song.to_owned(), playlist.keys.clone()).await?;
    let encrypted = Stream::pulling(
        kept.source,
        Some(kept.length),
        Fairplay::new(playlist, contexts),
    );
    let source = ClearSource::new(encrypted.reader());
    let facts = kept.facts;
    new.want(song, label);
    let result = async {
        let mut recording = new.keep(song, "", move || Some(facts), source);
        while recording.chunk().await?.is_some() {}
        if !new.holds(song) {
            bail!("cannot save the clear apple download");
        }
        Ok(())
    }
    .await;
    new.unwant(song);
    result?;
    old.discard(song);
    Ok(())
}

fn account_file() -> PathBuf {
    credentials::dir("apple").join("native-account.json")
}

fn device_file() -> PathBuf {
    credentials::dir("apple").join("native-device.json")
}

/// Whether a native Apple Music account was saved by Sonora.
pub fn available() -> bool {
    account_file().is_file()
}

/// Removes the native session when the listener signs out or changes accounts.
pub fn forget() {
    let _guard = ACCOUNT_FILE_LOCK
        .lock()
        .unwrap_or_else(|held| held.into_inner());
    ACCOUNT_GENERATION.fetch_add(1, Ordering::AcqRel);
    credentials::remove(&account_file());
    credentials::remove(&device_file());
}

fn entropy(bytes: &mut [u8]) -> Result<(), fairplay::client::Error> {
    SystemRandom::new()
        .fill(bytes)
        .map_err(|_| fairplay::client::Error::InvalidInput("OS entropy"))
}

fn now() -> Result<u64> {
    Ok(u64::try_from(
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
    )?)
}

fn load_account() -> Result<NativeAccountClient> {
    let account = load_private(&account_file())?;
    if !account.has_account_session() {
        bail!("native apple account is not signed in");
    }
    Ok(account)
}

fn load_private(path: &std::path::Path) -> Result<NativeAccountClient> {
    let bytes = std::fs::read(path).context("cannot read the native apple account")?;
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    let guid = json
        .get("guid")
        .and_then(serde_json::Value::as_str)
        .context("native apple account has no device id")?;
    Ok(NativeAccountClient::from_private_json(&bytes, guid)?)
}

fn save_account(account: &NativeAccountClient) -> Result<()> {
    credentials::write(&account_file(), &account.to_private_json()?)
}

/// Keeps updates only while they belong to the account that started the request.
fn save_current(account: &NativeAccountClient, generation: u64) -> Result<()> {
    let _guard = ACCOUNT_FILE_LOCK
        .lock()
        .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
    if ACCOUNT_GENERATION.load(Ordering::Acquire) != generation {
        bail!("native apple account changed during the request");
    }
    save_account(account)
}

/// Renews the catalog token and persists any updated account cookies.
pub async fn refresh() -> Result<String> {
    let generation = ACCOUNT_GENERATION.load(Ordering::Acquire);
    tokio::task::spawn_blocking(move || {
        let _guard = ACCOUNT_LOCK
            .get_or_init(Default::default)
            .lock()
            .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
        let mut account = load_account()?;
        let mut transport = NativeHttps::default();
        let mut nonce = [0; 16];
        entropy(&mut nonce)?;
        let result = account.refresh_tokens(&mut transport, &nonce, now()?);
        save_current(&account, generation)?;
        Ok(result?.music_token)
    })
    .await
    .context("native apple token refresh task failed")?
}

/// Discovers the manifests for a track, keeping any account updates Apple returned.
async fn discover(song: String) -> Result<Vec<String>> {
    let generation = ACCOUNT_GENERATION.load(Ordering::Acquire);
    tokio::task::spawn_blocking(move || {
        let _guard = ACCOUNT_LOCK
            .get_or_init(Default::default)
            .lock()
            .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
        let mut account = load_account()?;
        let mut transport = NativeHttps::default();
        let response = account.discover_native_audio_assets(&mut transport, &song, now()?, entropy);
        save_current(&account, generation)?;
        match response? {
            NativeAudioAssets::Enhanced(response) => Ok(response.manifests().urls().to_vec()),
            NativeAudioAssets::OfflineAac(_) => {
                bail!("apple did not offer lossless audio for this song")
            }
        }
    })
    .await
    .context("native apple discovery task failed")?
}

/// Acquires the contexts that open the playlist's sample keys.
async fn licenses(
    song: String,
    keys: Vec<String>,
) -> Result<Vec<fairplay::protocol::ckc::Cbc2ContextCandidate>> {
    tokio::task::spawn_blocking(move || {
        let _guard = ACCOUNT_LOCK
            .get_or_init(Default::default)
            .lock()
            .map_err(|_| anyhow::anyhow!("native apple account is unavailable"))?;
        let account = load_account()?;
        let mut transport = NativeHttps::default();
        let mut contexts = Vec::with_capacity(keys.len());
        for key in keys {
            let mut random = [0u8; 44];
            entropy(&mut random)?;
            contexts.push(
                license::acquire(
                    &mut transport,
                    &account,
                    &song,
                    &key,
                    &random,
                    now()? / 1000,
                )
                .map_err(|error| anyhow::anyhow!("cannot license apple audio: {error}"))?,
            );
        }
        Ok(contexts)
    })
    .await
    .context("native apple license task failed")?
}

async fn playlist(http: &reqwest::Client, url: &str) -> Result<String> {
    let mut response = http
        .get(url)
        .send()
        .await
        .map_err(reqwest::Error::without_url)?
        .error_for_status()
        .map_err(reqwest::Error::without_url)?;
    if response
        .content_length()
        .is_some_and(|size| size > PLAYLIST_LIMIT as u64)
    {
        bail!("apple playlist exceeds the size limit");
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(reqwest::Error::without_url)?
    {
        if chunk.len() > PLAYLIST_LIMIT.saturating_sub(bytes.len()) {
            bail!("apple playlist exceeds the size limit");
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8(bytes)?)
}

/// A lossless stream whose decrypted bytes continue arriving after playback starts.
#[derive(Clone)]
pub struct Progressive {
    pub stream: sound::stream::Stream<Clear>,
    pub playlist: audio::Playlist,
    pub encoding: Encoding,
}

/// Limits a range response to the exact size named by the media playlist.
struct RangeSource {
    response: reqwest::Response,
    remaining: usize,
}

impl sound::stream::Source for RangeSource {
    async fn chunk(&mut self) -> Result<Option<bytes::Bytes>> {
        let next = self
            .response
            .chunk()
            .await
            .map_err(reqwest::Error::without_url)?;
        match next {
            Some(bytes) if bytes.len() <= self.remaining => {
                self.remaining -= bytes.len();
                Ok(Some(bytes))
            }
            Some(_) => bail!("apple media exceeded the requested range"),
            None if self.remaining != 0 => bail!("apple media download is incomplete"),
            None => Ok(None),
        }
    }
}

/// Opens a native ALAC rendition and waits for the first decrypted segment.
pub async fn prepare_stream(
    http: &reqwest::Client,
    song: &str,
    quality: Quality,
    shelf: Option<&Shelf>,
) -> Result<Progressive> {
    use music::vault::Recording;
    use sound::stream::Stream;

    if let Some(shelf) = shelf
        && let Some(kept) = shelf.find(song, quality.id()).await
        && let Ok(facts) = serde_json::from_slice::<Facts>(&kept.facts)
    {
        let playlist = audio::playlist(&facts.playlist, &facts.playlist_url, MEDIA_LIMIT)
            .map_err(|error| anyhow::anyhow!("cannot read kept apple playlist: {error}"))?;
        if kept.length != playlist.size as u64 {
            bail!("the kept apple lossless track is incomplete");
        }
        let mut stream = Stream::pulling(kept.source, Some(kept.length), Clear)
            .primed()
            .await?;
        let first = &playlist.segments[0];
        stream.wait_for(first.start + first.len).await?;
        return Ok(Progressive {
            stream,
            playlist,
            encoding: facts
                .encoding
                .unwrap_or(Encoding::Alac { depth: facts.depth }),
        });
    }
    let manifests = discover(song.to_owned()).await?;
    if manifests.len() > 16 {
        bail!("apple returned too many playlists");
    }
    let mut choices = Vec::new();
    for manifest in manifests {
        let result = async {
            let text = playlist(http, &manifest).await?;
            audio::qualities(&text, &manifest)
                .map_err(|error| anyhow::anyhow!("cannot read apple qualities: {error}"))
        }
        .await;
        match result {
            Ok(found) => choices.extend(found),
            Err(error) => log::warn!("apple: cannot read an audio playlist: {error:#}"),
        }
    }
    choices.retain(|item| {
        (item.codec == "alac" && (quality == Quality::HiRes || item.rate <= 48_000))
            || (item.codec == "mp4a.40.2"
                && !item.id.ends_with("-binaural")
                && !item.id.ends_with("-downmix"))
    });
    audio::sort_qualities(&mut choices);
    let choice = match quality {
        Quality::HiRes | Quality::Lossless => choices.first(),
        _ => choices
            .iter()
            .find(|item| item.codec == "mp4a.40.2")
            .or_else(|| choices.first()),
    }
    .context("apple has no supported stereo rendition")?;
    let depth = u8::try_from(choice.depth)?;
    let encoding = match choice.codec.as_str() {
        "alac" => Encoding::Alac { depth },
        _ => Encoding::Aac { kbps: choice.kbps },
    };
    let text = playlist(http, &choice.url).await?;
    let media = audio::playlist(&text, &choice.url, MEDIA_LIMIT)
        .map_err(|error| anyhow::anyhow!("cannot read apple playlist: {error}"))?;
    let (response, contexts) = tokio::try_join!(
        async {
            let response = http
                .get(&media.url)
                .header(
                    reqwest::header::RANGE,
                    format!("bytes=0-{}", media.size - 1),
                )
                .send()
                .await
                .map_err(reqwest::Error::without_url)?;
            if response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
                bail!("apple media server did not return the requested range");
            }
            let expected = format!("bytes 0-{}/", media.size - 1);
            if !response
                .headers()
                .get(reqwest::header::CONTENT_RANGE)
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value.starts_with(&expected))
            {
                bail!("apple media server returned a different range");
            }
            Ok::<_, anyhow::Error>(response)
        },
        licenses(song.to_owned(), media.keys.clone()),
    )?;
    let facts = serde_json::to_vec(&Facts {
        playlist: text,
        playlist_url: choice.url.clone(),
        depth,
        encoding: Some(encoding),
    })?;
    let source = RangeSource {
        response,
        remaining: media.size,
    };
    let encrypted = Stream::pulling(
        source,
        Some(media.size as u64),
        Fairplay::new(media.clone(), contexts),
    );
    let source = ClearSource::new(encrypted.reader());
    let source = match shelf {
        Some(shelf) => shelf.keep(song, quality.id(), move || Some(facts), source),
        None => Recording::through(source),
    };
    let mut stream = Stream::pulling(source, Some(media.size as u64), Clear)
        .primed()
        .await?;
    let first = &media.segments[0];
    stream.wait_for(first.start + first.len).await?;
    Ok(Progressive {
        stream,
        playlist: media,
        encoding,
    })
}
