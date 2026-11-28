//! DeviceGUID text assembly and explicit-input MAC field derivation.
use super::Error;
use sha1::{Digest, Sha1};
use std::fmt;

/// Assembled device identifier. Debug omits its identifying contents.
pub struct DeviceGuid(String);
impl DeviceGuid {
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for DeviceGuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceGuid([redacted])")
    }
}

/// Logical model of CoreFP's retained Android-ID seed, without a native object.
///
/// The observed setter stores the first valid 16 UTF-8 bytes unchanged. Later
/// valid calls succeed without replacing them. This does not initialize
/// CoreFP/ADI or generate a complete GUID. Pass the retained bytes to
/// `derive_device_guid_field1` for the separately implemented F1 calculation.
#[derive(Default)]
pub struct DeviceGuidSeed(Option<[u8; 16]>);

impl DeviceGuidSeed {
    /// Reject non-16-byte IDs even after initialization. Length is measured
    /// in UTF-8 bytes; no hex decoding, case conversion or hashing is applied.
    pub fn set_android_id(&mut self, android_id: &str) -> Result<(), Error> {
        let seed: [u8; 16] = android_id
            .as_bytes()
            .try_into()
            .map_err(|_| Error::InvalidInput("16-byte Android ID"))?;
        if self.0.is_none() {
            self.0 = Some(seed);
        }
        Ok(())
    }

    /// Explicitly expose the retained bytes for a caller-supplied F1 operation.
    pub fn expose_bytes(&self) -> Option<&[u8; 16]> {
        self.0.as_ref()
    }
}

impl fmt::Debug for DeviceGuidSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceGuidSeed([redacted])")
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        result.push(DIGITS[(byte >> 4) as usize] as char);
        result.push(DIGITS[(byte & 15) as usize] as char);
    }
    result
}

/// Derive the seven-byte second GUID field from an explicitly selected MAC.
///
/// Hashes six raw address bytes, followed by CoreFP's fixed 32-byte ASCII
/// constant; the constant is not hex-decoded. Verified against two offline
/// interface fixtures and independent SHA-1 calculations. This does not select
/// a host interface, implement field-availability/error policy, generate F1,
/// or establish native/service acceptance of a complete GUID.
pub fn derive_device_guid_mac_field(mac: [u8; 6]) -> [u8; 7] {
    // CoreFP SHA-256 cc75fb416f3f03b283d16a22d2ffb130a03c830a6a66f291389472bae524b175,
    // read-only image address 0x23954C; see docs/guid-producer-investigation.md.
    const SUFFIX: &[u8; 32] = b"e6a755a8965763a898f9326eba046645";
    let mut hash = Sha1::new();
    hash.update(mac);
    hash.update(SUFFIX);
    let digest = hash.finalize();
    let mut field = [0; 7];
    field.copy_from_slice(&digest[..7]);
    field
}

