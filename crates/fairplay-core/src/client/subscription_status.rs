//! Read-only native subscription-state bootstrap. Keybag import is separate.
use super::{
    url_bag::endpoint_from_bag, Error, Method, Request, SessionHeaders, MAX_RESPONSE_BYTES,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fmt;

const STATUS_ENDPOINT: &str = "https://buy.itunes.apple.com/commerce/music/subscriptionStatus";

pub(super) fn status_endpoint(endpoint: &str) -> Result<(), Error> {
    super::anisette_provisioning::validate_endpoint(endpoint)?;
    if endpoint.split('?').next() != Some(STATUS_ENDPOINT) {
        return Err(Error::InvalidInput("subscription status endpoint"));
    }
    Ok(())
}

/// Resolve only the read-only status operation from an already trusted bag.
pub fn native_subscription_status_endpoint_from_bag(bag: &[u8]) -> Result<String, Error> {
    let endpoint = endpoint_from_bag(bag, "getSubscriptionStatus")?;
    status_endpoint(&endpoint)?;
    Ok(endpoint)
}

/// Build the SDK's status request without requesting a device slot or enabling
/// a subscription. When sync generation is unavailable, the SDK omits sbsync.
/// Omitting it does not establish that the service will accept the request.
pub fn native_subscription_status_request(
    endpoint: &str,
    guid: &str,
    subscription_sync: Option<&[u8]>,
    session: &SessionHeaders,
) -> Result<Request, Error> {
    status_endpoint(endpoint)?;
    if guid.is_empty() || guid.len() > 128 || guid.chars().any(char::is_control) {
        return Err(Error::InvalidInput("subscription status GUID"));
    }
    if subscription_sync
        .is_some_and(|bytes| bytes.is_empty() || bytes.len() > MAX_RESPONSE_BYTES / 4)
    {
        return Err(Error::InvalidInput("subscription status sync"));
    }
    for required in [
        "X-Dsid",
        "X-Token",
        "X-Apple-Store-Front",
        "X-Apple-AMD",
        "X-Apple-AMD-M",
    ] {
        if !session
            .as_slice()
            .iter()
            .any(|(name, value)| name.eq_ignore_ascii_case(required) && !value.is_empty())
        {
            return Err(Error::InvalidInput("subscription status account headers"));
        }
    }
    let mut fields = serde_json::Map::new();
    fields.insert("guid".into(), guid.into());
    if let Some(bytes) = subscription_sync {
        fields.insert("sbsync".into(), STANDARD.encode(bytes).into());
    }
    let body =
        serde_json::to_vec(&fields).map_err(|_| Error::InvalidInput("subscription status JSON"))?;
    let mut headers = session.as_slice().to_vec();
    headers.retain(|(name, _)| !name.eq_ignore_ascii_case("Content-Type"));
    headers.push(("Content-Type".into(), "application/json".into()));
    Ok(Request {
        method: Method::Post,
        url: endpoint.into(),
        headers,
        body,
    })
}

/// A service result and any opaque keybag awaiting authenticated import.
/// statusCode=0 alone is not proof of a usable playback/subscription context.
pub struct NativeSubscriptionStatusResponse {
    status_code: i64,
    subscription_keybag: Option<Vec<u8>>,
}
impl NativeSubscriptionStatusResponse {
    pub fn status_code(&self) -> i64 {
        self.status_code
    }
    pub fn subscription_keybag(&self) -> Option<&[u8]> {
        self.subscription_keybag.as_deref()
    }
}
impl fmt::Debug for NativeSubscriptionStatusResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NativeSubscriptionStatusResponse")
            .field("status_code", &self.status_code)
            .field("keybag_present", &self.subscription_keybag.is_some())
            .finish()
    }
}

