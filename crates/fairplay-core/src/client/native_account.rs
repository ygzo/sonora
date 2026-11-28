//! Fresh native device/SAP/anonymous provisioning and account authentication.
//! All protocol state is owned. Callers supply entropy, a clock and transport.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fmt;
const BAD: Error = Error::InvalidInput("native account state");

/// Explicit device presentation and storefront policy, not captured account data.
#[derive(Clone)]
pub struct NativeAccountConfiguration {
    pub user_agent: String,
    pub language: String,
    pub storefront: String,
    pub locale: String,
}
impl fmt::Debug for NativeAccountConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NativeAccountConfiguration([redacted])")
    }
}
impl NativeAccountConfiguration {
    fn headers(&self) -> Result<SessionHeaders, Error> {
        if [
            &self.user_agent,
            &self.language,
            &self.storefront,
            &self.locale,
        ]
        .iter()
        .any(|s| s.is_empty())
        {
            return Err(BAD);
        }
        let h = SessionHeaders::new(vec![
            ("User-Agent".into(), self.user_agent.clone()),
            ("Accept-Language".into(), self.language.clone()),
            ("X-Apple-Store-Front".into(), self.storefront.clone()),
        ])?;
        android_url_bag_request(0, &self.locale, false, &h)?;
        Ok(h)
    }
}
#[derive(Clone)]
struct SapInputs {
    words: [u32; 12],
    seconds: u32,
    micros: u32,
}
impl SapInputs {
    fn material(&self) -> Result<(SapFirstRequestEncodedMaterial, [u8; 29]), Error> {
        let w = &self.words;
        let mut random = SapSessionRandomGenerator::from_fresh_inputs(
            &w[..3].try_into().unwrap(),
            self.seconds,
            self.micros,
            &w[3..7].try_into().unwrap(),
        );
        let metadata =
            generate_sap_retained_metadata_record(&mut random, w[10], w[11]).ok_or(BAD)?;
        let policy =
            SapFirstRequestSourcePolicy::from_virtual_constructor(w[7] & !15, w[8]).ok_or(BAD)?;
        let material =
            generate_sap_first_request_encoded_material(&mut random, &policy, w[9]).ok_or(BAD)?;
        Ok((material, metadata))
    }
}
/// The result of one credential submission, without automatic retries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeAuthenticationOutcome {
    Hsa2Required,
    SessionMaterialReady,
    Rejected(AndroidAuthenticateResponseState),
}
/// Native discovery prefers enhanced audio when available and otherwise
/// exposes the authenticated legacy AAC download descriptors from the same reply.
pub enum NativeAudioAssets {
    Enhanced(NativeAssetDiscoveryResponse),
    OfflineAac(NativeDownloadDiscoveryResponse),
}

struct NativeAacSubscriptionRecord {
    dsid: u64,
    bytes: Vec<u8>,
}

/// Provisioned device plus fresh setup state and optional pending/signed-in account.
/// Private JSON contains no password/code or original native handle/address.
/// A saved candidate does not establish endpoint acceptance or file integrity.
pub struct NativeAccountClient {
    identity: [u8; 16],
    mac: [u8; 6],
    guid: String,
    config: NativeAccountConfiguration,
    sap: SapInputs,
    sap_response: Vec<u8>,
    provisioning: Vec<u8>,
    bag: Vec<u8>,
    pending: Option<ResponseDetails>,
    pending_account: Option<String>,
    login: Option<AndroidLoginSession>,
    // Opaque metadata response updates awaiting a separate authenticated importer.
    // These are never treated as active playback/subscription state.
    native_asset_updates: std::collections::BTreeMap<String, Vec<u8>>,
    native_aac_subscription: Option<NativeAacSubscriptionRecord>,
}
impl fmt::Debug for NativeAccountClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NativeAccountClient([redacted])")
    }
}
fn body(response: ResponseDetails) -> Result<Vec<u8>, Error> {
    if response.response.status != 200 {
        return Err(Error::HttpStatus(response.response.status));
    }
    if response.response.body.len() > MAX_RESPONSE_BYTES {
        return Err(Error::ResponseTooLarge);
    }
    Ok(response.response.body)
}

