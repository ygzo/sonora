//! Playback of audio uploaded to the listener's Apple Music library.

use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use music::Quality;
use music::vault::{Recording, Shelf};
use serde::{Deserialize, Serialize};
use sound::stream::{Plain, Stream};

use crate::auth::{self, AGENT};
use crate::client::AppleClient;

/// Apple's web playback lookup also returns direct files for library uploads.
const PLAYBACK: &str = "https://play.music.apple.com/WebObjects/MZPlay.woa/wa/webPlayback";

/// A progressively arriving, unprotected library upload.
#[derive(Clone)]
pub struct Upload {
    pub stream: Stream<Plain>,
    pub duration: Option<Duration>,
}

#[derive(Serialize, Deserialize)]
struct Facts {
    duration_ms: Option<u64>,
}

/// Moves an older unprotected upload into the plain-download shelf.
pub async fn migrate_download(
    old: &Shelf,
    new: &Shelf,
    id: &str,
    label: Option<String>,
) -> Result<()> {
    use sound::stream::Source as _;

    let kept = old
        .find(id, "")
        .await
        .context("cannot open the old apple upload")?;
    let facts: serde_json::Value = serde_json::from_slice(&kept.facts)?;
    if facts.get("key_uri").and_then(serde_json::Value::as_str) != Some("") {
        bail!("the old apple upload is protected");
    }
    let facts = serde_json::to_vec(&Facts {
        duration_ms: facts.get("duration_ms").and_then(serde_json::Value::as_u64),
    })?;
    new.want(id, label);
    let result = async {
        let mut recording = new.keep(id, "", move || Some(facts), kept.source);
        while recording.chunk().await?.is_some() {}
        if !new.holds(id) {
            bail!("cannot save the clear apple upload");
        }
        Ok(())
    }
    .await;
    new.unwant(id);
    result?;
    old.discard(id);
    Ok(())
}

/// Opens an upload from the shelf or resolves the direct audio file from Apple.
pub async fn prepare(
    client: &AppleClient,
    id: &str,
    quality: Quality,
    shelf: Option<&Shelf>,
) -> Result<Upload> {
    if let Some(shelf) = shelf
        && let Some(kept) = shelf.find(id, quality.id()).await
        && let Ok(facts) = serde_json::from_slice::<Facts>(&kept.facts)
    {
        let stream = Stream::pulling(kept.source, Some(kept.length), Plain)
            .primed()
            .await?;
        return Ok(Upload {
            stream,
            duration: facts.duration_ms.map(Duration::from_millis),
        });
    }

    let http = client.http();
    let bearer = auth::bearer(http).await?;
    let request = http
        .post(PLAYBACK)
        .header(reqwest::header::USER_AGENT, AGENT)
        .header(reqwest::header::ORIGIN, "https://music.apple.com")
        .header(reqwest::header::REFERER, "https://music.apple.com/")
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {bearer}"))
        .header("x-apple-music-user-token", client.user_token())
        .json(&serde_json::json!({ "universalLibraryId": id }));
    let retry = request.try_clone();
    let response = match request.send().await {
        Err(error) if error.is_connect() => match retry {
            Some(retry) => retry.send().await,
            None => Err(error),
        },
        result => result,
    }
    .map_err(reqwest::Error::without_url)
    .context("cannot reach apple web playback")?;
    let status = response.status();
    let answer: serde_json::Value = response
        .json()
        .await
        .map_err(reqwest::Error::without_url)
        .context("cannot read the apple playback response")?;
    if !status.is_success() {
        bail!("apple web playback refused the upload: http {status}");
    }
    if let Some(reason) = answer
        .get("failureType")
        .and_then(serde_json::Value::as_str)
        .filter(|reason| !reason.is_empty())
    {
        bail!("apple web playback refused the upload: {reason}");
    }
    let song = answer
        .get("songList")
        .and_then(serde_json::Value::as_array)
        .and_then(|songs| songs.first())
        .context("apple web playback listed no upload")?;
    let asset = song
        .get("assets")
        .and_then(serde_json::Value::as_array)
        .and_then(|assets| {
            assets.iter().find_map(|asset| {
                let flavor = asset.get("flavor").and_then(serde_json::Value::as_str);
                if !matches!(flavor, None | Some("item:audio")) {
                    return None;
                }
                let url = reqwest::Url::parse(asset.get("URL")?.as_str()?).ok()?;
                if url.scheme() != "https"
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.path().to_ascii_lowercase().ends_with(".m3u8")
                {
                    return None;
                }
                Some(url)
            })
        })
        .context("apple did not offer an unprotected upload")?;
    let duration = [
        song.pointer("/assets/0/metadata/durationInMillis"),
        song.pointer("/assets/0/metadata/duration"),
        song.pointer("/metadata/durationInMillis"),
        song.get("durationInMillis"),
    ]
    .into_iter()
    .flatten()
    .find_map(serde_json::Value::as_u64)
    .map(Duration::from_millis);
    let response = http
        .get(asset)
        .header(reqwest::header::USER_AGENT, AGENT)
        .send()
        .await
        .map_err(reqwest::Error::without_url)
        .context("cannot fetch the apple upload")?
        .error_for_status()
        .map_err(reqwest::Error::without_url)
        .context("apple refused the upload")?;
    let total = response.content_length();
    let facts = serde_json::to_vec(&Facts {
        duration_ms: duration.map(|duration| duration.as_millis() as u64),
    })?;
    let source = match shelf {
        Some(shelf) => shelf.keep(id, quality.id(), move || Some(facts), response),
        None => Recording::through(response),
    };
    let stream = Stream::pulling(source, total, Plain).primed().await?;
    Ok(Upload { stream, duration })
}
