use super::{Error, Method, Request, Response, ResponseDetails, Transport, MAX_RESPONSE_BYTES};
use std::io::Read;
use std::time::Duration;

/// Blocking native HTTPS with certificate verification, no redirects, a
/// 15-second timeout and an 8-MiB response cap. No Android/QEMU dependency.
/// Clones share the underlying connection pool.
#[derive(Clone)]
pub struct NativeHttps {
    agent: ureq::Agent,
}
impl Default for NativeHttps {
    fn default() -> Self {
        Self {
            agent: Self::agent_with_timeout(Duration::from_secs(15)),
        }
    }
}
impl NativeHttps {
    /// Verified HTTPS agent using the Rust-built crypto provider, no redirects.
    /// HTTP status handling remains with the caller so authentication challenges
    /// retain their response metadata.
    pub fn agent_with_timeout(timeout: Duration) -> ureq::Agent {
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(std::sync::Arc::new(
                rustls_graviola::default_provider(),
            ))
            .build();
        ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .into()
    }
}
// Explicit origins supported by source-backed wrapper request builders.
fn allowed_url(url: &str) -> bool {
    let allowed = [
        "https://music.apple.com/",
        "https://play.music.apple.com/",
        "https://play.itunes.apple.com/",
        "https://amp-api.music.apple.com/",
        "https://sf-api-token-service.itunes.apple.com/",
        "https://init.itunes.apple.com/",
        // Anonymous provisioning origin observed in the production bag.
        "https://auth.itunes.apple.com/",
    ];
    url == "https://music.apple.com"
        || url == "https://s.mzstatic.com/sap/setupCert.plist"
        || url == "https://fpinit.itunes.apple.com/v1/signSapSetup/legacy"
        || super::subscription_status::status_endpoint(url).is_ok()
        || allowed.iter().any(|prefix| url.starts_with(prefix))
}

// Preserve the earlier transport's case-insensitive last-value-wins requests.
// Responses are different: repeated Set-Cookie values must all be retained.
fn request_headers(fields: &[(String, String)]) -> Result<ureq::http::HeaderMap, Error> {
    let mut result = ureq::http::HeaderMap::with_capacity(fields.len());
    for (name, value) in fields {
        let name =
            ureq::http::HeaderName::from_bytes(name.as_bytes()).map_err(|_| Error::Transport)?;
        let value = ureq::http::HeaderValue::from_str(value).map_err(|_| Error::Transport)?;
        result.insert(name, value);
    }
    Ok(result)
}
fn response_headers(headers: &ureq::http::HeaderMap) -> Result<Vec<(String, String)>, Error> {
    let mut values = Vec::with_capacity(headers.len());
    for (name, value) in headers {
        values.push((
            name.as_str().to_owned(),
            value.to_str().map_err(|_| Error::Transport)?.to_owned(),
        ));
    }
    values.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(values)
}

impl Transport for NativeHttps {
    fn execute(&mut self, request: &Request) -> Result<Response, Error> {
        self.execute_with_headers(request)
            .map(|details| details.response)
    }
    fn execute_with_headers(&mut self, request: &Request) -> Result<ResponseDetails, Error> {
        // This backend handles requests produced by this module. Keep
        // caller-modified URLs from changing the origin receiving credentials.
        if !allowed_url(&request.url) {
            return Err(Error::InvalidInput("HTTPS origin"));
        }
        let fields = request_headers(&request.headers)?;
        let mut response = match request.method {
            Method::Get => {
                let mut native = self.agent.get(&request.url);
                for (name, value) in &fields {
                    native = native.header(name, value);
                }
                native.call()
            }
            Method::Post => {
                let mut native = self.agent.post(&request.url);
                for (name, value) in &fields {
                    native = native.header(name, value);
                }
                native.send(request.body.as_slice())
            }
        }
        .map_err(|_| Error::Transport)?;
        let status = response.status().as_u16();
        let headers = response_headers(response.headers())?;
        if status != 200 {
            return Ok(ResponseDetails {
                response: Response {
                    status,
                    body: Vec::new(),
                },
                headers,
            });
        }
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((MAX_RESPONSE_BYTES + 1) as u64)
            .read_to_end(&mut body)
            .map_err(|_| Error::Transport)?;
        if body.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        Ok(ResponseDetails {
            response: Response { status, body },
            headers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subscription_status_does_not_allow_other_commerce_operations() {
        assert!(allowed_url("https://buy.itunes.apple.com/commerce/music/subscriptionStatus"));
        assert!(!allowed_url("https://buy.itunes.apple.com/commerce/music/enableSubscription"));
        assert!(!allowed_url("https://buy.itunes.apple.com/commerce/music/subscriptionStatus/extra"));
        assert!(!allowed_url("https://buy.itunes.apple.com.example.test/commerce/music/subscriptionStatus"));
    }
    #[test]
    fn request_headers_replace_case_variants_and_reject_invalid_fields() {
        let fields = request_headers(&[
            ("Authorization".into(), "first".into()),
            ("AUTHORIZATION".into(), "last".into()),
        ])
        .unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields["authorization"], "last");
        assert!(request_headers(&[("X-Invalid\r\n".into(), "value".into())]).is_err());
        assert!(
            request_headers(&[("X-Header".into(), "value\r\nInjected: value".into())]).is_err()
        );
    }
    #[test]
    fn production_bag_origin_is_explicit_and_sandbox_and_lookalikes_stay_rejected() {
        assert!(allowed_url(super::super::ANDROID_URL_BAG_ENDPOINT));
        assert!(allowed_url("https://s.mzstatic.com/sap/setupCert.plist"));
        assert!(allowed_url(
            "https://fpinit.itunes.apple.com/v1/signSapSetup/legacy"
        ));
        assert!(!allowed_url("https://fpinit.itunes.apple.com/unlisted"));
        assert!(!allowed_url(
            "https://s.mzstatic.com/sap/setupCert.plist.evil"
        ));
        assert!(allowed_url("https://auth.itunes.apple.com/finish"));
        for url in [
            "http://sandbox.itunes.apple.com/bag.xml?ix=6",
            "https://init.itunes.apple.com.evil.test/bag.xml",
            "https://init.itunes.apple.com@evil.test/bag.xml",
            "https://unlisted.example.test/finish",
        ] {
            assert!(!allowed_url(url));
        }
    }
    #[test]
    fn response_metadata_preserves_real_duplicates_without_multiplying_them() {
        let mut fields = ureq::http::HeaderMap::new();
        fields.append(
            "set-cookie",
            ureq::http::HeaderValue::from_static("private-first"),
        );
        fields.append(
            "set-cookie",
            ureq::http::HeaderValue::from_static("private-second"),
        );
        fields.append(
            "x-apple-amd-action",
            ureq::http::HeaderValue::from_static("SP"),
        );
        let headers = response_headers(&fields).unwrap();
        assert_eq!(headers.iter().filter(|(n, _)| n == "set-cookie").count(), 2);
        assert_eq!(
            headers
                .iter()
                .filter(|(n, _)| n == "x-apple-amd-action")
                .count(),
            1
        );
        let detailed = ResponseDetails {
            response: Response {
                status: 200,
                body: b"private-body".to_vec(),
            },
            headers,
        };
        assert!(!format!("{detailed:?}").contains("private"));
    }
}
