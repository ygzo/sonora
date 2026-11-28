//! URLBag apiToken signing-input preparation from StoreServices 0x119380.
//! This produces message bytes, not a Mescal signature or an authenticated request.
use super::{plist, Error, SessionHeaders, MAX_RESPONSE_BYTES};
use std::{collections::BTreeMap, fmt};

/// Policy for the fixed Android developer-token endpoint's `apiToken` action.
/// Array order and repeated names are significant. Obtain the bag through a
/// trusted channel; parsing alone does not authenticate its contents.
#[derive(Clone)]
pub struct ApiTokenSigningPolicy {
    headers: Vec<String>,
    fields: Vec<String>,
}
impl fmt::Debug for ApiTokenSigningPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiTokenSigningPolicy")
            .field("headers", &self.headers.len())
            .field("fields", &self.fields.len())
            .finish()
    }
}

/// Potentially private canonical message. Debug never exposes its contents.
pub struct ApiTokenSigningInput(Vec<u8>);
impl ApiTokenSigningInput {
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}
impl fmt::Debug for ApiTokenSigningInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiTokenSigningInput([redacted])")
    }
}

/// Look up `signed-actions/apiToken/apiToken` in a trusted XML bag. Missing or
/// wrongly typed dictionaries disable this action. An empty action dictionary
/// still enables signing with an empty input. Non-string array entries are
/// ignored, matching the native CFString callbacks.
pub fn api_token_signing_policy_from_bag(
    input: &[u8],
) -> Result<Option<ApiTokenSigningPolicy>, Error> {
    let root = plist::dictionary(input)?;
    let mut node = &root;
    for key in ["signed-actions", "apiToken", "apiToken"] {
        node = match node.get(key) {
            Some(plist::Value::Dictionary(value)) => value,
            _ => return Ok(None),
        };
    }
    let strings = |key: &str| match node.get(key) {
        Some(plist::Value::Array(values)) => values
            .iter()
            .filter_map(|v| match v {
                plist::Value::String(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Ok(Some(ApiTokenSigningPolicy {
        headers: strings("headers"),
        fields: strings("fields"),
    }))
}

impl ApiTokenSigningPolicy {
    /// Use the final resolved request headers and raw request-parameter map.
    /// Append header values in policy order, then parameter values, without
    /// names, separators or URL encoding. Missing entries are skipped. Header
    /// names ignore ASCII case; parameter names compare exactly. SessionHeaders
    /// restricts values to printable ASCII, so trimming removes only spaces.
    /// A local output-size limit applies. No timestamp is generated here.
    pub fn canonical_input(
        &self,
        headers: &SessionHeaders,
        parameters: &BTreeMap<String, String>,
    ) -> Result<ApiTokenSigningInput, Error> {
        let mut output = Vec::new();
        let mut append = |value: &str| -> Result<(), Error> {
            if value.len() > MAX_RESPONSE_BYTES.saturating_sub(output.len()) {
                return Err(Error::ResponseTooLarge);
            }
            output.extend_from_slice(value.as_bytes());
            Ok(())
        };
        for name in &self.headers {
            if let Some((_, value)) = headers
                .as_slice()
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
            {
                append(value.trim_matches(' '))?;
            }
        }
        for name in &self.fields {
            if let Some(value) = parameters.get(name) {
                append(value)?;
            }
        }
        Ok(ApiTokenSigningInput(output))
    }

    /// Parameters set by the existing Android developer-token request builder.
    pub fn android_developer_token_input(
        &self,
        headers: &SessionHeaders,
    ) -> Result<ApiTokenSigningInput, Error> {
        self.canonical_input(
            headers,
            &BTreeMap::from([
                ("clientId".into(), "musicAndroid".into()),
                ("version".into(), "1".into()),
            ]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bag(action: &str) -> Vec<u8> {
        format!("<plist><dict><key>signed-actions</key><dict><key>apiToken</key><dict><key>apiToken</key>{action}</dict></dict></dict></plist>").into_bytes()
    }
    fn policy(action: &str) -> ApiTokenSigningPolicy {
        api_token_signing_policy_from_bag(&bag(action))
            .unwrap()
            .unwrap()
    }
    #[test]
    fn native_order_duplicates_missing_names_and_case_rules_are_preserved() {
        let p = policy("<dict><key>headers</key><array><string>X-B</string><string>missing</string><string>x-a</string><string>X-B</string></array><key>fields</key><array><string>Case</string><string>case</string><string>Missing</string><string>Case</string></array></dict>");
        let h = SessionHeaders::new(vec![
            ("X-A".into(), "  a  ".into()),
            ("x-b".into(), " b ".into()),
        ])
        .unwrap();
        let fields = BTreeMap::from([
            ("Case".into(), " A & B ".into()),
            ("case".into(), "lower".into()),
        ]);
        let result = p.canonical_input(&h, &fields).unwrap();
        assert_eq!(result.expose(), b"bab A & B lower A & B ");
        assert!(!format!("{result:?}").contains("lower"));
    }
    #[test]
    fn current_developer_policy_selects_client_id_and_supplied_context_only() {
        let p = policy("<dict><key>headers</key><array><string>x-apple-store-front</string><string>x-apple-client-application</string><string>x-request-timestamp</string></array><key>fields</key><array><string>clientId</string></array></dict>");
        let h = SessionHeaders::new(vec![
            ("X-Request-Timestamp".into(), " 123 ".into()),
            ("X-Apple-Client-Application".into(), " Music ".into()),
            ("X-Apple-Store-Front".into(), " 143441-1,31 ".into()),
        ])
        .unwrap();
        assert_eq!(
            p.android_developer_token_input(&h).unwrap().expose(),
            b"143441-1,31Music123musicAndroid"
        );
        assert_eq!(
            p.android_developer_token_input(&SessionHeaders::default())
                .unwrap()
                .expose(),
            b"musicAndroid"
        );
    }
    #[test]
    fn absent_or_wrongly_typed_action_differs_from_enabled_empty_action() {
        for input in [
            b"<plist><dict/></plist>".to_vec(),
            bag("<array/>"),
            b"<plist><dict><key>signed-actions</key><string>wrong</string></dict></plist>".to_vec(),
        ] {
            assert!(api_token_signing_policy_from_bag(&input).unwrap().is_none());
        }
        for action in [
            "<dict/>",
            "<dict><key>headers</key><string>wrong</string><key>fields</key><true/></dict>",
        ] {
            assert!(policy(action)
                .android_developer_token_input(&SessionHeaders::default())
                .unwrap()
                .expose()
                .is_empty());
        }
    }
    #[test]
    fn array_non_strings_are_ignored_and_xml_text_is_decoded() {
        let p = policy("<dict><key>fields</key><array><integer>1</integer><dict><key>x</key><string>ignored</string></dict><array/><data>AA==</data><string>a&amp;b</string></array></dict>");
        let fields = BTreeMap::from([("a&b".into(), "ü/+=".into())]);
        assert_eq!(
            p.canonical_input(&SessionHeaders::default(), &fields)
                .unwrap()
                .expose(),
            "ü/+=".as_bytes()
        );
    }
    #[test]
    fn malformed_duplicate_and_excessively_deep_bags_fail() {
        assert!(api_token_signing_policy_from_bag(&bag(
            "<dict><key>fields</key><array/><key>fields</key><array/></dict>"
        ))
        .is_err());
        assert!(api_token_signing_policy_from_bag(b"<plist><dict>").is_err());
        let deep = format!(
            "<plist><dict><key>x</key>{}<string>x</string>{}</dict></plist>",
            "<array>".repeat(65),
            "</array>".repeat(65)
        );
        assert!(api_token_signing_policy_from_bag(deep.as_bytes()).is_err());
    }
    #[test]
    fn accumulated_message_size_is_bounded_before_appending_duplicates() {
        let p = policy(
            "<dict><key>fields</key><array><string>x</string><string>x</string></array></dict>",
        );
        let fields = BTreeMap::from([("x".into(), "a".repeat(MAX_RESPONSE_BYTES / 2 + 1))]);
        assert!(matches!(
            p.canonical_input(&SessionHeaders::default(), &fields),
            Err(Error::ResponseTooLarge)
        ));
    }
}
