//! Anisette response-action parsing and dispatch policy, without execution.
use super::{decode_base64, Error, MAX_RESPONSE_BYTES};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnisetteVersion {
    Account = 0,
    Anonymous = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnisetteOperation {
    Provision,
    SyncMachine,
    ResetProvisioning,
}

/// A parsed service challenge. Action text and opaque data are redacted.
pub struct AnisetteAction {
    version: AnisetteVersion,
    action: String,
    data: Option<Vec<u8>>,
}
impl fmt::Debug for AnisetteAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AnisetteAction")
            .field("version", &self.version)
            .field("operation", &self.operation())
            .finish()
    }
}
impl AnisetteAction {
    pub fn version(&self) -> AnisetteVersion {
        self.version
    }
    pub fn expose_action(&self) -> &str {
        &self.action
    }
    pub fn expose_data(&self) -> Option<&[u8]> {
        self.data.as_deref()
    }
    /// Native action codes are exactly two bytes and case-sensitive.
    pub fn operation(&self) -> Option<AnisetteOperation> {
        match self.action.as_str() {
            "SP" => Some(AnisetteOperation::Provision),
            "SM" => Some(AnisetteOperation::SyncMachine),
            "RP" => Some(AnisetteOperation::ResetProvisioning),
            _ => None,
        }
    }
    /// performWithContext permits anonymous actions without an account.
    pub fn eligible(&self, has_account: bool) -> bool {
        (has_account || self.version == AnisetteVersion::Anonymous) && self.operation().is_some()
    }
    /// Selector passed to the reset backend only. Other actions use their own
    /// unresolved request objects. This method does not reset any state.
    pub fn reset_account_selector(&self, account_dsid: Option<i64>) -> Option<i64> {
        if self.operation() != Some(AnisetteOperation::ResetProvisioning) {
            return None;
        }
        match self.version {
            AnisetteVersion::Anonymous => Some(-1),
            AnisetteVersion::Account => account_dsid,
        }
    }
}

fn trim(input: &str) -> &str {
    input.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'))
}
fn unique_header<'a>(
    headers: &'a [(String, String)],
    name: &str,
) -> Result<Option<&'a str>, Error> {
    let mut matches = headers.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name));
    let first = matches.next().map(|(_, value)| value.as_str());
    if matches.next().is_some() {
        return Err(Error::InvalidInput("duplicate Anisette header"));
    }
    Ok(first)
}

/// Parse caller-supplied response headers, choosing MD for account protocol or
/// AMD for anonymous protocol. Missing action returns None; unknown or empty
/// action remains inspectable but has no operation. Opaque data is not decrypted.
///
/// Local strictness: ambiguous duplicate selected headers, oversized values and
/// invalid base64 are errors. Native code uses a multimap's first matching row
/// and may retain null data after a decoding failure. No native parity is
/// claimed for those malformed inputs. HTTP transport is not invoked here.
pub fn parse_anisette_action(
    headers: &[(String, String)],
    version: AnisetteVersion,
) -> Result<Option<AnisetteAction>, Error> {
    let (action_name, data_name) = match version {
        AnisetteVersion::Account => ("X-Apple-MD-Action", "X-Apple-MD-Data"),
        AnisetteVersion::Anonymous => ("X-Apple-AMD-Action", "X-Apple-AMD-Data"),
    };
    let Some(action) = unique_header(headers, action_name)? else {
        return Ok(None);
    };
    if action.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    let data = match unique_header(headers, data_name)? {
        Some(data) => {
            if data.len() > MAX_RESPONSE_BYTES {
                return Err(Error::ResponseTooLarge);
            }
            Some(decode_base64(trim(data))?)
        }
        None => None,
    };
    Ok(Some(AnisetteAction {
        version,
        action: trim(action).into(),
        data,
    }))
}

/// Provisioning retries only MediaPlatform errors 4..=6, with at most five
/// total attempts. completed_attempts counts the attempt that just failed.
pub fn should_retry_anisette_provision(category: &str, code: i32, completed_attempts: u32) -> bool {
    (1..5).contains(&completed_attempts) && category == "MediaPlatform" && (4..=6).contains(&code)
}

