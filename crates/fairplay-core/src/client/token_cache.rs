//! Native compatibility with wrapper plaintext token files and JSON cache.
use super::{normalize_storefront, Error, Tokens, MAX_RESPONSE_BYTES};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

/// Local bound per plaintext file, before trimming. No JSON/base64 decoding.
const MAX_TOKEN_FILE_BYTES: usize = 64 * 1024;

fn read_bounded(path: &Path, limit: usize) -> Result<Vec<u8>, Error> {
    if !std::fs::metadata(&path)
        .map_err(|_| Error::TokenCache)?
        .is_file()
    {
        return Err(Error::TokenCache);
    }
    let file = File::open(path).map_err(|_| Error::TokenCache)?;
    if !file.metadata().map_err(|_| Error::TokenCache)?.is_file() {
        return Err(Error::TokenCache);
    }
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::TokenCache)?;
    if bytes.len() > limit {
        return Err(Error::TokenCache);
    }
    Ok(bytes)
}

fn read_field(directory: &Path, filename: &'static str) -> Result<String, Error> {
    let content = String::from_utf8(read_bounded(
        &directory.join(filename),
        MAX_TOKEN_FILE_BYTES,
    )?)
    .map_err(|_| Error::TokenCache)?;
    // Exact read_token_file behavior: only trailing space, LF and CR.
    Ok(content.trim_end_matches([' ', '\n', '\r']).to_owned())
}

