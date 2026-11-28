//! Fresh initial-state subscription messages for native metadata discovery.
use super::*;
use sha1::{Digest, Sha1};

// Algorithm data recovered from the normalized AES round schedule in CoreFP
// cc75fb416f3f... . A clean intrinsic read audit excludes account memory; five
// independent profiles recover the same key. See the provenance report.
// This supports the observed metadata profile, not every SDK/version.
#[cfg(feature = "native-account")]
pub(super) const NATIVE_METADATA_PROFILE_KEY: [u8; 16] = [
    0x7a, 0x95, 0x7c, 0x7b, 0xca, 0x06, 0xe4, 0x62, 0x2d, 0x6c, 0xea, 0xaa, 0xc9, 0x39, 0xc6, 0x90,
];

/// Logical inputs owned by the matching authenticated account/device.
/// The derivation key is explicit for profile selection and independent vector
/// tests. The account coordinator supplies the supported algorithm profile.
/// This type never supplies captured account values as defaults.
pub struct NativeSubscriptionInitialInputs<'a> {
    pub device_f1: &'a [u8; 18],
    pub dsid: u64,
    pub machine_material: &'a [u8; 60],
    pub auxiliary_counter: u32,
    pub seconds: u64,
    pub profile_derivation_key: &'a [u8; 16],
}

impl std::fmt::Debug for NativeSubscriptionInitialInputs<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NativeSubscriptionInitialInputs([redacted])")
    }
}

/// Owned inputs retained from one request for processing its matching response.
/// Not a licensed context or imported account state. Debug output is redacted.
#[cfg_attr(not(feature = "protocol"), allow(dead_code))]
pub struct NativeSubscriptionResponseContext {
    device_f1: [u8; 18],
    dsid: u64,
    auxiliary: [u8; 48],
}

impl std::fmt::Debug for NativeSubscriptionResponseContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NativeSubscriptionResponseContext([redacted])")
    }
}

#[cfg(feature = "protocol")]
impl NativeSubscriptionResponseContext {
    /// Decode and authenticate a complete supported native subKeyBag using
    /// this invocation's retained request state, then frame its root fields.
    /// This does not select, register or persist an account key record.
    pub fn open_subscription_response(
        &self,
        response: &[u8],
    ) -> Result<
        crate::protocol::native_subscription_response::DecodedSubscriptionRecord,
        crate::protocol::Error,
    > {
        self.open_subscription_response_with_record(response)
            .map(|(_, opened)| opened)
    }

    pub(crate) fn open_subscription_response_with_record(
        &self,
        response: &[u8],
    ) -> Result<
        (
            Vec<u8>,
            crate::protocol::native_subscription_response::DecodedSubscriptionRecord,
        ),
        crate::protocol::Error,
    > {
        use crate::protocol::native_subscription_response::{
            authenticate_subscription_response_envelope, open_subscription_response_fields,
        };
        if response.len() < 8 || response[..4] != [0, 8, 0, 9] {
            return Err(crate::protocol::Error::InvalidMaterialProfile(
                "native subscription response header",
            ));
        }
        let body = self.decode_unverified_blocks(&response[8..])?;
        let opened = open_subscription_response_fields(&self.device_f1, &body)?;
        let record = authenticate_subscription_response_envelope(&body)?.to_vec();
        Ok((record, opened))
    }

    /// Process only the block-aligned body of the supported response profile.
    /// Header validation, record authentication and account import are separate.
    /// Successful processing returns unverified intermediate bytes.
    pub fn decode_unverified_blocks(
        &self,
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, crate::protocol::Error> {
        crate::protocol::native_subscription_response::decode_subscription_response_with_request(
            &self.device_f1,
            self.dsid,
            &self.auxiliary,
            ciphertext,
        )
    }
}

/// A fresh message together with the state required by its matching response.
pub struct NativeSubscriptionInitialExchange {
    message: Vec<u8>,
    response_context: NativeSubscriptionResponseContext,
}

impl std::fmt::Debug for NativeSubscriptionInitialExchange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NativeSubscriptionInitialExchange([redacted])")
    }
}