/// Decode the native JSON response without importing or discarding its keybag.
/// The SDK inspects subKeyBag even when statusCode is nonzero; preserve both.
pub fn parse_native_subscription_status_response(
    input: &[u8],
) -> Result<NativeSubscriptionStatusResponse, Error> {
    let value = super::json(input)?;
    let fields = value
        .as_object()
        .ok_or(Error::InvalidInput("subscription status dictionary"))?;
    let status = fields
        .get("statusCode")
        .ok_or(Error::MissingField("subscription statusCode"))?;
    let status_code = status
        .as_i64()
        .or_else(|| status.as_str()?.parse().ok())
        .ok_or(Error::InvalidInput("subscription statusCode"))?;
    let subscription_keybag = match fields.get("subKeyBag") {
        None => None,
        Some(serde_json::Value::String(value)) if !value.is_empty() => Some(
            STANDARD
                .decode(value)
                .map_err(|_| Error::InvalidInput("subscription keybag base64"))?,
        ),
        _ => return Err(Error::InvalidInput("subscription keybag")),
    };
    Ok(NativeSubscriptionStatusResponse {
        status_code,
        subscription_keybag,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn headers() -> SessionHeaders {
        SessionHeaders::new(
            [
                "X-Dsid",
                "X-Token",
                "X-Apple-Store-Front",
                "X-Apple-AMD",
                "X-Apple-AMD-M",
            ]
            .into_iter()
            .map(|name| (name.into(), "synthetic".into()))
            .collect(),
        )
        .unwrap()
    }
    #[test]
    fn status_bootstrap_omits_unavailable_proof_and_slot_request() {
        let request =
            native_subscription_status_request(STATUS_ENDPOINT, "synthetic-guid", None, &headers())
                .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&request.body).unwrap(),
            serde_json::json!({"guid":"synthetic-guid"})
        );
        let signed = native_subscription_status_request(
            STATUS_ENDPOINT,
            "synthetic-guid",
            Some(&[1, 2, 3]),
            &headers(),
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&signed.body).unwrap()["sbsync"],
            "AQID"
        );
    }
    #[test]
    fn only_status_origin_and_operation_are_allowed() {
        for endpoint in [
            "https://example.test/commerce/music/subscriptionStatus",
            "https://buy.itunes.apple.com/commerce/music/enableSubscription",
            "http://buy.itunes.apple.com/commerce/music/subscriptionStatus",
        ] {
            assert!(
                native_subscription_status_request(endpoint, "guid", None, &headers()).is_err()
            );
        }
        let bag = format!("<plist><dict><key>getSubscriptionStatus</key><string>{STATUS_ENDPOINT}</string></dict></plist>");
        assert_eq!(
            native_subscription_status_endpoint_from_bag(bag.as_bytes()).unwrap(),
            STATUS_ENDPOINT
        );
    }
    #[test]
    fn rejects_missing_authentication_and_bad_inputs() {
        assert!(native_subscription_status_request(
            STATUS_ENDPOINT,
            "guid",
            None,
            &SessionHeaders::default()
        )
        .is_err());
        assert!(native_subscription_status_request(STATUS_ENDPOINT, "", None, &headers()).is_err());
        assert!(
            native_subscription_status_request(STATUS_ENDPOINT, "guid", Some(&[]), &headers())
                .is_err()
        );
    }
    #[test]
    fn preserves_keybag_and_service_status_without_importing() {
        let response =
            parse_native_subscription_status_response(br#"{"statusCode":7,"subKeyBag":"AQID"}"#)
                .unwrap();
        assert_eq!(response.status_code(), 7);
        assert_eq!(response.subscription_keybag(), Some([1, 2, 3].as_slice()));
        assert!(!format!("{response:?}").contains("AQID"));
        assert_eq!(
            parse_native_subscription_status_response(br#"{"statusCode":"0"}"#)
                .unwrap()
                .status_code(),
            0
        );
    }
    #[test]
    fn rejects_invalid_service_response() {
        for input in [
            br#"{}"#.as_slice(),
            br#"{"statusCode":false}"#,
            br#"{"statusCode":0,"subKeyBag":"!"}"#,
            br#"{"statusCode":0,"subKeyBag":42}"#,
        ] {
            assert!(parse_native_subscription_status_response(input).is_err());
        }
    }
}
