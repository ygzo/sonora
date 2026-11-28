//! Bounded setup-envelope parsing and the observed pinned certificate signature chain.
use x509_parser::{prelude::*, public_key::PublicKey};

const ANCHOR: &[u8] = include_bytes!("fixtures/sap_setup_trust_anchor.der");
const MAX_ENVELOPE: usize = 128 * 1024;
const INTERMEDIATE_MARKER: &str = "1.2.840.113635.100.6.2.4";
const RECIPIENT_MARKER: &str = "1.2.840.113635.100.6.12.2";

/// Certificate time handling is explicit because the observed setup response
/// carries historical certificates. This is a dedicated protocol chain, not TLS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SapCertificateTimePolicy {
    /// Require the intermediate and recipient validity intervals to contain this
    /// Unix timestamp. The immutable pinned anchor is not date checked.
    At(i64),
    /// Verify the pinned signatures and role markers without enforcing dates.
    /// This preserves the historical setup-chain use; it is not general WebPKI.
    HistoricalProtocol,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SapSetupCertificateError {
    Envelope,
    Der,
    Signature,
    Profile,
    Key,
    Serial,
    Validity,
}
impl std::fmt::Display for SapSetupCertificateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SAP setup certificate error: {:?}", self)
    }
}
impl std::error::Error for SapSetupCertificateError {}

/// Owned recipient key and identifier after pinned signature/profile checks.
/// No original process, Android object or captured account state is retained.
/// General revocation and full RFC 5280 policy processing are outside this API.
#[derive(Clone)]
pub struct SapSetupCertificate {
    serial: Vec<u8>,
    modulus: [u8; 256],
    envelope_prefix: [u8; 2],
    validity: [(i64, i64); 2],
}
impl std::fmt::Debug for SapSetupCertificate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapSetupCertificate([redacted])")
    }
}
impl SapSetupCertificate {
    pub fn serial(&self) -> &[u8] {
        &self.serial
    }
    pub fn modulus(&self) -> &[u8; 256] {
        &self.modulus
    }
    /// The envelope's first two bytes are retained separately from the request's
    /// leading bytes. Their complete protocol validation remains separate work.
    pub fn envelope_prefix(&self) -> &[u8; 2] {
        &self.envelope_prefix
    }
    pub fn is_valid_at(&self, timestamp: i64) -> bool {
        self.validity
            .iter()
            .all(|(start, end)| *start <= timestamp && timestamp <= *end)
    }
}

