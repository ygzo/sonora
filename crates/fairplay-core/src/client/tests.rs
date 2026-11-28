use super::*;
use serde_json::{json, Value};
use std::collections::VecDeque;

fn tokens() -> Tokens {
    Tokens {
        dev_token: "synthetic-dev".into(),
        music_token: "synthetic-user".into(),
        storefront_id: "143480-1,31".into(),
    }
}
#[test]
fn short_lived_tokens_refresh_before_expiry_without_requiring_sign_in() {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let mut t = tokens();
    assert_eq!(t.refresh_delay_seconds(1000), 240);
    for (expiry, expected) in [(1300, 240), (1100, 70), (1031, 1), (1030, 0), (900, 0)] {
        let payload = URL_SAFE_NO_PAD.encode(json!({"exp":expiry}).to_string());
        t.dev_token = format!("header.{payload}.signature");
        assert_eq!(t.refresh_delay_seconds(1000), expected);
    }
    t.dev_token = "header.invalid.signature".into();
    assert_eq!(t.refresh_delay_seconds(1000), 240);
}
fn header<'a>(request: &'a Request, key: &str) -> &'a str {
    &request
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .unwrap()
        .1
}

#[test]
fn requests_match_wrapper_headers_and_json_without_string_interpolation() {
    let t = tokens();
    let r = web_playback_request("123", &t).unwrap();
    assert_eq!(r.method, Method::Post);
    assert_eq!(
        r.url,
        "https://play.music.apple.com/WebObjects/MZPlay.woa/wa/webPlayback"
    );
    assert_eq!(header(&r, "Authorization"), "Bearer synthetic-dev");
    assert_eq!(header(&r, "X-Apple-Music-User-Token"), "synthetic-user");
    assert_eq!(
        serde_json::from_slice::<Value>(&r.body).unwrap(),
        json!({"salableAdamId":"123"})
    );
    for system in [DrmSystem::Widevine, DrmSystem::PlayReady] {
        let r = license_request("123", "a\"\\\nchallenge", "skd://test/\"x", system, &t).unwrap();
        let body: Value = serde_json::from_slice(&r.body).unwrap();
        assert_eq!(
            body,
            json!({"adamId":"123","challenge":"a\"\\\nchallenge",
            "uri":"skd://test/\"x","key-system":system.key_system(),"isLibrary":false,"user-initiated":true})
        );
        assert_eq!(header(&r, "Content-Type"), "application/json");
        assert!(r.url.ends_with("/acquireWebPlaybackLicense"));
    }
    assert_eq!(
        DrmSystem::from_wrapper_name("").unwrap(),
        DrmSystem::Widevine
    );
    assert_eq!(
        DrmSystem::from_wrapper_name("pr").unwrap(),
        DrmSystem::PlayReady
    );
    assert!(DrmSystem::from_wrapper_name("fp").is_err());
}

#[test]
fn lyrics_request_normalizes_region_and_encodes_each_query_value() {
    let r = lyrics_request(
        "123",
        LyricsOptions {
            language: "ja&admin=true",
            script: "日本 Latn",
            mode: LyricsMode::Line,
        },
        &tokens(),
    )
    .unwrap();
    assert_eq!(r.method, Method::Get);
    assert!(r
        .url
        .starts_with("https://amp-api.music.apple.com/v1/catalog/tr/songs/123/syllable-lyrics?"));
    assert!(r.url.contains("l[lyrics]=ja%26admin%3Dtrue"));
    assert!(r.url.ends_with("l[script]=%E6%97%A5%E6%9C%AC%20Latn"));
    assert_eq!(header(&r, "media-user-token"), "synthetic-user");
    assert_eq!(header(&r, "Origin"), "https://music.apple.com");
    assert!(r.body.is_empty());
    let defaults = lyrics_request(
        "123",
        LyricsOptions {
            language: "",
            script: "",
            ..Default::default()
        },
        &tokens(),
    )
    .unwrap();
    assert!(defaults
        .url
        .ends_with("l[lyrics]=en&extend=ttmlLocalizations&l[script]=en-Latn"));
}