static CACHE_SEQUENCE: AtomicU64 = AtomicU64::new(0);
struct PendingCache {
    path: PathBuf,
    file: Option<File>,
    committed: bool,
}
impl Drop for PendingCache {
    fn drop(&mut self) {
        // Close before unlinking, including on platforms that lock open files.
        self.file.take();
        if !self.committed {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
fn stage_cache(directory: &Path) -> Result<PendingCache, Error> {
    for _ in 0..32 {
        let sequence = CACHE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(
            ".token_cache.json.{}.{sequence}.tmp",
            std::process::id()
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => {
                return Ok(PendingCache {
                    path,
                    file: Some(file),
                    committed: false,
                })
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(Error::TokenCache),
        }
    }
    Err(Error::TokenCache)
}

impl Tokens {
    /// Read only token_cache.json in an explicit directory, bounded to the same
    /// response-size limit as from_cache_json. No plaintext-file fallback,
    /// directory creation, refresh or partial cache acceptance.
    pub fn from_wrapper_cache_json_file(directory: impl AsRef<Path>) -> Result<Self, Error> {
        let bytes = read_bounded(
            &directory.as_ref().join("token_cache.json"),
            MAX_RESPONSE_BYTES,
        )?;
        Self::from_cache_json(&bytes)
    }

    /// Save the complete JSON cache through a unique create-new file in the
    /// destination directory, flush it, then rename it over token_cache.json.
    /// Validation completes before any file is created. Errors leave the old
    /// cache intact and clean up this call's temporary file. No directory is
    /// created; caller must supply an existing, trusted directory.
    ///
    /// Temporary files use mode 0600 on Unix. Replacements install that new
    /// file (existing permissions/ACLs are not copied). Visibility is atomic
    /// where the OS supports replace-by-rename; if replacement is unsupported,
    /// return an error without removing the destination. Parent-directory
    /// durability across power loss is not guaranteed. Concurrent writers use
    /// separate files and the last successful rename wins; no cross-process
    /// lock, cache merge or multi-file transaction is provided.
    pub fn save_wrapper_cache_json(&self, directory: impl AsRef<Path>) -> Result<(), Error> {
        let json = self.to_cache_json()?;
        if json.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        let directory = directory.as_ref();
        let mut pending = stage_cache(directory)?;
        let file = pending.file.as_mut().ok_or(Error::TokenCache)?;
        file.write_all(json.as_bytes())
            .map_err(|_| Error::TokenCache)?;
        file.sync_all().map_err(|_| Error::TokenCache)?;
        drop(pending.file.take());
        std::fs::rename(&pending.path, directory.join("token_cache.json"))
            .map_err(|_| Error::TokenCache)?;
        pending.committed = true;
        Ok(())
    }

    /// Load DEV_TOKEN, MUSIC_TOKEN and STOREFRONT_ID from an explicit wrapper
    /// directory. All three are required and validated before returning.
    /// Numeric storefronts normalize through the pinned wrapper mapping.
    /// Reads only these files, never falls back to JSON/another directory and
    /// never writes or refreshes credentials. Missing, unreadable, invalid UTF-8
    /// and over-64-KiB files return errors without paths or secret values.
    ///
    /// The files are not an atomic set; use an offline copy or coordinate with
    /// the writer. Loading does not establish account ownership or freshness.
    pub fn from_wrapper_token_files(directory: impl AsRef<Path>) -> Result<Self, Error> {
        let directory = directory.as_ref();
        let dev_token = read_field(directory, "DEV_TOKEN")?;
        let music_token = read_field(directory, "MUSIC_TOKEN")?;
        let storefront_id = normalize_storefront(&read_field(directory, "STOREFRONT_ID")?)
            .ok_or(Error::InvalidInput("cached storefront"))?;
        let tokens = Self {
            dev_token,
            music_token,
            storefront_id,
        };
        tokens.validate()?;
        // File tokens have the same non-whitespace syntax as HTTP token results.
        if [&tokens.dev_token, &tokens.music_token]
            .iter()
            .any(|value| !value.bytes().all(|b| (33..127).contains(&b)))
        {
            return Err(Error::InvalidInput("cached token"));
        }
        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    static TEST_DIRECTORY_SEQUENCE: AtomicU64 = AtomicU64::new(0);
    struct Directory(std::path::PathBuf);
    impl Directory {
        fn new() -> Self {
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "temari-tokens-{}-{n}-{}",
                std::process::id(),
                TEST_DIRECTORY_SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir(&dir).unwrap();
            for (name, value) in [
                ("DEV_TOKEN", "synthetic-dev\r\n "),
                ("MUSIC_TOKEN", "synthetic-user \n"),
                ("STOREFRONT_ID", "143480-1,31\n"),
            ] {
                std::fs::write(dir.join(name), value).unwrap();
            }
            Self(dir)
        }
    }
    impl Drop for Directory {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
    #[test]
    fn plaintext_files_match_exact_trimming_and_leave_source_bytes_unchanged() {
        let dir = Directory::new();
        let before: Vec<_> = ["DEV_TOKEN", "MUSIC_TOKEN", "STOREFRONT_ID"]
            .map(|n| std::fs::read(dir.0.join(n)).unwrap())
            .into();
        let tokens = Tokens::from_wrapper_token_files(&dir.0).unwrap();
        assert_eq!(tokens.dev_token, "synthetic-dev");
        assert_eq!(tokens.music_token, "synthetic-user");
        assert_eq!(tokens.storefront_id, "tr");
        assert!(!format!("{tokens:?}").contains("synthetic-"));
        for (name, bytes) in ["DEV_TOKEN", "MUSIC_TOKEN", "STOREFRONT_ID"]
            .into_iter()
            .zip(before)
        {
            assert_eq!(std::fs::read(dir.0.join(name)).unwrap(), bytes);
        }
        std::fs::write(dir.0.join("STOREFRONT_ID"), "US").unwrap();
        assert_eq!(
            Tokens::from_wrapper_token_files(&dir.0)
                .unwrap()
                .storefront_id,
            "us"
        );
    }
    #[test]
    fn plaintext_cache_requires_complete_files_without_implicit_json_fallback() {
        let dir = Directory::new();
        std::fs::remove_file(dir.0.join("MUSIC_TOKEN")).unwrap();
        std::fs::write(
            dir.0.join("token_cache.json"),
            br#"{"music_token":"another-source"}"#,
        )
        .unwrap();
        assert_eq!(
            Tokens::from_wrapper_token_files(&dir.0),
            Err(Error::TokenCache)
        );
        assert!(!dir.0.join("MUSIC_TOKEN").exists());
        assert_eq!(
            Tokens::from_wrapper_token_files(dir.0.join("missing")),
            Err(Error::TokenCache)
        );
        assert!(!dir.0.join("missing").exists());
    }
    #[test]
    fn plaintext_cache_rejects_invalid_encoding_syntax_and_oversized_files() {
        let dir = Directory::new();
        for bytes in [
            b"".as_slice(),
            b"   \r\n",
            b" leading",
            b"trailing\t",
            b"private\r\nInjected: value",
            b"bad\0token",
            b"\xff",
        ] {
            std::fs::write(dir.0.join("MUSIC_TOKEN"), bytes).unwrap();
            let error = Tokens::from_wrapper_token_files(&dir.0).unwrap_err();
            assert!(!error.to_string().contains("private"));
            assert!(!error.to_string().contains(dir.0.to_str().unwrap()));
        }
        std::fs::write(dir.0.join("MUSIC_TOKEN"), vec![b'x'; MAX_TOKEN_FILE_BYTES]).unwrap();
        assert_eq!(
            Tokens::from_wrapper_token_files(&dir.0)
                .unwrap()
                .music_token
                .len(),
            MAX_TOKEN_FILE_BYTES
        );
        std::fs::write(
            dir.0.join("MUSIC_TOKEN"),
            vec![b'x'; MAX_TOKEN_FILE_BYTES + 1],
        )
        .unwrap();
        assert_eq!(
            Tokens::from_wrapper_token_files(&dir.0),
            Err(Error::TokenCache)
        );
        std::fs::write(dir.0.join("MUSIC_TOKEN"), "valid").unwrap();
        std::fs::write(dir.0.join("STOREFRONT_ID"), "unknown").unwrap();
        assert_eq!(
            Tokens::from_wrapper_token_files(&dir.0),
            Err(Error::InvalidInput("cached storefront"))
        );
    }
    fn sample_tokens(value: &str) -> Tokens {
        Tokens {
            dev_token: format!("dev-{value}"),
            music_token: format!("music-{value}"),
            storefront_id: "us".into(),
        }
    }
    fn staging_files(directory: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(directory)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(".token_cache.json.")
            })
            .collect()
    }
    #[test]
    fn json_cache_file_round_trip_uses_wrapper_schema_and_private_unix_permissions() {
        let directory = Directory::new();
        let old_plaintext = std::fs::read(directory.0.join("MUSIC_TOKEN")).unwrap();
        let tokens = sample_tokens("first");
        tokens.save_wrapper_cache_json(&directory.0).unwrap();
        assert_eq!(
            Tokens::from_wrapper_cache_json_file(&directory.0).unwrap(),
            tokens
        );
        let bytes = std::fs::read(directory.0.join("token_cache.json")).unwrap();
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value.as_object().unwrap().len(), 3);
        assert_eq!(value["music_token"], "music-first");
        assert_eq!(
            std::fs::read(directory.0.join("MUSIC_TOKEN")).unwrap(),
            old_plaintext
        );
        assert!(staging_files(&directory.0).is_empty());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(directory.0.join("token_cache.json"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            sample_tokens("second")
                .save_wrapper_cache_json(&directory.0)
                .unwrap();
            assert_eq!(
                Tokens::from_wrapper_cache_json_file(&directory.0).unwrap(),
                sample_tokens("second")
            );
        }
    }
    #[test]
    fn json_cache_validation_and_rename_failures_preserve_destination_and_cleanup() {
        let directory = Directory::new();
        let path = directory.0.join("token_cache.json");
        sample_tokens("old")
            .save_wrapper_cache_json(&directory.0)
            .unwrap();
        let before = std::fs::read(&path).unwrap();
        let mut invalid = sample_tokens("private");
        invalid.music_token = "private\r\nInjected: yes".into();
        let error = invalid.save_wrapper_cache_json(&directory.0).unwrap_err();
        assert!(!error.to_string().contains("private"));
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(staging_files(&directory.0).is_empty());
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("keep"), "untouched").unwrap();
        std::fs::write(directory.0.join("token_cache.json.tmp"), "other-writer").unwrap();
        assert_eq!(
            sample_tokens("new").save_wrapper_cache_json(&directory.0),
            Err(Error::TokenCache)
        );
        assert_eq!(std::fs::read(path.join("keep")).unwrap(), b"untouched");
        assert_eq!(
            std::fs::read(directory.0.join("token_cache.json.tmp")).unwrap(),
            b"other-writer"
        );
        assert!(staging_files(&directory.0).is_empty());
    }
    #[test]
    fn json_cache_loading_is_bounded_and_missing_paths_are_never_created() {
        let directory = Directory::new();
        assert_eq!(
            Tokens::from_wrapper_cache_json_file(&directory.0),
            Err(Error::TokenCache)
        );
        assert!(!directory.0.join("token_cache.json").exists());
        let absent = directory.0.join("absent");
        assert_eq!(
            sample_tokens("valid").save_wrapper_cache_json(&absent),
            Err(Error::TokenCache)
        );
        assert!(!absent.exists());
        std::fs::write(directory.0.join("token_cache.json"), b"{").unwrap();
        assert_eq!(
            Tokens::from_wrapper_cache_json_file(&directory.0),
            Err(Error::InvalidJson)
        );
        let file = File::create(directory.0.join("token_cache.json")).unwrap();
        file.set_len(MAX_RESPONSE_BYTES as u64 + 1).unwrap();
        drop(file);
        assert_eq!(
            Tokens::from_wrapper_cache_json_file(&directory.0),
            Err(Error::TokenCache)
        );
        let before = std::fs::metadata(directory.0.join("token_cache.json"))
            .unwrap()
            .len();
        let mut large = sample_tokens("large");
        large.dev_token = "x".repeat(MAX_RESPONSE_BYTES);
        assert_eq!(
            large.save_wrapper_cache_json(&directory.0),
            Err(Error::ResponseTooLarge)
        );
        assert_eq!(
            std::fs::metadata(directory.0.join("token_cache.json"))
                .unwrap()
                .len(),
            before
        );
        assert!(staging_files(&directory.0).is_empty());
    }
    #[cfg(unix)]
    #[test]
    fn json_cache_replacement_replaces_symlink_without_modifying_its_target() {
        use std::os::unix::fs::symlink;
        let directory = Directory::new();
        let target = directory.0.join("other-file");
        std::fs::write(&target, "original").unwrap();
        symlink(&target, directory.0.join("token_cache.json")).unwrap();
        sample_tokens("new")
            .save_wrapper_cache_json(&directory.0)
            .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"original");
        assert!(
            !std::fs::symlink_metadata(directory.0.join("token_cache.json"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            Tokens::from_wrapper_cache_json_file(&directory.0).unwrap(),
            sample_tokens("new")
        );
    }
    #[cfg(unix)]
    #[test]
    fn concurrent_json_cache_replacements_never_expose_mixed_credentials() {
        let directory = Directory::new();
        sample_tokens("initial")
            .save_wrapper_cache_json(&directory.0)
            .unwrap();
        let barrier = std::sync::Barrier::new(3);
        std::thread::scope(|scope| {
            for writer in ["a", "b"] {
                let directory = &directory;
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    for i in 0..20 {
                        sample_tokens(&format!("{writer}-{i}"))
                            .save_wrapper_cache_json(&directory.0)
                            .unwrap();
                    }
                });
            }
            barrier.wait();
            for _ in 0..100 {
                let t = Tokens::from_wrapper_cache_json_file(&directory.0).unwrap();
                assert_eq!(
                    t.dev_token.strip_prefix("dev-"),
                    t.music_token.strip_prefix("music-")
                );
                assert_eq!(t.storefront_id, "us");
            }
        });
        assert!(staging_files(&directory.0).is_empty());
    }
}
