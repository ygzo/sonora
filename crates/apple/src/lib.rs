//! Apple Music catalog, account and playback support.
//!
//! Native sign-in provisions an account session for FairPlay playback through the shared
//! playback engine and sound path.
//!
//! The library, search, albums, artists, playlists, stations and what Apple recommends all come
//! from the same endpoints the web player calls, described in [`client`].

mod auth;
mod client;
mod links;
mod lyrics;
mod native;
mod native_stream;
mod playback;
mod recommend;
mod upload;
mod wire;

use std::sync::Arc;

use anyhow::{Context as _, Result};
use async_trait::async_trait;
use music::{
    Arrival, Capabilities, Catalog, InputSource, MusicApi as _, MusicProvider, PromptSink,
    ProviderSession, Shape, SignIn, SignInFailure, SignInProblem, SignInPrompt,
};

use crate::playback::Factory;
pub use client::AppleClient;
pub use lyrics::AppleLyrics;

/// The account token a run without a window uses: whatever `SONORA_APPLE_MEDIA_USER_TOKEN`
/// names, or the one the sign-in window stored.
pub fn account() -> Option<String> {
    auth::load()
}

pub struct AppleProvider;

impl AppleProvider {
    pub fn new() -> Self {
        Self
    }

    async fn connect(secret: &str) -> Result<ProviderSession> {
        let token = auth::user_token(secret)?;
        let client = AppleClient::connect(&token)
            .await
            .context("cannot reach apple music with that account")?;
        session(client).await
    }

    async fn restore_stored() -> Result<Option<ProviderSession>> {
        let mut token = auth::load();
        if native::available() {
            match native::refresh().await {
                Ok(refreshed) => token = Some(refreshed),
                Err(error) => {
                    log::warn!("apple: cannot refresh the native account: {error:#}");
                }
            }
        }
        let Some(token) = token else {
            return Ok(None);
        };
        match AppleClient::connect(&token).await {
            Ok(client) => {
                let session = session(client).await?;
                auth::store(&token)?;
                Ok(Some(session))
            }
            Err(error) if music::trouble::offline(&format!("{error:#}")) => Err(error),
            Err(error) => {
                log::warn!("apple: the stored account is no longer usable: {error:#}");
                Ok(None)
            }
        }
    }
}

/// Refuses an account Apple says has no active subscription, since every library read and
/// every play would fail for it. A check that cannot be made lets the account through.
async fn entitled(client: &AppleClient) -> Result<()> {
    match client.subscribed().await {
        Ok(Some(false)) => {
            log::warn!(
                "apple: the account has no active subscription in storefront {}",
                client.storefront()
            );
            Err(anyhow::Error::new(SignInFailure(
                SignInProblem::Subscription,
            )))
        }
        Ok(_) => Ok(()),
        Err(error) if music::trouble::offline(&format!("{error:#}")) => Err(error),
        Err(error) => {
            log::debug!("apple: cannot read the subscription status: {error:#}");
            Ok(())
        }
    }
}

/// Loads the account's independent setup data together once the storefront is known.
async fn session(mut client: AppleClient) -> Result<ProviderSession> {
    let (_, profile, root_genre) = tokio::try_join!(entitled(&client), client.profile(), async {
        Ok(client.read_root_genre().await)
    })?;
    client.set_root_genre(root_genre);
    Ok(ProviderSession {
        profile,
        api: Arc::new(client.clone()),
        playback: Arc::new(Factory::new(client)),
        // The library is what the listener added, and favorites are a separate set on top of
        // it. Songs and albums go into it apart from the star, and a favorited song still
        // lands in it through the account's Add Favorite Songs to Library setting, which is on
        // by default.
        shape: Shape::Catalog(Catalog::Editable),
        authenticated: true,
        // Apple keeps no play counts. Stations it does have, through the same endpoint the web
        // player's autoplay uses. An artist can be favorited like anything else, and pins live
        // behind `me/library/pins`. A download only saves the fetch, since every play still
        // needs a license. A library song or one in your own playlist carries no date, but both
        // are listed in the order they were added. The library comes newest first because its
        // listing asks Apple to sort that way, and your own playlists come oldest first.
        capabilities: Capabilities {
            radio: true,
            follow_artists: true,
            pins: true,
            keeps: true,
            downloads: true,
            plain_downloads: true,
            qualities: native::QUALITIES,
            song_arrival: Some(Arrival::NewestFirst),
            playlist_arrival: Some(Arrival::OldestFirst),
            ..Capabilities::NONE
        },
    })
}

impl Default for AppleProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MusicProvider for AppleProvider {
    fn name(&self) -> &'static str {
        "Apple Music"
    }

    fn slug(&self) -> &'static str {
        "apple"
    }

    fn link(&self, link: &str) -> Option<music::link::Linked> {
        links::read(link)
    }

    fn reach(&self) -> Option<String> {
        Some("music.apple.com".to_owned())
    }

    fn sign_in_options(&self) -> Vec<SignIn> {
        vec![SignIn::Credentials {
            server: String::new(),
            username: String::new(),
            password: String::new(),
        }]
    }

    fn stored(&self) -> bool {
        auth::stored() || native::available()
    }

    fn public_art(&self) -> bool {
        // artwork lives on mzstatic, open to anyone with the url
        true
    }

    fn protected(&self) -> bool {
        false
    }

    async fn restore(&self) -> Result<Option<ProviderSession>> {
        Self::restore_stored().await
    }

    async fn sign_in(
        &self,
        method: SignIn,
        prompt: PromptSink,
        mut input: InputSource,
    ) -> Result<ProviderSession> {
        match method {
            SignIn::Secret | SignIn::Default => {
                anyhow::bail!("apple music needs a native account sign-in")
            }
            SignIn::Anonymous => anyhow::bail!("apple music has no anonymous sign-in"),
            SignIn::Path(_) => anyhow::bail!("apple music does not sign in with a folder path"),
            SignIn::Credentials {
                username, password, ..
            } => {
                let login =
                    tokio::task::spawn_blocking(move || native::sign_in(username, password))
                        .await
                        .context("native apple sign-in task failed")??;
                let authenticated = match login {
                    native::Login::Verified(account) => account,
                    native::Login::VerificationRequired(pending) => {
                        prompt(SignInPrompt::VerificationCode);
                        let code = input.recv().await.context("sign-in was cancelled")?;
                        tokio::task::spawn_blocking(move || pending.verify(code.trim()))
                            .await
                            .context("native apple verification task failed")??
                    }
                };
                let mut session = Self::connect(&authenticated.token).await?;
                let previous = auth::load();
                auth::store(&authenticated.token)?;
                if let Err(error) = authenticated.save() {
                    match previous {
                        Some(token) => {
                            if let Err(restore) = auth::store(&token) {
                                log::warn!(
                                    "apple: cannot restore the previous account: {restore:#}"
                                );
                            }
                        }
                        None => auth::forget(),
                    }
                    return Err(error);
                }
                session.capabilities.qualities = native::QUALITIES;
                Ok(session)
            }
        }
    }

    fn sign_out(&self) {
        auth::forget();
        native::forget();
    }
}
