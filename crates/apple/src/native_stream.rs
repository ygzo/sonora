//! Progressive FairPlay audio framing and sample decryption.

use std::io::{self, Read as _};

use fairplay::audio::{self, Playlist, Segment};
use fairplay::protocol::ckc::Cbc2ContextCandidate;
use sound::cbc::{self, Key};
use sound::stream::{Body, Reader, Source, Spool};

/// The most an Apple Music track may take in the encrypted spool.
pub const CEILING: usize = 2 * 1024 * 1024 * 1024;

/// Clear audio may be as large as the FairPlay stream it came from.
pub struct Clear;

impl Body for Clear {
    fn ceiling(&self) -> usize {
        CEILING
    }
}

/// Reads decrypted fragments off the blocking reader without blocking Tokio.
pub struct ClearSource {
    reader: Option<Reader<Fairplay>>,
}

impl ClearSource {
    pub fn new(reader: Reader<Fairplay>) -> Self {
        Self {
            reader: Some(reader),
        }
    }
}

impl Source for ClearSource {
    async fn chunk(&mut self) -> anyhow::Result<Option<bytes::Bytes>> {
        let mut reader = self
            .reader
            .take()
            .ok_or_else(|| io::Error::other("apple reader is unavailable"))?;
        let (reader_back, data) = tokio::task::spawn_blocking(move || {
            let mut data = vec![0; 128 * 1024];
            let count = reader.read(&mut data)?;
            data.truncate(count);
            Ok::<_, io::Error>((reader, data))
        })
        .await??;
        self.reader = Some(reader_back);
        Ok((!data.is_empty()).then(|| bytes::Bytes::from(data)))
    }
}

/// Reads one decrypted segment at a time from a spool holding encrypted audio.
pub struct Fairplay {
    playlist: Playlist,
    contexts: Vec<Key>,
    head_size: usize,
    opened: Option<(usize, Vec<u8>)>,
}

impl Fairplay {
    pub fn new(playlist: Playlist, contexts: Vec<Cbc2ContextCandidate>) -> Self {
        let head_size = playlist.segments[0].start;
        let contexts = contexts
            .into_iter()
            .map(|context| {
                let (key, iv) = context.sample_material();
                Key::new(key, iv)
            })
            .collect();
        Self {
            playlist,
            contexts,
            head_size,
            opened: None,
        }
    }

    /// Opens a complete segment into memory and leaves the encrypted spool untouched.
    fn open_segment(&mut self, spool: &Spool, index: usize) -> io::Result<&[u8]> {
        if self.opened.as_ref().is_none_or(|(held, _)| *held != index) {
            let segment = &self.playlist.segments[index];
            let mut data = spool.bytes(0..self.head_size)?;
            data.extend_from_slice(&spool.bytes(segment.start..segment.start + segment.len)?);
            let playlist = Playlist {
                url: String::new(),
                size: data.len(),
                duration: segment.duration,
                keys: Vec::new(),
                segments: vec![Segment {
                    start: self.head_size,
                    ..segment.clone()
                }],
            };
            let layout = audio::layout(&data, &playlist).map_err(|error| {
                io::Error::other(format!("cannot read apple audio segment: {error}"))
            })?;
            if layout.codec != "alac" && layout.codec != "mp4a" {
                return Err(io::Error::other(
                    "apple audio codec does not match the playlist",
                ));
            }
            let samples = layout
                .samples
                .iter()
                .map(|sample| cbc::Sample {
                    start: sample.start,
                    len: sample.size,
                    key: sample.key,
                })
                .collect::<Vec<_>>();
            if !cbc::decrypt_samples(&mut data, &samples, &self.contexts) {
                return Err(io::Error::other(
                    "apple sample has an invalid range or license",
                ));
            }
            for (position, bytes) in layout.patches {
                data[position..position + 4].copy_from_slice(&bytes);
            }
            self.opened = Some((index, data));
        }
        Ok(&self.opened.as_ref().expect("segment just opened").1)
    }
}

impl Body for Fairplay {
    fn limit(&mut self, spool: &mut Spool, _complete: bool) -> usize {
        let completed = self
            .playlist
            .segments
            .partition_point(|segment| segment.start + segment.len <= spool.len());
        match completed {
            0 => 0,
            count => {
                let segment = &self.playlist.segments[count - 1];
                segment.start + segment.len
            }
        }
    }

    fn read(&mut self, spool: &mut Spool, mut start: usize, mut out: &mut [u8]) -> io::Result<()> {
        while !out.is_empty() {
            let index = match start < self.head_size {
                true => 0,
                false => self
                    .playlist
                    .segments
                    .partition_point(|segment| segment.start <= start)
                    .checked_sub(1)
                    .ok_or_else(|| io::Error::other("apple audio range is invalid"))?,
            };
            let segment = &self.playlist.segments[index];
            let (offset, end) = match start < self.head_size {
                true => (start, self.head_size),
                false => (
                    self.head_size + start - segment.start,
                    segment.start + segment.len,
                ),
            };
            let count = out.len().min(end - start);
            let data = self.open_segment(spool, index)?;
            out[..count].copy_from_slice(&data[offset..offset + count]);
            start += count;
            out = &mut out[count..];
        }
        Ok(())
    }

    fn ceiling(&self) -> usize {
        CEILING
    }
}