impl NativeSubscriptionInitialExchange {
    pub fn message(&self) -> &[u8] {
        &self.message
    }

    pub fn response_context(&self) -> &NativeSubscriptionResponseContext {
        &self.response_context
    }

    pub fn into_parts(self) -> (Vec<u8>, NativeSubscriptionResponseContext) {
        (self.message, self.response_context)
    }
}

/// Construct the observed 628-byte initial-state selector-302 message.
///
/// Uses the supported 04 02 00 01 profile, caller entropy for its header and
/// filler, and a bounded fresh word pool with zero auxiliary masks. That
/// portable entropy policy has live metadata acceptance evidence; it does not
/// reproduce the reference's address masks or random-generator lifecycle.
///
/// This starts a new metadata context. It does not replace imported account
/// state, authenticate a subscription, send HTTP, or import response keybags.
/// Authentication and API status checks remain required at the endpoint.
pub fn build_initial_native_subscription_sync(
    inputs: &NativeSubscriptionInitialInputs<'_>,
    entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
) -> Result<Vec<u8>, Error> {
    Ok(build_initial_native_subscription_exchange(inputs, entropy)?.message)
}

/// Construct the initial message and retain its fresh auxiliary record.
/// Uses the same entropy policy and bytes as the message-only API.
/// The retained context must stay paired with this request, not a later retry.
pub fn build_initial_native_subscription_exchange(
    inputs: &NativeSubscriptionInitialInputs<'_>,
    mut entropy: impl FnMut(&mut [u8]) -> Result<(), Error>,
) -> Result<NativeSubscriptionInitialExchange, Error> {
    if inputs.dsid == 0 || inputs.auxiliary_counter == 0 {
        return Err(Error::InvalidInput("native subscription initial inputs"));
    }
    const PROFILE: [u8; 4] = [4, 2, 0, 1];
    let mut header = [0u8; 16];
    header[..4].copy_from_slice(&PROFILE);
    entropy(&mut header[4..])?;
    // Bounded source prevents a broken entropy callback from causing an
    // unbounded rejection loop. Only consumed candidates affect the result.
    let mut words = [0u8; 1024];
    entropy(&mut words)?;
    let mut words = words.chunks_exact(4);
    let auxiliary = collect_native_subscription_auxiliary(
        || {
            words
                .next()
                .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        },
        &[0; 144],
    )
    .ok_or(Error::InvalidInput("native subscription entropy exhausted"))?;
    let mut filler = [0u8; 14 * 16];
    entropy(&mut filler)?;

    let selector = 302u32.to_be_bytes();
    let dsid = inputs.dsid.to_be_bytes();
    let word2 = 66u32.to_be_bytes();
    let zero4 = [0; 4];
    let word4 = 0x0149_0000u32.to_be_bytes();
    let seconds = inputs.seconds.to_be_bytes();
    let counter = inputs.auxiliary_counter.to_be_bytes();
    let zero16 = [0; 16];
    let retained = native_default_subscription_retained_buffer();
    let zero8 = [0; 8];
    let status = native_default_subscription_status_record();
    let values: [&[u8]; 14] = [
        &selector,
        &dsid,
        &word2,
        &zero4,
        &word4,
        &seconds,
        inputs.machine_material,
        &counter,
        &auxiliary,
        &zero16,
        &retained,
        &zero8,
        &status,
        &zero4,
    ];
    let records = std::array::from_fn(|i| NativeSubscriptionRecord {
        value: values[i],
        padding: &filler[i * 16..i * 16 + 16 - values[i].len() % 16],
    });
    let plain = assemble_native_subscription_records(&records)?;
    let mut hash = Sha1::new();
    hash.update(PROFILE);
    hash.update(inputs.device_f1);
    hash.update(dsid);
    hash.update(&header[4..]);
    let digest: [u8; 20] = hash.finalize().into();
    let payload_key =
        derive_native_subscription_payload_key(inputs.profile_derivation_key, &digest);
    let encrypted = encrypt_native_subscription_blocks(&plain, &payload_key)?;
    let mac_key = derive_native_subscription_sync_mac_key(
        &PROFILE,
        inputs.device_f1,
        inputs.dsid,
        header[4..].try_into().unwrap(),
    );
    let mut body = header.to_vec();
    body.extend_from_slice(&encrypted);
    let message = finalize_native_subscription_message(&body, &mac_key)?;
    Ok(NativeSubscriptionInitialExchange {
        message,
        response_context: NativeSubscriptionResponseContext {
            device_f1: *inputs.device_f1,
            dsid: inputs.dsid,
            auxiliary,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};

    fn inputs() -> NativeSubscriptionInitialInputs<'static> {
        NativeSubscriptionInitialInputs {
            device_f1: &[0; 18],
            dsid: 1,
            machine_material: &[0; 60],
            auxiliary_counter: 1,
            seconds: 1,
            profile_derivation_key: &[0; 16],
        }
    }

    #[test]
    fn fresh_message_matches_independent_python_crypto_and_serializer() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("testdata/native_subscription_initial.json"))
                .unwrap();
        let f1 = std::array::from_fn(|i| fixture["device_f1"][i].as_u64().unwrap() as u8);
        let machine =
            std::array::from_fn(|i| fixture["machine_material"][i].as_u64().unwrap() as u8);
        let key = std::array::from_fn(|i| fixture["derivation_key"][i].as_u64().unwrap() as u8);
        let data = NativeSubscriptionInitialInputs {
            device_f1: &f1,
            dsid: fixture["dsid"].as_u64().unwrap(),
            machine_material: &machine,
            auxiliary_counter: fixture["counter"].as_u64().unwrap() as u32,
            seconds: fixture["seconds"].as_u64().unwrap(),
            profile_derivation_key: &key,
        };
        let mut calls = Vec::new();
        let result = build_initial_native_subscription_exchange(&data, |bytes| {
            let phase = calls.len();
            calls.push(bytes.len());
            for (i, b) in bytes.iter_mut().enumerate() {
                *b = (i * 37 + phase * 73 + 11) as u8;
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(calls, [12, 1024, 224]);
        assert_eq!(result.message().len(), 628);
        assert_eq!(
            STANDARD.encode(result.message()),
            fixture["packet_base64"].as_str().unwrap()
        );
        let expected_auxiliary: [u8; 48] =
            std::array::from_fn(|i| fixture["auxiliary_record48"][i].as_u64().unwrap() as u8);
        assert_eq!(result.response_context().auxiliary, expected_auxiliary);
        assert_eq!(result.response_context().device_f1, f1);
        assert_eq!(result.response_context().dsid, data.dsid);
        assert_eq!(
            format!("{:?}", result.response_context()),
            "NativeSubscriptionResponseContext([redacted])"
        );
        #[cfg(feature = "protocol")]
        assert!(result
            .response_context()
            .decode_unverified_blocks(&[])
            .is_err());
        let (message, context) = result.into_parts();
        assert_eq!(
            STANDARD.encode(message),
            fixture["packet_base64"].as_str().unwrap()
        );
        assert_eq!(context.auxiliary, expected_auxiliary);
        assert!(!format!("{data:?}").contains("123456789"));
    }

    #[test]
    fn entropy_failure_and_rejection_exhaustion_abort_without_message() {
        assert_eq!(
            build_initial_native_subscription_sync(&inputs(), |_| Err(Error::Transport)),
            Err(Error::Transport)
        );
        let mut calls = 0;
        assert_eq!(
            build_initial_native_subscription_sync(&inputs(), |b| {
                calls += 1;
                b.fill(0);
                Ok(())
            }),
            Err(Error::InvalidInput("native subscription entropy exhausted"))
        );
        assert_eq!(calls, 2);
        let mut invalid = inputs();
        invalid.dsid = 0;
        assert!(
            build_initial_native_subscription_sync(&invalid, |_| panic!("no entropy")).is_err()
        );
    }
}
