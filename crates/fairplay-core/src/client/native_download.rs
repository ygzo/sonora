//! Native AAC download descriptors. Parsing does not import account keybags or
//! turn legacy SINF records into a usable decryption key.
use super::{native_assets::parse_native_item, plist::Value, Error, NativeAssetAccountUpdate};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub struct NativeDownloadSinf {
    identifier: u32,
    sinf: Vec<u8>,
    sinf2: Option<Vec<u8>>,
}
impl NativeDownloadSinf {
    pub fn identifier(&self) -> u32 {
        self.identifier
    }
    pub fn sinf(&self) -> &[u8] {
        &self.sinf
    }
    pub fn sinf2(&self) -> Option<&[u8]> {
        self.sinf2.as_deref()
    }
}
impl fmt::Debug for NativeDownloadSinf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeDownloadSinf")
            .field("identifier", &self.identifier)
            .field("protection_data", &"[redacted]")
            .finish()
    }
}
pub struct NativeDownloadAacAsset {
    flavor: String,
    url: String,
    size: u64,
    kbps: u32,
    sample_rate: u32,
    sinfs: Vec<NativeDownloadSinf>,
}
impl NativeDownloadAacAsset {
    pub fn flavor(&self) -> &str {
        &self.flavor
    }
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn bitrate_kbps(&self) -> u32 {
        self.kbps
    }
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    pub fn sinfs(&self) -> &[NativeDownloadSinf] {
        &self.sinfs
    }
}
impl fmt::Debug for NativeDownloadAacAsset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeDownloadAacAsset")
            .field("flavor", &self.flavor)
            .field("size", &self.size)
            .field("kbps", &self.kbps)
            .field("url", &"[redacted]")
            .field("sinf_records", &self.sinfs.len())
            .finish()
    }
}
#[derive(Debug)]
pub struct NativeDownloadDiscoveryResponse {
    assets: Vec<NativeDownloadAacAsset>,
    account_updates: Vec<NativeAssetAccountUpdate>,
}
impl NativeDownloadDiscoveryResponse {
    pub fn assets(&self) -> &[NativeDownloadAacAsset] {
        &self.assets
    }
    /// Opaque updates must be imported by the matching account protection
    /// implementation before treating these as available offline keys.
    pub fn account_updates(&self) -> &[NativeAssetAccountUpdate] {
        &self.account_updates
    }
}
pub(super) fn integer(fields: &BTreeMap<String, Value>, key: &'static str) -> Result<u64, Error> {
    match fields.get(key) {
        Some(Value::Integer(v) | Value::String(v)) => {
            v.parse().map_err(|_| Error::InvalidInput(key))
        }
        _ => Err(Error::MissingField(key)),
    }
}
pub(super) fn string<'a>(
    fields: &'a BTreeMap<String, Value>,
    key: &'static str,
) -> Result<&'a str, Error> {
    match fields.get(key) {
        Some(Value::String(v)) if !v.is_empty() => Ok(v),
        _ => Err(Error::MissingField(key)),
    }
}
/// Read AAC M4P assets for exactly the requested song. Does not use webPlayback
/// or FPS streaming licensing; callers execute the authenticated native request.
pub fn parse_native_download_assets(
    input: &[u8],
    adam_id: &str,
) -> Result<NativeDownloadDiscoveryResponse, Error> {
    let (mut item, account_updates) = parse_native_item(input, adam_id, true)?;
    let Some(Value::Array(assets)) = item.remove("assets") else {
        return Err(Error::MissingField("native download assets"));
    };
    if assets.len() > 32 {
        return Err(Error::InvalidInput("too many native download assets"));
    }
    let mut result = Vec::new();
    let mut flavors = BTreeSet::new();
    for value in assets {
        let Value::Dictionary(mut asset) = value else {
            return Err(Error::InvalidInput("native download asset"));
        };
        let flavor = string(&asset, "flavor")?;
        if !matches!(flavor, "HQ" | "LW" | "SLW" | "LWHQ") {
            continue;
        }
        let flavor = flavor.to_owned();
        if !flavors.insert(flavor.clone()) {
            return Err(Error::InvalidInput("ambiguous native download flavor"));
        }
        let url = string(&asset, "URL")?.to_owned();
        super::anisette_provisioning::validate_endpoint(&url)?;
        if !url.split('?').next().is_some_and(|p| p.ends_with(".m4p")) {
            return Err(Error::InvalidInput("native AAC download URL"));
        }
        let size = integer(&asset, "file-size")?;
        if size == 0 {
            return Err(Error::InvalidInput("native download size"));
        }
        let Some(Value::Dictionary(metadata)) = asset.get("metadata") else {
            return Err(Error::MissingField("native download metadata"));
        };
        if integer(metadata, "itemId")?
            != adam_id
                .parse::<u64>()
                .map_err(|_| Error::InvalidInput("native download adamId"))?
        {
            return Err(Error::InvalidInput("native download metadata identifier"));
        }
        let kbps = integer(metadata, "bitRate")?
            .try_into()
            .map_err(|_| Error::InvalidInput("native download bitrate"))?;
        let sample_rate = integer(metadata, "sampleRate")?
            .try_into()
            .map_err(|_| Error::InvalidInput("native download sample rate"))?;
        if kbps == 0 || sample_rate == 0 {
            return Err(Error::InvalidInput("native download audio properties"));
        }
        let sinfs = parse_download_sinfs(&mut asset)?;
        result.push(NativeDownloadAacAsset {
            flavor,
            url,
            size,
            kbps,
            sample_rate,
            sinfs,
        });
    }
    if result.is_empty() {
        return Err(Error::MissingField("native AAC download assets"));
    }
    result.sort_by_key(|asset| std::cmp::Reverse((asset.kbps, asset.flavor == "HQ")));
    Ok(NativeDownloadDiscoveryResponse {
        assets: result,
        account_updates,
    })
}

