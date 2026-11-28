//! FairPlay certificate profile extraction from caller-trusted DER certificates.
use super::Error;
use sha1::{Digest, Sha1};
use x509_parser::{prelude::*, public_key::PublicKey};

/// The observed SPC v2 recipient profile. Public key/identifier data only.
/// Extraction does not verify certificate signatures, validity or server trust.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FpsCertificateProfile {
    modulus: [u8; 256],
    certificate_identifier: [u8; 20],
    material_suffix: [u8; 32],
    identifier_extension: [u8; 38],
}
impl FpsCertificateProfile {
    pub fn modulus(&self) -> &[u8; 256] {
        &self.modulus
    }
    /// SHA-1 of the selected complete DER certificate, matching SPC[280..300].
    /// This is a profile identifier, not an authentication tag over the SPC.
    pub fn certificate_identifier(&self) -> &[u8; 20] {
        &self.certificate_identifier
    }
    /// Public certificate extension bytes consumed after the modulus by the
    /// observed initial-material compression stage. This is not a session key.
    pub fn material_suffix(&self) -> &[u8; 32] {
        &self.material_suffix
    }
    /// Derive initial material with the bundled certificate arithmetic.
    /// This does not perform the later key chain or create an SPC exchange.
    #[cfg(feature = "protocol")]
    pub fn derive_material(&self) -> [u8; 16] {
        crate::protocol::spc::derive_certificate_material(&self.modulus, &self.material_suffix)
    }
    /// Contents after the format marker of certificate extension13.1.3.
    /// Its first20 bytes are appended to the identifier SHA-1 message. The
    /// remaining18 bytes are preserved without assigning an unproved role.
    pub fn identifier_extension(&self) -> &[u8; 38] {
        &self.identifier_extension
    }

    /// Derive the observed SK_R1 identifier from an explicit logical seed.
    ///
    /// The message is F1(seed)[18] followed by the first20 bytes of extension
    /// 13.1.3. Capture-backed replay agrees for the captured seed and three
    /// synthetic inputs. Fresh acquisition of the SPC caller's seed and full
    /// fresh SPC/service acceptance remain separate requirements.
    pub fn derive_spc_identifier(&self, seed: &[u8; 16]) -> [u8; 20] {
        let mut message = [0u8; 38];
        message[..18].copy_from_slice(&super::device_guid_f1::derive_device_guid_field1(seed));
        message[18..].copy_from_slice(&self.identifier_extension[..20]);
        Sha1::digest(message).into()
    }

