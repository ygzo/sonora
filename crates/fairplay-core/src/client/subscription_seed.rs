//! Seed initialization and native subscription-sync temporary table construction.
//! Recovered from CoreFP+0x3E0730..0x3E0A10; see the verification report in docs.

/// Derive the temporary-table seed from the supplied 16-byte source span.
///
/// This implements seed initialization only. It does not generate an
/// authenticated subscription-sync proof or establish a cipher key.
/// The upstream interpretation and encoding of this source remain separate.
/// No retained account state, process addresses or native runtime are used.
pub fn derive_native_subscription_table_seed(input: &[u8; 16]) -> u32 {
    // Immutable input-byte encoding in the reference implementation, rather
    // than a mask obtained from one invocation or an account snapshot.
    const INPUT_ENCODING: [u8; 16] = [
        0xc9, 0x41, 0xb5, 0x99, 0x0b, 0x01, 0x53, 0x18, 0x30, 0x45, 0xae, 0x07, 0x72, 0x38, 0xa1,
        0x0c,
    ];
    let mut state = [0xe1dc_0577, 0x2f3f_fa82, 0x1ef5_c8af, 0x7404_52d7];
    let mut seed = 0;
    for (index, (&byte, &encoding)) in input.iter().zip(&INPUT_ENCODING).enumerate() {
        (state, seed) = iteration(state, byte ^ encoding, index as u32);
    }
    seed
}

fn iteration([a, b, c, d]: [u32; 4], byte: u8, index: u32) -> ([u32; 4], u32) {
    let u = u32::from(byte)
        .wrapping_add(index)
        .wrapping_add(0x96ed_f57b)
        .wrapping_mul(0xe048_0433)
        .wrapping_add(0x6c4d_40fa)
        ^ d
        ^ 0xcbcd_669d;
    // The native reciprocal multiplication was proved to compute u / 257.
    let t = c.wrapping_sub(0x25d9_d2b7)
        ^ (u % 257)
            .wrapping_sub(u)
            .wrapping_add(b ^ 0x85e5_2fc2)
            .wrapping_add(a ^ 0xb114_3bb4)
            .wrapping_add(2)
        ^ 0x61fa_3bb5;
    let other = t ^ 0x835b_1709;
    let mix = t ^ a ^ ((other.wrapping_mul(2) ^ 0x59f8_8266) | 1) ^ 0x9448_5125;
    let seed = (t ^ b ^ 0xf941_c734)
        .wrapping_add(mix ^ ((!t) >> 31))
        .wrapping_add(0x29bb_cb20);
    let word = seed
        .wrapping_sub(c)
        .wrapping_sub(other)
        .wrapping_add(0x09b9_8f40)
        ^ 0xcbcd_669d;
    (
        [
            word ^ t ^ a ^ 0xc896_7194,
            word ^ t ^ b ^ 0xc896_7194,
            seed.wrapping_add(0x89b9_8f40),
            word,
        ],
        seed,
    )
}

/// Identify a temporary table by native allocation order in the supported profile.
/// These identifiers do not assign cipher, key or IV roles.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum NativeSubscriptionTableId {
    T0,
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
}

struct TableEncoding {
    input_columns: [u8; 8],
    input_xor: u8,
    output_columns: [u32; 8],
    word_xor: u32,
}