/// Port DeviceGUID::configure's successful-query formatting branch. `field1`
/// and `field2` are externally obtained logical field bytes; None represents
/// a clear field-availability flag, NOT a failed query. A set flag with zero
/// length is represented by Some(&[]). The native fields each occupy 23 bytes.
///
/// Android ID is hashed as its exact UTF-8 bytes; serial is copied verbatim.
/// This does not configure FairPlay, implement QHioSBsQR, obtain fields, or
/// establish that a resulting GUID will be accepted by a service.
pub fn format_device_guid(
    android_id: &str,
    serial: &str,
    field1: Option<&[u8]>,
    field2: Option<&[u8]>,
) -> Result<DeviceGuid, Error> {
    if android_id.is_empty() {
        return Err(Error::InvalidInput("nonempty Android ID"));
    }
    if [field1, field2].into_iter().flatten().any(|v| v.len() > 23) {
        return Err(Error::InvalidInput("GUID field exceeds 23 bytes"));
    }
    let first = field1.map(hex).unwrap_or_else(|| "0".repeat(36));
    let second = field2.map(hex).unwrap_or_else(|| "0".repeat(14));
    let third = if serial.is_empty() {
        "00000000000000"
    } else {
        serial
    };
    let digest = hex(&Sha1::digest(android_id.as_bytes()));
    let fourth = &digest[digest.len() - 14..];
    Ok(DeviceGuid(format!(
        "{first}.{second}.{third}.{fourth}.00000000000000.00000000000000"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_retains_first_valid_android_id_and_redacts_debug() {
        let mut seed = DeviceGuidSeed::default();
        assert_eq!(seed.expose_bytes(), None);
        seed.set_android_id("0123456789abcdef").unwrap();
        assert_eq!(seed.expose_bytes(), Some(b"0123456789abcdef"));
        seed.set_android_id("fedcba9876543210").unwrap();
        assert_eq!(seed.expose_bytes(), Some(b"0123456789abcdef"));
        assert_eq!(format!("{seed:?}"), "DeviceGuidSeed([redacted])");
    }

    #[test]
    fn seed_validation_uses_exact_utf8_bytes_without_normalizing() {
        for invalid in ["", "0123456789abcde", "0123456789abcdef0"] {
            let mut seed = DeviceGuidSeed::default();
            assert_eq!(
                seed.set_android_id(invalid),
                Err(Error::InvalidInput("16-byte Android ID"))
            );
            assert!(seed.expose_bytes().is_none());
            seed.set_android_id("Gg12Zz!@ABcdEF00").unwrap();
            assert!(seed.set_android_id(invalid).is_err());
            assert_eq!(seed.expose_bytes(), Some(b"Gg12Zz!@ABcdEF00"));
        }
        let mut seed = DeviceGuidSeed::default();
        seed.set_android_id("设备设备abcd").unwrap();
        assert_eq!(
            seed.expose_bytes().unwrap().as_slice(),
            "设备设备abcd".as_bytes()
        );
    }

    #[test]
    fn mac_field_matches_independent_sha1_and_replay_fixtures() {
        // First two public synthetic addresses also match complete offline
        // CoreFP fixture runs. Expected values were calculated with hashlib.
        for (mac, expected) in [
            ([2, 17, 34, 51, 68, 85], [138, 51, 98, 28, 248, 62, 140]),
            ([2, 17, 34, 51, 68, 86], [186, 177, 10, 191, 6, 224, 177]),
            ([0, 0, 0, 0, 0, 0], [75, 93, 30, 233, 87, 164, 153]),
            (
                [255, 255, 255, 255, 255, 255],
                [90, 193, 102, 64, 114, 206, 234],
            ),
        ] {
            assert_eq!(derive_device_guid_mac_field(mac), expected);
        }
        let field = derive_device_guid_mac_field([2, 17, 34, 51, 68, 85]);
        let guid = format_device_guid("abc", "", None, Some(&field)).unwrap();
        assert_eq!(guid.expose().split('.').nth(1).unwrap(), hex(&field));
    }

    #[test]
    fn explicit_fields_and_sha1_suffix_match_independent_fixture() {
        // SHA-1("abc") = a9993e364706816aba3e25717850c26c9cd0d89d.
        let guid =
            format_device_guid("abc", "serial", Some(&[0x01, 0xab, 0xff]), Some(&[0x80])).unwrap();
        assert_eq!(
            guid.expose(),
            "01abff.80.serial.50c26c9cd0d89d.00000000000000.00000000000000"
        );
        assert_eq!(format!("{guid:?}"), "DeviceGuid([redacted])");
    }

    #[test]
    fn missing_flags_use_native_widths_and_present_empty_fields_stay_empty() {
        let guid = format_device_guid("abc", "", None, None).unwrap();
        let parts: Vec<_> = guid.expose().split('.').collect();
        assert_eq!(
            parts,
            vec![
                "000000000000000000000000000000000000",
                "00000000000000",
                "00000000000000",
                "50c26c9cd0d89d",
                "00000000000000",
                "00000000000000"
            ]
        );
        assert_eq!(guid.expose().len(), 111);
        assert!(format_device_guid("abc", "", Some(&[]), Some(&[]))
            .unwrap()
            .expose()
            .starts_with("..00000000000000."));
    }

    #[test]
    fn exact_utf8_input_and_verbatim_serial_are_preserved() {
        let guid = format_device_guid("设备", "sn.设备\0", None, Some(&[0; 23])).unwrap();
        assert!(guid.expose().contains(".sn.设备\0.1ab1094a6a6be0."));
        assert_eq!(guid.expose().split('.').nth(1).unwrap(), "0".repeat(46));
        assert_ne!(
            format_device_guid("abc", "", None, None).unwrap().expose(),
            format_device_guid("abc ", "", None, None).unwrap().expose()
        );
    }

    #[test]
    fn rejects_empty_android_id_and_out_of_record_lengths() {
        assert!(format_device_guid("", "", None, None).is_err());
        assert!(format_device_guid("abc", "", Some(&[0; 24]), None).is_err());
        assert!(format_device_guid("abc", "", None, Some(&[0; 24])).is_err());
    }
}
