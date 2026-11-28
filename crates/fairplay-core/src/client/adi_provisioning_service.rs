//! Explicit-input primitives recovered from the provisioning service path.
//!
//! Build constants derive from verified immutable code/table bytes. Account
//! material and native addresses are not embedded. Input packing and table
//! construction do not decrypt the service envelope or provision an account.

/// Pack a sixteen-byte service block into four encoded working words.
///
/// Words follow source order (bytes 0..4, 4..8, 8..12, 12..16). The codec is
/// recovered from CoreADI 0xF1115..0xF1C42 in the validated build. Its byte maps
/// and masks are fixed algorithm constants, not a captured account profile.
/// The subsequent transform, key setup and chaining are separate operations.
#[must_use]
pub fn prepare_adi_provisioning_service_block(source: &[u8; 16]) -> [u32; 4] {
    const BASES: [[u8; 8]; 4] = [
        [0xf7, 0x72, 0xa6, 0x5d, 0x30, 0x41, 0xa2, 0x73],
        [0xf7, 0x72, 0xa6, 0x5d, 0x30, 0x41, 0xa2, 0x73],
        [0xf7, 0x72, 0xa6, 0x5d, 0x30, 0x41, 0xa2, 0x73],
        [0xf7, 0x72, 0xa6, 0x5d, 0x30, 0x41, 0xa2, 0x73],
    ];
    const MASKS: [u32; 4] = [0xedf0ea84, 0xde61cd42, 0x92e3ddff, 0xbd29f83b];
    let mut words = MASKS;
    for (i, byte) in source.iter().enumerate() {
        let mut encoded = 0u8;
        for (bit, column) in BASES[i % 4].iter().enumerate() {
            if byte & (1 << bit) != 0 {
                encoded ^= column;
            }
        }
        words[i / 4] ^= u32::from(encoded) << (8 * (3 - i % 4));
    }
    words
}

/// An invertible affine byte map used by service-table construction.
///
/// The basis and XOR constant may contain fresh exchange material. Debug output
/// is redacted; callers must derive these parameters rather than reuse a capture.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AdiProvisioningByteMap {
    basis: [u8; 8],
    xor: u8,
}

impl core::fmt::Debug for AdiProvisioningByteMap {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningByteMap { .. }")
    }
}

impl AdiProvisioningByteMap {
    /// Construct a map, rejecting a basis with fewer than eight independent bits.
    #[must_use]
    pub fn from_basis(basis: [u8; 8], xor: u8) -> Option<Self> {
        let mut pivots = [0u8; 8];
        for mut column in basis {
            for bit in (0..8).rev() {
                if column & (1 << bit) == 0 {
                    continue;
                }
                if pivots[bit] == 0 {
                    pivots[bit] = column;
                    break;
                }
                column ^= pivots[bit];
            }
            if column == 0 {
                return None;
            }
        }
        Some(Self { basis, xor })
    }

    /// Apply the affine map to one byte.
    #[must_use]
    pub fn apply(&self, input: u8) -> u8 {
        let mut result = self.xor;
        for (bit, column) in self.basis.iter().enumerate() {
            if input & (1 << bit) != 0 {
                result ^= column;
            }
        }
        result
    }
}