fn der(input: &[u8]) -> Result<X509Certificate<'_>, SapSetupCertificateError> {
    let (rest, cert) =
        X509Certificate::from_der(input).map_err(|_| SapSetupCertificateError::Der)?;
    if !rest.is_empty() || cert.signature_algorithm != cert.tbs_certificate.signature {
        return Err(SapSetupCertificateError::Der);
    }
    cert.extensions_map()
        .map_err(|_| SapSetupCertificateError::Profile)?;
    Ok(cert)
}
fn certificate_part<'a>(
    input: &'a [u8],
    offset: &mut usize,
) -> Result<&'a [u8], SapSetupCertificateError> {
    let end = offset
        .checked_add(4)
        .ok_or(SapSetupCertificateError::Envelope)?;
    let raw: [u8; 4] = input
        .get(*offset..end)
        .ok_or(SapSetupCertificateError::Envelope)?
        .try_into()
        .map_err(|_| SapSetupCertificateError::Envelope)?;
    let n = u32::from_be_bytes(raw) as usize;
    if n == 0 {
        return Err(SapSetupCertificateError::Envelope);
    }
    let end_of_cert = end
        .checked_add(n)
        .ok_or(SapSetupCertificateError::Envelope)?;
    let cert = input
        .get(end..end_of_cert)
        .ok_or(SapSetupCertificateError::Envelope)?;
    *offset = end_of_cert;
    Ok(cert)
}
fn profile(
    cert: &X509Certificate<'_>,
    ca: bool,
    marker: &str,
) -> Result<(), SapSetupCertificateError> {
    let constraints = cert
        .basic_constraints()
        .map_err(|_| SapSetupCertificateError::Profile)?
        .ok_or(SapSetupCertificateError::Profile)?;
    if constraints.value.ca != ca {
        return Err(SapSetupCertificateError::Profile);
    }
    let usage = cert
        .key_usage()
        .map_err(|_| SapSetupCertificateError::Profile)?
        .ok_or(SapSetupCertificateError::Profile)?;
    if (ca && !usage.value.key_cert_sign()) || (!ca && !usage.value.key_encipherment()) {
        return Err(SapSetupCertificateError::Profile);
    }
    let mut found = false;
    for ext in cert.extensions() {
        let oid = ext.oid.to_id_string();
        if oid == marker {
            if ext.value != [5, 0] || ext.critical == ca {
                return Err(SapSetupCertificateError::Profile);
            }
            found = true;
        } else if ext.critical && oid != "2.5.29.19" && oid != "2.5.29.15" {
            return Err(SapSetupCertificateError::Profile);
        }
    }
    if !found {
        return Err(SapSetupCertificateError::Profile);
    }
    Ok(())
}
fn rsa_modulus(cert: &X509Certificate<'_>) -> Result<[u8; 256], SapSetupCertificateError> {
    let PublicKey::RSA(key) = cert
        .public_key()
        .parsed()
        .map_err(|_| SapSetupCertificateError::Key)?
    else {
        return Err(SapSetupCertificateError::Key);
    };
    if key
        .try_exponent()
        .map_err(|_| SapSetupCertificateError::Key)?
        != 65537
    {
        return Err(SapSetupCertificateError::Key);
    }
    let modulus = if key.modulus.len() == 257 && key.modulus[0] == 0 {
        &key.modulus[1..]
    } else {
        key.modulus
    };
    let value: [u8; 256] = modulus
        .try_into()
        .map_err(|_| SapSetupCertificateError::Key)?;
    if value[0] & 0x80 == 0 || value[255] & 1 == 0 {
        return Err(SapSetupCertificateError::Key);
    }
    Ok(value)
}
// SAP's pinned historical certificates use SHA-1 signatures. Keep that
// protocol-only handling separate from the HTTPS verifier's modern algorithms.
fn verify_certificate_signature(
    certificate: &X509Certificate<'_>,
    issuer: &X509Certificate<'_>,
) -> Result<(), SapSetupCertificateError> {
    use rsa::{pkcs1::DecodeRsaPublicKey, traits::PublicKeyParts, Pkcs1v15Sign, RsaPublicKey};
    use sha2::Digest;
    let fail = SapSetupCertificateError::Signature;
    let key = RsaPublicKey::from_pkcs1_der(issuer.public_key().subject_public_key.data.as_ref())
        .map_err(|_| SapSetupCertificateError::Signature)?;
    let algorithm = certificate.signature_algorithm.algorithm.to_id_string();
    let legacy = matches!(algorithm.as_str(), "1.2.840.113549.1.1.5" | "1.3.14.3.2.29");
    if key.n().bits() < if legacy { 1024 } else { 2048 }
        || key.n().bits() > 8192
        || certificate.signature_value.unused_bits != 0
    {
        return Err(fail);
    }
    let message = certificate.tbs_certificate.as_ref();
    let signature = certificate.signature_value.data.as_ref();
    let result = match algorithm.as_str() {
        "1.2.840.113549.1.1.5" | "1.3.14.3.2.29" => key.verify(
            Pkcs1v15Sign::new::<sha1::Sha1>(),
            &sha1::Sha1::digest(message),
            signature,
        ),
        "1.2.840.113549.1.1.11" => key.verify(
            Pkcs1v15Sign::new::<sha2::Sha256>(),
            &sha2::Sha256::digest(message),
            signature,
        ),
        "1.2.840.113549.1.1.12" => key.verify(
            Pkcs1v15Sign::new::<sha2::Sha384>(),
            &sha2::Sha384::digest(message),
            signature,
        ),
        "1.2.840.113549.1.1.13" => key.verify(
            Pkcs1v15Sign::new::<sha2::Sha512>(),
            &sha2::Sha512::digest(message),
            signature,
        ),
        _ => return Err(fail),
    };
    result.map_err(|_| SapSetupCertificateError::Signature)
}