// Only use for requests authenticated by the saved account. A CDN 401 or a
// failed bootstrap request does not establish that this account must sign in.
fn account_body(response: ResponseDetails) -> Result<Vec<u8>, Error> {
    if response.response.status == 401 {
        return Err(Error::AccountSessionExpired);
    }
    body(response)
}
fn data(input: &[u8], key: &'static str) -> Result<Vec<u8>, Error> {
    match super::plist::dictionary(input)?.remove(key) {
        Some(super::plist::Value::Data(v)) => Ok(v),
        _ => Err(Error::MissingField(key)),
    }
}
fn get(url: &str) -> Request {
    Request {
        method: Method::Get,
        url: url.into(),
        headers: vec![],
        body: vec![],
    }
}
fn guid(identity: &[u8; 16], mac: [u8; 6]) -> Result<String, Error> {
    let id = std::str::from_utf8(identity).map_err(|_| BAD)?;
    if !id
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(BAD);
    }
    Ok(format_device_guid(
        id,
        "",
        Some(&derive_device_guid_field1(identity)),
        Some(&derive_device_guid_mac_field(mac)),
    )?
    .expose()
    .into())
}
impl NativeAccountClient {
    /// Run one fresh certificate/setup/bag/developer/SP/finish sequence. Uses the
    /// pinned SAP chain with an explicit time policy. Only the observed empty
    /// keybag profile is supported; nonempty keybags fail without fabrication.
    /// No credentials, old account files, original libraries or runtime addresses.
    pub fn provision(
        transport: &mut impl Transport,
        config: NativeAccountConfiguration,
        certificate_policy: SapCertificateTimePolicy,
        mut entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
        mut clock_millis: impl FnMut() -> Result<u64, Error>,
    ) -> Result<Self, Error> {
        let headers = config.headers()?;
        let mut fresh = [0u8; 86];
        entropy(&mut fresh)?;
        let id: String = fresh[..8].iter().map(|b| format!("{b:02x}")).collect();
        let identity = id.as_bytes().try_into().map_err(|_| BAD)?;
        let mut mac: [u8; 6] = fresh[8..14].try_into().unwrap();
        mac[0] = (mac[0] | 2) & !1;
        let guid = guid(&identity, mac)?;
        let now = clock_millis()?;
        let sap = SapInputs {
            words: std::array::from_fn(|i| {
                u32::from_le_bytes(fresh[14 + 4 * i..18 + 4 * i].try_into().unwrap())
            }),
            seconds: (now / 1000) as u32,
            micros: ((now % 1000) * 1000) as u32,
        };
        let cert_response = body(
            transport.execute_with_headers(&get("https://s.mzstatic.com/sap/setupCert.plist"))?,
        )?;
        let certificate = data(&cert_response, "sign-sap-setup-cert")?;
        let recipient = verify_sap_setup_certificate_chain(&certificate, certificate_policy)
            .map_err(|_| Error::InvalidInput("SAP certificate verification"))?;
        let (material, _) = sap.material()?;
        let packet = material.build_request(&recipient).ok_or(BAD)?;
        let request=Request {method:Method::Post,url:"https://fpinit.itunes.apple.com/v1/signSapSetup/legacy".into(),headers:vec![("Content-Type".into(),"application/x-apple-plist".into())],body:format!("<plist version=\"1.0\"><dict><key>sign-sap-setup-buffer</key><data>{}</data></dict></plist>",STANDARD.encode(packet)).into_bytes()};
        let response = body(transport.execute_with_headers(&request)?)?;
        let sap_response = data(&response, "sign-sap-setup-buffer")?;
        decode_sap_setup_response(&sap_response, &material).ok_or(BAD)?;
        let request = android_url_bag_request(0, &config.locale, false, &headers)?;
        let bag = body(transport.execute_with_headers(&request)?)?;
        // Validate both routes before any credential or ADI material is sent.
        let endpoint = anonymous_provisioning_endpoint_from_bag(&bag)?;
        trusted_auth_endpoint(&android_authenticate_endpoint_from_bag(&bag)?)?;
        let mut client = Self {
            identity,
            mac,
            guid,
            config,
            sap,
            sap_response,
            provisioning: vec![],
            bag,
            pending: None,
            pending_account: None,
            login: None,
            native_asset_updates: Default::default(),
            native_aac_subscription: None,
        };
        let mut nonce = [0u8; 16];
        entropy(&mut nonce)?;
        let developer = client.developer_token(transport, &nonce)?;
        let request = create_music_token_request(&MusicTokenParameters {
            guid: &client.guid,
            assertion: developer.expose(),
            storefront_header: &client.config.storefront,
            tcc_acceptance_ms: clock_millis()?,
            session_headers: &SessionHeaders::default(),
        })?;
        let request = apply_request_context_headers(
            &request,
            &RequestContextHeaders {
                origin: "https://play.itunes.apple.com",
                account_dsid: None,
                preferred_dsid: None,
                account_token: "",
                storefront: &client.config.storefront,
                selected_cookies: "",
                content_encoding: "",
                language: &client.config.language,
                user_agent: &client.config.user_agent,
            },
            Default::default(),
        )?;
        let response = transport.execute_with_headers(&request)?;
        if response.response.status != 200 {
            return Err(Error::HttpStatus(response.response.status));
        }
        let action = parse_anisette_action(&response.headers, AnisetteVersion::Anonymous)?
            .ok_or(Error::MissingField("anonymous provisioning action"))?;
        let words: [u32; 6] = std::array::from_fn(|i| {
            u32::from_le_bytes(fresh[62 + 4 * i..66 + 4 * i].try_into().unwrap())
        });
        let mut random = AdiProvisioningRandomGenerator::from_entropy_words(
            words[..5].try_into().unwrap(),
            words[5],
        );
        let prepared = prepare_anonymous_provisioning_start(
            &mut random,
            &client.identity,
            clock_millis()? / 1000,
            &action,
            None,
        )?;
        let request = anonymous_provisioning_finish_request(
            &endpoint,
            Some(prepared.client_data()),
            &client.guid,
            &headers,
        )?;
        let response = body(transport.execute_with_headers(&request)?)?;
        let response = parse_anonymous_provisioning_finish(&response)?;
        if response.expose_keybag().is_some_and(|b| !b.is_empty()) {
            return Err(Error::InvalidInput(
                "unsupported nonempty provisioning keybag",
            ));
        }
        let key = response
            .expose_transport_key()
            .try_into()
            .map_err(|_| BAD)?;
        let stored = prepared
            .session_material()
            .finish_initial_service_response(
                response.expose_setting_info(),
                key,
                (clock_millis()? / 1000) as u32,
            )
            .ok_or(BAD)?;
        let prefix = random.next_initial_storage_prefix(None).ok_or(BAD)?;
        client.provisioning = stored.encode(&client.identity, &prefix).ok_or(BAD)?;
        // Check file reload as part of provisioning, before returning saved state.
        client.machine_headers(clock_millis()? / 1000)?;
        Ok(client)
    }
    pub fn device_guid(&self) -> &str {
        &self.guid
    }
    /// Prepare the native AAC account-loader message for this device identity.
    ///
    /// `header_salt` is bytes 4..19 of the corresponding account disk. This
    /// derives the hardware field from the client's retained Android ID and
    /// builds the logical message before MD5. It does not authenticate the disk,
    /// derive its AES key, import a license, or perform network requests.
    pub fn prepare_native_aac_disk_material_message(&self, header_salt: &[u8; 15]) -> [u8; 255] {
        let hardware = derive_device_guid_field1(&self.identity);
        crate::protocol::native_aac_material::build_disk_material_message(&hardware, header_salt)
    }
    /// Derive the legacy AAC account disk key for this retained device identity.
    ///
    /// The caller selects bytes 4..19 from the corresponding disk record and
    /// remains responsible for its framing and authentication. This derives an
    /// account disk key, not a song content key, and performs no network I/O.
    pub fn derive_native_aac_disk_key(&self, header_salt: &[u8; 15]) -> [u8; 16] {
        let hardware = derive_device_guid_field1(&self.identity);
        crate::protocol::native_aac_account::derive_disk_key(&hardware, header_salt)
    }