pub(super) fn parse_download_sinfs(
    asset: &mut BTreeMap<String, Value>,
) -> Result<Vec<NativeDownloadSinf>, Error> {
    let Some(Value::Array(records)) = asset.remove("sinfs") else {
        return Err(Error::MissingField("native download sinfs"));
    };
    if records.is_empty() || records.len() > 64 {
        return Err(Error::InvalidInput("native download sinf count"));
    }
    let mut ids = BTreeSet::new();
    let mut sinfs = Vec::new();
    for record in records {
        let Value::Dictionary(mut record) = record else {
            return Err(Error::InvalidInput("native download sinf"));
        };
        let identifier = integer(&record, "id")?
            .try_into()
            .map_err(|_| Error::InvalidInput("native download sinf identifier"))?;
        if !ids.insert(identifier) {
            return Err(Error::InvalidInput(
                "ambiguous native download sinf identifier",
            ));
        }
        let Some(Value::Data(sinf)) = record.remove("sinf") else {
            return Err(Error::MissingField("native download sinf bytes"));
        };
        if sinf.len() < 8
            || sinf.get(4..8) != Some(b"sinf")
            || u32::from_be_bytes(sinf[..4].try_into().unwrap()) as usize != sinf.len()
        {
            return Err(Error::InvalidInput("native download sinf box"));
        }
        let sinf2 = match record.remove("sinf2") {
            None => None,
            Some(Value::Data(bytes)) if !bytes.is_empty() => Some(bytes),
            _ => return Err(Error::InvalidInput("native download sinf2 bytes")),
        };
        sinfs.push(NativeDownloadSinf {
            identifier,
            sinf,
            sinf2,
        });
    }
    Ok(sinfs)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(asset: &str) -> String {
        format!("<plist><dict><key>status</key><integer>0</integer><key>songList</key><array><dict><key>songId</key><integer>123</integer><key>assets</key><array>{asset}</array></dict></array><key>subKeyBag</key><data>AQID</data></dict></plist>")
    }
    fn asset() -> String {
        "<dict><key>flavor</key><string>HQ</string><key>URL</key><string>https://example.test/track.m4p?accessKey=synthetic-secret</string><key>file-size</key><integer>12345</integer><key>metadata</key><dict><key>itemId</key><integer>123</integer><key>bitRate</key><integer>256</integer><key>sampleRate</key><integer>44100</integer></dict><key>sinfs</key><array><dict><key>id</key><integer>1</integer><key>sinf</key><data>AAAACHNpbmY=</data><key>sinf2</key><data>AQIDBA==</data></dict></array></dict>".into()
    }
    #[test]
    fn native_m4p_keeps_matching_asset_sinf_and_account_updates_separate() {
        let parsed = parse_native_download_assets(fixture(&asset()).as_bytes(), "123").unwrap();
        let a = &parsed.assets()[0];
        assert_eq!(a.flavor(), "HQ");
        assert_eq!(a.bitrate_kbps(), 256);
        assert_eq!(a.sample_rate(), 44100);
        assert_eq!(a.size(), 12345);
        assert_eq!(a.sinfs()[0].identifier(), 1);
        assert_eq!(a.sinfs()[0].sinf(), b"\0\0\0\x08sinf");
        assert_eq!(a.sinfs()[0].sinf2(), Some([1, 2, 3, 4].as_slice()));
        assert_eq!(parsed.account_updates()[0].field(), "subKeyBag");
        assert_eq!(parsed.account_updates()[0].bytes(), [1, 2, 3]);
        assert!(!format!("{parsed:?}").contains("synthetic-secret"));
        assert!(super::super::parse_native_asset_manifest_candidates(
            fixture(&asset()).as_bytes(),
            "123"
        )
        .is_err());
    }
    #[test]
    fn native_m4p_rejects_wrong_identifiers_failures_and_malformed_protection() {
        let valid = fixture(&asset());
        for bad in [
            valid.replace("<integer>0</integer>", "<integer>5</integer>"),
            valid.replace(
                "<key>songId</key><integer>123</integer>",
                "<key>songId</key><integer>456</integer>",
            ),
            valid.replace(
                "<key>itemId</key><integer>123</integer>",
                "<key>itemId</key><integer>456</integer>",
            ),
            valid.replace("https://example.test/", "http://example.test/"),
            valid.replace("track.m4p", "master.m3u8"),
            valid.replace("AAAACHNpbmY=", "AAAACXNpbmY="),
            valid.replace(
                "<key>sinf2</key><data>AQIDBA==</data>",
                "<key>sinf2</key><string>wrong type</string>",
            ),
            fixture(&(asset() + &asset())),
        ] {
            assert!(parse_native_download_assets(bad.as_bytes(), "123").is_err());
        }
    }
}