fn verify_with_anchor(
    input: &[u8],
    anchor: &[u8],
    policy: SapCertificateTimePolicy,
) -> Result<SapSetupCertificate, SapSetupCertificateError> {
    if input.len() < 10 || input.len() > MAX_ENVELOPE {
        return Err(SapSetupCertificateError::Envelope);
    }
    let mut offset = 2;
    let intermediate = der(certificate_part(input, &mut offset)?)?;
    let recipient = der(certificate_part(input, &mut offset)?)?;
    if offset != input.len() {
        return Err(SapSetupCertificateError::Envelope);
    }
    let anchor = der(anchor)?;
    if intermediate.issuer() != anchor.subject() || recipient.issuer() != intermediate.subject() {
        return Err(SapSetupCertificateError::Signature);
    }
    verify_certificate_signature(&intermediate, &anchor)?;
    verify_certificate_signature(&recipient, &intermediate)?;
    profile(&intermediate, true, INTERMEDIATE_MARKER)?;
    profile(&recipient, false, RECIPIENT_MARKER)?;
    rsa_modulus(&intermediate)?;
    let modulus = rsa_modulus(&recipient)?;
    let serial = recipient.raw_serial().to_vec();
    if serial.is_empty() || serial.len() > 20 || serial[0] & 0x80 != 0 {
        return Err(SapSetupCertificateError::Serial);
    }
    let result = SapSetupCertificate {
        serial,
        modulus,
        envelope_prefix: [input[0], input[1]],
        validity: [
            (
                intermediate.validity().not_before.timestamp(),
                intermediate.validity().not_after.timestamp(),
            ),
            (
                recipient.validity().not_before.timestamp(),
                recipient.validity().not_after.timestamp(),
            ),
        ],
    };
    if let SapCertificateTimePolicy::At(time) = policy {
        if !result.is_valid_at(time) {
            return Err(SapSetupCertificateError::Validity);
        }
    }
    Ok(result)
}