    /// Load the legacy AAC preparation source from this device's ADI storage.
    ///
    /// The observed native consumer uses the same logical 60-byte material as
    /// the anonymous anisette -M header. Reload checks the storage framing and
    /// trailer with this client's retained identity. No native call, captured
    /// address, clock or HTTP request is needed. Matching account-key selection,
    /// license authentication and acquisition of the sample IV remain separate.
    pub fn native_aac_preparation_source(&self) -> Result<[u8; 60], Error> {
        let stored =
            AdiProvisioningStoredMaterial::from_storage_file(&self.identity, &self.provisioning)
                .ok_or(BAD)?;
        Ok(*stored.material())
    }
    /// Prepare a native playback exchange using this provisioned device identity.
    ///
    /// The same retained16 Android-ID bytes used by this client's GUID feed
    /// the certificate/F1 identifier path. The caller supplies the initialized
    /// word source and retains responsibility for full record policy and live
    /// playback authorization. This performs no HTTP and does not authenticate
    /// an account, seal a complete SPC, or create a decryption context.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn prepare_spc_request(
        &self,
        words: &mut crate::protocol::SpcWordPool,
    ) -> Result<crate::protocol::spc::PreparedSpcRequest, Error> {
        let profile = apple_music_fps_certificate_profile()?;
        let identifier = profile.derive_spc_material_identifier(&self.identity)?;
        crate::protocol::spc::SpcRequestSources::generate(words)
            .into_native_request(
                profile.modulus(),
                profile.material_suffix(),
                &identifier,
                profile.certificate_identifier(),
            )
            .map_err(|_| Error::InvalidInput("unsupported native SPC exchange"))
    }

    /// Generate a logical movie ID and then prepare its device-bound exchange
    /// from the same uninterrupted word source. The returned tuple retains
    /// both values for playback-state construction and later CKC processing.
    ///
    /// This uses the bundled trusted public certificate profile. It does not
    /// reproduce the original binary's object registry or certificate-validation
    /// API, authenticate a license, or establish complete SPC record policy.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn prepare_spc_request_with_movie_id(
        &self,
        words: &mut crate::protocol::SpcWordPool,
    ) -> Result<(u64, crate::protocol::spc::PreparedSpcRequest), Error> {
        let profile = apple_music_fps_certificate_profile()?;
        let identifier = profile.derive_spc_material_identifier(&self.identity)?;
        let movie_id = words.next_movie_id();
        let request = crate::protocol::spc::SpcRequestSources::generate(words)
            .into_native_request(
                profile.modulus(),
                profile.material_suffix(),
                &identifier,
                profile.certificate_identifier(),
            )
            .map_err(|_| Error::InvalidInput("unsupported native SPC exchange"))?;
        Ok((movie_id, request))
    }
    /// Build the simplified app FPS request with this account's GUID, account
    /// headers and cookies selected for the exact FPS origin. The caller owns
    /// HTTP execution/cookie updates and must verify status plus the returned
    /// CKC against the retained exchange. This adds no web-token headers and
    /// performs no network request or automatic offline-slot retry.
    pub fn simplified_fps_request(
        &self,
        adam_id: &str,
        key_uri: &str,
        spc: &[u8],
        offline_slot: bool,
    ) -> Result<Request, Error> {
        let login = self
            .login
            .as_ref()
            .ok_or(Error::InvalidInput("account session missing"))?;
        let request =
            super::simplified_fps_request(adam_id, key_uri, spc, &self.guid, offline_slot)?;
        let cookies = login.selected_cookie_header(&request.url)?;
        apply_request_context_headers(
            &request,
            &RequestContextHeaders {
                origin: "https://play.itunes.apple.com",
                account_dsid: Some(login.account().dsid()),
                preferred_dsid: None,
                account_token: login.account().expose_x_token(),
                storefront: login.storefront(),
                selected_cookies: &cookies,
                content_encoding: "",
                language: &self.config.language,
                user_agent: &self.config.user_agent,
            },
            Default::default(),
        )
    }

    pub fn has_account_session(&self) -> bool {
        self.login.is_some()
    }

    /// Start an explicit re-login on the already provisioned device. Callers
    /// should retain the saved state until replacement authentication succeeds.
    /// This does not generate a new device identity or perform network requests.
    pub fn clear_account_session(&mut self) {
        self.login = None;
        self.pending = None;
        self.pending_account = None;
        self.native_asset_updates.clear();
        self.native_aac_subscription = None;
    }

    /// Build one authenticated initial-state native metadata request using this
    /// device's own identity, provisioning material, DSID, storefront and cookies.
    /// The profile key remains explicit; it is not taken from an account snapshot.
    /// Caller executes HTTP, preserves response cookies and pending account updates,
    /// and checks HTTP/API status. No imported subscription state is overwritten.
    pub fn initial_native_asset_request(
        &self,
        adam_id: &str,
        profile_derivation_key: &[u8; 16],
        auxiliary_counter: u32,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<Request, Error> {
        Ok(self
            .initial_native_asset_exchange(
                adam_id,
                profile_derivation_key,
                auxiliary_counter,
                now_millis,
                entropy,
            )?
            .0)
    }

    /// Build a native request and retain the matching response inputs.
    /// The returned context does not authenticate or import account keybags.
    pub fn initial_native_asset_exchange(
        &self,
        adam_id: &str,
        profile_derivation_key: &[u8; 16],
        auxiliary_counter: u32,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<(Request, NativeSubscriptionResponseContext), Error> {
        let login = self
            .login
            .as_ref()
            .ok_or(Error::InvalidInput("account session missing"))?;
        let endpoint = native_asset_endpoint_from_bag(&self.bag)?;
        let material =
            AdiProvisioningStoredMaterial::from_storage_file(&self.identity, &self.provisioning)
                .ok_or(BAD)?;
        let f1 = derive_device_guid_field1(&self.identity);
        let exchange = build_initial_native_subscription_exchange(
            &NativeSubscriptionInitialInputs {
                device_f1: &f1,
                dsid: u64::try_from(login.account().dsid()).map_err(|_| BAD)?,
                machine_material: material.material(),
                auxiliary_counter,
                seconds: now_millis / 1000,
                profile_derivation_key,
            },
            entropy,
        )?;
        let mut headers = login.account().account_headers().as_slice().to_vec();
        headers.extend_from_slice(self.machine_headers(now_millis / 1000)?.as_slice());
        headers.extend([
            ("X-Apple-Store-Front".into(), login.storefront().into()),
            ("User-Agent".into(), self.config.user_agent.clone()),
            ("Accept-Language".into(), self.config.language.clone()),
        ]);
        let cookies = login.selected_cookie_header(&endpoint)?;
        if !cookies.is_empty() {
            headers.push(("Cookie".into(), cookies));
        }
        let (message, response_context) = exchange.into_parts();
        let request = native_asset_discovery_request(
            &endpoint,
            &NativeAssetRequestParameters {
                adam_id,
                guid: &self.guid,
                keybag_sync: None,
                subscription_sync: &STANDARD.encode(message),
                account_headers: &SessionHeaders::new(headers)?,
            },
        )?;
        Ok((request, response_context))
    }

    /// Discover native metadata through this signed-in account. Each lookup
    /// creates a fresh initial metadata context with the supported profile.
    /// Refresh account tokens separately when needed. There are no retries,
    /// device-slot requests, or DRM/decryption changes.
    ///
    /// Response cookies and opaque updates are retained in private state. A
    /// supported subKeyBag is authenticated with its matching request context
    /// and saved as a device/account-bound common record. This alone does not
    /// establish a usable track key.
    /// Persist Self after both success and failure to retain cookie changes.
    pub fn discover_native_assets(
        &mut self,
        transport: &mut impl Transport,
        adam_id: &str,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<NativeAssetDiscoveryResponse, Error> {
        let (bytes, context) =
            self.native_asset_response(transport, adam_id, now_millis, entropy)?;
        let result = parse_native_asset_discovery_response(&bytes, adam_id)?;
        self.retain_native_asset_updates(result.account_updates(), &context)?;
        Ok(result)
    }

    /// Discover enhanced audio or offline AAC in one native request. Missing
    /// enhanced audio selects native M4P assets, without web playback licensing.
    pub fn discover_native_audio_assets(
        &mut self,
        transport: &mut impl Transport,
        adam_id: &str,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<NativeAudioAssets, Error> {
        let (bytes, context) =
            self.native_asset_response(transport, adam_id, now_millis, entropy)?;
        match parse_native_asset_discovery_response(&bytes, adam_id) {
            Ok(enhanced) => {
                self.retain_native_asset_updates(enhanced.account_updates(), &context)?;
                Ok(NativeAudioAssets::Enhanced(enhanced))
            }
            Err(Error::MissingField("native asset URL")) => {
                let aac = parse_native_download_assets(&bytes, adam_id)?;
                self.retain_native_asset_updates(aac.account_updates(), &context)?;
                Ok(NativeAudioAssets::OfflineAac(aac))
            }
            Err(error) => Err(error),
        }
    }

    /// Fetch native legacy AAC descriptors and authenticate/save the matching
    /// subscription record. SINF selection and track-key processing are separate.
    pub fn discover_native_download_assets(
        &mut self,
        transport: &mut impl Transport,
        adam_id: &str,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<NativeDownloadDiscoveryResponse, Error> {
        let (bytes, context) =
            self.native_asset_response(transport, adam_id, now_millis, entropy)?;
        let result = parse_native_download_assets(&bytes, adam_id)?;
        self.retain_native_asset_updates(result.account_updates(), &context)?;
        Ok(result)
    }

    /// Discover native M4V offers and authenticate their matching account update.
    /// The returned licenses still require supported, validated media processing.
    pub fn discover_native_video_assets(
        &mut self,
        transport: &mut impl Transport,
        adam_id: &str,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<NativeVideoDiscoveryResponse, Error> {
        let (bytes, context) =
            self.native_asset_response(transport, adam_id, now_millis, entropy)?;
        let result = parse_native_video_download_assets(&bytes, adam_id)?;
        self.retain_native_asset_updates(result.account_updates(), &context)?;
        Ok(result)
    }

    /// The authenticated common record retained from this account's matching
    /// subscription response. It remains encrypted; consumers must validate the
    /// contained preparation material against the selected SINF before use.
    pub fn native_aac_subscription_record(&self) -> Result<&[u8], Error> {
        let saved = self
            .native_aac_subscription
            .as_ref()
            .ok_or(Error::MissingField("native AAC subscription record"))?;
        let dsid =
            u64::try_from(self.login.as_ref().ok_or(BAD)?.account().dsid()).map_err(|_| BAD)?;
        if dsid != saved.dsid {
            return Err(BAD);
        }
        Ok(&saved.bytes)
    }

    /// Derive a native AAC sample context from the authenticated saved record,
    /// owned ADI source and a SINF2 returned by authenticated native discovery.
    /// Candidate preparation inputs must produce a validated AES schedule.
    /// Conflicting successful content keys are rejected; opaque record metadata
    /// is never guessed to be an account-key selector.
    pub fn native_aac_context(
        &self,
        sinf: &NativeDownloadSinf,
    ) -> Result<crate::protocol::native_aac::NativeAacContext, Error> {
        let (key, iv) = self.native_download_content_key(sinf, false)?;
        Ok(crate::protocol::native_aac::NativeAacContext::from_content_key(&key, &iv))
    }

    /// Export only the selected AAC asset's validated content key and sample IV.
    /// Account/provisioning material is intentionally never exported to clients.
    #[cfg(feature = "web")]
    pub fn browser_aac_sample_material(
        &self,
        sinf: &NativeDownloadSinf,
    ) -> Result<([u8; 16], [u8; 16]), Error> {
        self.native_download_content_key(sinf, false)
    }

    /// Derive a native video sample context using this account's retained
    /// subscription material and the selected video's SINF2. The byte pattern
    /// must come from the matching container's `skcr` box.
    pub fn native_video_context(
        &self,
        sinf: &NativeDownloadSinf,
        pattern: crate::protocol::native_video::NativeVideoPattern,
    ) -> Result<crate::protocol::native_video::NativeVideoContext, Error> {
        let (key, iv) = self.native_download_content_key(sinf, true)?;
        Ok(crate::protocol::native_video::NativeVideoContext::from_content_key(&key, &iv, pattern))
    }

    fn native_download_content_key(
        &self,
        sinf: &NativeDownloadSinf,
        video: bool,
    ) -> Result<([u8; 16], [u8; 16]), Error> {
        use crate::protocol::{
            native_aac::NativeAacContext, native_aac_license::NativeAacLicense, native_aac_sinf,
            native_aac_subscription::account_material_candidates, native_video::NativeVideoContext,
            native_video_sinf,
        };
        let bytes = sinf
            .sinf2()
            .ok_or(Error::MissingField("native AAC SINF2"))?;
        let license = NativeAacLicense::parse_sinf2(bytes)
            .map_err(|_| Error::InvalidInput("native AAC SINF2"))?;
        let iv = license
            .sample_iv()
            .map_err(|_| Error::InvalidInput("native AAC sample IV"))?;
        let materials = account_material_candidates(
            &derive_device_guid_field1(&self.identity),
            self.native_aac_subscription_record()?,
        )
        .map_err(|_| Error::InvalidInput("native AAC subscription materials"))?;
        let dsid =
            u64::try_from(self.login.as_ref().ok_or(BAD)?.account().dsid()).map_err(|_| BAD)?;
        let source = self.native_aac_preparation_source()?;
        let mut selectors = std::collections::BTreeSet::new();
        let mut selected_key = None;
        for item in license.records() {
            let Some(processing) = item.processing_inputs() else {
                continue;
            };
            if video && item.payload().get(..4) != Some(&37u32.to_be_bytes()) {
                continue;
            }
            if !selectors.insert(processing.selector()) {
                return Err(Error::InvalidInput(
                    "ambiguous native AAC processing selector",
                ));
            }
            if selectors.len() > 16 {
                return Err(Error::InvalidInput(
                    "too many native AAC processing selectors",
                ));
            }
            for material in &materials {
                let process = if video {
                    native_video_sinf::process_sinf_license_record
                } else {
                    native_aac_sinf::process_sinf_license_record
                };
                let Ok(result) = process(
                    &material.retained_record,
                    &material.preparation_parameter,
                    dsid,
                    &processing,
                    &source,
                ) else {
                    continue;
                };
                let decode = if video {
                    NativeVideoContext::validated_content_key
                } else {
                    NativeAacContext::validated_content_key
                };
                let Ok(key) = decode(&result.context_words) else {
                    continue;
                };
                if selected_key.is_some_and(|prior| prior != key) {
                    return Err(Error::InvalidInput("ambiguous native AAC content key"));
                }
                selected_key = Some(key);
            }
        }
        let key =
            selected_key.ok_or(Error::MissingField("matching native AAC account material"))?;
        Ok((key, *iv))
    }

    fn retain_native_asset_updates(
        &mut self,
        updates: &[NativeAssetAccountUpdate],
        context: &NativeSubscriptionResponseContext,
    ) -> Result<(), Error> {
        let mut authenticated = None;
        for update in updates {
            if update.field() == "subKeyBag" {
                let (bytes, _) = context
                    .open_subscription_response_with_record(update.bytes())
                    .map_err(|_| {
                        Error::InvalidInput("native subscription response authentication")
                    })?;
                let dsid = u64::try_from(self.login.as_ref().ok_or(BAD)?.account().dsid())
                    .map_err(|_| BAD)?;
                authenticated = Some(NativeAacSubscriptionRecord { dsid, bytes });
            }
        }
        // Commit only after all supported subscription updates authenticate.
        if let Some(record) = authenticated {
            self.native_aac_subscription = Some(record);
        }
        for update in updates {
            self.native_asset_updates
                .insert(update.field().into(), update.bytes().to_vec());
        }
        Ok(())
    }

    fn native_asset_response(
        &mut self,
        transport: &mut impl Transport,
        adam_id: &str,
        now_millis: u64,
        entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
    ) -> Result<(Vec<u8>, NativeSubscriptionResponseContext), Error> {
        let (request, context) = self.initial_native_asset_exchange(
            adam_id,
            &super::subscription_initial::NATIVE_METADATA_PROFILE_KEY,
            1,
            now_millis,
            entropy,
        )?;
        let response = transport.execute_with_headers(&request)?;
        self.login
            .as_mut()
            .ok_or(BAD)?
            .update_http_cookies(&request.url, &response)?;
        for version in [AnisetteVersion::Account, AnisetteVersion::Anonymous] {
            if let Some(operation) =
                parse_anisette_action(&response.headers, version)?.and_then(|a| a.operation())
            {
                return Err(Error::AnisetteRequired { version, operation });
            }
        }
        Ok((account_body(response)?, context))
    }

    pub fn requires_hsa2(&self) -> bool {
        self.pending
            .as_ref()
            .and_then(|r| inspect_android_authenticate_response(r).ok())
            == Some(AndroidAuthenticateResponseState::Hsa2VerificationRequired)
    }
    fn signer(&self) -> Result<(SapSetupSessionCandidate, [u8; 29]), Error> {
        let (material, metadata) = self.sap.material()?;
        Ok((
            decode_sap_setup_response(&self.sap_response, &material).ok_or(BAD)?,
            metadata,
        ))
    }
    fn developer_token(
        &self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
    ) -> Result<AccountToken, Error> {
        let (session, metadata) = self.signer()?;
        let signature = session
            .build_fallback_action_signature(&metadata, fresh_nonce, b"musicAndroid")
            .ok_or(BAD)?;
        let headers = SessionHeaders::new(vec![(
            "X-Apple-ActionSignature".into(),
            STANDARD.encode(signature),
        )])?;
        fetch_android_developer_token(transport, &headers)
    }
    fn machine_headers(&self, seconds: u64) -> Result<SessionHeaders, Error> {
        let bytes = decode_adi_initial_provisioning_storage(&self.identity, &self.provisioning)
            .ok_or(BAD)?;
        AdiProvisioningStoredMaterial::from_logical_body(&bytes)
            .ok_or(BAD)?
            .prepare_anisette_headers(
                AnisetteVersion::Anonymous,
                i64::try_from(seconds).map_err(|_| BAD)?,
            )
            .ok_or(BAD)
    }
    /// Submit credentials once using a caller-supplied fresh cryptographic nonce.
    /// A code is accepted only for this saved exchange's actual HSA2 challenge
    /// and the same username. Passwords and codes are never retained in Self.
    pub fn authenticate(
        &mut self,
        transport: &mut impl Transport,
        username: &str,
        password: &str,
        code: Option<&str>,
        fresh_nonce: &[u8; 16],
        now_millis: u64,
    ) -> Result<NativeAuthenticationOutcome, Error> {
        if self.login.is_some() {
            return Err(Error::InvalidInput("account session already present"));
        }
        let composed = if let Some(code) = code {
            if !self.requires_hsa2() || self.pending_account.as_deref() != Some(username) {
                return Err(Error::InvalidInput("no matching HSA2 account challenge"));
            }
            Some(compose_android_hsa2_password(
                AndroidAuthenticateResponseState::Hsa2VerificationRequired,
                password,
                code,
            )?)
        } else {
            if self.requires_hsa2() {
                return Err(Error::InvalidInput("pending HSA2 challenge requires code"));
            }
            None
        };
        if username.is_empty() || password.is_empty() {
            return Err(Error::InvalidInput("empty account credentials"));
        }
        let password = composed
            .as_ref()
            .map(AndroidHsa2Password::expose)
            .unwrap_or(password);
        let endpoint = android_authenticate_endpoint_from_bag(&self.bag)?;
        trusted_auth_endpoint(&endpoint)?;
        let mut headers = self.config.headers()?.as_slice().to_vec();
        headers.extend_from_slice(self.machine_headers(now_millis / 1000)?.as_slice());
        let (session, metadata) = self.signer()?;
        let request = signed_android_authenticate_request(
            &AndroidAuthenticateParameters {
                endpoint: &endpoint,
                user_name: username,
                password,
                guid: &self.guid,
                attempt_number: if code.is_some() { 1 } else { 0 },
                session_headers: &SessionHeaders::new(headers)?,
            },
            &session,
            &metadata,
            fresh_nonce,
        )?;
        let response = transport.execute_with_headers(&request)?;
        let state = inspect_android_authenticate_response(&response)?;
        if state == AndroidAuthenticateResponseState::Hsa2VerificationRequired {
            self.pending = Some(response);
            self.pending_account = Some(username.into());
            return Ok(NativeAuthenticationOutcome::Hsa2Required);
        }
        if matches!(state, AndroidAuthenticateResponseState::RateLimited { .. }) {
            return Ok(NativeAuthenticationOutcome::Rejected(state));
        }
        if let Some(mut login) =
            AndroidLoginSession::from_authenticate_response(&response, &endpoint, &self.guid)?
        {
            let bag = super::plist::dictionary(&self.bag)?;
            if let Some(super::plist::Value::String(suffix)) = bag.get("storefront-header-suffix") {
                login.apply_storefront_suffix(suffix)?;
            }
            self.native_aac_subscription = None;
            self.login = Some(login);
            self.pending = None;
            self.pending_account = None;
            Ok(NativeAuthenticationOutcome::SessionMaterialReady)
        } else {
            Ok(NativeAuthenticationOutcome::Rejected(state))
        }
    }
    /// Fetch a current developer assertion, reload native machine state and send
    /// one account-bound music request. Saves response-cookie updates in Self.
    /// Caller persists updated private state; there are no automatic retries.
    pub fn fetch_music_token(
        &mut self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
        now_millis: u64,
    ) -> Result<AccountToken, Error> {
        self.fetch_token_pair(transport, fresh_nonce, now_millis)
            .map(|(_, music)| music)
    }
    /// Fetch catalog authorization and the signed-in account's storefront.
    /// Sends only the developer assertion request; no account-token renewal,
    /// playback request or persistent account mutation is needed for search.
    pub fn fetch_catalog_authorization(
        &self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
    ) -> Result<(AccountToken, String), Error> {
        let storefront = self.login.as_ref().ok_or(BAD)?.storefront();
        let storefront =
            normalize_storefront(storefront).ok_or(Error::InvalidInput("account storefront"))?;
        Ok((self.developer_token(transport, fresh_nonce)?, storefront))
    }
    /// Renew only the short-lived developer assertion, preserving the account's
    /// music-user token. This sends no account-token or playback request and
    /// leaves both the account session and supplied tokens intact on failure.
    pub fn refresh_developer_token(
        &self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
        tokens: &mut Tokens,
    ) -> Result<(), Error> {
        tokens.validate()?;
        let storefront = self.login.as_ref().ok_or(BAD)?.storefront();
        if normalize_storefront(storefront).as_deref() != Some(tokens.storefront_id.as_str()) {
            return Err(Error::InvalidInput("account storefront"));
        }
        let developer = self.developer_token(transport, fresh_nonce)?;
        tokens.dev_token = developer.expose().into();
        Ok(())
    }
    /// Fetch both authorization tokens at the start of an account operation.
    /// Use refresh_developer_token for periodic catalog assertion renewal.
    /// The storefront comes from the signed-in account, not the bootstrap default.
    pub fn refresh_tokens(
        &mut self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
        now_millis: u64,
    ) -> Result<Tokens, Error> {
        let (developer, music) = self.fetch_token_pair(transport, fresh_nonce, now_millis)?;
        let storefront = self.login.as_ref().ok_or(BAD)?.storefront();
        Ok(Tokens {
            dev_token: developer.expose().into(),
            music_token: music.expose().into(),
            storefront_id: normalize_storefront(storefront)
                .ok_or(Error::InvalidInput("account storefront"))?,
        })
    }
    fn fetch_token_pair(
        &mut self,
        transport: &mut impl Transport,
        fresh_nonce: &[u8; 16],
        now_millis: u64,
    ) -> Result<(AccountToken, AccountToken), Error> {
        if self.login.is_none() {
            return Err(Error::InvalidInput("account session missing"));
        }
        let developer = self.developer_token(transport, fresh_nonce)?;
        let machine = self.machine_headers(now_millis / 1000)?;
        let login = self.login.as_mut().ok_or(BAD)?;
        let request = login.music_token_request(
            developer.expose(),
            now_millis,
            &machine,
            &self.config.language,
            &self.config.user_agent,
        )?;
        let response = transport.execute_with_headers(&request)?;
        login.update_http_cookies(&request.url, &response)?;
        for version in [AnisetteVersion::Account, AnisetteVersion::Anonymous] {
            if let Some(operation) =
                parse_anisette_action(&response.headers, version)?.and_then(|a| a.operation())
            {
                return Err(Error::AnisetteRequired { version, operation });
            }
        }
        Ok((developer, parse_music_user_token(&account_body(response)?)?))
    }
    pub fn to_private_json(&self) -> Result<Vec<u8>, Error> {
        let pending=self.pending.as_ref().map(|r|serde_json::json!({"status":r.response.status,"headers":r.headers,"body":STANDARD.encode(&r.response.body)}));
        let login = self
            .login
            .as_ref()
            .map(|s| s.to_private_json())
            .transpose()?
            .map(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|_| BAD))
            .transpose()?;
        let mut v = serde_json::json!({"schema":1,"identity":std::str::from_utf8(&self.identity).map_err(|_|BAD)?,"mac":self.mac,"guid":self.guid,"config":{"user_agent":self.config.user_agent,"language":self.config.language,"storefront":self.config.storefront,"locale":self.config.locale},"sap":{"words":self.sap.words,"seconds":self.sap.seconds,"micros":self.sap.micros,"response":STANDARD.encode(&self.sap_response)},"provisioning":STANDARD.encode(&self.provisioning),"bag":STANDARD.encode(&self.bag),"pending":pending,"pending_account":self.pending_account,"login":login});
        if !self.native_asset_updates.is_empty() {
            v["native_asset_updates"] = self
                .native_asset_updates
                .iter()
                .map(|(field, bytes)| {
                    (
                        field.clone(),
                        serde_json::Value::String(STANDARD.encode(bytes)),
                    )
                })
                .collect::<serde_json::Map<_, _>>()
                .into();
        }
        if let Some(record) = &self.native_aac_subscription {
            self.native_aac_subscription_record()?;
            v["native_aac_subscription"] = serde_json::json!({"dsid":record.dsid.to_string(),"record":STANDARD.encode(&record.bytes)});
        }
        let bytes = serde_json::to_vec(&v).map_err(|_| BAD)?;
        if bytes.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        Ok(bytes)
    }
    /// Persist only the provisioned device, without account sessions, pending
    /// sign-in responses, cookies or subscription records. This remains private
    /// device material and requires the same storage protection as account state.
    pub fn to_device_private_json(&self) -> Result<Vec<u8>, Error> {
        let mut value: serde_json::Value =
            serde_json::from_slice(&self.to_private_json()?).map_err(|_| BAD)?;
        for field in ["login", "pending", "pending_account"] {
            value[field] = serde_json::Value::Null;
        }
        let fields = value.as_object_mut().ok_or(BAD)?;
        fields.remove("native_asset_updates");
        fields.remove("native_aac_subscription");
        serde_json::to_vec(&value).map_err(|_| BAD)
    }

    pub fn from_private_json(input: &[u8], expected_guid: &str) -> Result<Self, Error> {
        if input.len() > MAX_RESPONSE_BYTES {
            return Err(Error::ResponseTooLarge);
        }
        let v: serde_json::Value = serde_json::from_slice(input).map_err(|_| BAD)?;
        if v.as_object().map(|m| m.len())
            != Some(
                11 + usize::from(v.get("native_asset_updates").is_some())
                    + usize::from(v.get("native_aac_subscription").is_some()),
            )
            || v["schema"] != 1
            || text(&v, "guid")? != expected_guid
        {
            return Err(BAD);
        }
        let identity = text(&v, "identity")?
            .as_bytes()
            .try_into()
            .map_err(|_| BAD)?;
        let mac = nums::<6, u8>(&v["mac"])?;
        if guid(&identity, mac)? != expected_guid {
            return Err(BAD);
        }
        let cfg = &v["config"];
        let config = NativeAccountConfiguration {
            user_agent: text(cfg, "user_agent")?.into(),
            language: text(cfg, "language")?.into(),
            storefront: text(cfg, "storefront")?.into(),
            locale: text(cfg, "locale")?.into(),
        };
        config.headers()?;
        let sap = SapInputs {
            words: nums(&v["sap"]["words"])?,
            seconds: u32::try_from(v["sap"]["seconds"].as_u64().ok_or(BAD)?).map_err(|_| BAD)?,
            micros: u32::try_from(v["sap"]["micros"].as_u64().ok_or(BAD)?).map_err(|_| BAD)?,
        };
        if sap.micros >= 1_000_000 {
            return Err(BAD);
        }
        let pending = if v["pending"].is_null() {
            None
        } else {
            let p = &v["pending"];
            let headers = p["headers"]
                .as_array()
                .ok_or(BAD)?
                .iter()
                .map(|row| {
                    Ok((
                        row.get(0).and_then(|v| v.as_str()).ok_or(BAD)?.into(),
                        row.get(1).and_then(|v| v.as_str()).ok_or(BAD)?.into(),
                    ))
                })
                .collect::<Result<Vec<_>, Error>>()?;
            Some(ResponseDetails {
                response: Response {
                    status: u16::try_from(p["status"].as_u64().ok_or(BAD)?).map_err(|_| BAD)?,
                    body: decoded(p, "body")?,
                },
                headers,
            })
        };
        let pending_account = if v["pending_account"].is_null() {
            None
        } else {
            Some(text(&v, "pending_account")?.to_owned())
        };
        let login = if v["login"].is_null() {
            None
        } else {
            Some(AndroidLoginSession::from_private_json(
                v["login"].to_string().as_bytes(),
                expected_guid,
            )?)
        };
        let mut client = Self {
            identity,
            mac,
            guid: expected_guid.into(),
            config,
            sap,
            sap_response: decoded(&v["sap"], "response")?,
            provisioning: decoded(&v, "provisioning")?,
            bag: decoded(&v, "bag")?,
            pending,
            pending_account,
            login,
            native_asset_updates: native_asset_updates_from_json(v.get("native_asset_updates"))?,
            native_aac_subscription: None,
        };
        if let Some(saved) = v.get("native_aac_subscription") {
            if saved.as_object().map(|v| v.len()) != Some(2) {
                return Err(BAD);
            }
            let dsid: u64 = text(saved, "dsid")?.parse().map_err(|_| BAD)?;
            let actual = u64::try_from(client.login.as_ref().ok_or(BAD)?.account().dsid())
                .map_err(|_| BAD)?;
            if dsid == 0 || dsid != actual {
                return Err(BAD);
            }
            let bytes = decoded(saved, "record")?;
            let end = bytes
                .len()
                .checked_sub(20)
                .filter(|_| bytes.len() <= 65536)
                .ok_or(BAD)?;
            let tag = bytes[end..].try_into().map_err(|_| BAD)?;
            crate::protocol::native_subscription_response::open_subscription_record_fields(
                &derive_device_guid_field1(&client.identity),
                &bytes[..end],
                tag,
                518,
            )
            .map_err(|_| BAD)?;
            client.native_aac_subscription = Some(NativeAacSubscriptionRecord { dsid, bytes });
        }
        if client.pending.is_some()
            && (!client.requires_hsa2()
                || client
                    .pending_account
                    .as_ref()
                    .map_or(true, |s| s.is_empty())
                || client.login.is_some())
        {
            return Err(BAD);
        }
        if client.pending.is_none() && client.pending_account.is_some() {
            return Err(BAD);
        }
        trusted_auth_endpoint(&android_authenticate_endpoint_from_bag(&client.bag)?)?;
        anonymous_provisioning_endpoint_from_bag(&client.bag)?;
        client.signer()?;
        let bytes = decode_adi_initial_provisioning_storage(&client.identity, &client.provisioning)
            .ok_or(BAD)?;
        AdiProvisioningStoredMaterial::from_logical_body(&bytes).ok_or(BAD)?;
        Ok(client)
    }
}
fn trusted_auth_endpoint(value: &str) -> Result<(), Error> {
    if [
        "https://auth.itunes.apple.com/auth/v1/native",
        "https://auth.itunes.apple.com/auth/v1/native/fast",
    ]
    .contains(&value)
    {
        Ok(())
    } else {
        Err(Error::InvalidInput("account authentication origin"))
    }
}
fn text<'a>(v: &'a serde_json::Value, key: &str) -> Result<&'a str, Error> {
    v[key].as_str().ok_or(BAD)
}
fn decoded(v: &serde_json::Value, key: &str) -> Result<Vec<u8>, Error> {
    STANDARD.decode(text(v, key)?).map_err(|_| BAD)
}
fn nums<const N: usize, T: TryFrom<u64> + Copy + Default>(
    v: &serde_json::Value,
) -> Result<[T; N], Error> {
    let values = v.as_array().filter(|a| a.len() == N).ok_or(BAD)?;
    let mut out = [T::default(); N];
    for (d, s) in out.iter_mut().zip(values) {
        *d = T::try_from(s.as_u64().ok_or(BAD)?).map_err(|_| BAD)?;
    }
    Ok(out)
}

fn native_asset_updates_from_json(
    value: Option<&serde_json::Value>,
) -> Result<std::collections::BTreeMap<String, Vec<u8>>, Error> {
    let Some(value) = value else {
        return Ok(Default::default());
    };
    let fields = value.as_object().filter(|v| v.len() <= 3).ok_or(BAD)?;
    fields
        .iter()
        .map(|(field, value)| {
            if !["keybag", "subKeyBag", "sbKeyBag"].contains(&field.as_str()) {
                return Err(BAD);
            }
            let bytes = STANDARD
                .decode(value.as_str().ok_or(BAD)?)
                .map_err(|_| BAD)?;
            if bytes.is_empty() || bytes.len() > MAX_RESPONSE_BYTES {
                return Err(BAD);
            }
            Ok((field.clone(), bytes))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct NoNetwork;
    impl Transport for NoNetwork {
        fn execute(&mut self, _: &Request) -> Result<Response, Error> {
            panic!("invalid phase must not send HTTP")
        }
    }
    fn config() -> NativeAccountConfiguration {
        NativeAccountConfiguration {
            user_agent: "native-test".into(),
            language: "en-US".into(),
            storefront: "143441-1,29".into(),
            locale: "en_US".into(),
        }
    }
    fn shell() -> NativeAccountClient {
        let identity = *b"0123456789abcdef";
        let mac = [2, 1, 2, 3, 4, 5];
        NativeAccountClient {
            identity,
            mac,
            guid: guid(&identity, mac).unwrap(),
            config: config(),
            sap: SapInputs {
                words: [0; 12],
                seconds: 1,
                micros: 2,
            },
            sap_response: vec![],
            provisioning: vec![],
            bag: vec![],
            pending: None,
            pending_account: None,
            login: None,
            native_asset_updates: Default::default(),
            native_aac_subscription: None,
        }
    }
    #[test]
    fn developer_renewal_rejects_missing_or_mismatched_account_without_network() {
        let mut client = shell();
        assert!(client
            .fetch_catalog_authorization(&mut NoNetwork, &[1; 16])
            .is_err());
        let mut tokens = Tokens {
            dev_token: "old-developer".into(),
            music_token: "saved-user".into(),
            storefront_id: "us".into(),
        };
        let original = tokens.clone();
        assert!(client
            .refresh_developer_token(&mut NoNetwork, &[1; 16], &mut tokens)
            .is_err());
        let response = ResponseDetails {
            response: Response {
                status: 200,
                body: include_bytes!("fixtures/android_account_material.plist").to_vec(),
            },
            headers: vec![("x-set-apple-store-front".into(), "143480-2,31".into())],
        };
        client.login = AndroidLoginSession::from_authenticate_response(
            &response,
            "https://auth.itunes.apple.com/auth/v1/native",
            &client.guid,
        )
        .unwrap();
        assert!(client
            .refresh_developer_token(&mut NoNetwork, &[1; 16], &mut tokens)
            .is_err());
        assert_eq!(tokens, original);
    }
    #[test]
    fn relogin_and_device_export_keep_provisioning_but_remove_account_state() {
        let mut client = shell();
        client.provisioning = vec![1, 2, 3];
        client.sap_response = vec![4, 5, 6];
        let response = ResponseDetails {
            response: Response {
                status: 200,
                body: include_bytes!("fixtures/android_account_material.plist").to_vec(),
            },
            headers: vec![("x-set-apple-store-front".into(), "143480-2,31".into())],
        };
        client.login = AndroidLoginSession::from_authenticate_response(
            &response,
            "https://auth.itunes.apple.com/auth/v1/native",
            &client.guid,
        )
        .unwrap();
        assert!(client.has_account_session());
        client.pending = Some(hsa2());
        client.pending_account = Some("account@example.test".into());
        client
            .native_asset_updates
            .insert("subKeyBag".into(), vec![7; 16]);
        let before: serde_json::Value =
            serde_json::from_slice(&client.to_private_json().unwrap()).unwrap();
        let device: serde_json::Value =
            serde_json::from_slice(&client.to_device_private_json().unwrap()).unwrap();
        for field in ["login", "pending", "pending_account"] {
            assert!(device[field].is_null());
        }
        assert!(device.get("native_asset_updates").is_none());
        assert!(device.get("native_aac_subscription").is_none());
        // Export must not sign the original object out.
        assert!(client.has_account_session());
        client.clear_account_session();
        let after: serde_json::Value =
            serde_json::from_slice(&client.to_private_json().unwrap()).unwrap();
        for field in [
            "identity",
            "guid",
            "mac",
            "config",
            "sap",
            "provisioning",
            "bag",
        ] {
            assert_eq!(after[field], before[field], "{field}");
            assert_eq!(device[field], before[field], "{field}");
        }
        assert!(!client.has_account_session());
        assert!(!client.requires_hsa2());
        assert!(client.pending_account.is_none());
        assert!(client.native_asset_updates.is_empty());
        assert!(client.native_aac_subscription.is_none());
    }

    #[test]
    fn only_account_authenticated_401_requires_relogin() {
        let response = |status| ResponseDetails {
            response: Response {
                status,
                body: vec![],
            },
            headers: vec![],
        };
        assert_eq!(
            account_body(response(401)),
            Err(Error::AccountSessionExpired)
        );
        assert_eq!(body(response(401)), Err(Error::HttpStatus(401)));
        assert_eq!(account_body(response(403)), Err(Error::HttpStatus(403)));
        assert_eq!(account_body(response(200)), Ok(vec![]));
    }
    #[test]
    fn native_aac_material_uses_owned_identity_and_explicit_disk_salt() {
        let mut client = shell();
        let salt = [0; 15];
        let original = client.prepare_native_aac_disk_material_message(&salt);
        let original_key = client.derive_native_aac_disk_key(&salt);
        // An externally supplied/displayed GUID must not become the hardware
        // source: the account loader uses F1 of the retained identity bytes.
        client.guid = "unrelated-display-value".into();
        assert_eq!(
            client.prepare_native_aac_disk_material_message(&salt),
            original
        );
        assert_eq!(client.derive_native_aac_disk_key(&salt), original_key);
        client.identity = *b"fedcba9876543210";
        assert_ne!(
            client.prepare_native_aac_disk_material_message(&salt),
            original
        );
        assert_ne!(client.derive_native_aac_disk_key(&salt), original_key);
        let mut changed_salt = salt;
        changed_salt[14] = 1;
        let before = client.prepare_native_aac_disk_material_message(&salt);
        let after = client.prepare_native_aac_disk_material_message(&changed_salt);
        assert_ne!(before, after);
        assert_eq!(after[32], before[32] ^ 1);
        assert_ne!(
            client.derive_native_aac_disk_key(&salt),
            client.derive_native_aac_disk_key(&changed_salt)
        );
    }

    #[test]
    fn native_aac_source_reloads_own_provisioning_and_checks_identity_and_trailer() {
        let mut client = shell();
        assert!(client.native_aac_preparation_source().is_err());
        let source = std::array::from_fn(|i| (i as u8).wrapping_mul(73).wrapping_add(19));
        let body =
            assemble_adi_initial_provisioning_storage_body(u64::MAX, &source, &[0; 272], &[0; 32]);
        let prefix = [&1u32.to_be_bytes()[..], &16u32.to_be_bytes(), &[0; 32]].concat();
        client.provisioning =
            encode_adi_initial_provisioning_storage(&client.identity, &body, &prefix).unwrap();
        assert_eq!(client.native_aac_preparation_source().unwrap(), source);
        client.identity[0] ^= 1;
        assert!(client.native_aac_preparation_source().is_err());
        client.identity[0] ^= 1;
        let last = client.provisioning.len() - 1;
        client.provisioning[last] ^= 1;
        assert!(client.native_aac_preparation_source().is_err());
    }
    fn hsa2() -> ResponseDetails {
        ResponseDetails {response:Response {status:200,body:b"<plist><dict><key>failureType</key><string>-5000</string><key>errorCode</key><integer>-22947</integer></dict></plist>".to_vec()},headers:vec![]}
    }
    #[test]
    fn invalid_configuration_fails_before_entropy_or_transport_and_routes_are_pinned() {
        let mut c = config();
        c.locale = "en_US&foreign=1".into();
        assert!(NativeAccountClient::provision(
            &mut NoNetwork,
            c,
            SapCertificateTimePolicy::HistoricalProtocol,
            |_| panic!("no entropy needed"),
            || panic!("no clock needed")
        )
        .is_err());
        for path in [
            "https://auth.itunes.apple.com/auth/v1/native",
            "https://auth.itunes.apple.com/auth/v1/native/fast",
        ] {
            assert!(trusted_auth_endpoint(path).is_ok());
        }
        for path in [
            "https://auth.itunes.apple.com.evil.test/auth/v1/native",
            "http://auth.itunes.apple.com/auth/v1/native",
            "https://example.test/login",
            "https://auth.itunes.apple.com/other",
        ] {
            assert!(trusted_auth_endpoint(path).is_err());
        }
    }

    #[test]
    fn native_asset_initial_request_requires_owned_signed_in_state_before_entropy() {
        assert_eq!(
            shell()
                .initial_native_asset_request("123", &[0; 16], 1, 1000, |_| panic!("no entropy"))
                .unwrap_err(),
            Error::InvalidInput("account session missing")
        );
    }

    #[test]
    fn pending_native_updates_are_optional_bounded_and_never_active_state() {
        assert!(native_asset_updates_from_json(None).unwrap().is_empty());
        let mut account = shell();
        let old: serde_json::Value =
            serde_json::from_slice(&account.to_private_json().unwrap()).unwrap();
        assert!(old.get("native_asset_updates").is_none());
        account
            .native_asset_updates
            .insert("subKeyBag".into(), vec![1, 2, 3]);
        let saved: serde_json::Value =
            serde_json::from_slice(&account.to_private_json().unwrap()).unwrap();
        assert_eq!(
            native_asset_updates_from_json(saved.get("native_asset_updates")).unwrap(),
            account.native_asset_updates
        );
        assert!(!account.has_account_session());
        assert!(!format!("{account:?}").contains("AQID"));
        for value in [
            serde_json::json!(null),
            serde_json::json!([]),
            serde_json::json!({"unknown":"AQID"}),
            serde_json::json!({"subKeyBag":""}),
            serde_json::json!({"subKeyBag":"!"}),
            serde_json::json!({"subKeyBag":42}),
        ] {
            assert!(native_asset_updates_from_json(Some(&value)).is_err());
        }
    }
    #[test]
    fn hsa2_is_bound_to_actual_saved_challenge_and_same_account_without_network() {
        let mut s = shell();
        assert!(s
            .authenticate(
                &mut NoNetwork,
                "one@example.invalid",
                "private",
                Some("907263"),
                &[1; 16],
                1
            )
            .is_err());
        s.pending = Some(hsa2());
        s.pending_account = Some("one@example.invalid".into());
        assert!(s.requires_hsa2());
        assert!(s
            .authenticate(
                &mut NoNetwork,
                "other@example.invalid",
                "private",
                Some("907263"),
                &[1; 16],
                1
            )
            .is_err());
        assert!(s
            .authenticate(
                &mut NoNetwork,
                "one@example.invalid",
                "private",
                None,
                &[1; 16],
                1
            )
            .is_err());
        assert!(s
            .authenticate(
                &mut NoNetwork,
                "one@example.invalid",
                "private",
                Some("bad-code"),
                &[1; 16],
                1
            )
            .is_err());
        assert!(s.fetch_music_token(&mut NoNetwork, &[1; 16], 1).is_err());
        let bytes = s.to_private_json().unwrap();
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["schema"], 1);
        assert!(!String::from_utf8(bytes.clone()).unwrap().contains("907263"));
        assert!(NativeAccountClient::from_private_json(&bytes, "different-device").is_err());
        assert!(!format!("{s:?}").contains("one@example.invalid"));
    }
    #[test]
    fn independent_device_inputs_and_owned_state_never_use_runtime_addresses() {
        let first = shell();
        let mut second = shell();
        second.identity = *b"fedcba9876543210";
        second.mac = [2, 5, 4, 3, 2, 1];
        second.guid = guid(&second.identity, second.mac).unwrap();
        assert_ne!(first.guid, second.guid);
        assert_ne!(
            first.to_private_json().unwrap(),
            second.to_private_json().unwrap()
        );
        assert!(NativeAccountClient::from_private_json(b"{}", &first.guid).is_err());
        let mut v: serde_json::Value =
            serde_json::from_slice(&first.to_private_json().unwrap()).unwrap();
        v["schema"] = serde_json::json!(2);
        assert!(
            NativeAccountClient::from_private_json(v.to_string().as_bytes(), &first.guid).is_err()
        );
    }

    #[cfg(feature = "protocol-forward-kernel")]
    #[test]
    fn playback_exchange_uses_owned_device_identity_without_external_seed_or_transport() {
        use crate::protocol::{SpcColdInputs, SpcWordPool};
        let first = shell();
        let mut second = shell();
        second.identity = *b"fedcba9876543210";
        second.guid = guid(&second.identity, second.mac).unwrap();
        let source = || {
            SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: 0x12345678,
                working: [1, 2, 3, 4],
                feedback: [5, 6, 7, 8],
            })
        };
        let mut first_words = source();
        let mut second_words = source();
        let a = first.prepare_spc_request(&mut first_words).unwrap();
        let b = second.prepare_spc_request(&mut second_words).unwrap();
        let profile = apple_music_fps_certificate_profile().unwrap();
        assert_eq!(
            a.exchange().identifier(),
            &profile
                .derive_spc_material_identifier(&first.identity)
                .unwrap()
        );
        assert_eq!(
            b.exchange().identifier(),
            &profile
                .derive_spc_material_identifier(&second.identity)
                .unwrap()
        );
        assert_ne!(a.exchange().identifier(), b.exchange().identifier());
        assert_ne!(a.exchange().wire_body(), b.exchange().wire_body());
        assert_eq!(
            a.exchange().retained_r1().stored_bytes(),
            b.exchange().retained_r1().stored_bytes()
        );
        assert_eq!(
            a.exchange().exchange_material().expose_bytes(),
            b.exchange().exchange_material().expose_bytes()
        );
        assert_eq!(a.ar_seed(), b.ar_seed());
        assert_eq!(
            first_words.next_stored_word(),
            second_words.next_stored_word()
        );
        assert_eq!(format!("{a:?}"), "PreparedSpcRequest([redacted])");
        assert_eq!(format!("{b:?}"), "PreparedSpcRequest([redacted])");
    }

    #[cfg(feature = "protocol-forward-kernel")]
    #[test]
    fn movie_id_preparation_preserves_following_exchange_and_device_binding() {
        use crate::protocol::{SpcColdInputs, SpcWordPool};
        let client = shell();
        let source = || {
            SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: 0x12345678,
                working: [1, 2, 3, 4],
                feedback: [5, 6, 7, 8],
            })
        };
        let mut combined = source();
        let (movie_id, request) = client
            .prepare_spc_request_with_movie_id(&mut combined)
            .unwrap();
        let mut split = source();
        assert_eq!(movie_id, split.next_movie_id());
        let expected = client.prepare_spc_request(&mut split).unwrap();
        assert_eq!(
            request.exchange().wire_body(),
            expected.exchange().wire_body()
        );
        assert_eq!(request.ar_seed(), expected.ar_seed());
        assert_eq!(
            request.requested_auxiliary(),
            expected.requested_auxiliary()
        );
        assert_eq!(combined.next_stored_word(), split.next_stored_word());
        let body = crate::protocol::spc::playback_state_for_default_profile(0x100000001, movie_id);
        assert_eq!(&body[..4], &1u32.to_be_bytes());
        assert_eq!(&body[8..], &movie_id.to_be_bytes());
        let profile = apple_music_fps_certificate_profile().unwrap();
        assert_eq!(
            request.exchange().identifier(),
            &profile
                .derive_spc_material_identifier(&client.identity)
                .unwrap()
        );
    }
}
