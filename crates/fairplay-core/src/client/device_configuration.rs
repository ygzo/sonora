//! Logical RequestContextConfig formatting and storefront resolution.
use super::{Error, SessionHeaders};
use std::fmt;

/// Derive the wrapper's Android ID from a fresh login username.
///
/// This preserves the wrapper's literal 64-bit initial value, which differs
/// from the standard FNV-1a offset basis. It hashes unmodified UTF-8 bytes and
/// formats sixteen lowercase hexadecimal characters. Empty input returns None:
/// the wrapper's service-mode branch instead reuses a configured/persisted ID.
/// This pure helper does not read account files or persist the resulting ID.
pub fn wrapper_android_id_from_username(username: &str) -> Option<String> {
    if username.is_empty() {
        return None;
    }
    let mut hash = 1_469_598_103_934_665_603u64;
    for byte in username.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(1_099_511_628_211);
    }
    Some(format!("{hash:016x}"))
}

/// The nine slash-separated wrapper device-info fields. This is configuration,
/// not a configured DeviceGUID/FairPlay instance. No native objects are created.
pub struct DeviceConfiguration<'a> {
    pub client: &'a str,
    pub version: &'a str,
    pub platform: &'a str,
    pub product_version: &'a str,
    pub model: &'a str,
    pub build: &'a str,
    pub locale: &'a str,
    pub language: &'a str,
    pub android_id: &'a str,
}
impl fmt::Debug for DeviceConfiguration<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceConfiguration")
            .field("client", &self.client)
            .field("platform", &self.platform)
            .field("android_id", &"[redacted]")
            .finish()
    }
}
impl<'a> DeviceConfiguration<'a> {
    /// Strictly parse nine nonempty fields. Unlike wrapper's strtok_r, missing
    /// fields are errors rather than shifting positions/reusing old globals.
    pub fn from_wrapper_device_info(input: &'a str) -> Result<Self, Error> {
        let parts: Vec<_> = input.split('/').collect();
        if parts.len() != 9
            || parts
                .iter()
                .any(|s| s.is_empty() || s.chars().any(char::is_control))
        {
            return Err(Error::InvalidInput("nine device-info fields"));
        }
        Ok(Self {
            client: parts[0],
            version: parts[1],
            platform: parts[2],
            product_version: parts[3],
            model: parts[4],
            build: parts[5],
            locale: parts[6],
            language: parts[7],
            android_id: parts[8],
        })
    }

    /// Recovered RequestContextConfig::userAgent formatter. None represents a
    /// failed device-type query, which native code handles by omitting dt.
    /// This does not implement CjHbHx or assume the commonly observed value 66.
    pub fn user_agent(&self, device_type: Option<u32>) -> Result<String, Error> {
        let mut result = format!("{}/{}", self.client, self.version);
        if !self.platform.is_empty() && !self.product_version.is_empty() {
            result.push_str(&format!(" {}/{}", self.platform, self.product_version));
        }
        if !self.model.is_empty() {
            result.push_str(&format!(" model/{}", self.model));
        }
        if !self.build.is_empty() {
            result.push_str(&format!(" build/{}", self.build));
        }
        if let Some(dt) = device_type {
            result.push_str(&format!(" (dt:{dt})"));
        }
        SessionHeaders::new(vec![("User-Agent".into(), result.clone())])?;
        Ok(result)
    }

    /// Language is copied directly by RequestContext::init, without deriving it
    /// from locale or reducing it to a two-letter code.
    pub fn accept_language(&self) -> Result<&'a str, Error> {
        SessionHeaders::new(vec![("Accept-Language".into(), self.language.into())])?;
        Ok(self.language)
    }
}

