//! Authenticated native music-video download descriptors. Stream manifests and
//! account-bound download licenses are distinct delivery paths.
use super::{
    native_assets::parse_native_item,
    native_download::{integer, parse_download_sinfs, string},
    plist::Value,
    Error, NativeAssetAccountUpdate, NativeDownloadSinf,
};
use std::collections::BTreeSet;

pub struct NativeDownloadVideoAsset {
    flavor: String,
    url: String,
    size: u64,
    duration_millis: u64,
    sinfs: Vec<NativeDownloadSinf>,
}
impl NativeDownloadVideoAsset {
    pub fn flavor(&self) -> &str {
        &self.flavor
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn duration_millis(&self) -> u64 {
        self.duration_millis
    }
    pub fn sinfs(&self) -> &[NativeDownloadSinf] {
        &self.sinfs
    }
}
impl std::fmt::Debug for NativeDownloadVideoAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NativeDownloadVideoAsset")
            .field("flavor", &self.flavor)
            .field("bytes", &self.size)
            .field("license_count", &self.sinfs.len())
            .finish_non_exhaustive()
    }
}
#[derive(Debug)]
pub struct NativeVideoDiscoveryResponse {
    assets: Vec<NativeDownloadVideoAsset>,
    updates: Vec<NativeAssetAccountUpdate>,
}
impl NativeVideoDiscoveryResponse {
    pub fn assets(&self) -> &[NativeDownloadVideoAsset] {
        &self.assets
    }
    pub fn account_updates(&self) -> &[NativeAssetAccountUpdate] {
        &self.updates
    }
}

/// Parse the native M4V offers for the requested item, retaining the original
/// SINF identifiers. This neither imports account updates nor decrypts media.
pub fn parse_native_video_download_assets(
    input: &[u8],
    adam_id: &str,
) -> Result<NativeVideoDiscoveryResponse, Error> {
    let (mut item, updates) = parse_native_item(input, adam_id, true)?;
    let Some(Value::Array(assets)) = item.remove("assets") else {
        return Err(Error::MissingField("native video assets"));
    };
    if assets.len() > 32 {
        return Err(Error::InvalidInput("too many native video assets"));
    }
    let mut result = Vec::new();
    let mut flavors = BTreeSet::new();
    for asset in assets {
        let Value::Dictionary(mut asset) = asset else {
            return Err(Error::InvalidInput("native video asset"));
        };
        let flavor = string(&asset, "flavor")?;
        if !matches!(flavor, "SDMV" | "480p" | "hdmv" | "1080p") {
            continue;
        }
        if !flavors.insert(flavor.to_owned()) {
            return Err(Error::InvalidInput("ambiguous native video flavor"));
        }
        let flavor = flavor.to_owned();
        let url = string(&asset, "URL")?.to_owned();
        super::anisette_provisioning::validate_endpoint(&url)?;
        if !url.split('?').next().is_some_and(|p| p.ends_with(".m4v")) {
            return Err(Error::InvalidInput("native video download URL"));
        }
        let size = integer(&asset, "file-size")?;
        let Some(Value::Dictionary(metadata)) = asset.get("metadata") else {
            return Err(Error::MissingField("native video metadata"));
        };
        if string(metadata, "kind")? != "music-video"
            || integer(metadata, "itemId")?
                != adam_id
                    .parse::<u64>()
                    .map_err(|_| Error::InvalidInput("native video identifier"))?
        {
            return Err(Error::InvalidInput(
                "native video metadata identifier or type",
            ));
        }
        let duration_millis = integer(metadata, "duration")?;
        if size == 0 || duration_millis == 0 {
            return Err(Error::InvalidInput("native video size or duration"));
        }
        let sinfs = parse_download_sinfs(&mut asset)?;
        result.push(NativeDownloadVideoAsset {
            flavor,
            url,
            size,
            duration_millis,
            sinfs,
        });
    }
    if result.is_empty() {
        return Err(Error::MissingField("native video download assets"));
    }
    Ok(NativeVideoDiscoveryResponse {
        assets: result,
        updates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn asset() -> String {
        "<dict><key>flavor</key><string>1080p</string><key>URL</key><string>https://example.test/private.m4v</string><key>file-size</key><integer>1234</integer><key>metadata</key><dict><key>kind</key><string>music-video</string><key>itemId</key><integer>123</integer><key>duration</key><integer>1000</integer></dict><key>sinfs</key><array><dict><key>id</key><integer>2</integer><key>sinf</key><data>AAAACHNpbmY=</data></dict><dict><key>id</key><integer>1</integer><key>sinf</key><data>AAAACHNpbmY=</data></dict></array></dict>".into()
    }
    fn response(assets: &str) -> Vec<u8> {
        format!("<plist><dict><key>status</key><integer>0</integer><key>songList</key><array><dict><key>songId</key><integer>123</integer><key>assets</key><array>{assets}</array></dict></array></dict></plist>").into_bytes()
    }
    #[test]
    fn video_offers_preserve_license_ids_without_assuming_response_order() {
        let v = parse_native_video_download_assets(&response(&asset()), "123").unwrap();
        let a = &v.assets()[0];
        assert_eq!(
            (a.flavor(), a.size(), a.duration_millis()),
            ("1080p", 1234, 1000)
        );
        assert_eq!(
            a.sinfs().iter().map(|s| s.identifier()).collect::<Vec<_>>(),
            [2, 1]
        );
        assert!(!format!("{v:?}").contains("private.m4v"));
    }
    #[test]
    fn video_offers_reject_wrong_items_types_duplicates_and_malformed_metadata() {
        let a = asset();
        for bad in [
            a.replace("music-video", "song"),
            a.replace("<integer>123</integer>", "<integer>124</integer>"),
            a.replace("https://", "http://"),
            a.replace(".m4v", ".m4p"),
            a.replace("<integer>1000</integer>", "<integer>0</integer>"),
            a.replace("<integer>2</integer>", "<integer>1</integer>"),
            a.repeat(2),
        ] {
            assert!(parse_native_video_download_assets(&response(&bad), "123").is_err());
        }
        assert!(parse_native_video_download_assets(&response(&a), "999").is_err());
    }
}
