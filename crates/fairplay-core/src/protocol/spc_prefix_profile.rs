//! Explicit-profile construction of the observed first16 SK_R1 bytes.
use super::crypto::cbc_encrypt;

/// Logical affine/AES/affine profile for the first16-byte prefix producer.
///
/// Columns use little-endian bit numbering: column8*i+b is the output16-byte
/// XOR contribution of input byte i's bit b. No native profile is bundled.
/// Profile acquisition and cross-account/version independence remain separate
/// requirements; the existing original-instruction evidence is parameterized
/// by recovered profiles. A profile must not substitute for fresh entropy.
pub struct SkR1PrefixProfile<'a> {
    pub input_columns: &'a [[u8; 16]; 128],
    pub input_bias: &'a [u8; 16],
    pub encrypt_key: &'a [u8; 16],
    pub output_columns: &'a [[u8; 16]; 128],
    pub output_bias: &'a [u8; 16],
}

fn affine(input: &[u8; 16], columns: &[[u8; 16]; 128], bias: &[u8; 16]) -> [u8; 16] {
    let mut out = *bias;
    for (bit, column) in columns.iter().enumerate() {
        let mask = 0u8.wrapping_sub((input[bit / 8] >> (bit % 8)) & 1);
        for (byte, contribution) in out.iter_mut().zip(column) {
            *byte ^= contribution & mask;
        }
    }
    out
}

/// Produce the first16 SK_R1 bytes from the original source material16.
///
/// Apply the logical input map, AES-128 encryption of one block, and the
/// logical output map. Native address masks are outside this contract. The
/// source is the first16 bytes of the observed SPC-time64-byte source, not
/// the later working-stack representation or the SPC header IV. Complete SPC,
/// retained exchange ownership and CKC/sample acceptance are separate.
pub fn derive_sk_r1_prefix(material: &[u8; 16], profile: &SkR1PrefixProfile<'_>) -> [u8; 16] {
    let logical = affine(material, profile.input_columns, profile.input_bias);
    // One CBC block under an all-zero IV is exactly ECB block encryption.
    let encrypted: [u8; 16] = cbc_encrypt(&logical, profile.encrypt_key, &[0; 16])
        .expect("fixed one-block input")
        .try_into()
        .expect("fixed one-block output");
    affine(&encrypted, profile.output_columns, profile.output_bias)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_transform_matches_independent_affine_aes_vectors() {
        let vectors = include_bytes!("fixtures/prefix_profile_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMPFX1\0\0");
        assert_eq!(vectors.len(), 8 + 8 * 4176);
        for row in vectors[8..].chunks_exact(4176) {
            let input_columns =
                std::array::from_fn(|i| row[16 + 16 * i..32 + 16 * i].try_into().unwrap());
            let output_columns =
                std::array::from_fn(|i| row[2096 + 16 * i..2112 + 16 * i].try_into().unwrap());
            let profile = SkR1PrefixProfile {
                input_bias: row[..16].try_into().unwrap(),
                input_columns: &input_columns,
                encrypt_key: row[2064..2080].try_into().unwrap(),
                output_bias: row[2080..2096].try_into().unwrap(),
                output_columns: &output_columns,
            };
            let material = row[4144..4160].try_into().unwrap();
            assert_eq!(derive_sk_r1_prefix(material, &profile), row[4160..4176]);
        }
    }
}