/// Construct the eight service-processing tables from explicit fresh parameters.
///
/// `byte_maps` follow the low-to-high byte order of each composed word. They
/// are the normalized native maps at object offsets 0x2980, 0x1F30, 0xC50 and
/// 0x1280 respectively (XOR 0x3B, XOR 0x57, add 0xE0, add 0xEB).
/// `word_parameters` follow native frame offsets -0x108, -0x90, -0x48, -0x98;
/// `index_parameters` follow -0x40, -0x38, -0x50, -0x78, -0x70.
/// These offsets document the recovered representation; no native memory is read.
///
/// Outputs follow object offsets 0x830, 0x2570, 0x410, 0xE70, 0x1B10, 0x14A0,
/// 0x0 and 0x2040. Constructing the fresh parameter values remains separate.
/// This does not decrypt a response, persist state, or provision an account.
#[must_use]
pub fn build_adi_provisioning_service_tables(
    byte_maps: &[AdiProvisioningByteMap; 4],
    word_parameters: &[u32; 4],
    index_parameters: &[u8; 5],
) -> [[u32; 256]; 8] {
    let mut maps = [[0u8; 256]; 4];
    for (map, output) in byte_maps.iter().zip(maps.iter_mut()) {
        for (i, value) in output.iter_mut().enumerate() {
            *value = map.apply(i as u8);
        }
    }
    let word_xors = [
        word_parameters[0] ^ 0x4a5e_a897,
        word_parameters[1],
        word_parameters[2],
        word_parameters[3],
        0x57b5_5b33,
        0x43b4_3e64,
        0x58b9_d77f,
        0x4f9f_a93a,
    ];
    let index_xors = [
        index_parameters[0],
        index_parameters[1],
        index_parameters[2].rotate_left(1) ^ 0xc2,
        index_parameters[3] ^ 0x3b,
        index_parameters[0],
        index_parameters[1],
        index_parameters[4] ^ 0x57,
        index_parameters[3] ^ 0x3b,
    ];
    let index_maps = [3, 2, 1, 0, 3, 2, 1, 0];
    let mut output = [[0u32; 256]; 8];
    for table in 0..8 {
        for (i, source) in super::adi_provisioning_tables::WORDS[table]
            .iter()
            .enumerate()
        {
            let bytes = source.to_le_bytes();
            let word = u32::from_le_bytes([
                maps[0][usize::from(bytes[0])],
                maps[1][usize::from(bytes[1])],
                maps[2][usize::from(bytes[2])],
                maps[3][usize::from(bytes[3])],
            ]);
            let index = maps[index_maps[table]][i] ^ index_xors[table];
            output[table][usize::from(index)] = word ^ word_xors[table];
        }
    }
    output
}

#[cfg(test)]
mod factory_tests {
    use super::AdiProvisioningByteMap;

    #[test]
    fn rejects_degenerate_byte_maps() {
        assert!(AdiProvisioningByteMap::from_basis([0; 8], 0).is_none());
        assert!(AdiProvisioningByteMap::from_basis([1, 2, 4, 8, 16, 32, 64, 64], 17).is_none());
    }

    #[test]
    fn accepts_a_permutation_and_redacts_its_debug_value() {
        let map = AdiProvisioningByteMap::from_basis([3, 2, 4, 8, 16, 32, 64, 128], 0x95).unwrap();
        let mut seen = [false; 256];
        for input in 0..=255u8 {
            let value = usize::from(map.apply(input));
            assert!(!seen[value]);
            seen[value] = true;
        }
        assert_eq!(format!("{:?}", map), "AdiProvisioningByteMap { .. }");
    }
}

/// Shared table parameters derived from explicit provisioning input.
///
/// These values still need the separately derived byte maps before table
/// construction. They depend on the input and their Debug representation is redacted.
#[derive(Clone, PartialEq, Eq)]
pub struct AdiProvisioningServiceScalarParameters {
    words: [u32; 4],
    indices: [u8; 5],
}

impl core::fmt::Debug for AdiProvisioningServiceScalarParameters {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningServiceScalarParameters { .. }")
    }
}

impl AdiProvisioningServiceScalarParameters {
    /// Input-dependent word parameters in the service factory's declared order.
    #[must_use]
    pub fn word_parameters(&self) -> &[u32; 4] {
        &self.words
    }

    /// Input-dependent index parameters in the service factory's declared order.
    #[must_use]
    pub fn index_parameters(&self) -> &[u8; 5] {
        &self.indices
    }

    /// Build the service tables using independently derived fresh byte maps.
    #[must_use]
    pub fn build_tables(&self, maps: &[AdiProvisioningByteMap; 4]) -> [[u32; 256]; 8] {
        build_adi_provisioning_service_tables(maps, &self.words, &self.indices)
    }
}

/// Derive the scalar part of service-table setup from a fresh 16-byte key.
///
/// This portable bounded lift requires no captured state, native addresses or
/// Android binary. Its control constant is reconstructed from immutable control
/// targets and proved loop-counter algebra. Unknown reads, control targets or
/// exhausted instruction fuel return `None`; the observed CFG is not a universal
/// proof over every possible key. Byte-map derivation and the complete response
/// transform remain separate; this does not provision or authenticate an account.
#[must_use]
pub fn derive_adi_provisioning_service_scalar_parameters(
    transport_key: &[u8; 16],
) -> Option<AdiProvisioningServiceScalarParameters> {
    let (words, indices) = super::adi_provisioning_scalar::derive(transport_key)?;
    Some(AdiProvisioningServiceScalarParameters { words, indices })
}

