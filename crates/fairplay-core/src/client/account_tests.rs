use super::*;
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    time::{Duration, UNIX_EPOCH},
};

#[derive(Default)]
struct Mock {
    responses: VecDeque<Response>,
    requests: Vec<Request>,
}
impl Transport for Mock {
    fn execute(&mut self, request: &Request) -> Result<Response, Error> {
        self.requests.push(request.clone());
        self.responses.pop_front().ok_or(Error::Transport)
    }
}
fn responses(bodies: &[&[u8]]) -> Mock {
    Mock {
        responses: bodies
            .iter()
            .map(|body| Response {
                status: 200,
                body: body.to_vec(),
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn android_token_request_uses_wrapper_parameters_and_explicit_headers() {
    let session =
        SessionHeaders::new(vec![("User-Agent".into(), "synthetic-client".into())]).unwrap();
    let request = android_developer_token_request(&session);
    assert_eq!(request.method, Method::Get);
    assert_eq!(
        request.url,
        "https://sf-api-token-service.itunes.apple.com/apiToken?clientId=musicAndroid&version=1"
    );
    assert_eq!(request.headers, session.as_slice());
    assert!(request.body.is_empty());
    let mut mock = responses(&[br#"{ "token" : "synthetic-android-token", "extra":true }"#]);
    let token = fetch_android_developer_token(&mut mock, &session).unwrap();
    assert_eq!(token.expose(), "synthetic-android-token");
    assert!(!format!("{token:?}").contains("synthetic-android-token"));
    assert_eq!(mock.requests, vec![request]);
}

#[test]
fn token_responses_require_correct_fields_and_reject_api_failures() {
    for bad in [
        b"{".as_slice(),
        b"[]",
        br#"{}"#,
        br#"{"token":42}"#,
        br#"{"token":""}"#,
        br#"{"token":"contains space"}"#,
        br#"{"token":"x\r\ny"}"#,
        br#"{"errors":[{}],"token":"x"}"#,
        br#"{"failureType":"2002","token":"x"}"#,
    ] {
        assert!(parse_android_developer_token(bad).is_err());
    }
    assert!(parse_music_user_token(br#"{"token":"wrong-field"}"#).is_err());
    assert_eq!(
        parse_music_user_token(br#"{ "music_token" : "synthetic-user" }"#)
            .unwrap()
            .expose(),
        "synthetic-user"
    );
    assert_eq!(
        parse_android_developer_token(&vec![b' '; MAX_RESPONSE_BYTES + 1]),
        Err(Error::ResponseTooLarge)
    );
}

#[test]
fn music_token_request_preserves_wrapper_fields_and_timestamp_string() {
    let session = SessionHeaders::new(vec![
        ("Cookie".into(), "synthetic-cookie".into()),
        ("X-Dsid".into(), "12345".into()),
    ])
    .unwrap();
    let params = MusicTokenParameters {
        guid: "synthetic-\"guid",
        assertion: "synthetic-assertion",
        storefront_header: "143462-1,31",
        tcc_acceptance_ms: 1720000000123,
        session_headers: &session,
    };
    let request = create_music_token_request(&params).unwrap();
    assert_eq!(request.method, Method::Post);
    assert_eq!(
        request.url,
        "https://play.itunes.apple.com/WebObjects/MZPlay.woa/wa/createMusicToken"
    );
    let body: Value = serde_json::from_slice(&request.body).unwrap();
    assert_eq!(
        body,
        json!({"guid":"synthetic-\"guid","assertion":"synthetic-assertion","tcc-acceptance-date":"1720000000123"})
    );
    for (name, value) in [
        ("Content-Type", "application/json; charset=UTF-8"),
        ("Expect", ""),
        ("X-Apple-Requesting-Bundle-Id", "com.apple.android.music"),
        (
            "X-Apple-Requesting-Bundle-Version",
            "Music/4.9 Android/10 model/Samsung S9 build/7663313 (dt:66)",
        ),
        ("X-Apple-Store-Front", "143462-1,31"),
        ("Cookie", "synthetic-cookie"),
        ("X-Dsid", "12345"),
    ] {
        assert!(request.headers.iter().any(|(n, v)| n == name && v == value));
    }
    let debug = format!("{params:?} {request:?} {session:?}");
    for secret in [
        "synthetic-cookie",
        "synthetic-assertion",
        "synthetic-\\\"guid",
    ] {
        assert!(!debug.contains(secret));
    }
    let mut mock = responses(&[br#"{"music_token":"new-synthetic-user"}"#]);
    assert_eq!(
        create_music_user_token(&mut mock, &params)
            .unwrap()
            .expose(),
        "new-synthetic-user"
    );
    assert_eq!(mock.requests, vec![request]);
}

#[test]
fn session_headers_validate_names_values_duplicates_and_conflicts() {
    for (name, value) in [
        ("", "x"),
        ("Bad Header", "x"),
        ("Cookie", "x\r\nOther: y"),
        ("Cookie", "x\0y"),
        ("Host", "other.test"),
        ("Content-Length", "100"),
        ("Transfer-Encoding", "chunked"),
    ] {
        assert!(SessionHeaders::new(vec![(name.into(), value.into())]).is_err());
    }
    assert!(SessionHeaders::new(vec![
        ("Cookie".into(), "x".into()),
        ("cookie".into(), "y".into())
    ])
    .is_err());
    let conflict = SessionHeaders::new(vec![("content-type".into(), "text/plain".into())]).unwrap();
    let params = MusicTokenParameters {
        guid: "guid",
        assertion: "assertion",
        storefront_header: "143441",
        tcc_acceptance_ms: 0,
        session_headers: &conflict,
    };
    assert_eq!(
        create_music_token_request(&params),
        Err(Error::InvalidInput("conflicting session header"))
    );
}

#[test]
fn refresh_uses_developer_response_as_assertion_and_keeps_origin_headers_separate() {
    let public = SessionHeaders::default();
    let music = SessionHeaders::new(vec![("Cookie".into(), "account-cookie".into())]).unwrap();
    let session = AndroidTokenSession {
        developer_headers: &public,
        music_headers: &music,
    };
    let mut mock = responses(&[
        br#"{"token":"android-dev"}"#,
        br#"{"music_token":"fresh-user"}"#,
    ]);
    let tokens =
        refresh_android_tokens(&mut mock, "guid", "143480-1,31", 123456, &session).unwrap();
    assert_eq!(tokens.dev_token, "android-dev");
    assert_eq!(tokens.music_token, "fresh-user");
    assert_eq!(tokens.storefront_id, "tr");
    assert_eq!(mock.requests.len(), 2);
    assert!(mock.requests[0].headers.is_empty());
    assert!(mock.requests[1]
        .headers
        .iter()
        .any(|(n, v)| n == "Cookie" && v == "account-cookie"));
    let body: Value = serde_json::from_slice(&mock.requests[1].body).unwrap();
    assert_eq!(body["assertion"], "android-dev");
    assert_eq!(body["tcc-acceptance-date"], "123456");
}

#[test]
fn refresh_fails_before_network_on_invalid_inputs_and_never_returns_partial_tokens() {
    let headers = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &headers,
        music_headers: &headers,
    };
    for (guid, storefront) in [("", "143441"), ("guid", "unknown"), ("guid", "143441\r\n")] {
        let mut mock = Mock::default();
        assert!(refresh_android_tokens(&mut mock, guid, storefront, 0, &session).is_err());
        assert!(mock.requests.is_empty());
    }
    let mut mock = responses(&[br#"{"token":"new-dev"}"#, br#"{"errors":[{}]}"#]);
    assert!(refresh_android_tokens(&mut mock, "guid", "143441", 0, &session).is_err());
    assert_eq!(mock.requests.len(), 2);
    let mut mock = responses(&[br#"{"errors":[{}]}"#]);
    assert!(refresh_android_tokens(&mut mock, "guid", "143441", 0, &session).is_err());
    assert_eq!(mock.requests.len(), 1);
    for status in [0, 302, 401, 500] {
        let mut mock = Mock {
            responses: VecDeque::from([Response {
                status,
                body: vec![],
            }]),
            ..Default::default()
        };
        assert_eq!(
            fetch_android_developer_token(&mut mock, &headers),
            Err(Error::HttpStatus(status))
        );
    }
}

#[test]
fn timestamp_matches_gettimeofday_millisecond_truncation() {
    assert_eq!(unix_time_millis(UNIX_EPOCH).unwrap(), 0);
    assert_eq!(
        unix_time_millis(UNIX_EPOCH + Duration::new(1, 999_999_999)).unwrap(),
        1999
    );
    assert!(unix_time_millis(UNIX_EPOCH - Duration::from_nanos(1)).is_err());
}

#[test]
fn offline_support_reads_only_second_status_and_its_observed_state_field() {
    assert!(!subscription_supports_offline(&[]));
    assert!(!subscription_supports_offline(&[2]));
    for state in [-1, 0, 1, 2, 3, 4, i32::MAX] {
        assert_eq!(
            subscription_supports_offline(&[2, state, 3]),
            matches!(state, 2 | 3)
        );
        let mut records = [0u8; 48];
        records[8..12].copy_from_slice(&2i32.to_le_bytes());
        records[24..28].copy_from_slice(&state.to_le_bytes());
        records[40..44].copy_from_slice(&3i32.to_le_bytes());
        assert_eq!(
            subscription_supports_offline_bytes(&records).unwrap(),
            matches!(state, 2 | 3)
        );
    }
    assert!(!subscription_supports_offline_bytes(&[]).unwrap());
    assert!(!subscription_supports_offline_bytes(&[0; 16]).unwrap());
    for len in [1, 15, 17, 31, 33] {
        assert!(subscription_supports_offline_bytes(&vec![0; len]).is_err());
    }
}

#[test]
fn cached_music_refresh_prefers_fresh_response_and_keeps_new_developer_assertion() {
    let h = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &h,
        music_headers: &h,
    };
    let mut mock = responses(&[br#"{"token":"new-dev"}"#, br#"{"music_token":"new-user"}"#]);
    let result = refresh_android_tokens_with_cached_music(
        &mut mock,
        "guid",
        "143480",
        0,
        &session,
        Some("old-user"),
    )
    .unwrap();
    assert_eq!(result.music_source, MusicTokenSource::Fresh);
    assert_eq!(result.tokens.dev_token, "new-dev");
    assert_eq!(result.tokens.music_token, "new-user");
    assert!(!format!("{result:?}").contains("new-user"));
    let body: Value = serde_json::from_slice(&mock.requests[1].body).unwrap();
    assert_eq!(body["assertion"], "new-dev");
}

#[test]
fn cached_music_refresh_reports_original_failure_and_never_reuses_old_developer_token() {
    let h = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &h,
        music_headers: &h,
    };
    for (response, error) in [
        (
            Response {
                status: 503,
                body: b"private-service-body".to_vec(),
            },
            Error::HttpStatus(503),
        ),
        (
            Response {
                status: 200,
                body: br#"{"errors":[{"detail":"private-detail"}]}"#.to_vec(),
            },
            Error::ApiFailure,
        ),
        (
            Response {
                status: 200,
                body: b"{".to_vec(),
            },
            Error::InvalidJson,
        ),
    ] {
        let mut mock = responses(&[br#"{"token":"fresh-dev"}"#]);
        mock.responses.push_back(response);
        let result = refresh_android_tokens_with_cached_music(
            &mut mock,
            "guid",
            "143441",
            0,
            &session,
            Some("cached-user"),
        )
        .unwrap();
        assert_eq!(
            result.music_source,
            MusicTokenSource::CachedAfterFailure(error)
        );
        assert_eq!(result.tokens.dev_token, "fresh-dev");
        assert_eq!(result.tokens.music_token, "cached-user");
        assert_eq!(mock.requests.len(), 2);
        let debug = format!("{result:?}");
        for secret in ["fresh-dev", "cached-user", "private-"] {
            assert!(!debug.contains(secret));
        }
    }
    let mut mock = responses(&[br#"{"token":"fresh-dev"}"#]);
    let result = refresh_android_tokens_with_cached_music(
        &mut mock,
        "guid",
        "143441",
        0,
        &session,
        Some("cached-user"),
    )
    .unwrap();
    assert_eq!(
        result.music_source,
        MusicTokenSource::CachedAfterFailure(Error::Transport)
    );
}

#[test]
fn cached_music_refresh_never_hides_developer_failure_or_invalid_inputs() {
    let h = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &h,
        music_headers: &h,
    };
    for cached in ["", "with space", "private\r\nInjected: value"] {
        let mut mock = Mock::default();
        assert!(matches!(
            refresh_android_tokens_with_cached_music(
                &mut mock,
                "guid",
                "143441",
                0,
                &session,
                Some(cached)
            ),
            Err(Error::InvalidInput("cached music token"))
        ));
        assert!(mock.requests.is_empty());
    }
    let mut mock = responses(&[br#"{"errors":[{}]}"#]);
    assert!(matches!(
        refresh_android_tokens_with_cached_music(
            &mut mock,
            "guid",
            "143441",
            0,
            &session,
            Some("cached-user")
        ),
        Err(Error::ApiFailure)
    ));
    assert_eq!(mock.requests.len(), 1);
    let mut mock = Mock::default();
    assert!(refresh_android_tokens_with_cached_music(
        &mut mock,
        "",
        "143441",
        0,
        &session,
        Some("cached-user")
    )
    .is_err());
    assert!(mock.requests.is_empty());
}

#[test]
fn cached_music_refresh_without_cache_retains_strict_failure_behavior() {
    let h = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &h,
        music_headers: &h,
    };
    let mut mock = responses(&[br#"{"token":"fresh-dev"}"#]);
    assert!(matches!(
        refresh_android_tokens_with_cached_music(&mut mock, "guid", "143441", 0, &session, None),
        Err(Error::Transport)
    ));
    assert_eq!(mock.requests.len(), 2);
}

#[derive(Default)]
struct HeaderTransport {
    responses: VecDeque<ResponseDetails>,
    requests: Vec<Request>,
}
impl Transport for HeaderTransport {
    fn execute(&mut self, request: &Request) -> Result<Response, Error> {
        self.execute_with_headers(request).map(|d| d.response)
    }
    fn execute_with_headers(&mut self, request: &Request) -> Result<ResponseDetails, Error> {
        self.requests.push(request.clone());
        self.responses.pop_front().ok_or(Error::Transport)
    }
}
fn challenge(status: u16, headers: &[(&str, &str)]) -> ResponseDetails {
    ResponseDetails {
        response: Response {
            status,
            body: b"<?xml version=\"1.0\"?><plist><dict/></plist>".to_vec(),
        },
        headers: headers
            .iter()
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect(),
    }
}
#[test]
fn existing_transports_default_to_empty_response_headers_without_losing_body() {
    let mut mock = responses(&[b"legacy-response"]);
    let request = android_developer_token_request(&SessionHeaders::default());
    let result = mock.execute_with_headers(&request).unwrap();
    assert!(result.headers.is_empty());
    assert_eq!(result.response.body, b"legacy-response");
    assert_eq!(mock.requests.len(), 1);
}
#[test]
fn token_http_challenges_are_typed_before_status_or_json_parsing() {
    for (headers, version, operation, status) in [
        (
            vec![("X-Apple-AMD-Action", " SP ")],
            AnisetteVersion::Anonymous,
            AnisetteOperation::Provision,
            200,
        ),
        (
            vec![("x-apple-md-action", "SM")],
            AnisetteVersion::Account,
            AnisetteOperation::SyncMachine,
            401,
        ),
        (
            vec![("X-Apple-AMD-Action", "RP")],
            AnisetteVersion::Anonymous,
            AnisetteOperation::ResetProvisioning,
            200,
        ),
    ] {
        let mut transport = HeaderTransport {
            responses: VecDeque::from([challenge(status, &headers)]),
            ..Default::default()
        };
        let error =
            fetch_android_developer_token(&mut transport, &SessionHeaders::default()).unwrap_err();
        assert_eq!(error, Error::AnisetteRequired { version, operation });
        assert_eq!(transport.requests.len(), 1);
        assert!(!error.to_string().contains("<?xml"));
    }
    assert_eq!(
        Error::AnisetteRequired {
            version: AnisetteVersion::Anonymous,
            operation: AnisetteOperation::Provision
        }
        .to_string(),
        "service requires anonymous Anisette provisioning"
    );
}
#[test]
fn ambiguous_and_malformed_token_challenges_fail_without_extra_requests() {
    for (headers, error) in [
        (
            vec![("X-Apple-AMD-Action", "SP"), ("x-apple-amd-action", "SP")],
            Error::InvalidInput("duplicate Anisette header"),
        ),
        (
            vec![
                ("X-Apple-AMD-Action", "SP"),
                ("X-Apple-AMD-Data", "private-invalid-base64"),
            ],
            Error::InvalidBase64("input"),
        ),
        (
            vec![("X-Apple-AMD-Action", "SP"), ("X-Apple-MD-Action", "SM")],
            Error::InvalidInput("ambiguous Anisette challenge"),
        ),
    ] {
        let mut transport = HeaderTransport {
            responses: VecDeque::from([challenge(401, &headers)]),
            ..Default::default()
        };
        assert_eq!(
            fetch_android_developer_token(&mut transport, &SessionHeaders::default()),
            Err(error)
        );
        assert_eq!(transport.requests.len(), 1);
    }
    let mut transport = HeaderTransport {
        responses: VecDeque::from([challenge(401, &[("X-Apple-AMD-Action", "UNKNOWN")])]),
        ..Default::default()
    };
    assert_eq!(
        fetch_android_developer_token(&mut transport, &SessionHeaders::default()),
        Err(Error::HttpStatus(401))
    );
}
#[test]
fn explicit_cached_recovery_preserves_typed_challenge_without_performing_it() {
    let mut transport = HeaderTransport {
        responses: VecDeque::from([
            ResponseDetails {
                response: Response {
                    status: 200,
                    body: br#"{"token":"fresh-dev"}"#.to_vec(),
                },
                headers: vec![],
            },
            challenge(
                200,
                &[
                    ("X-Apple-AMD-Action", "SP"),
                    ("X-Apple-AMD-Data", "cHJpdmF0ZS1vcGFxdWU="),
                ],
            ),
        ]),
        ..Default::default()
    };
    let h = SessionHeaders::default();
    let session = AndroidTokenSession {
        developer_headers: &h,
        music_headers: &h,
    };
    let result = refresh_android_tokens_with_cached_music(
        &mut transport,
        "guid",
        "143441",
        0,
        &session,
        Some("cached-user"),
    )
    .unwrap();
    assert_eq!(
        result.music_source,
        MusicTokenSource::CachedAfterFailure(Error::AnisetteRequired {
            version: AnisetteVersion::Anonymous,
            operation: AnisetteOperation::Provision
        })
    );
    assert_eq!(result.tokens.dev_token, "fresh-dev");
    assert_eq!(result.tokens.music_token, "cached-user");
    assert_eq!(transport.requests.len(), 2);
    assert!(!format!("{result:?}").contains("private-opaque"));
}