#[test]
fn invalid_ids_and_header_values_fail_before_transport() {
    for id in ["", "../123", "123?x", "１２３", "-1"] {
        assert!(web_playback_request(id, &tokens()).is_err());
    }
    for bad in ["", "   ", "a\r\nInjected: yes", "abc\0def", "tökén"] {
        let mut t = tokens();
        t.dev_token = bad.into();
        assert_eq!(
            web_playback_request("123", &t),
            Err(Error::InvalidInput("dev_token"))
        );
    }
    let mut t = tokens();
    t.storefront_id = "unknown".into();
    assert!(lyrics_request("123", Default::default(), &t).is_err());
}

#[test]
fn webplayback_prefers_hls_then_the_matching_asset_in_first_song() {
    let value = json!({"songList":[{"hls-playlist-url":"https://test/direct","assets":[
        {"flavor":"28:ctrp256","URL":"https://test/fallback"}]}]});
    assert_eq!(
        parse_web_playback(value.to_string().as_bytes()).unwrap(),
        "https://test/direct"
    );
    let value = json!({"songList":[{"assets":[{"flavor":"other","URL":"bad"},
        {"flavor":"28:ctrp256","URL":"https://test/fallback"}]},{"hls-playlist-url":"bad-second-song"}]});
    assert_eq!(
        parse_web_playback(value.to_string().as_bytes()).unwrap(),
        "https://test/fallback"
    );
    for bad in [
        r#"{"songList":[]}"#,
        r#"{"songList":[{"assets":[]}]}"#,
        r#"{"songList":[{"assets":[{"flavor":"other","URL":"wrong"}]}]}"#,
    ] {
        assert!(parse_web_playback(bad.as_bytes()).is_err());
    }
}

#[test]
fn service_errors_and_malformed_json_do_not_become_success() {
    for body in [
        b"{".as_slice(),
        b"[]",
        br#"{"errors":[{"detail":"secret"}],"license":"x"}"#,
        br#"{"errors":{},"license":"x"}"#,
        br#"{"failureType":"2002","songList":[]}"#,
    ] {
        assert!(parse_license(body).is_err());
        assert!(parse_web_playback(body).is_err());
        assert!(parse_lyrics(body, LyricsMode::Word).is_err());
    }
    let huge = vec![b' '; MAX_RESPONSE_BYTES + 1];
    assert_eq!(parse_license(&huge), Err(Error::ResponseTooLarge));
}

