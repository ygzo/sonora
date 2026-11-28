//! Cookie selection over explicitly supplied logical records.
use super::Error;
use std::{collections::HashSet, fmt};

/// CoreFoundation seconds since 2001-01-01, not Unix seconds or milliseconds.
/// SQL retains zero-expiry cookies and accepts expiry equal to now.
pub fn cookie_cf_time_from_unix_seconds(unix_seconds: f64) -> Result<f64, Error> {
    if !unix_seconds.is_finite() {
        return Err(Error::InvalidInput("cookie timestamp"));
    }
    Ok(unix_seconds - 978307200.0)
}

/// URL components already resolved by the caller. This keeps CFURL parsing
/// semantics separate from the recovered SQL; path includes no query/fragment.
/// Domain matching is SQLite's case-sensitive suffix operation, not RFC cookie
/// domain matching. Host case/canonicalization must match the source URL parser.
pub struct CookieQuery<'a> {
    pub secure_request: bool,
    pub dsid: i64,
    pub host: &'a str,
    pub path: &'a str,
    pub now_cf_seconds: f64,
}
impl fmt::Debug for CookieQuery<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieQuery([redacted])")
    }
}
impl CookieQuery<'_> {
    fn dotted_host(&self) -> Result<String, Error> {
        if self.host.is_empty()
            || !self
                .host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
            || !self.path.starts_with('/')
            || self.path.chars().any(char::is_control)
            || self.path.contains(['?', '#'])
            || !self.now_cf_seconds.is_finite()
        {
            return Err(Error::InvalidInput("cookie query"));
        }
        Ok(if self.host.starts_with('.') {
            self.host.into()
        } else {
            format!(".{}", self.host)
        })
    }
}

/// Plaintext cookie row as stored in CookieStorage's v1 table. A caller must
/// provide a snapshot; this type does not parse Set-Cookie or grant a session.
pub struct StoredCookie<'a> {
    pub name: &'a str,
    pub value: &'a str,
    pub domain: &'a str,
    pub path: &'a str,
    pub secure: bool,
    pub user: i64,
    pub expire_cf_seconds: f64,
}
impl fmt::Debug for StoredCookie<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StoredCookie([redacted])")
    }
}

/// Secret cookie pair. Debug omits values; expose explicitly for transport.
#[derive(PartialEq, Eq)]
pub struct CookiePair {
    name: String,
    value: String,
}
impl CookiePair {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn value(&self) -> &str {
        &self.value
    }
}
impl fmt::Debug for CookiePair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookiePair([redacted])")
    }
}
fn pair(name: &str, value: &str) -> Result<CookiePair, Error> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
        || !value.bytes().all(|b| (33..127).contains(&b) && b != b';')
    {
        return Err(Error::InvalidInput("cookie pair"));
    }
    Ok(CookiePair {
        name: name.into(),
        value: value.into(),
    })
}

