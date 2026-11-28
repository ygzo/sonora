use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use async_trait::async_trait;
use serde::Deserialize;

use lyrics::ttml;
use music::{LyricsHit, LyricsProvider, LyricsQuery};

const SOURCE: &str = lyrics::LRC_RED;
const SEARCH: &str = "https://lrc.red/api/v1";
const TRUST: u32 = 180;
/// Leave time for the public catalogue when the signed-in source is slow.
const DIRECT_PATIENCE: Duration = Duration::from_secs(8);
const AGENT: &str = concat!(
    "sonora/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/sonorahq/sonora; team@sonorahq.org)"
);

/// The lrc.red catalogue of Apple Music lyrics. Its terms ask every client to name itself with a
/// link and a contact email in the User-Agent.
pub struct LrcRed {
    http: reqwest::Client,
    direct: Option<Arc<dyn LyricsProvider>>,
}

impl LrcRed {
    /// Sends every request through `http`, which the app shares between its lyrics sources.
    pub fn new(http: reqwest::Client) -> Self {
        Self { http, direct: None }
    }

    /// Tries the signed-in Apple Music source before this catalogue.
    pub fn with_direct(mut self, direct: Arc<dyn LyricsProvider>) -> Self {
        self.direct = Some(direct);
        self
    }

    /// Searches the catalogue by title, artist and length, narrowed to `album` when given. The
    /// catalogue may name an album edition differently, so a caller can retry without it.
    async fn find(&self, query: &LyricsQuery, album: Option<&str>) -> Result<Vec<Match>> {
        let duration = query.duration.as_secs().to_string();
        let mut params = vec![
            ("track", query.title.as_str()),
            ("artist", query.artist.as_str()),
        ];
        if let Some(album) = album {
            params.push(("album", album));
        }
        if !query.duration.is_zero() {
            params.push(("duration", duration.as_str()));
        }

        let response = self
            .http
            .get(SEARCH)
            .query(&params)
            .header("User-Agent", AGENT)
            .send()
            .await
            .context("cannot reach the apple lyrics catalogue")?;
        let status = response.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Ok(Vec::new());
        }
        if !status.is_success() {
            anyhow::bail!("the apple lyrics catalogue answered with status {status}");
        }
        let found: Found = response
            .json()
            .await
            .context("cannot read the apple lyrics catalogue response")?;
        Ok(found.results)
    }

    async fn sheet(&self, url: &str) -> Result<String> {
        if !url.starts_with("https://") {
            anyhow::bail!("the apple lyrics catalogue offered an insecure sheet");
        }
        let response = self
            .http
            .get(url)
            .header("User-Agent", AGENT)
            .send()
            .await
            .context("cannot reach the apple lyrics sheet")?;
        let status = response.status();
        if !status.is_success() {
            anyhow::bail!("the apple lyrics sheet answered with status {status}");
        }
        response
            .text()
            .await
            .context("cannot read the apple lyrics sheet")
    }
}

#[derive(Deserialize)]
struct Found {
    #[serde(default)]
    results: Vec<Match>,
}

#[derive(Deserialize)]
struct Match {
    #[serde(default)]
    track_name: String,
    #[serde(default)]
    artist_name: String,
    #[serde(default)]
    album_name: String,
    #[serde(default)]
    duration: u64,
    #[serde(default)]
    timing_type: String,
    #[serde(rename = "lyricsUrl")]
    lyrics_url: Option<String>,
}

impl Match {
    fn worded(&self) -> bool {
        self.timing_type == "word" || self.timing_type == "syllable"
    }

    /// Describes the recording before its lyrics have been fetched.
    fn hit(&self) -> LyricsHit {
        LyricsHit {
            source: SOURCE,
            via: Some("lrc.red"),
            trust: TRUST,
            lyrics: lyrics::plain(""),
            instrumental: false,
            title: self.track_name.clone(),
            artist: self.artist_name.clone(),
            album: (!self.album_name.is_empty()).then(|| self.album_name.clone()),
            duration: (self.duration > 0).then(|| Duration::from_secs(self.duration)),
            writers: Vec::new(),
        }
    }
}

impl LrcRed {
    /// Finds the closest matching sheet in the public lyrics catalogue.
    async fn search_catalog(&self, query: &LyricsQuery) -> Result<Vec<LyricsHit>> {
        let album = query.album.as_deref().filter(|album| !album.is_empty());
        let mut found = self.find(query, album).await?;
        found.retain(|item| lyrics::matched(query, &item.hit()));
        if found.is_empty() && album.is_some() {
            log::debug!(
                "lyrics: apple catalogue found no album match for {}, retrying without the album",
                query.title
            );
            found = self.find(query, None).await?;
            found.retain(|item| lyrics::matched(query, &item.hit()));
        }
        found.sort_by_key(|item| {
            (
                std::cmp::Reverse(item.worded()),
                std::cmp::Reverse(lyrics::score(query, &item.hit())),
            )
        });
        let Some((best, url)) = found
            .iter()
            .find_map(|found| Some((found, found.lyrics_url.as_deref()?)))
        else {
            return Ok(Vec::new());
        };

        let sheet = ttml::parse(&self.sheet(url).await?)?;
        if sheet.lyrics.is_empty() {
            return Ok(Vec::new());
        }

        let mut hit = best.hit();
        hit.lyrics = sheet.lyrics;
        hit.writers = sheet.writers;
        Ok(vec![hit])
    }
}

#[async_trait]
impl LyricsProvider for LrcRed {
    fn name(&self) -> &'static str {
        SOURCE
    }

    async fn search(&self, query: &LyricsQuery) -> Result<Vec<LyricsHit>> {
        let mut direct = match &self.direct {
            Some(source) => match tokio::time::timeout(DIRECT_PATIENCE, source.search(query)).await
            {
                Ok(Ok(hits)) => hits,
                Ok(Err(error)) => {
                    log::debug!("lyrics: direct apple music lookup failed: {error:#}");
                    Vec::new()
                }
                Err(_) => {
                    log::debug!("lyrics: direct apple music lookup timed out");
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
        if direct
            .iter()
            .any(|hit| lyrics::eligible(query, hit) && lyrics::best_kind(query, &hit.lyrics, true))
        {
            return Ok(direct);
        }
        match self.search_catalog(query).await {
            Ok(fallback) => {
                direct.extend(fallback);
                Ok(direct)
            }
            Err(_) if !direct.is_empty() => Ok(direct),
            Err(error) => Err(error),
        }
    }
}