    /// Derive the internal20-byte SPC material identifier from an explicit seed.
    ///
    /// The raw identifier SHA-1 remains available through `derive_spc_identifier`.
    /// This additionally applies the bundled prefix transform and preserves its
    /// digest tail. Fresh seed acquisition, exchange construction and service
    /// acceptance are separate requirements.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_spc_material_identifier(&self, seed: &[u8; 16]) -> Result<[u8; 20], Error> {
        crate::protocol::forward::derive_spc_identifier_field(&self.derive_spc_identifier(seed))
            .map_err(|_| Error::InvalidInput("unsupported SPC material identifier"))
    }

    /// Derive temporary SPC prefix material using this certificate and seed.
    ///
    /// The identifier follows the existing native F1/SHA1/internal-field path.
    /// Other inputs must already be transformed logical values from the same
    /// exchange. Retain all48 R1 bytes separately; this consumes prefix44 only.
    /// This neither constructs a complete SPC nor registers a kdContext.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_spc_prefix_material(
        &self,
        seed: &[u8; 16],
        r1_prefix: &[u8; 44],
        r2_prefix: &[u8; 21],
        integrity: &[u8; 16],
        processed_working: &[u8; 16],
    ) -> Result<[u8; 128], Error> {
        let identifier = self.derive_spc_material_identifier(seed)?;
        let inputs = crate::protocol::forward::SpcPrefixMaterialInputs {
            modulus: &self.modulus,
            certificate_suffix: &self.material_suffix,
            r1_prefix,
            r2_prefix,
            integrity,
            identifier: &identifier,
            processed_working,
        };
        crate::protocol::forward::derive_spc_prefix_material(&inputs)
            .map_err(|_| Error::InvalidInput("unsupported SPC prefix material"))
    }

    /// Produce complete SK_R1 wire data from retained material and an explicit IV.
    /// This supplies certificate fields and the seed-derived identifier. Fresh
    /// IV/source acquisition, complete SPC policy and CKC validation are separate.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn encrypt_spc_sk_r1_from_material(
        &self,
        seed: &[u8; 16],
        material: &crate::protocol::spc::SpcExchangeMaterial,
        r1: &crate::protocol::RetainedR1,
        r2: &[u8; 21],
        integrity: &[u8; 16],
        iv: &[u8; 16],
    ) -> Result<[u8; 112], Error> {
        let identifier = self.derive_spc_material_identifier(seed)?;
        material
            .encrypt_native_sk_r1(
                &self.modulus,
                &self.material_suffix,
                r1,
                r2,
                integrity,
                &identifier,
                iv,
            )
            .map_err(|_| Error::InvalidInput("unsupported native SK_R1 wire body"))
    }

    /// Process the retained selected source and derive its SK_R1 prefix.
    ///
    /// The seed and transformed R1/R2/integrity must belong to this exchange.
    /// The selected source remains owned by `material` for later operations.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_spc_sk_r1_prefix_from_material(
        &self,
        seed: &[u8; 16],
        material: &crate::protocol::spc::SpcExchangeMaterial,
        r1: &crate::protocol::RetainedR1,
        r2: &[u8; 21],
        integrity: &[u8; 16],
    ) -> Result<[u8; 16], Error> {
        let identifier = self.derive_spc_material_identifier(seed)?;
        material
            .derive_native_prefix(
                &self.modulus,
                &self.material_suffix,
                r1,
                r2,
                integrity,
                &identifier,
            )
            .map_err(|_| Error::InvalidInput("unsupported retained-source SPC prefix"))
    }

    /// Produce the first16 SK_R1 prefix bytes using this certificate and seed.
    ///
    /// The remaining inputs must be already-transformed logical values from
    /// the matching exchange. Keep the full48 R1 bytes separately. This owns
    /// no fresh source lifecycle and does not create a complete SPC or kdContext.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_spc_sk_r1_prefix(
        &self,
        seed: &[u8; 16],
        r1_prefix: &[u8; 44],
        r2_prefix: &[u8; 21],
        integrity: &[u8; 16],
        processed_working: &[u8; 16],
    ) -> Result<[u8; 16], Error> {
        let identifier = self.derive_spc_material_identifier(seed)?;
        let inputs = crate::protocol::forward::SpcPrefixMaterialInputs {
            modulus: &self.modulus,
            certificate_suffix: &self.material_suffix,
            r1_prefix,
            r2_prefix,
            integrity,
            identifier: &identifier,
            processed_working,
        };
        crate::protocol::forward::derive_spc_sk_r1_prefix(&inputs)
            .map_err(|_| Error::InvalidInput("unsupported native SK_R1 prefix"))
    }
}

const MATERIAL_EXTENSION_OID: &str = "1.2.840.113635.100.6.13.1.4";

fn material_suffix<'a>(mut values: impl Iterator<Item = &'a [u8]>) -> Result<[u8; 32], Error> {
    let value = values
        .next()
        .ok_or(Error::InvalidInput("missing FPS material extension"))?;
    if values.next().is_some() {
        return Err(Error::InvalidInput("duplicate FPS material extension"));
    }
    // The observed extension's OCTET STRING contains a one-byte format marker
    // followed by the 32 bytes. Do not interpret these bytes as nested DER.
    if value.len() != 33 || value[0] != 1 {
        return Err(Error::InvalidInput("unsupported FPS material extension"));
    }
    Ok(value[1..].try_into().unwrap())
}