// Immutable algorithm data, derived from read-only source tables and proved
// codecs. One common curve and 45 logical parameter bytes per table replace
// eight independently stored curves. No account or invocation data is used.
#[rustfmt::skip]
const REFERENCE_CURVE: [u8; 256] = [
    0x34, 0xdc, 0x91, 0x49, 0x8b, 0x60, 0x79, 0xad, 0xb0, 0x21, 0x76, 0x61, 0xda, 0xff, 0xf9, 0xcd,
    0xed, 0x9f, 0x7d, 0x97, 0x31, 0x80, 0x04, 0x8f, 0x06, 0x87, 0xe6, 0x2e, 0x55, 0x20, 0x01, 0xe4,
    0x6c, 0xd3, 0x26, 0x73, 0x46, 0x40, 0xb2, 0x5b, 0xef, 0xe0, 0x11, 0x77, 0xe9, 0x1a, 0xfa, 0xd6,
    0x75, 0x93, 0x6d, 0xeb, 0xac, 0xa5, 0x42, 0xc2, 0x94, 0xa6, 0x48, 0x69, 0x9c, 0x68, 0x6f, 0xc0,
    0xdd, 0xe3, 0x17, 0x37, 0x78, 0xa7, 0x4b, 0xf1, 0xd7, 0x58, 0x84, 0x64, 0x3d, 0xa9, 0x02, 0x7a,
    0xf5, 0xbd, 0xe8, 0xd0, 0x4d, 0x4a, 0x8c, 0x10, 0xea, 0xbb, 0x95, 0x30, 0x9a, 0xf2, 0xc7, 0x50,
    0xaf, 0x6a, 0x52, 0xb3, 0x24, 0x1b, 0xd2, 0xde, 0x43, 0x29, 0x9b, 0x00, 0xd4, 0xfe, 0x67, 0xa0,
    0x62, 0x1c, 0x88, 0x83, 0x44, 0x85, 0xf3, 0x5e, 0x32, 0x3c, 0x2c, 0x70, 0xf0, 0xec, 0x6e, 0x92,
    0x86, 0x65, 0xb8, 0x90, 0x96, 0x1f, 0xb9, 0x15, 0x23, 0xb5, 0xb1, 0x82, 0x9e, 0xa3, 0xa8, 0xf6,
    0x36, 0xe1, 0x45, 0xcf, 0x7e, 0x3a, 0x3b, 0xbc, 0x2b, 0xb6, 0x63, 0x3e, 0xaa, 0x7b, 0x51, 0x8a,
    0xfc, 0x33, 0x4c, 0xdf, 0xcc, 0x5c, 0x25, 0xfb, 0x08, 0x47, 0x74, 0x98, 0xab, 0xca, 0xbf, 0x2d,
    0xbe, 0x1e, 0x4e, 0x19, 0xcb, 0x0d, 0xba, 0x81, 0x09, 0x0b, 0x4f, 0x72, 0x0e, 0x56, 0x8e, 0xfd,
    0x6b, 0xc1, 0x5a, 0xb4, 0xdb, 0x12, 0x0c, 0xc8, 0x89, 0x9d, 0xa4, 0x05, 0x3f, 0x35, 0xc3, 0x27,
    0xa2, 0xd5, 0x14, 0x07, 0xc4, 0xd1, 0x03, 0xce, 0x28, 0x59, 0x0a, 0x7c, 0xc9, 0x38, 0x2a, 0x41,
    0x39, 0x66, 0x8d, 0x5f, 0x57, 0x53, 0xd9, 0x0f, 0x2f, 0x13, 0xae, 0x54, 0x18, 0xe5, 0x1d, 0xa1,
    0xee, 0xb7, 0x7f, 0xe7, 0xe2, 0xf8, 0xc5, 0x71, 0xf4, 0x99, 0x22, 0xf7, 0xd8, 0xc6, 0x16, 0x5d,
];

#[rustfmt::skip]
const TABLE_ENCODINGS: [TableEncoding; 8] = [
    TableEncoding {
        input_columns: [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80],
        input_xor: 0x00,
        output_columns: [0x00010000, 0x00020000, 0x00040000, 0x00080000, 0x00100000, 0x00200000, 0x00400000, 0x00800000],
        word_xor: 0x3000da93,
    },
    TableEncoding {
        input_columns: [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80],
        input_xor: 0x00,
        output_columns: [0x2d5e2aa5, 0x677ae22c, 0xeb9e7133, 0x5cd579c4, 0xe6abf242, 0xc363852d, 0x95750d7d, 0x1f2e81a3],
        word_xor: 0x06550c3c,
    },
    TableEncoding {
        input_columns: [0x01, 0x04, 0x94, 0x86, 0xda, 0xd4, 0x47, 0x7b],
        input_xor: 0xe2,
        output_columns: [0xab000000, 0xb2000000, 0xb1000000, 0x62000000, 0x9a000000, 0xd9000000, 0x1e000000, 0xcb000000],
        word_xor: 0x8d6e10a5,
    },
    TableEncoding {
        input_columns: [0x01, 0x77, 0xe8, 0xa1, 0x69, 0x34, 0x28, 0x13],
        input_xor: 0xa6,
        output_columns: [0x137c1aae, 0xaf63d543, 0x0f2d4e0d, 0x7182ed0c, 0x2cac9f1f, 0xe6bb0cf8, 0x1da228d5, 0x87ba331c],
        word_xor: 0x78955647,
    },
    TableEncoding {
        input_columns: [0x01, 0x36, 0x42, 0x0e, 0x2a, 0x79, 0x99, 0x09],
        input_xor: 0xdf,
        output_columns: [0x0e1fa647, 0x3e64b4a4, 0xdbcb0cea, 0x10899b2a, 0x12ce27dd, 0x199d9626, 0xf12e7be0, 0xb7884cc7],
        word_xor: 0xb4bfe627,
    },
    TableEncoding {
        input_columns: [0x01, 0x36, 0x42, 0x0e, 0x2a, 0x79, 0x99, 0x09],
        input_xor: 0x53,
        output_columns: [0x00009400, 0x00004d00, 0x00003100, 0x00004900, 0x00004100, 0x0000c700, 0x00001400, 0x0000b400],
        word_xor: 0x117db7b7,
    },
    TableEncoding {
        input_columns: [0x01, 0x04, 0x94, 0x86, 0xda, 0xd4, 0x47, 0x7b],
        input_xor: 0xe2,
        output_columns: [0xc116615e, 0x15c1a6ed, 0x443e9d64, 0x1dfe11c8, 0x20188b4f, 0x996b3954, 0xf75dddfe, 0x69e47851],
        word_xor: 0x30d5c37d,
    },
    TableEncoding {
        input_columns: [0x01, 0x77, 0xe8, 0xa1, 0x69, 0x34, 0x28, 0x13],
        input_xor: 0xa6,
        output_columns: [0x000000e5, 0x000000d9, 0x0000007f, 0x0000008f, 0x00000079, 0x00000081, 0x000000a2, 0x00000024],
        word_xor: 0x83629218,
    },
];