#[cfg(test)]
mod scalar_tests {
    use super::derive_adi_provisioning_service_scalar_parameters;
    #[test]
    fn synthetic_keys_match_machine_replay_vectors() {
        let params = derive_adi_provisioning_service_scalar_parameters(&[0; 16]).unwrap();
        assert_eq!(
            params.word_parameters(),
            &[2832407944, 3632833516, 4120517803, 3018275187]
        );
        assert_eq!(params.index_parameters(), &[114, 84, 161, 43, 214]);
        let params = derive_adi_provisioning_service_scalar_parameters(&[255; 16]).unwrap();
        assert_eq!(
            params.word_parameters(),
            &[772690441, 1479164738, 1433636245, 1164828761]
        );
        assert_eq!(params.index_parameters(), &[34, 72, 82, 16, 49]);
    }
    #[test]
    fn scalar_parameter_debug_is_redacted() {
        let params = derive_adi_provisioning_service_scalar_parameters(&[0; 16]).unwrap();
        assert_eq!(
            format!("{params:?}"),
            "AdiProvisioningServiceScalarParameters { .. }"
        );
    }
}

/// Derive the four service-table byte maps from a fresh prepared source block.
///
/// `source` is the 64-byte window produced by the preceding word-table stage,
/// serialized in its native little-endian byte order. Producing that fresh
/// window remains an upstream operation. The fixed codecs and four lookup tables
/// are algorithm data; this function uses no captured account values, original
/// addresses or Android binary at runtime.
///
/// Returns `None` on an unknown internal read or when any normalized map is
/// non-affine or singular. This derives the four maps consumed by table setup;
/// the surrounding processing, additional auxiliary maps and complete account
/// provisioning remain separate operations.
#[must_use]
pub fn derive_adi_provisioning_service_byte_maps(
    source: &[u8; 64],
) -> Option<[AdiProvisioningByteMap; 4]> {
    let raw = super::adi_provisioning_maps::raw(source)?;
    let maps: [Option<AdiProvisioningByteMap>; 4] = std::array::from_fn(|j| {
        let values = raw[j].map(|x| match j {
            0 => x ^ 0x3b,
            1 => x ^ 0x57,
            2 => x.wrapping_add(0xe0),
            _ => x.wrapping_add(0xeb),
        });
        let xor = values[0];
        let basis = std::array::from_fn(|bit| values[1 << bit] ^ xor);
        let map = AdiProvisioningByteMap::from_basis(basis, xor)?;
        if values
            .iter()
            .enumerate()
            .all(|(i, value)| map.apply(i as u8) == *value)
        {
            Some(map)
        } else {
            None
        }
    });
    Some([maps[0]?, maps[1]?, maps[2]?, maps[3]?])
}

#[cfg(test)]
mod map_derivation_tests {
    use super::derive_adi_provisioning_service_byte_maps;
    #[test]
    fn public_synthetic_source_matches_full_machine_replay() {
        let source = [
            125, 8, 164, 127, 79, 229, 22, 49, 212, 168, 28, 205, 52, 110, 173, 134, 40, 104, 249,
            105, 183, 115, 51, 106, 13, 131, 155, 10, 197, 8, 51, 94, 189, 15, 159, 212, 28, 167,
            136, 39, 46, 152, 138, 74, 71, 84, 88, 31, 92, 32, 82, 24, 217, 89, 5, 53, 249, 156,
            93, 60, 176, 96, 67, 205,
        ];
        let expected = [
            [0, 125, 42, 173, 12, 101, 205, 207, 69],
            [0, 229, 92, 104, 95, 160, 193, 249, 237],
            [0, 4, 161, 52, 30, 113, 210, 213, 176],
            [0, 153, 35, 147, 250, 214, 208, 30, 95],
        ];
        let maps = derive_adi_provisioning_service_byte_maps(&source).unwrap();
        let actual: [[u8; 9]; 4] = std::array::from_fn(|j| {
            std::array::from_fn(|i| {
                if i == 0 {
                    maps[j].apply(0)
                } else {
                    maps[j].apply(1 << (i - 1)) ^ maps[j].apply(0)
                }
            })
        });
        assert_eq!(actual, expected);
    }
    #[test]
    fn degenerate_synthetic_sources_are_rejected() {
        assert!(derive_adi_provisioning_service_byte_maps(&[0; 64]).is_none());
        assert!(derive_adi_provisioning_service_byte_maps(&[255; 64]).is_none());
    }
}

