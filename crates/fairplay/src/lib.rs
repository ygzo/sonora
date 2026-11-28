//! Apple Music FairPlay account, licensing, and audio framing.

pub mod audio;
pub mod license;
pub use fairplay_core::{client, protocol};

/// Errors while interpreting Apple Music audio and license responses.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn error<T>(message: &str) -> Result<T> {
    Err(message.to_owned().into())
}