/// Verify the observed two-certificate signature and role chain against the
/// immutable SAP anchor. Lengths are BE32 and must consume the complete envelope.
/// Reject duplicate/unknown critical extensions and require the observed CA and
/// recipient marker OIDs, key usage, RSA-2048/65537 key and a one-to-twenty-byte positive serial.
///
/// The mandatory time policy selects explicit timestamp validation or historical
/// protocol handling. This is not a general-purpose X.509/TLS validator and does
/// not claim equivalence with every check in the Android certificate consumer.
/// The two envelope-prefix bytes are returned without a guessed protocol meaning.
pub fn verify_sap_setup_certificate_chain(
    input: &[u8],
    policy: SapCertificateTimePolicy,
) -> Result<SapSetupCertificate, SapSetupCertificateError> {
    verify_with_anchor(input, ANCHOR, policy)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SYNTHETIC: &[u8] = include_bytes!("fixtures/sap_setup_synthetic_anchor.der");
    fn bytes(v: &serde_json::Value) -> Vec<u8> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
            .collect()
    }
    fn fixtures() -> serde_json::Value {
        serde_json::from_str(include_str!("fixtures/sap_setup_chain_fresh_vectors.json")).unwrap()
    }
    #[test]
    fn independent_modern_rsa_signatures_reject_corruption_and_wrong_issuer() {
        let certificates: [&[u8]; 3] = [
            include_bytes!("fixtures/sap_rsa_sha256_verification.der"),
            include_bytes!("fixtures/sap_rsa_sha384_verification.der"),
            include_bytes!("fixtures/sap_rsa_sha512_verification.der"),
        ];
        for (i, input) in certificates.iter().enumerate() {
            let mut certificate = der(input).unwrap();
            let issuer = der(input).unwrap();
            verify_certificate_signature(&certificate, &issuer).unwrap();
            let other = der(certificates[(i + 1) % certificates.len()]).unwrap();
            assert!(matches!(
                verify_certificate_signature(&certificate, &other),
                Err(SapSetupCertificateError::Signature)
            ));
            certificate.signature_value.data.to_mut()[0] ^= 1;
            assert!(matches!(
                verify_certificate_signature(&certificate, &issuer),
                Err(SapSetupCertificateError::Signature)
            ));
        }
    }
    #[test]
    fn immutable_anchor_is_self_signed_and_matches_recovered_public_digest() {
        use sha2::{Digest, Sha256};
        let anchor = der(ANCHOR).unwrap();
        verify_certificate_signature(&anchor, &anchor).unwrap();
        assert_eq!(rsa_modulus(&anchor).unwrap().len(), 256);
        let digest = Sha256::digest(ANCHOR);
        assert_eq!(
            format!("{:x}", digest),
            "b0b1730ecbc7ff4505142c49f1295e6eda6bcaed7e2c68c5be91b5a11001f024"
        );
    }
    #[test]
    fn independent_signed_cases_return_owned_key_and_identifier() {
        let cases = fixtures();
        assert_eq!(cases["valid"].as_array().unwrap().len(), 8);
        for case in cases["valid"].as_array().unwrap() {
            let input = bytes(&case["envelope"]);
            let cert = verify_with_anchor(
                &input,
                SYNTHETIC,
                SapCertificateTimePolicy::HistoricalProtocol,
            )
            .unwrap();
            assert_eq!(cert.serial(), bytes(&case["serial"]));
            assert_eq!(cert.modulus().as_slice(), bytes(&case["modulus"]));
            assert!(cert.is_valid_at(1325376000));
            assert!(!cert.is_valid_at(1792530000));
            assert!(verify_with_anchor(
                &input,
                SYNTHETIC,
                SapCertificateTimePolicy::At(1325376000)
            )
            .is_ok());
            assert!(matches!(
                verify_with_anchor(&input, SYNTHETIC, SapCertificateTimePolicy::At(1792530000)),
                Err(SapSetupCertificateError::Validity)
            ));
            assert_eq!(format!("{:?}", cert), "SapSetupCertificate([redacted])");
            assert!(verify_sap_setup_certificate_chain(
                &input,
                SapCertificateTimePolicy::HistoricalProtocol
            )
            .is_err());
        }
    }
    #[test]
    fn checked_certificate_and_fresh_generation_produce_complete_independent_requests() {
        let cases = fixtures();
        let packets: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_first_request_envelope_fresh_vectors.json"
        ))
        .unwrap();
        fn words<const N: usize>(v: &serde_json::Value) -> [u32; N] {
            assert_eq!(v.as_array().unwrap().len(), N);
            std::array::from_fn(|i| u32::try_from(v[i].as_u64().unwrap()).unwrap())
        }
        for (case, packet) in cases["valid"]
            .as_array()
            .unwrap()
            .iter()
            .zip(packets.as_array().unwrap())
        {
            let cert = verify_with_anchor(
                &bytes(&case["envelope"]),
                SYNTHETIC,
                SapCertificateTimePolicy::HistoricalProtocol,
            )
            .unwrap();
            let generation = &packet["generation"];
            let input = &generation["initial_five_inputs"];
            let mut generator = super::super::SapSessionRandomGenerator::from_fresh_inputs(
                &words(&input["entropy"]),
                input["seconds_low"].as_u64().unwrap() as u32,
                input["microseconds_low"].as_u64().unwrap() as u32,
                &words(&input["seed_word_xors"]),
            );
            let policy = super::super::SapFirstRequestSourcePolicy::from_virtual_constructor(
                input["constructor_word"].as_u64().unwrap() as u32,
                input["encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            let material = super::super::generate_sap_first_request_encoded_material(
                &mut generator,
                &policy,
                generation["mask_seed_encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            let result = material.build_request(&cert).unwrap();
            assert_eq!(result, bytes(&packet["packet"]));
            assert_eq!(result.len(), 346 + cert.serial().len());
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - generation["total_words"].as_u64().unwrap() as usize
            );
        }
    }

    #[test]
    fn signed_wrong_roles_unknown_critical_and_signature_mutation_are_rejected() {
        let cases = fixtures();
        for case in cases["invalid_profiles"].as_array().unwrap() {
            assert!(matches!(
                verify_with_anchor(
                    &bytes(&case["envelope"]),
                    SYNTHETIC,
                    SapCertificateTimePolicy::HistoricalProtocol
                ),
                Err(SapSetupCertificateError::Profile)
            ));
        }
        let mut input = bytes(&cases["valid"][0]["envelope"]);
        let last = input.len() - 1;
        input[last] ^= 1;
        assert!(matches!(
            verify_with_anchor(
                &input,
                SYNTHETIC,
                SapCertificateTimePolicy::HistoricalProtocol
            ),
            Err(SapSetupCertificateError::Signature)
        ));
    }
    #[test]
    fn truncated_overlong_trailing_and_zero_length_envelopes_are_rejected() {
        let cases = fixtures();
        let input = bytes(&cases["valid"][0]["envelope"]);
        for n in [0, 1, 2, 5, 10, input.len() - 1] {
            assert!(verify_with_anchor(
                &input[..n],
                SYNTHETIC,
                SapCertificateTimePolicy::HistoricalProtocol
            )
            .is_err());
        }
        for length in [0u32, u32::MAX] {
            let mut bad = input.clone();
            bad[2..6].copy_from_slice(&length.to_be_bytes());
            assert!(verify_with_anchor(
                &bad,
                SYNTHETIC,
                SapCertificateTimePolicy::HistoricalProtocol
            )
            .is_err());
        }
        let mut bad = input.clone();
        bad.push(0);
        assert!(verify_with_anchor(
            &bad,
            SYNTHETIC,
            SapCertificateTimePolicy::HistoricalProtocol
        )
        .is_err());
        assert!(verify_with_anchor(
            &vec![0; MAX_ENVELOPE + 1],
            SYNTHETIC,
            SapCertificateTimePolicy::HistoricalProtocol
        )
        .is_err());
    }
}