fn ascii_trim(input: &str) -> &str {
    input.trim_matches(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'))
}

/// Port RequestContext::storeFrontIdentifier after value retrieval. Account
/// takes priority over persisted storage based on raw nonemptiness. Only that
/// selected branch is trimmed and suffixed. Fallback is copied as-is without
/// the URLBag suffix. This does not read account storage or URLBag values.
pub fn resolve_storefront_header(
    account: &str,
    persisted: &str,
    fallback: &str,
    urlbag_suffix: &str,
) -> Result<String, Error> {
    let selected = if !account.is_empty() {
        Some(account)
    } else if !persisted.is_empty() {
        Some(persisted)
    } else {
        None
    };
    let result = match selected {
        Some(value) => format!("{}{urlbag_suffix}", ascii_trim(value)),
        None => fallback.into(),
    };
    SessionHeaders::new(vec![("X-Apple-Store-Front".into(), result.clone())])?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DEFAULT: &str = "Music/5.0.2/Android/10/Pixel 8/7663314/en-US/en-US/0123456789abcdef";
    #[test]
    fn fresh_android_ids_match_original_cpp_bytes_and_formatting() {
        for (username, expected) in [
            ("alice@example.invalid", "2dc9bca2de0c466a"),
            ("Alice@example.invalid", "40505b302389dd4a"),
            ("δοκιμή@example.invalid", "52f3c906656abfee"),
            (" alice@example.invalid ", "9023889195680784"),
        ] {
            assert_eq!(
                wrapper_android_id_from_username(username).as_deref(),
                Some(expected)
            );
        }
        assert_eq!(wrapper_android_id_from_username(""), None);
    }

    #[test]
    fn wrapper_fields_produce_recovered_user_agent_and_language() {
        let config = DeviceConfiguration::from_wrapper_device_info(DEFAULT).unwrap();
        assert_eq!(
            config.user_agent(Some(66)).unwrap(),
            "Music/5.0.2 Android/10 model/Pixel 8 build/7663314 (dt:66)"
        );
        assert_eq!(
            config.user_agent(None).unwrap(),
            "Music/5.0.2 Android/10 model/Pixel 8 build/7663314"
        );
        assert_eq!(config.accept_language().unwrap(), "en-US");
        assert_eq!(config.locale, "en-US");
        assert_eq!(config.android_id, "0123456789abcdef");
        assert!(!format!("{config:?}").contains("0123456789abcdef"));
    }
    #[test]
    fn optional_user_agent_parts_and_unsigned_device_type_match_branches() {
        let mut c = DeviceConfiguration::from_wrapper_device_info(DEFAULT).unwrap();
        c.platform = "";
        c.model = "";
        c.build = "";
        assert_eq!(
            c.user_agent(Some(u32::MAX)).unwrap(),
            "Music/5.0.2 (dt:4294967295)"
        );
        c.platform = "Android";
        c.product_version = "";
        assert_eq!(c.user_agent(Some(0)).unwrap(), "Music/5.0.2 (dt:0)");
        c.client = "";
        c.version = "";
        assert_eq!(c.user_agent(None).unwrap(), "/");
    }
    #[test]
    fn parser_rejects_missing_empty_extra_and_control_fields() {
        for input in [
            "",
            "a/b/c",
            "a/b/c/d/e/f/g/h",
            "a/b/c/d/e/f/g/h/i/j",
            "a/b//d/e/f/g/h/i",
            "a/b/c/d/e/f/g/h/i\n",
        ] {
            assert!(DeviceConfiguration::from_wrapper_device_info(input).is_err());
        }
    }
    #[test]
    fn header_producers_reject_injection_and_do_not_infer_language_from_locale() {
        let mut c = DeviceConfiguration::from_wrapper_device_info(DEFAULT).unwrap();
        c.locale = "ja-JP";
        c.language = "tr-TR";
        assert_eq!(c.accept_language().unwrap(), "tr-TR");
        c.model = "Pixel\r\nX-Injected: yes";
        assert!(c.user_agent(None).is_err());
        c.language = "en\r\nInjected: yes";
        assert!(c.accept_language().is_err());
    }
    #[test]
    fn storefront_account_then_persisted_then_fallback_preserves_suffix_policy() {
        assert_eq!(
            resolve_storefront_header(" 143462 ", "143480", "143441", "-1,31").unwrap(),
            "143462-1,31"
        );
        assert_eq!(
            resolve_storefront_header("", "\t143480\r\n", "143441", "-1,31").unwrap(),
            "143480-1,31"
        );
        assert_eq!(
            resolve_storefront_header("", "", " 143441 ", "-1,31").unwrap(),
            " 143441 "
        );
        assert_eq!(resolve_storefront_header("", "", "", "-1,31").unwrap(), "");
    }
    #[test]
    fn whitespace_account_blocks_persisted_fallback_before_trimming() {
        assert_eq!(
            resolve_storefront_header(" \t\n", "143480", "143441", "-1,31").unwrap(),
            "-1,31"
        );
        assert_eq!(
            resolve_storefront_header(" \t\n", "143480", "143441", "").unwrap(),
            ""
        );
        assert_eq!(
            resolve_storefront_header("143462-1,31", "", "", "-1,31").unwrap(),
            "143462-1,31-1,31"
        );
    }
    #[test]
    fn storefront_rejects_embedded_controls_and_does_not_unicode_trim() {
        assert!(resolve_storefront_header("143462\r\nInjected: yes", "", "", "").is_err());
        assert!(resolve_storefront_header("143462", "", "", "\r\nInjected: yes").is_err());
        assert!(resolve_storefront_header("\u{a0}143462\u{a0}", "", "", "").is_err());
    }
}