/// Sync retries any failed result, with the same five-attempt limit.
pub fn should_retry_anisette_sync(succeeded: bool, completed_attempts: u32) -> bool {
    !succeeded && (1..5).contains(&completed_attempts)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn header(name: &str, value: &str) -> (String, String) {
        (name.into(), value.into())
    }

    #[test]
    fn protocol_selects_header_family_case_insensitively() {
        let headers = vec![
            header("x-apple-md-action", " \tSP\r\n"),
            header("X-APPLE-MD-DATA", " AQID/w== "),
            header("X-Apple-AMD-Action", "SM"),
        ];
        let account = parse_anisette_action(&headers, AnisetteVersion::Account)
            .unwrap()
            .unwrap();
        assert_eq!(account.operation(), Some(AnisetteOperation::Provision));
        assert_eq!(account.expose_data(), Some([1, 2, 3, 255].as_slice()));
        assert!(!account.eligible(false));
        assert!(account.eligible(true));
        let anon = parse_anisette_action(&headers, AnisetteVersion::Anonymous)
            .unwrap()
            .unwrap();
        assert_eq!(anon.operation(), Some(AnisetteOperation::SyncMachine));
        assert!(anon.eligible(false));
        assert_eq!(anon.expose_data(), None);
    }

    #[test]
    fn reset_uses_account_dsid_or_anonymous_minus_one() {
        for (version, expected) in [
            (AnisetteVersion::Account, Some(42)),
            (AnisetteVersion::Anonymous, Some(-1)),
        ] {
            let a = parse_anisette_action(
                &[
                    header("X-Apple-MD-Action", "RP"),
                    header("X-Apple-AMD-Action", "RP"),
                ],
                version,
            )
            .unwrap()
            .unwrap();
            assert_eq!(a.reset_account_selector(Some(42)), expected);
            assert_eq!(
                a.reset_account_selector(None),
                if version == AnisetteVersion::Anonymous {
                    Some(-1)
                } else {
                    None
                }
            );
        }
    }

    #[test]
    fn missing_empty_unknown_and_case_sensitive_actions_are_distinct() {
        assert!(parse_anisette_action(&[], AnisetteVersion::Account)
            .unwrap()
            .is_none());
        for value in ["", "  ", "sp", "SPextra", "\u{a0}SP\u{a0}", "SP\0"] {
            let a = parse_anisette_action(
                &[header("X-Apple-MD-Action", value)],
                AnisetteVersion::Account,
            )
            .unwrap()
            .unwrap();
            assert_eq!(a.operation(), None);
            assert!(!a.eligible(true));
            assert_eq!(a.reset_account_selector(Some(42)), None);
        }
    }

    #[test]
    fn duplicate_and_invalid_data_fail_without_echoing_values() {
        let h = [
            header("X-Apple-MD-Action", "SP"),
            header("x-apple-md-action", "SM"),
        ];
        assert!(parse_anisette_action(&h, AnisetteVersion::Account).is_err());
        let h = [
            header("X-Apple-MD-Action", "SP"),
            header("X-Apple-MD-Data", "private-invalid-base64"),
        ];
        let e = parse_anisette_action(&h, AnisetteVersion::Account).unwrap_err();
        assert!(!format!("{e:?}").contains("private-invalid"));
        let h = [
            header("X-Apple-MD-Action", "private-action"),
            header("X-Apple-MD-Data", "cHJpdmF0ZS1kYXRh"),
        ];
        let a = parse_anisette_action(&h, AnisetteVersion::Account)
            .unwrap()
            .unwrap();
        assert!(!format!("{a:?}").contains("private"));
        let mut h = h.to_vec();
        h.push(header("x-apple-md-data", ""));
        assert!(parse_anisette_action(&h, AnisetteVersion::Account).is_err());
    }

    #[test]
    fn empty_present_data_and_oversized_input_are_handled_explicitly() {
        let h = [
            header("X-Apple-MD-Action", "SM"),
            header("X-Apple-MD-Data", " \t "),
        ];
        assert_eq!(
            parse_anisette_action(&h, AnisetteVersion::Account)
                .unwrap()
                .unwrap()
                .expose_data(),
            Some([].as_slice())
        );
        for name in ["X-Apple-MD-Action", "X-Apple-MD-Data"] {
            let mut h = vec![header("X-Apple-MD-Action", "SM")];
            if name.ends_with("Action") {
                h.clear();
            }
            h.push((name.into(), "a".repeat(MAX_RESPONSE_BYTES + 1)));
            assert!(matches!(
                parse_anisette_action(&h, AnisetteVersion::Account),
                Err(Error::ResponseTooLarge)
            ));
        }
    }

    #[test]
    fn retry_policies_limit_total_attempts_and_error_categories() {
        for attempts in [0, 1, 2, 3, 4, 5, 6, u32::MAX] {
            for code in [-1, 3, 4, 5, 6, 7, i32::MAX] {
                assert_eq!(
                    should_retry_anisette_provision("MediaPlatform", code, attempts),
                    (1..5).contains(&attempts) && (4..=6).contains(&code)
                );
                assert!(!should_retry_anisette_provision(
                    "mediaplatform",
                    code,
                    attempts
                ));
            }
            assert_eq!(
                should_retry_anisette_sync(false, attempts),
                (1..5).contains(&attempts)
            );
            assert!(!should_retry_anisette_sync(true, attempts));
        }
    }
}