/// Select rows with the native predicate. Pair deduplication preserves first
/// input occurrence; native unordered-set output ordering is not reproduced.
/// Empty values are skipped. This local API validates emitted cookie syntax.
pub fn select_cookie_pairs(
    rows: &[StoredCookie<'_>],
    q: &CookieQuery<'_>,
) -> Result<Vec<CookiePair>, Error> {
    let host = q.dotted_host()?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for row in rows {
        if !row.expire_cf_seconds.is_finite() {
            return Err(Error::InvalidInput("cookie expiry"));
        }
        // SQLite substr(x, -length('')) returns all x, so empty domain cannot
        // match this nonempty host. Empty path does match every path.
        if (row.secure && !q.secure_request)
            || (row.user != q.dsid && row.user != -1)
            || (row.expire_cf_seconds != 0.0 && row.expire_cf_seconds < q.now_cf_seconds)
            || row.domain.is_empty()
            || !host.ends_with(row.domain)
            || !q.path.starts_with(row.path)
            || row.value.is_empty()
        {
            continue;
        }
        let candidate = pair(row.name, row.value)?;
        if seen.insert((candidate.name.clone(), candidate.value.clone())) {
            out.push(candidate);
        }
    }
    Ok(out)
}

/// Canonical header formatting: sort complete name=value pairs and join with
/// "; ". Same-name/different-value pairs remain. Native iteration order over
/// its unordered_set is not established, so byte-for-byte ordering is not
/// claimed; the recovered selected pair set is the compatibility boundary.
pub fn canonical_cookie_header(pairs: &[CookiePair]) -> String {
    let mut entries: Vec<_> = pairs
        .iter()
        .map(|p| format!("{}={}", p.name, p.value))
        .collect();
    entries.sort();
    entries.dedup();
    entries.join("; ")
}





#[cfg(test)]
mod tests {
    use super::*;
    fn q() -> CookieQuery<'static> {
        CookieQuery {
            secure_request: true,
            dsid: 123,
            host: "play.itunes.apple.com",
            path: "/WebObjects/path",
            now_cf_seconds: 100.0,
        }
    }
    fn row() -> StoredCookie<'static> {
        StoredCookie {
            name: "session",
            value: "synthetic",
            domain: ".itunes.apple.com",
            path: "/",
            secure: true,
            user: 123,
            expire_cf_seconds: 0.0,
        }
    }
    #[test]
    fn selection_accounts_shared_users_expiry_and_secure_flag() {
        for user in [123, -1, 0, 124] {
            for secure in [true, false] {
                for expiry in [0.0, 99.0, 100.0, 101.0] {
                    let mut r = row();
                    r.user = user;
                    r.secure = secure;
                    r.expire_cf_seconds = expiry;
                    let mut query = q();
                    query.secure_request = false;
                    let found = select_cookie_pairs(&[r], &query).unwrap();
                    assert_eq!(
                        !found.is_empty(),
                        (user == 123 || user == -1)
                            && !secure
                            && (expiry == 0.0 || expiry >= 100.0)
                    );
                }
            }
        }
    }
    #[test]
    fn sql_matching_is_suffix_and_raw_path_prefix_not_browser_path_rules() {
        let mut r = row();
        r.path = "/Web";
        assert_eq!(select_cookie_pairs(&[r], &q()).unwrap().len(), 1);
        let mut r = row();
        r.domain = ".apple.com";
        assert_eq!(select_cookie_pairs(&[r], &q()).unwrap().len(), 1);
        for domain in [".APPLE.COM", ".example.com", ""] {
            let mut r = row();
            r.domain = domain;
            assert!(select_cookie_pairs(&[r], &q()).unwrap().is_empty());
        }
        let mut r = row();
        r.path = "";
        assert_eq!(select_cookie_pairs(&[r], &q()).unwrap().len(), 1);
    }
    #[test]
    fn pair_set_deduplicates_exact_pairs_and_canonicalizes_without_logging_values() {
        let a = row();
        let b = row();
        let mut c = row();
        c.value = "other";
        let mut d = row();
        d.value = "";
        let pairs = select_cookie_pairs(&[a, b, c, d], &q()).unwrap();
        assert_eq!(pairs.len(), 2);
        assert_eq!(
            canonical_cookie_header(&pairs),
            "session=other; session=synthetic"
        );
        assert_eq!(pairs[0].name(), "session");
        assert_eq!(pairs[0].value(), "synthetic");
        assert!(!format!("{pairs:?} {:?} {:?}", row(), q()).contains("synthetic"));
    }
    #[test]
    fn cftime_conversion_and_invalid_query_or_cookie_values_are_bounded() {
        assert_eq!(cookie_cf_time_from_unix_seconds(978307200.0).unwrap(), 0.0);
        assert_eq!(
            cookie_cf_time_from_unix_seconds(978307200.25).unwrap(),
            0.25
        );
        assert!(cookie_cf_time_from_unix_seconds(f64::NAN).is_err());
        let mut query = q();
        query.host = "host@evil";
        assert!(select_cookie_pairs(&[], &query).is_err());
        let mut r = row();
        r.value = "x\r\nInjected: yes";
        assert!(select_cookie_pairs(&[r], &q()).is_err());
        let mut r = row();
        r.value = "x; y=z";
        assert!(select_cookie_pairs(&[r], &q()).is_err());
    }


}
