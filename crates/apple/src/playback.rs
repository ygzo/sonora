//! Apple Music playback through the native FairPlay audio path.

use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use engine::{self, Fetch, Loudness};
use music::vault::Shelf;
use music::{
    Encoding, MusicApi as _, PlaybackConfig, PlaybackEvents, PlaybackFactory, Player, Quality,
};
use sound::decode::{self, Decoded};

use crate::client::AppleClient;
use crate::native;

/// A resolved, progressively arriving Apple Music track.
#[derive(Clone)]
pub struct Loaded {
    media: native::Progressive,
    loudness: Option<Loudness>,
}

pub struct Factory {
    client: AppleClient,
}

impl Factory {
    pub fn new(client: AppleClient) -> Self {
        Self { client }
    }
}

impl PlaybackFactory for Factory {
    fn start(&self, config: PlaybackConfig) -> (Box<dyn Player>, Box<dyn PlaybackEvents>) {
        engine::start(
            Apple {
                client: self.client.clone(),
                quality: config.quality,
                shelf: config
                    .vault
                    .as_ref()
                    .map(|vault| vault.shelf("apple").within("clear-v1").plain()),
                legacy: config.vault.as_ref().map(|vault| vault.shelf("apple")),
            },
            config,
        )
    }
}

struct Apple {
    client: AppleClient,
    quality: Quality,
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

    async fn load(&self, id: &str) -> Result<Loaded> {
        let (prepared, details) = tokio::join!(
            native::prepare_stream(self.client.http(), id, self.quality, self.shelf.as_ref()),
            self.client.playback_details(id),
        );
        Ok(Loaded {
            media: prepared?,
            loudness: details.loudness,
        })
    }

    fn length(&self, loaded: &Loaded) -> Option<Duration> {
        Some(Duration::from_secs_f64(loaded.media.playlist.duration))
    }

    fn loudness(&self, loaded: &Loaded) -> Option<Loudness> {
        loaded.loudness
    }

    fn encoding(&self, loaded: &Loaded) -> Option<Encoding> {
        Some(loaded.media.encoding)
    }

    async fn label(&self, id: &str) -> Option<String> {
        let track = self.client.track(id).await.ok()?;
        Some(format!("{} - {}", track.artists, track.name))
    }

    async fn migrate_download(&self, id: &str) -> Result<()> {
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
        let label = self.label(id).await;
        native::migrate_download(old, new, id, label).await
    }

    async fn downloaded(&self, loaded: &Loaded) {
        loaded.media.stream.finished().await;
    }

    fn progress(&self, loaded: &Loaded) -> Option<f32> {
        Some(loaded.media.stream.arrived() as f32 / loaded.media.playlist.size as f32)
    }

    fn reopen_to_seek(&self) -> bool {
        true
    }

    fn open(&self, id: &str, loaded: &Loaded, at: Duration) -> Option<Decoded> {
        let media = &loaded.media;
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
