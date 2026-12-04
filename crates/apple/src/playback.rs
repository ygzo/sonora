//! Apple Music playback through the native FairPlay audio path.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use engine::{self, Fetch, Loudness};
use music::vault::Shelf;
use music::{Ask, Encoding, MusicApi as _, PlaybackFactory, TrackId};
use rodio::Source as _;
use sound::decode::{self, Decoded};

use crate::client::AppleClient;
use crate::native;
use crate::upload;

/// Extra time to wait for optional loudness metadata once the audio is ready.
const LOUDNESS_GRACE: Duration = Duration::from_millis(150);

/// A resolved, progressively arriving Apple Music track.
#[derive(Clone)]
pub struct Loaded {
    media: Media,
    loudness: Option<Loudness>,
}

/// Catalog streams use FairPlay; library uploads are already clear audio files.
#[derive(Clone)]
enum Media {
    Catalog(native::Progressive),
    Upload(upload::Upload),
}

/// Starts Apple Music playback with the native stream and downloaded track shelves.
pub fn factory(client: AppleClient) -> Arc<dyn PlaybackFactory> {
    engine::factory(move |config| Apple {
        client: client.clone(),
        shelf: config
            .vault
            .as_ref()
            .map(|vault| vault.shelf("apple").within("clear-v1").plain()),
        legacy: config.vault.as_ref().map(|vault| vault.shelf("apple")),
    })
}

/// Fetches Apple Music catalog audio and library uploads for the shared engine.
struct Apple {
    client: AppleClient,
    shelf: Option<Shelf>,
    legacy: Option<Shelf>,
}

#[async_trait]
impl Fetch for Apple {
    type Loaded = Loaded;

    fn name(&self) -> &'static str {
        "apple"
    }

    fn shelf(&self) -> Option<&Shelf> {
        self.shelf.as_ref()
    }

    async fn load(&self, track: &TrackId, ask: Ask) -> Result<Loaded> {
        let id = track.require_provider()?;
        if AppleClient::is_mine(id) {
            let media = upload::prepare(&self.client, id, ask.quality, self.shelf.as_ref()).await?;
            return Ok(Loaded {
                media: Media::Upload(media),
                loudness: None,
            });
        }
        let prepared =
            native::prepare_stream(self.client.http(), id, ask.quality, self.shelf.as_ref());
        let details = self.client.playback_details(id);
        tokio::pin!(prepared, details);
        let (media, loudness) = tokio::select! {
            details = &mut details => (prepared.await?, details.loudness),
            prepared = &mut prepared => (
                prepared?,
                tokio::time::timeout(LOUDNESS_GRACE, details)
                    .await
                    .ok()
                    .and_then(|details| details.loudness),
            ),
        };
        Ok(Loaded {
            media: Media::Catalog(media),
            loudness,
        })
    }

    fn length(&self, loaded: &Loaded) -> Option<Duration> {
        match &loaded.media {
            Media::Catalog(media) => Some(Duration::from_secs_f64(media.playlist.duration)),
            Media::Upload(media) => media.duration,
        }
    }

    fn loudness(&self, loaded: &Loaded) -> Option<Loudness> {
        loaded.loudness
    }

    fn encoding(&self, loaded: &Loaded) -> Option<Encoding> {
        match &loaded.media {
            Media::Catalog(media) => Some(media.encoding),
            Media::Upload(_) => None,
        }
    }

    async fn label(&self, track: &TrackId) -> Option<String> {
        let track = self.client.track(track.provider()?).await.ok()?;
        Some(format!("{} - {}", track.artists, track.name))
    }

    async fn migrate_download(&self, track: &TrackId) -> Result<()> {
        let id = track.require_provider()?;
        let (Some(old), Some(new)) = (&self.legacy, &self.shelf) else {
            return Ok(());
        };
        if !old.holds(id) {
            return Ok(());
        }
        if new.holds(id) {
            old.discard(id);
            return Ok(());
        }
        let label = self.label(track).await;
        match AppleClient::is_mine(id) {
            true => upload::migrate_download(old, new, id, label).await,
            false => native::migrate_download(old, new, id, label).await,
        }
    }

    async fn downloaded(&self, loaded: &Loaded) {
        match &loaded.media {
            Media::Catalog(media) => media.stream.finished().await,
            Media::Upload(media) => media.stream.finished().await,
        }
    }

    fn progress(&self, loaded: &Loaded) -> Option<f32> {
        match &loaded.media {
            Media::Catalog(media) => {
                Some(media.stream.arrived() as f32 / media.playlist.size as f32)
            }
            Media::Upload(media) => media
                .stream
                .total()
                .filter(|total| *total > 0)
                .map(|total| media.stream.arrived() as f32 / total as f32),
        }
    }

    fn reopen_to_seek(&self) -> bool {
        true
    }

    fn open(&self, track: &TrackId, loaded: &Loaded, at: Duration) -> Option<Decoded> {
        let id = track.provider()?;
        let media = match &loaded.media {
            Media::Upload(media) => {
                let mut builder = rodio::Decoder::builder()
                    .with_data(decode::Media::new(media.stream.reader()))
                    .with_seekable(true);
                if let Some(total) = media.stream.total() {
                    builder = builder.with_byte_len(total);
                }
                let mut decoder = match builder.build() {
                    Ok(decoder) => decoder,
                    Err(error) => {
                        log::warn!("apple: cannot decode uploaded track {id}: {error}");
                        return None;
                    }
                };
                if !at.is_zero()
                    && let Err(error) = decoder.try_seek(at)
                {
                    log::warn!("apple: cannot seek uploaded track {id}: {error}");
                    return None;
                }
                return Some(Decoded::new(decoder));
            }
            Media::Catalog(media) => media,
        };
        let mut start = Duration::ZERO;
        let mut chosen_start = Duration::ZERO;
        let mut chosen = &media.playlist.segments[0];
        for segment in &media.playlist.segments {
            chosen = segment;
            chosen_start = start;
            if start + Duration::from_secs_f64(segment.duration) > at {
                break;
            }
            start += Duration::from_secs_f64(segment.duration);
        }
        let reader = match at.is_zero() {
            true => media.stream.reader(),
            false => media
                .stream
                .spliced(media.playlist.segments[0].start, chosen.start),
        };
        let decoder = match rodio::Decoder::builder()
            .with_data(decode::Media::new(reader))
            .with_seekable(false)
            .build()
        {
            Ok(decoder) => decoder,
            Err(error) => {
                log::warn!("apple: cannot decode track {id}: {error}");
                return None;
            }
        };
        Some(Decoded::trimmed(
            decoder,
            at.saturating_sub(chosen_start),
            None,
        ))
    }
}
