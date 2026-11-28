//! Fixed first-segment fields in the supported SDK profile.
//! Values derive from compiled scalar arguments and serializer masks. Their
//! remaining unnamed fields and behavior in other SDK profiles are unresolved.
pub const PROTOCOL_VERSION_USED_TAG: u64 = 0x5d81bcbcc7f61703;
pub const PROTOCOL_VERSIONS_SUPPORTED_TAG: u64 = 0x67b8fb79ecce1a13;
pub fn default_protocol_version_used() -> [u8; 4] {
    1u32.to_be_bytes()
}
pub fn default_protocol_versions_supported() -> [u8; 4] {
    1u32.to_be_bytes()
}

/// File-initialized lookup defaults for this SDK profile. The original table
/// is writable; alternate table configurations are not selected by this API.
pub const FIELD_90AC_TAG: u64 = 0x90ac153dacff0416;
pub fn default_field_90ac() -> [u8; 16] {
    let mut out = [0; 16];
    out[..8].copy_from_slice(&1u64.to_be_bytes());
    out[8..].copy_from_slice(&10u64.to_be_bytes());
    out
}

/// Security Level Report (B18E) body for the supported Baseline route.
/// Its decoded level is 0x32f0004966a5c4f8, matching the native oracle.
/// The shared global is stable
/// between its two reads. The producer's address masks cancel on decoding;
/// its scalar MBA reduces to (global_delta - K) * A. No saved field is used.
/// Alternate routes that mutate this global have not been verified.
pub const FIELD_B18E_TAG: u64 = 0xb18ee16ea50f6c02;
pub fn stable_global_field_b18e() -> [u8; 20] {
    let mut out = [0; 20];
    out[..4].copy_from_slice(&1u32.to_be_bytes());
    let word = 0u64
        .wrapping_sub(0x4308e762e12d0838)
        .wrapping_mul(0x3ad7708ee9848257);
    out[8..16].copy_from_slice(&word.to_be_bytes());
    out
}

pub const FIELD_A8F4_TAG: u64 = 0xa8f47e43af7e84e8;
pub const FIELD_D43F_TAG: u64 = 0xd43fc6abc596aae7;

pub fn default_field_a8f4() -> [u8; 8] {
    let mut out = [0; 8];
    out[..4].copy_from_slice(&1u32.to_be_bytes());
    out[4..].copy_from_slice(&0x8a447b20u32.to_be_bytes());
    out
}

pub fn default_field_d43f() -> [u8; 16] {
    let mut out = [0; 16];
    out[..8].copy_from_slice(&0x61f568a4799cef9bu64.to_be_bytes());
    out[8..12].copy_from_slice(&0u32.to_be_bytes());
    out[12..].copy_from_slice(&1u32.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_fields_match_independent_original_instruction_outputs() {
        let expected = include_bytes!("fixtures/spc_fixed_first_fields.bin");
        assert_eq!(
            stable_global_field_b18e().as_slice(),
            include_bytes!("fixtures/spc_stable_global_field.bin")
        );
        assert_eq!(
            default_field_90ac().as_slice(),
            include_bytes!("fixtures/spc_lookup_first_field.bin")
        );
        assert_eq!(default_field_a8f4().as_slice(), &expected[..8]);
        assert_eq!(default_field_d43f().as_slice(), &expected[8..24]);
        assert_eq!(
            default_protocol_version_used().as_slice(),
            &expected[24..28]
        );
        assert_eq!(
            default_protocol_versions_supported().as_slice(),
            &expected[28..32]
        );
    }
}