/// Reconstruct the service map-source window from a retained SP-start payload.
///
/// `start_payload` is the 240-byte payload retained from the SP-start action
/// data. The surrounding envelope must be handled separately. Four carried
/// words are derived from preceding input blocks; no captured session, native
/// addresses or original binary are required. The result feeds
/// `derive_adi_provisioning_service_byte_maps`.
///
/// This is a bounded, build-specific transform. Unknown internal reads return
/// `None`. Envelope authentication, SP-start client-data generation, the complete
/// service transform, persistence and account authentication remain separate.
#[must_use]
pub fn prepare_adi_provisioning_service_map_source(start_payload: &[u8; 240]) -> Option<[u8; 64]> {
    super::adi_provisioning_source::prepare(start_payload)
}

#[cfg(test)]
mod source_window_tests {
    use super::*;
    #[test]
    fn public_zero_and_one_payloads_match_original_machine_windows() {
        assert_eq!(
            prepare_adi_provisioning_service_map_source(&[0; 240]).unwrap(),
            [
                203, 208, 165, 194, 163, 134, 112, 134, 231, 0, 129, 173, 230, 13, 86, 139, 203,
                208, 165, 194, 163, 134, 112, 134, 231, 0, 129, 173, 230, 13, 86, 139, 203, 208,
                165, 194, 163, 134, 112, 134, 231, 0, 129, 173, 230, 13, 86, 139, 203, 208, 165,
                194, 163, 134, 112, 134, 231, 0, 129, 173, 230, 13, 86, 139
            ]
        );
        assert_eq!(
            prepare_adi_provisioning_service_map_source(&[255; 240]).unwrap(),
            [
                105, 12, 36, 202, 147, 179, 55, 223, 228, 151, 22, 194, 129, 135, 153, 173, 105,
                12, 36, 202, 147, 179, 55, 223, 228, 151, 22, 194, 129, 135, 153, 173, 105, 12, 36,
                202, 147, 179, 55, 223, 228, 151, 22, 194, 129, 135, 153, 173, 105, 12, 36, 202,
                147, 179, 55, 223, 228, 151, 22, 194, 129, 135, 153, 173
            ]
        );
    }
    #[test]
    fn public_payload_builds_original_reference_tables() {
        use sha1::{Digest, Sha1};
        let payload = [
            174, 22, 14, 129, 203, 130, 97, 107, 188, 102, 164, 232, 163, 196, 39, 163, 178, 122,
            143, 198, 7, 134, 217, 89, 2, 129, 51, 126, 65, 54, 103, 117, 165, 115, 188, 110, 175,
            134, 78, 121, 190, 177, 156, 98, 56, 223, 64, 107, 107, 109, 237, 105, 146, 24, 202,
            16, 33, 80, 143, 247, 221, 7, 2, 44, 242, 137, 248, 51, 138, 28, 14, 92, 18, 53, 0,
            227, 172, 178, 14, 16, 158, 121, 190, 93, 163, 158, 196, 163, 239, 61, 73, 233, 99, 41,
            106, 89, 65, 188, 46, 235, 50, 227, 175, 48, 68, 62, 1, 238, 41, 86, 18, 212, 39, 103,
            156, 20, 100, 239, 234, 119, 196, 6, 137, 119, 32, 129, 62, 193, 37, 25, 169, 147, 18,
            93, 89, 12, 132, 47, 180, 68, 254, 143, 228, 238, 95, 251, 13, 170, 99, 237, 239, 103,
            77, 5, 98, 84, 23, 29, 174, 205, 181, 31, 16, 230, 133, 129, 21, 244, 95, 155, 110,
            166, 54, 104, 238, 241, 217, 97, 36, 48, 187, 173, 78, 196, 157, 202, 252, 226, 221,
            229, 84, 137, 247, 224, 59, 219, 51, 180, 89, 147, 220, 46, 192, 43, 33, 86, 106, 249,
            89, 235, 55, 88, 68, 125, 205, 146, 0, 90, 178, 58, 34, 15, 9, 193, 47, 224, 252, 149,
            202, 45, 188, 90, 251, 177, 179, 62, 149, 117, 36, 98,
        ];
        let source = prepare_adi_provisioning_service_map_source(&payload).unwrap();
        let maps = derive_adi_provisioning_service_byte_maps(&source).unwrap();
        let scalar = derive_adi_provisioning_service_scalar_parameters(&[0; 16]).unwrap();
        let tables = scalar.build_tables(&maps);
        let mut hash = Sha1::new();
        for table in tables {
            for word in table {
                hash.update(word.to_le_bytes());
            }
        }
        let actual: [u8; 20] = hash.finalize().into();
        assert_eq!(
            actual,
            [
                241, 163, 116, 48, 146, 121, 162, 59, 212, 114, 56, 168, 127, 137, 93, 97, 166,
                115, 59, 87
            ]
        );
    }
}