// Expand at compile time, keeping runtime construction to one lookup and XOR
// per word. The compact source does not introduce generated instruction trees.
const fn immutable_table_bases() -> [[u32; 256]; 8] {
    let mut tables = [[0; 256]; 8];
    let mut table = 0;
    while table < 8 {
        let encoding = &TABLE_ENCODINGS[table];
        let mut slot = 0;
        while slot < 256 {
            let mut index = encoding.input_xor;
            let mut bit = 0;
            while bit < 8 {
                if slot & (1 << bit) != 0 {
                    index ^= encoding.input_columns[bit];
                }
                bit += 1;
            }
            let substituted = REFERENCE_CURVE[index as usize];
            let mut word = encoding.word_xor;
            bit = 0;
            while bit < 8 {
                if substituted & (1 << bit) != 0 {
                    word ^= encoding.output_columns[bit];
                }
                bit += 1;
            }
            tables[table][slot] = word;
            slot += 1;
        }
        table += 1;
    }
    tables
}

const TABLE_BASES: [[u32; 256]; 8] = immutable_table_bases();

/// Build one native subscription temporary table from explicit normalized masks.
///
/// Masks must agree with the processing context. This function does not retain
/// account state or generate an authenticated subscription proof. Its algorithm data
/// comes from immutable native source and requires no original binary or address.
pub fn build_native_subscription_table(
    table: NativeSubscriptionTableId,
    index_mask: u8,
    word_mask: u32,
) -> [u32; 256] {
    let base = &TABLE_BASES[table as usize];
    std::array::from_fn(|slot| base[slot ^ usize::from(index_mask)] ^ word_mask)
}

/// Build the first native subscription temporary table from explicit masks.
pub fn build_native_subscription_first_table(index_mask: u8, word_mask: u32) -> [u32; 256] {
    build_native_subscription_table(NativeSubscriptionTableId::T0, index_mask, word_mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_tables_match_synthetic_original_x86_execution() {
        use NativeSubscriptionTableId::*;
        let ids = [T0, T1, T2, T3, T4, T5, T6, T7];
        let fixtures: Vec<(u8, u32, Vec<Vec<u32>>)> = serde_json::from_str(include_str!(
            "testdata/native_subscription_table_family.json"
        ))
        .unwrap();
        assert_eq!(fixtures.len(), 3);
        for (index_mask, word_mask, expected) in fixtures {
            assert_eq!(expected.len(), ids.len());
            for (id, words) in ids.into_iter().zip(expected) {
                assert_eq!(words.len(), 256);
                assert_eq!(
                    build_native_subscription_table(id, index_mask, word_mask).as_slice(),
                    words
                );
            }
        }
    }

    #[test]
    fn first_table_matches_synthetic_x86_execution_at_every_slot() {
        let (index_mask, word_mask, expected): (u8, u32, Vec<u32>) = serde_json::from_str(
            include_str!("testdata/native_subscription_first_table.json"),
        )
        .unwrap();
        assert_eq!(expected.len(), 256);
        assert_eq!(
            build_native_subscription_first_table(index_mask, word_mask).as_slice(),
            expected
        );
    }

    #[test]
    fn synthetic_inputs_match_fresh_native_seed_captures() {
        let vectors: Vec<([u8; 16], u32)> = serde_json::from_str(include_str!(
            "testdata/native_subscription_seed_vectors.json"
        ))
        .unwrap();
        assert_eq!(vectors.len(), 12);
        for (input, expected) in vectors {
            assert_eq!(derive_native_subscription_table_seed(&input), expected);
        }
    }
}