#[test]
fn license_keeps_opaque_data_and_checks_renewal() {
    let result =
        parse_license(br#"{"errors":[],"license":"opaque-license","renew-after":3600}"#).unwrap();
    assert_eq!(result.license, "opaque-license");
    assert_eq!(result.renew_after, 3600);
    assert_eq!(parse_license(br#"{"license":"x"}"#).unwrap().renew_after, 0);
    for body in [
        br#"{"license":""}"#.as_slice(),
        br#"{"license":"x","renew-after":-1}"#,
        br#"{"license":"x","renew-after":1.5}"#,
        br#"{"license":"x","renew-after":"1"}"#,
    ] {
        assert!(parse_license(body).is_err());
    }
    assert!(!format!("{result:?}").contains("opaque-license"));
}

#[test]
fn ttml_preserves_translation_keys_entities_unicode_and_breaks() {
    let input = r#"<?xml version="1.0"?><tt xmlns:itunes="urn:itunes" itunes:timing="Word"><body><p itunes:key="L1" begin="1s"><span begin="1s">Gün</span>  <span begin="2s">&amp; 夜</span><br/>line</p><translations><text itunes:key="L1"><span>hello</span>   <span>world</span></text></translations><transliterations><text itunes:key="L1"><span>yo</span>  <span>ru</span></text></transliterations></body></tt>"#;
    let result = line_timed_ttml(input).unwrap();
    assert!(result.contains("itunes:timing=\"Line\""));
    assert!(result.contains(r#"<p itunes:key="L1" begin="1s">Gün &amp; 夜<br/>line</p>"#));
    assert!(result.contains(r#"<text itunes:key="L1">hello world</text>"#));
    assert!(result.contains(r#"<text itunes:key="L1">yo ru</text>"#));
    assert!(!result.contains("<span"));
    assert_eq!(line_timed_ttml(&result).unwrap(), result);
}

#[test]
fn ttml_handles_bare_namespaced_empty_spans_cdata_and_rejects_broken_documents() {
    let result = line_timed_ttml(r#"<tt xmlns:t="tt"><p><span>A</span> <span/> <t:span>B</t:span><![CDATA[  C]]></p><p><span xmlns:x="x"><x:mark/>D</span></p></tt>"#).unwrap();
    assert!(result.contains("<p>A B<![CDATA[ C]]></p>"));
    assert!(result.contains(r#"<span xmlns:x="x"><x:mark/>D</span>"#));
    for bad in [
        "",
        "<tt><p>",
        "<tt><p></tt>",
        "<tt/><tt/>",
        "<tt/><![CDATA[unexpected]]>",
        "text<tt/>",
        "<!DOCTYPE tt><tt/>",
        "<tt><p>&unknown;</p></tt>",
    ] {
        assert_eq!(line_timed_ttml(bad), Err(Error::InvalidXml), "{bad}");
    }
}

#[test]
fn lyrics_word_mode_is_exact_and_line_mode_supports_plain_text_fallback() {
    let ttml = r#"<tt itunes:timing="Word"><p><span>hello</span></p></tt>"#;
    let body = json!({"data":[{"attributes":{"ttmlLocalizations":ttml}}]}).to_string();
    assert_eq!(
        parse_lyrics(body.as_bytes(), LyricsMode::Word).unwrap(),
        ttml
    );
    assert_eq!(
        parse_lyrics(body.as_bytes(), LyricsMode::Line).unwrap(),
        r#"<tt itunes:timing="Line"><p>hello</p></tt>"#
    );
    let body = br#"{"data":[{"attributes":{"text":"plain lyrics"}}]}"#;
    assert_eq!(
        parse_lyrics(body, LyricsMode::Line).unwrap(),
        "plain lyrics"
    );
    assert!(parse_lyrics(body, LyricsMode::Word).is_err());
}

#[test]
fn storefront_mapping_hash_and_device_string_match_wrapper_conventions() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/compatibility.json")).unwrap();
    let hashes = reference["android_ids"].as_array().unwrap();
    assert_eq!(hashes.len(), 10);
    for case in hashes {
        assert_eq!(
            android_id(case["username"].as_str().unwrap()),
            case["expected"].as_str().unwrap()
        );
    }
    let storefronts = reference["storefronts"].as_object().unwrap();
    assert_eq!(storefronts.len(), 184);
    for (id, region) in storefronts {
        assert_eq!(
            normalize_storefront(&format!("{id}-1,31")).as_deref(),
            region.as_str()
        );
    }
    for (input, output) in [
        ("143462-1,31", "jp"),
        ("143441", "us"),
        ("143480-1,31", "tr"),
        ("143624", "xk"),
        ("GB", "gb"),
    ] {
        assert_eq!(normalize_storefront(input).as_deref(), Some(output));
    }
    for input in ["", "999999", "143625", "143441/../../", "日本", "143462,31"] {
        assert_eq!(normalize_storefront(input), None);
    }
    // Independent wrapper C++ hash constants and unsigned multiplication.
    assert_eq!(android_id(""), "14650fb0739d0383");
    assert_eq!(android_id("a"), "44bd8ad473cd9906");
    assert_eq!(
        device_info("44bd8ad473cd9906").unwrap(),
        "Music/5.0.2/Android/10/Pixel 8/7663314/en-US/en-US/44bd8ad473cd9906"
    );
    assert!(device_info("abc/def").is_err());
}

#[test]
fn cache_roundtrip_and_diagnostics_do_not_expose_credentials() {
    let t = tokens();
    let parsed = Tokens::from_cache_json(t.to_cache_json().unwrap().as_bytes()).unwrap();
    assert_eq!(parsed.storefront_id, "tr");
    assert_eq!(parsed.dev_token, t.dev_token);
    assert_eq!(parsed.music_token, t.music_token);
    assert!(Tokens::from_cache_json(br#"{"dev_token":"x"}"#).is_err());
    let request = license_request(
        "123",
        "secret-challenge",
        "skd://test",
        DrmSystem::Widevine,
        &t,
    )
    .unwrap();
    let response = Response {
        status: 200,
        body: b"secret-response".to_vec(),
    };
    let debug = format!("{t:?} {request:?} {response:?}");
    for secret in [
        "synthetic-dev",
        "synthetic-user",
        "secret-challenge",
        "secret-response",
    ] {
        assert!(!debug.contains(secret));
    }
}

#[test]
fn strict_base64_and_fps_ckc_json_preserve_binary_bytes() {
    for input in [b"".as_slice(), b"a", b"ab", b"abc", &[0, 255, 128, 3]] {
        assert_eq!(decode_base64(&encode_base64(input)).unwrap(), input);
    }
    for bad in ["!", "YQ", "YQ=", "YQ==x", "YQ==\n", "YR=="] {
        assert!(decode_base64(bad).is_err(), "{bad}");
    }
    let value = json!({"fairplay-streaming-response":{"streaming-keys":[{"ckc":"AP+AAw=="},{"ckc":"ignored"}]}});
    assert_eq!(decode_ckc_fixture(value), vec![0, 255, 128, 3]);
    for body in [
        br#"{}"#.as_slice(),
        br#"{"fairplay-streaming-response":{"streaming-keys":[]}}"#,
        br#"{"fairplay-streaming-response":{"streaming-keys":[{"ckc":"!!!"}]}}"#,
    ] {
        assert!(ckc_from_fps_response(body).is_err());
    }
}
fn decode_ckc_fixture(value: Value) -> Vec<u8> {
    ckc_from_fps_response(value.to_string().as_bytes()).unwrap()
}

struct Mock {
    responses: VecDeque<Response>,
    requests: Vec<Request>,
}

#[test]
fn developer_token_route_uses_only_public_requests_and_updates_after_success() {
    let html = br#"<script src="/assets/index~test-123.js"></script>"#;
    let script = br#"const dev = "eyJtest.payload.signature";"#;
    let mock = Mock {
        responses: [
            html.as_slice(),
            script.as_slice(),
            br#"{"songList":[{"hls-playlist-url":"https://test/hls"}]}"#,
        ]
        .into_iter()
        .map(|body| Response {
            status: 200,
            body: body.to_vec(),
        })
        .collect(),
        requests: vec![],
    };
    let mut client = Client::new(mock, tokens()).unwrap();
    client.refresh_developer_token().unwrap();
    client.web_playback("123").unwrap();
    let mock = client.into_transport();
    assert_eq!(mock.requests[0].url, "https://music.apple.com");
    assert_eq!(
        mock.requests[1].url,
        "https://music.apple.com/assets/index~test-123.js"
    );
    for r in &mock.requests[..2] {
        assert_eq!(r.method, Method::Get);
        assert!(!r
            .headers
            .iter()
            .any(|(n, _)| n.eq_ignore_ascii_case("Authorization")));
        assert!(!format!("{:?}", r.headers).contains("synthetic-user"));
    }
    assert_eq!(
        header(&mock.requests[2], "Authorization"),
        "Bearer eyJtest.payload.signature"
    );
    assert!(developer_script_url("<script src=\"https://evil.test/x.js\">").is_err());
    for bad in [
        "nothing",
        "eyJbad..sig",
        "eyJbad.payload",
        "eyJbad.p.s.extra",
    ] {
        assert!(developer_token_from_script(bad).is_err());
    }
    let mut mock = Mock {
        responses: VecDeque::from([Response {
            status: 200,
            body: b"no script".to_vec(),
        }]),
        requests: vec![],
    };
    assert!(fetch_developer_token(&mut mock).is_err());
    assert_eq!(mock.requests.len(), 1);
}
impl Transport for Mock {
    fn execute(&mut self, request: &Request) -> Result<Response, Error> {
        self.requests.push(request.clone());
        self.responses.pop_front().ok_or(Error::Transport)
    }
}

#[test]
fn client_routes_all_operations_through_supplied_transport_and_checks_status() {
    let bodies = [
        br#"{"songList":[{"hls-playlist-url":"https://test/hls"}]}"#.as_slice(),
        br#"{"data":[{"attributes":{"text":"words"}}]}"#,
        br#"{"license":"opaque","renew-after":15}"#,
    ];
    let mock = Mock {
        responses: bodies
            .into_iter()
            .map(|b| Response {
                status: 200,
                body: b.to_vec(),
            })
            .collect(),
        requests: vec![],
    };
    let mut client = Client::new(mock, tokens()).unwrap();
    assert_eq!(client.web_playback("123").unwrap(), "https://test/hls");
    assert_eq!(
        client
            .lyrics(
                "123",
                LyricsOptions {
                    mode: LyricsMode::Line,
                    ..Default::default()
                }
            )
            .unwrap(),
        "words"
    );
    assert_eq!(
        client
            .license("123", "challenge", "uri", DrmSystem::PlayReady)
            .unwrap()
            .renew_after,
        15
    );
    let mock = client.into_transport();
    assert_eq!(mock.requests.len(), 3);
    for status in [0, 302, 401, 500] {
        let mock = Mock {
            responses: VecDeque::from([Response {
                status,
                body: b"{}".to_vec(),
            }]),
            requests: vec![],
        };
        assert_eq!(
            Client::new(mock, tokens()).unwrap().web_playback("123"),
            Err(Error::HttpStatus(status))
        );
    }
    let mock = Mock {
        responses: VecDeque::from([Response {
            status: 200,
            body: vec![0; MAX_RESPONSE_BYTES + 1],
        }]),
        requests: vec![],
    };
    assert_eq!(
        Client::new(mock, tokens()).unwrap().web_playback("123"),
        Err(Error::ResponseTooLarge)
    );
}

#[cfg(feature = "http")]
#[test]
fn native_transport_rejects_changed_origins_before_any_network_operation() {
    let mut native = NativeHttps::default();
    let mut r = web_playback_request("123", &tokens()).unwrap();
    for bad in [
        "http://play.music.apple.com/x",
        "https://play.music.apple.com.evil.test/x",
        "https://play.music.apple.com@evil.test/x",
        "https://example.test/x",
    ] {
        r.url = bad.into();
        assert_eq!(native.execute(&r), Err(Error::InvalidInput("HTTPS origin")));
    }
}

#[test]
fn aac_playback_fallback_matches_requested_song_and_only_supported_cbc_assets() {
    let mut response = json!({"songList":[
        {"songId":"456","assets":[{"flavor":"30:cbcp256","URL":"https://example.test/wrong.m3u8"}]},
        {"songId":123,"assets":[
            {"flavor":"28:ctrp256","URL":"https://example.test/ctr.m3u8"},
            {"flavor":"HQ","URL":"https://example.test/legacy.m4p"},
            {"flavor":"34:cbcp64","URL":"https://example.test/64.m3u8"},
            {"flavor":"30:cbcp256","URL":"https://example.test/256.m3u8?token=synthetic"}
        ]}
    ]});
    let parse = |value: &Value| parse_web_playback_aac_assets(value.to_string().as_bytes(), "123");
    let assets = parse(&response).unwrap();
    assert_eq!(assets.iter().map(|a| a.kbps).collect::<Vec<_>>(), [256, 64]);
    assert!(assets[0].url.ends_with("256.m3u8?token=synthetic"));
    response["songList"][1]["songId"] = json!("789");
    assert!(parse(&response).is_err());
    response["songList"][1]["songId"] = json!("123");
    let duplicate = response["songList"][1].clone();
    response["songList"].as_array_mut().unwrap().push(duplicate);
    assert!(parse(&response).is_err());
}

#[test]
fn aac_playback_fallback_rejects_api_failures_invalid_urls_and_ambiguous_renditions() {
    let valid = json!({"songList":[{"songId":"123","assets":[{"flavor":"30:cbcp256","URL":"https://example.test/a.m3u8"}]}]});
    let parse = |value: &Value| parse_web_playback_aac_assets(value.to_string().as_bytes(), "123");
    for field in ["errors", "failureType"] {
        let mut bad = valid.clone();
        bad[field] = json!("rejected");
        assert!(matches!(parse(&bad), Err(Error::ApiFailure)));
    }
    for url in [
        "http://example.test/a.m3u8",
        "https://example.test/a.m4p",
        "https://example.test/a.m3u8\n",
    ] {
        let mut bad = valid.clone();
        bad["songList"][0]["assets"][0]["URL"] = json!(url);
        assert!(parse(&bad).is_err());
    }
    let mut bad = valid.clone();
    let duplicate = bad["songList"][0]["assets"][0].clone();
    bad["songList"][0]["assets"]
        .as_array_mut()
        .unwrap()
        .push(duplicate);
    assert!(parse(&bad).is_err());
    let mut bad = valid;
    bad["songList"][0]["assets"][0]["flavor"] = json!("28:ctrp256");
    assert!(parse(&bad).is_err());
}
