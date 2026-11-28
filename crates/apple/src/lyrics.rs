//! Apple Music's own timed lyrics, using the listener's existing account.

use anyhow::{Context as _, Result};
use async_trait::async_trait;
use futures::future::join_all;
use music::{LyricsHit, LyricsProvider, LyricsQuery, MusicApi as _};

use crate::{
    auth,
    client::{AppleClient, Missing},
};

/// A lyrics-only Apple Music connection, independent of the active playback provider.
pub struct AppleLyrics;

impl AppleLyrics {
    pub fn new() -> Self {
        Self
    }

    /// Opens a connection only while the listener has an account saved.
    async fn client(&self) -> Result<Option<AppleClient>> {
        let Some(token) = auth::load() else {
            return Ok(None);
        };
        Ok(Some(AppleClient::connect(&token).await?))
    }
}

impl Default for AppleLyrics {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl LyricsProvider for AppleLyrics {
    fn name(&self) -> &'static str {
        lyrics::LRC_RED
    }

    async fn search(&self, query: &LyricsQuery) -> Result<Vec<LyricsHit>> {
        let Some(client) = self.client().await? else {
            return Ok(Vec::new());
        };
        if let Some(id) = query
            .id_for("apple")
            .filter(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
        {
            return Ok(sheet(&client, id)
                .await?
                .map(|sheet| {
                    let mut hit = lyrics::catalog::hit(self.name(), query, sheet.lyrics);
                    hit.trust = 200;
                    hit.writers = sheet.writers;
                    hit
                })
                .into_iter()
                .collect());
        }
        let tracks = client
            .search(&format!("{} {}", query.title, query.artist))
            .await?;
        let candidates = lyrics::catalog::candidates(self.name(), query, tracks);
        let results = join_all(candidates.into_iter().map(|(id, mut hit)| {
            let client = &client;
            async move {
                sheet(client, &id).await.map(|sheet| {
                    sheet.map(|sheet| {
                        hit.trust = 200;
                        hit.lyrics = sheet.lyrics;
                        hit.writers = sheet.writers;
                        hit
                    })
                })
            }
        }))
        .await;
        let mut hits = Vec::new();
        let mut failure = None;
        for result in results {
            match result {
                Ok(Some(hit)) => hits.push(hit),
                Ok(None) => {}
                Err(error) => {
                    failure.get_or_insert(error);
                }
            }
        }
        if hits.is_empty()
            && let Some(error) = failure
        {
            return Err(error);
        }
        Ok(hits)
    }
}

/// Reads Apple's localized syllable TTML, falling back to an untimed text sheet.
async fn sheet(client: &AppleClient, id: &str) -> Result<Option<lyrics::ttml::Sheet>> {
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(None);
    }
    let path = client.catalog(&format!("/songs/{id}/syllable-lyrics"));
    let body = match client
        .get(
            &path,
            &[
                ("l[lyrics]", "en"),
                ("extend", "ttmlLocalizations"),
                ("l[script]", "en-Latn"),
            ],
        )
        .await
    {
        Ok(body) => body,
        Err(error) if error.downcast_ref::<Missing>().is_some() => return Ok(None),
        Err(error) => return Err(error),
    };
    let answer: serde_json::Value =
        serde_json::from_str(&body).context("cannot read apple lyrics")?;
    let Some(attributes) = answer
        .get("data")
        .and_then(serde_json::Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(|row| row.get("attributes"))
    else {
        return Ok(None);
    };
    if let Some(ttml) = attributes
        .get("ttmlLocalizations")
        .and_then(serde_json::Value::as_str)
        .filter(|text| !text.is_empty())
    {
        let parsed = lyrics::ttml::parse(ttml)?;
        return Ok((!parsed.lyrics.is_empty()).then_some(parsed));
    }
    Ok(attributes
        .get("text")
        .and_then(serde_json::Value::as_str)
        .filter(|text| !text.trim().is_empty())
        .map(|text| lyrics::ttml::Sheet {
            lyrics: lyrics::plain(text),
            writers: Vec::new(),
        }))
}
