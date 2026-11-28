//! Certificate-fed initial material with bundled scalar arithmetic.
//!
//! The immutable program contains integer operations, its static initializer
//! and output basis. It contains no account/exchange state or guest addresses.
use super::spc_material_profile::{compress_certificate_material, MaterialCompressionProfile};
use std::sync::OnceLock;

const PROGRAM: &[u8] = include_bytes!("programs/certificate_material.bin");

fn compression() -> &'static MaterialCompressionProfile<'static> {
    static PROFILE: OnceLock<MaterialCompressionProfile<'static>> = OnceLock::new();
    PROFILE.get_or_init(|| {
        assert_eq!(
            &PROGRAM[..8],
            b"TMMATL1\0",
            "invalid bundled material program"
        );
        MaterialCompressionProfile::parse(&PROGRAM[40..])
            .expect("validated bundled certificate-material arithmetic")
    })
}

/// Derive the observed logical16-byte certificate material from public fields.
///
/// This processes the fixed288-byte modulus/extension message in five blocks
/// using the recovered initializer, word order, padding and output basis.
/// No algorithm profile, Android image, runtime address or session snapshot is
/// supplied by the caller. Certificate selection/trust and the later three-key
/// chain, SPC construction and service acceptance remain separate operations.
pub fn derive_certificate_material(modulus: &[u8; 256], suffix: &[u8; 32]) -> [u8; 16] {
    let initial = std::array::from_fn(|i| {
        u32::from_le_bytes(
            PROGRAM[8 + 4 * i..12 + 4 * i]
                .try_into()
                .expect("fixed word"),
        )
    });
    let state = compress_certificate_material(compression(), &initial, modulus, suffix);
    std::array::from_fn(|i| state[i / 4].to_be_bytes()[i % 4] ^ PROGRAM[24 + i])
}