fn identifier_extension<'a>(mut values: impl Iterator<Item = &'a [u8]>) -> Result<[u8; 38], Error> {
    let value = values
        .next()
        .ok_or(Error::InvalidInput("missing FPS identifier extension"))?;
    if values.next().is_some() {
        return Err(Error::InvalidInput("duplicate FPS identifier extension"));
    }
    if value.len() != 39 || value[0] != 1 {
        return Err(Error::InvalidInput("unsupported FPS identifier extension"));
    }
    Ok(value[1..].try_into().unwrap())
}
/// Extract the unique RSA-2048/exponent-65537 profile from a concatenation of
/// complete DER certificates. Smaller legacy recipients are parsed but skipped.
/// Reject malformed trailing input and multiple supported recipients. The caller
/// must establish trust in the bundle; this function is not WebPKI validation.
pub fn fps_profile_from_trusted_certificates(
    mut input: &[u8],
) -> Result<FpsCertificateProfile, Error> {
    if input.is_empty() || input.len() > 128 * 1024 {
        return Err(Error::InvalidInput("FPS certificate bundle"));
    }
    let mut selected = None;
    let mut count = 0;
    while !input.is_empty() {
        count += 1;
        if count > 16 {
            return Err(Error::InvalidInput("FPS certificate count"));
        }
        let (rest, cert) = parse_x509_certificate(input)
            .map_err(|_| Error::InvalidInput("FPS DER certificate"))?;
        let consumed = input.len() - rest.len();
        if consumed == 0 {
            return Err(Error::InvalidInput("FPS DER certificate"));
        }
        if let Ok(PublicKey::RSA(key)) = cert.public_key().parsed() {
            let modulus = key.modulus.strip_prefix(&[0]).unwrap_or(key.modulus);
            let exponent = key.exponent.strip_prefix(&[0]).unwrap_or(key.exponent);
            if modulus.len() == 256
                && modulus[0] & 128 != 0
                && modulus[255] & 1 != 0
                && exponent == [1, 0, 1]
            {
                if selected.is_some() {
                    return Err(Error::InvalidInput("ambiguous FPS recipient"));
                }
                selected = Some(FpsCertificateProfile {
                    modulus: modulus.try_into().unwrap(),
                    certificate_identifier: Sha1::digest(&input[..consumed]).into(),
                    material_suffix: material_suffix(
                        cert.extensions()
                            .iter()
                            .filter(|extension| {
                                extension.oid.to_id_string() == MATERIAL_EXTENSION_OID
                            })
                            .map(|extension| extension.value),
                    )?,
                    identifier_extension: identifier_extension(
                        cert.extensions()
                            .iter()
                            .filter(|extension| {
                                extension.oid.to_id_string() == "1.2.840.113635.100.6.13.1.3"
                            })
                            .map(|extension| extension.value),
                    )?,
                });
            }
        }
        input = rest;
    }
    selected.ok_or(Error::InvalidInput("missing supported FPS recipient"))
}
/// Public certificate bundle embedded by the inspected wrapper source. This
/// supplies the captured protocol profile without an SDK binary or snapshot.
/// Its profile parity does not establish fresh service acceptance/current dates.
pub fn apple_music_fps_certificate_profile() -> Result<FpsCertificateProfile, Error> {
    fps_profile_from_trusted_certificates(include_bytes!(
        "fixtures/apple_music_fps_certificates.der"
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    const BUNDLE: &[u8] = include_bytes!("fixtures/apple_music_fps_certificates.der");
    #[test]
    fn modern_recipient_is_selected_from_complete_two_certificate_bundle() {
        let (rest, legacy) = parse_x509_certificate(BUNDLE).unwrap();
        assert_eq!(BUNDLE.len() - rest.len(), 1234);
        let (_, modern) = parse_x509_certificate(rest).unwrap();
        let profile = apple_music_fps_certificate_profile().unwrap();
        assert_eq!(
            profile,
            fps_profile_from_trusted_certificates(rest).unwrap()
        );
        assert_eq!(
            profile.certificate_identifier(),
            Sha1::digest(rest).as_slice()
        );
        assert_eq!(profile.modulus().len(), 256);
        let extension = modern
            .extensions()
            .iter()
            .find(|extension| extension.oid.to_id_string() == MATERIAL_EXTENSION_OID)
            .unwrap();
        assert_eq!(extension.value.len(), 33);
        assert_eq!(extension.value[0], 1);
        assert_eq!(profile.material_suffix(), &extension.value[1..]);
        let extension = modern
            .extensions()
            .iter()
            .find(|extension| extension.oid.to_id_string() == "1.2.840.113635.100.6.13.1.3")
            .unwrap();
        assert_eq!(extension.value.len(), 39);
        assert_eq!(extension.value[0], 1);
        assert_eq!(profile.identifier_extension(), &extension.value[1..]);
        assert!(legacy.subject().to_string().contains("FPS1"));
        assert!(modern
            .subject()
            .to_string()
            .contains("fps2048.itunes.apple.com"));
        assert!(fps_profile_from_trusted_certificates(&BUNDLE[..1234]).is_err());
    }
    #[test]
    fn unsupported_truncated_trailing_and_ambiguous_profiles_reject() {
        for input in [&[][..], &BUNDLE[..BUNDLE.len() - 1], &BUNDLE[..10]] {
            assert!(fps_profile_from_trusted_certificates(input).is_err());
        }
        let mut bad = BUNDLE.to_vec();
        bad.push(0);
        assert!(fps_profile_from_trusted_certificates(&bad).is_err());
        let mut ambiguous = BUNDLE.to_vec();
        ambiguous.extend_from_slice(&BUNDLE[1234..]);
        assert!(fps_profile_from_trusted_certificates(&ambiguous).is_err());
    }

    #[test]
    fn missing_duplicate_and_unsupported_material_extensions_reject() {
        assert!(material_suffix(std::iter::empty()).is_err());
        let valid = [1u8; 33];
        assert!(material_suffix([valid.as_slice(), valid.as_slice()].into_iter()).is_err());
        for invalid in [&[][..], &valid[..32], &[0u8; 33][..], &[1u8; 34][..]] {
            assert!(material_suffix(std::iter::once(invalid)).is_err());
        }
        assert_eq!(
            material_suffix(std::iter::once(valid.as_slice())).unwrap(),
            [1; 32]
        );
    }

    #[test]
    fn missing_duplicate_and_unsupported_identifier_extensions_reject() {
        assert!(identifier_extension(std::iter::empty()).is_err());
        let valid = [1u8; 39];
        assert!(identifier_extension([valid.as_slice(), valid.as_slice()].into_iter()).is_err());
        for invalid in [&[][..], &valid[..38], &[0u8; 39][..], &[1u8; 40][..]] {
            assert!(identifier_extension(std::iter::once(invalid)).is_err());
        }
        assert_eq!(
            identifier_extension(std::iter::once(valid.as_slice())).unwrap(),
            [1; 38]
        );
    }
    #[test]
    fn spc_identifier_matches_independent_synthetic_vectors() {
        // Each36-byte row is seed16 + independently computed SHA1 result20.
        // Prefix oracles come from varied-input instruction replay, rather
        // than calling the implementation under test to generate expectations.
        let vectors = include_bytes!("fixtures/spc_identifier_synthetic.bin");
        assert_eq!(vectors.len(), 3 * 36);
        let profile = apple_music_fps_certificate_profile().unwrap();
        for row in vectors.chunks_exact(36) {
            let seed: &[u8; 16] = row[..16].try_into().unwrap();
            assert_eq!(profile.derive_spc_identifier(seed), row[16..]);
            let mut other_suffix = profile.clone();
            other_suffix.identifier_extension[0] ^= 1;
            assert_ne!(other_suffix.derive_spc_identifier(seed), row[16..]);
            let mut unused_suffix = profile.clone();
            unused_suffix.identifier_extension[20] ^= 1;
            assert_eq!(unused_suffix.derive_spc_identifier(seed), row[16..]);
        }
    }
}
