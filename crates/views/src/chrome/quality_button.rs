use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{Context, Entity, FontWeight, Render, SharedString, Window, div};
use i18n::t;
use music::Encoding;
use router::{Destination, SettingsPage, navigate};
use state::{Playback, Sonora};
use ui::{ActiveTheme as _, Menu, MenuItem, Picker, Popovers, Text};

/// The player bar's audio-quality control and its current stream details.
pub(crate) struct QualityButton {
    playback: Entity<Playback>,
    popovers: Popovers,
}

impl QualityButton {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let playback = Sonora::global(cx).playback.clone();
        cx.observe(&playback, |_, _, cx| cx.notify()).detach();
        Self {
            playback,
            popovers: Popovers::default(),
        }
    }

    /// Whether the quality details are open over the fullscreen player.
    pub fn open(&self) -> bool {
        self.popovers.shows("player-quality")
    }
}

impl Render for QualityButton {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let signal = self.playback.read(cx).track_signal().flatten();
        let lossless = signal
            .and_then(|signal| signal.encoding)
            .is_some_and(|encoding| encoding.depth().is_some());
        let (title, detail) = match signal {
            Some(signal) => {
                let rate = match signal.rate % 1000 {
                    0 => (signal.rate / 1000).to_string(),
                    _ => format!("{:.1}", f64::from(signal.rate) / 1000.0),
                };
                let detail = match signal.encoding {
                    Some(Encoding::Alac { depth }) => Some(lossless_detail("ALAC", depth, &rate)),
                    Some(Encoding::Flac { depth, .. }) => {
                        Some(lossless_detail("FLAC", depth, &rate))
                    }
                    Some(Encoding::Pcm { depth }) => Some(lossless_detail("PCM", depth, &rate)),
                    Some(Encoding::Aac { kbps }) => Some(lossy_detail("AAC", kbps)),
                    Some(Encoding::Vorbis { kbps }) => Some(lossy_detail("Vorbis", kbps)),
                    Some(Encoding::Mp3 { kbps }) => Some(lossy_detail("MP3", kbps)),
                    Some(Encoding::Opus { kbps }) => Some(lossy_detail("Opus", kbps)),
                    Some(Encoding::Other) | None => None,
                };
                let title = match (lossless, signal.rate > 48_000, detail.is_some()) {
                    (true, true, _) => t!("player-quality-hi-res"),
                    (true, false, _) => t!("player-quality-lossless-title"),
                    (false, _, true) => t!("player-quality-compressed"),
                    (false, _, false) => t!("player-quality-unknown"),
                };
                (title, detail)
            }
            None => (t!("player-quality-unavailable"), None),
        };
        let accessible = match &detail {
            Some(detail) => t!(
                "player-quality-summary",
                title = title.to_string(),
                detail = detail.to_string()
            ),
            None => title.clone(),
        };
        let header = div()
            .id("player-quality-details")
            .role(Role::Group)
            .aria_label(accessible)
            .flex()
            .flex_col()
            .gap(theme.metrics.pad / 2.)
            .p(theme.metrics.pad * 1.5)
            .child(
                div()
                    .text_size(theme.text(Text::Small))
                    .text_color(theme.muted_foreground)
                    .child(t!("player-quality")),
            )
            .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
            .when_some(detail, |this, detail| {
                this.child(
                    div()
                        .text_size(theme.text(Text::Small))
                        .text_color(theme.muted_foreground)
                        .child(detail),
                )
            });
        let menu = Menu::new("player-quality-menu")
            .w(Picker::WIDE)
            .name(t!("player-quality"))
            .header(header)
            .item(MenuItem::separator("player-quality-separator"))
            .item(
                MenuItem::new("player-quality-settings", t!("player-quality-settings"))
                    .icon("icons/settings.svg")
                    .on_click(|_, _, cx| {
                        navigate(Destination::Settings(SettingsPage::Playback), cx)
                    }),
            );
        Picker::icon("player-quality", &self.popovers, "icons/gauge.svg")
            .name(t!("player-quality"))
            .tooltip_above("player-quality")
            .tint(theme.muted_foreground)
            .when(lossless, |picker| picker.status(theme.primary))
            .menu(menu)
    }
}

/// Formats the codec and precision of the actual lossless stream.
fn lossless_detail(codec: &str, depth: u8, rate: &str) -> SharedString {
    t!(
        "player-quality-format",
        codec = codec.to_owned(),
        depth = i64::from(depth),
        rate = rate.to_owned()
    )
}

/// Formats the actual codec and bitrate of a compressed stream.
fn lossy_detail(codec: &str, kbps: u32) -> SharedString {
    t!(
        "player-quality-lossy",
        codec = codec.to_owned(),
        kbps = i64::from(kbps)
    )
}