/// Derive table parameters from the 144-byte SP-start working input.
///
/// This uses the same verified scalar CFG as service-key setup with its distinct
/// input length and instruction bound. It reads all 144 bytes. The producer of
/// this working input, envelope validation and client-output processing remain
/// separate. It requires no native binary, captured state or original addresses.
/// Unknown reads, unknown targets or exhausted fuel return `None`.
#[must_use]
pub fn derive_adi_provisioning_start_scalar_parameters(
    input: &[u8; 144],
) -> Option<AdiProvisioningServiceScalarParameters> {
    let (words, indices) = super::adi_provisioning_scalar::derive(input)?;
    Some(AdiProvisioningServiceScalarParameters { words, indices })
}

#[cfg(test)]
mod start_scalar_tests {
    use super::derive_adi_provisioning_start_scalar_parameters;
    #[test]
    fn synthetic_start_inputs_match_fresh_machine_oracle() {
        let p = derive_adi_provisioning_start_scalar_parameters(&[0; 144]).unwrap();
        assert_eq!(
            p.word_parameters(),
            &[2056636336, 24513337, 1038250266, 2573727090]
        );
        assert_eq!(p.index_parameters(), &[155, 20, 72, 118, 5]);
        let p = derive_adi_provisioning_start_scalar_parameters(&[255; 144]).unwrap();
        assert_eq!(
            p.word_parameters(),
            &[3772087973, 2294008248, 649585791, 3006364547]
        );
        assert_eq!(p.index_parameters(), &[185, 154, 120, 118, 101]);
    }
}

/// Assemble the fixed SP-start working record from fresh logical inputs.
///
/// `transformed` and `copied` are the two separately produced 32-byte spans;
/// `material` is the logical 60-byte retained-material transfer. Their producers
/// remain separate. No key, IV or digest role is assigned to these byte spans.
/// The account selector is serialized as its 64-bit bit pattern. Clock seconds
/// wrap to 32 bits, matching the original gettimeofday consumer.
///
/// The result feeds `derive_adi_provisioning_start_scalar_parameters`. This
/// assembly requires no original addresses, encoded state, binary or snapshot;
/// it does not generate the three material spans or authenticate an account.
#[must_use]
pub fn assemble_adi_provisioning_start_working_input(
    transformed: &[u8; 32],
    copied: &[u8; 32],
    material: &[u8; 60],
    account_selector: u64,
    clock_seconds: u64,
) -> [u8; 144] {
    let mut input = [0; 144];
    input[..4].copy_from_slice(&32u32.to_be_bytes());
    input[4..36].copy_from_slice(transformed);
    input[36..40].copy_from_slice(&32u32.to_be_bytes());
    input[40..72].copy_from_slice(copied);
    input[72..132].copy_from_slice(material);
    input[132..140].copy_from_slice(&account_selector.to_be_bytes());
    input[140..].copy_from_slice(&(clock_seconds as u32).to_be_bytes());
    input
}
