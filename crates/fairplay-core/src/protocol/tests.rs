use super::{ckc, crypto, exchange_digest, select_r1_material, spc, transform_r1, Error};

#[test]
fn digest_key_chain_and_sk_r1_match_independent_synthetic_crypto() {
    let material = std::array::from_fn(|i| (11 * i + 3) as u8);
    let first_key = std::array::from_fn(|i| i as u8);
    let middle_key = std::array::from_fn(|i| (3 * i + 17) as u8);
    let last_key = std::array::from_fn(|i| (7 * i + 19) as u8);
    let expected = |name: &str| -> Vec<u8> {
        let hex = include_str!("fixtures/digest_key_synthetic.txt")
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .unwrap();
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    };
    let digest_key = spc::derive_digest_key(
        &material,
        &spc::DigestKeyParameters {
            first_decrypt_key: &first_key,
            encrypt_key: &middle_key,
            final_decrypt_key: &last_key,
        },
    );
    assert_eq!(digest_key.as_slice(), expected("synthetic_digest_key16"));
    let r2 = std::array::from_fn(|i| i as u8);
    let initial = std::array::from_fn(|i| (13 * i + 7) as u8);
    let permutation = std::array::from_fn(|i| (197 * i + 17) as u8);
    assert_eq!(
        spc::derive_sk_r1_key_with_digest_key(
            &r2,
            &digest_key,
            &spc::KeyReductionProfile {
                permutation: &permutation,
                initial_states: &initial,
            },
        )
        .unwrap()
        .as_slice(),
        expected("synthetic_composed_sk_r1_key16")
    );
}

#[test]
fn logical_key_producer_matches_independent_synthetic_aes_and_reduction() {
    let r2 = std::array::from_fn(|i| i as u8);
    let key = std::array::from_fn(|i| i as u8);
    let block = std::array::from_fn(|i| (3 * i + 7) as u8);
    let initial = std::array::from_fn(|i| (13 * i + 7) as u8);
    let permutation = std::array::from_fn(|i| (197 * i + 17) as u8);
    let expected = |name: &str| -> Vec<u8> {
        let hex = include_str!("fixtures/key_producer_synthetic.txt")
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .unwrap();
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
    };
    let profile = spc::SkR1KeyProfile {
        inverse_aes_key: &key,
        inverse_aes_input: &block,
        reduction: spc::KeyReductionProfile {
            permutation: &permutation,
            initial_states: &initial,
        },
    };
    let message = spc::key_input_from_r2(&r2);
    assert_eq!(
        spc::reduce_key_input(&message, &profile.reduction)
            .unwrap()
            .as_slice(),
        expected("synthetic_reduction16")
    );
    assert_eq!(
        spc::derive_sk_r1_key(&r2, &profile).unwrap().as_slice(),
        expected("synthetic_sk_r1_key16")
    );
    let mut last_changed = message;
    last_changed[47] ^= 1;
    let before = spc::reduce_key_input(&message, &profile.reduction).unwrap();
    let after = spc::reduce_key_input(&last_changed, &profile.reduction).unwrap();
    assert!(before.iter().zip(after).all(|(&x, y)| x ^ y == 1));
}

#[test]
fn logical_key_producer_rejects_nonpermutation_profile() {
    let profile = spc::SkR1KeyProfile {
        inverse_aes_key: &[0; 16],
        inverse_aes_input: &[0; 16],
        reduction: spc::KeyReductionProfile {
            permutation: &[0; 256],
            initial_states: &[0; 16],
        },
    };
    assert_eq!(
        spc::reduce_key_input(&[0; 48], &profile.reduction),
        Err(Error::InvalidPermutation)
    );
    assert_eq!(
        spc::derive_sk_r1_key(&[0; 21], &profile),
        Err(Error::InvalidPermutation)
    );
    assert_eq!(
        spc::derive_sk_r1_key_with_digest_key(&[0; 21], &[0; 16], &profile.reduction),
        Err(Error::InvalidPermutation)
    );
}

fn vector(name: &str) -> Vec<u8> {
    let line = include_str!("fixtures/synthetic.txt")
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{name}=")))
        .expect("named synthetic vector");
    (0..line.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&line[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn r1_matches_nist_cbc_and_retains_last_four_bytes() {
    let key = vector("nist_key").try_into().unwrap();
    let iv = vector("nist_iv").try_into().unwrap();
    let input = vector("nist_plain48").try_into().unwrap();
    let r1 = transform_r1(&input, &key, &iv);
    assert_eq!(r1.stored_bytes().as_slice(), vector("nist_cipher48"));
    assert_eq!(
        r1.protocol_bytes().as_slice(),
        &vector("nist_cipher48")[..44]
    );
}

#[test]
fn filler_selection_wraps_at_503_and_checks_the_entire_window() {
    let mut pool = vec![0; 550];
    pool[500..548].fill(0x5a);
    pool[0] = 125;
    assert_eq!(select_r1_material(&pool).unwrap(), &[0x5a; 48]);
    assert!(select_r1_material(&pool[..547]).is_err());
    pool[1..49].fill(0x33);
    pool[0] = 126;
    assert_eq!(select_r1_material(&pool).unwrap(), &[0x33; 48]);
    assert!(select_r1_material(&[]).is_err());
}

#[test]
fn exact44_byte_sha1_matches_independent_digest() {
    let input = vector("digest_input44").try_into().unwrap();
    let result = exchange_digest(&input);
    assert_eq!(result.as_bytes().as_slice(), vector("digest20"));
    assert_eq!(result.prefix16().as_slice(), &vector("digest20")[..16]);
}

#[test]
fn skr1_layout_and_cipher_match_independent_six_block_vector() {
    let input = vector("skr1_input96");
    let fields = spc::SkR1Input {
        prefix: input[..36].try_into().unwrap(),
        r1: input[36..80].try_into().unwrap(),
        integrity: input[80..].try_into().unwrap(),
    };
    assert_eq!(fields.to_bytes().as_slice(), input);
    let result = fields.encrypt(
        &vector("synthetic_key").try_into().unwrap(),
        &vector("synthetic_iv").try_into().unwrap(),
    );
    assert_eq!(result.as_slice(), vector("skr1_envelope112"));
}

#[test]
fn records_preserve_identifiers_declared_bytes_and_explicit_excess() {
    let raw = vector("records");
    let records = spc::parse_records(&raw).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].identifier, 0xfedc_ba98_7654_3210);
    assert_eq!(records[0].declared, b"hello");
    assert_eq!(records[0].excess.len(), 27);
    assert_eq!(spc::serialize_records(&records).unwrap(), raw);
}

#[test]
fn record_parser_rejects_truncation_and_bad_declared_lengths() {
    let raw = vector("records");
    for end in 1..raw.len() {
        if end != 48 {
            assert!(spc::parse_records(&raw[..end]).is_err());
        }
    }
    let mut bad = raw.clone();
    bad[12..16].copy_from_slice(&33u32.to_be_bytes());
    assert!(spc::parse_records(&bad).is_err());
    bad = raw;
    bad[8..12].copy_from_slice(&31u32.to_be_bytes());
    assert!(spc::parse_records(&bad).is_err());
}

#[test]
fn record_serializer_requires_explicit_aligned_bodies_and_nonempty_stream() {
    assert!(spc::serialize_records(&[]).is_err());
    assert!(spc::serialize_records(&[spc::Record {
        identifier: 1,
        declared: b"x",
        excess: &[]
    }])
    .is_err());
    assert_eq!(spc::parse_records(&[]).unwrap().len(), 0);
}

#[test]
fn oaep_representative_matches_independent_sha256_mgf1_vector() {
    assert_eq!(
        crypto::oaep_key(
            &vector("synthetic_key").try_into().unwrap(),
            &vector("oaep_seed").try_into().unwrap()
        )
        .as_slice(),
        vector("oaep256")
    );
}

fn envelope(records: &[u8], modulus: &[u8; 256]) -> Result<Vec<u8>, Error> {
    spc::encode_envelope(
        records,
        &spc::EnvelopeParameters {
            payload_key: &vector("synthetic_key").try_into().unwrap(),
            iv: &vector("synthetic_iv").try_into().unwrap(),
            oaep_seed: &vector("oaep_seed").try_into().unwrap(),
            modulus,
            opaque20: &vector("opaque20").try_into().unwrap(),
        },
    )
}

#[test]
fn full_spc_matches_independent_oaep_rsa_and_cbc_vector() {
    let result = envelope(
        &vector("records"),
        &vector("modulus256").try_into().unwrap(),
    )
    .unwrap();
    assert_eq!(result, vector("spc_envelope"));
    let parsed = spc::inspect_envelope(&result).unwrap();
    assert_eq!(parsed.iv.as_slice(), vector("synthetic_iv"));
    assert_eq!(parsed.opaque20.as_slice(), vector("opaque20"));
    assert_eq!(parsed.ciphertext.len(), 80);
}

#[test]
fn envelope_rejects_invalid_moduli_and_record_streams() {
    let mut modulus: [u8; 256] = vector("modulus256").try_into().unwrap();
    modulus[0] &= 0x7f;
    assert_eq!(
        envelope(&vector("records"), &modulus),
        Err(Error::InvalidModulus)
    );
    modulus[0] |= 0x80;
    modulus[255] &= 0xfe;
    assert_eq!(
        envelope(&vector("records"), &modulus),
        Err(Error::InvalidModulus)
    );
    assert!(envelope(&[], &modulus).is_err());
    assert!(envelope(&[0; 15], &modulus).is_err());
    let mut malformed = vec![0; 16];
    malformed[12..16].copy_from_slice(&1u32.to_be_bytes());
    assert!(envelope(&malformed, &modulus).is_err());
}

#[test]
fn strict_spc_envelope_rejects_truncation_trailing_data_and_bad_headers() {
    let raw = vector("spc_envelope");
    for n in 0..raw.len() {
        assert!(spc::inspect_envelope(&raw[..n]).is_err());
    }
    let mut bad = raw.clone();
    bad.push(0);
    assert!(spc::inspect_envelope(&bad).is_err());
    bad = raw.clone();
    bad[7] = 1;
    assert_eq!(spc::inspect_envelope(&bad), Err(Error::UnsupportedVersion));
    bad = raw;
    bad[300..304].copy_from_slice(&1u32.to_be_bytes());
    assert!(spc::inspect_envelope(&bad).is_err());
}

#[test]
fn ckc_upper_bound_preserves_trailing_data_and_unclassified_header_word() {
    let mut raw = vec![0; 28];
    raw[..4].copy_from_slice(&1u32.to_be_bytes());
    raw[4..8].copy_from_slice(&0xf00du32.to_be_bytes());
    raw[8..24].copy_from_slice(&[0x55; 16]);
    raw[24..28].copy_from_slice(&3u32.to_be_bytes());
    raw.extend_from_slice(&[1, 2, 3, 4, 5]);
    let parsed = ckc::inspect_header(&raw).unwrap();
    assert_eq!(parsed.word_at_4, 0xf00d);
    assert_eq!(parsed.header_block, &[0x55; 16]);
    assert_eq!(parsed.payload, &[1, 2, 3]);
    assert_eq!(parsed.trailing, &[4, 5]);
}

#[test]
fn ckc_inspector_rejects_short_unsupported_overrun_and_wrapping_lengths() {
    for n in 0..28 {
        assert!(ckc::inspect_header(&vec![0; n]).is_err());
    }
    assert_eq!(
        ckc::inspect_header(&[0; 28]),
        Err(Error::UnsupportedVersion)
    );
    let mut raw = vec![0; 28];
    raw[..4].copy_from_slice(&1u32.to_be_bytes());
    raw[24..28].copy_from_slice(&1u32.to_be_bytes());
    assert!(ckc::inspect_header(&raw).is_err());
    raw[24..28].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(ckc::inspect_header(&raw), Err(Error::LengthOverflow));
}

#[test]
fn spc_key_input_digest_consumes_all48_logical_bytes() {
    let mut input = [0u8; 48];
    for (i, byte) in input.iter_mut().enumerate() {
        *byte = i as u8;
    }
    let digest = spc::key_input_digest(&input);
    let expected: [u8; 20] = [
        0xdf, 0x7f, 0x23, 0xb1, 0x60, 0xe7, 0x5b, 0x9b, 0xae, 0x5e, 0xa1, 0xe6, 0x2b, 0x43, 0xa5,
        0xa3, 0x4a, 0x26, 0x01, 0x27,
    ];
    assert_eq!(digest, expected);
    assert_ne!(
        digest,
        *exchange_digest(input[..44].try_into().unwrap()).as_bytes()
    );
    input[47] ^= 1;
    assert_ne!(spc::key_input_digest(&input), digest);
}

#[test]
fn spc_r2_selection_matches_all256_machine_code_offsets() {
    let offsets: Vec<usize> = include_str!("fixtures/r2_selector_offsets.txt")
        .split_whitespace()
        .map(|value| value.parse().unwrap())
        .collect();
    assert_eq!(offsets.len(), 256);
    let mut pool = [0u8; 530];
    for (selector, offset) in offsets.into_iter().enumerate() {
        pool[359] = selector as u8;
        let selected = spc::select_r2_material(&pool).unwrap();
        assert_eq!(selected.as_ptr(), pool[offset..].as_ptr());
        assert_eq!(selected.len(), 32);
    }
}

#[test]
fn spc_r2_selection_checks_selector_and_complete_window() {
    assert_eq!(
        spc::select_r2_material(&[0; 359]),
        Err(Error::Truncated("R2 filler selector"))
    );
    let mut pool = [0; 360];
    assert!(spc::select_r2_material(&pool).is_ok());
    pool[359] = 124;
    assert_eq!(
        spc::select_r2_material(&pool),
        Err(Error::Truncated("selected R2 material"))
    );
}

#[test]
fn spc_r2_matches_two_block_cbc_prefix_and_chaining() {
    let key = vector("nist_key").try_into().unwrap();
    let iv = vector("nist_iv").try_into().unwrap();
    let mut material: [u8; 32] = vector("nist_plain48")[..32].try_into().unwrap();
    let r2 = spc::r2_from_material(&material, &key, &iv);
    assert_eq!(r2.as_slice(), &vector("nist_cipher48")[..21]);
    material[16] ^= 1;
    let changed = spc::r2_from_material(&material, &key, &iv);
    assert_eq!(&changed[..16], &r2[..16]);
    assert_ne!(&changed[16..], &r2[16..]);
}

#[test]
fn spc_r2_key_input_builder_matches_independent_source_formula() {
    let mut r2 = [0u8; 21];
    for (i, byte) in r2.iter_mut().enumerate() {
        *byte = i as u8;
    }
    let expected: [u8; 48] = [
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e,
        0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x80, 0xd3, 0x5c, 0xe9, 0x7a, 0x0f, 0xa8, 0x45, 0xe6,
        0x8b, 0x34, 0xe1, 0x92, 0x47, 0x00, 0xbd, 0x7e, 0x43, 0x0c, 0xd9, 0xaa, 0x7f, 0x58, 0x35,
        0x16, 0xfb, 0xe4,
    ];
    let expected_digest: [u8; 20] = [
        0x1a, 0x41, 0x70, 0xca, 0xe0, 0x03, 0xe4, 0x93, 0x9d, 0x15, 0xd3, 0x91, 0xa0, 0xe5, 0xd4,
        0xbf, 0xfe, 0x54, 0x28, 0x2b,
    ];
    let input = spc::key_input_from_r2(&r2);
    assert_eq!(input, expected);
    assert_eq!(spc::key_input_digest(&input), expected_digest);
    r2[20] ^= 1;
    let changed = spc::key_input_from_r2(&r2);
    assert_eq!(&changed[21..], &input[21..]);
    assert_ne!(spc::key_input_digest(&changed), expected_digest);
}

fn final_key_fixture() -> Vec<(Vec<u8>, Vec<u8>, Vec<u8>)> {
    include_str!("fixtures/final_inverse_profile_synthetic.txt")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut fields = line.split_whitespace().map(|hex| {
                (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect::<Vec<_>>()
            });
            (
                fields.next().unwrap(),
                fields.next().unwrap(),
                fields.next().unwrap(),
            )
        })
        .collect()
}

#[test]
fn compiled_key_profiles_match_forward_expansion_and_independent_crypto() {
    let first = std::array::from_fn(|i| i as u8);
    let middle = std::array::from_fn(|i| (3 * i + 17) as u8);
    let material = std::array::from_fn(|i| (11 * i + 3) as u8);
    let fixtures = final_key_fixture();
    assert_eq!(fixtures.len(), 8);
    for (bytes, expected_key, expected_digest) in fixtures {
        let inputs = bytes[..16].try_into().unwrap();
        let decoders: [[u8; 8]; 4] =
            std::array::from_fn(|i| bytes[16 + 8 * i..24 + 8 * i].try_into().unwrap());
        let rows = bytes[48..64].try_into().unwrap();
        let positions = bytes[64..80].try_into().unwrap();
        let profile = spc::FinalDecryptKeyProfile {
            round_inputs: inputs,
            decoder_columns: &decoders,
            table_rows: rows,
            key_positions: positions,
        };
        assert_eq!(
            spc::derive_final_decrypt_key(&profile).unwrap().as_slice(),
            expected_key
        );
        assert_eq!(
            spc::derive_digest_key_with_final_profile(&material, &first, &middle, &profile)
                .unwrap()
                .as_slice(),
            expected_digest
        );
    }
}

#[test]
fn compiled_key_profile_rejects_invalid_decoders_and_routing() {
    let fixture = final_key_fixture().remove(0).0;
    let inputs = fixture[..16].try_into().unwrap();
    let original_decoders: [[u8; 8]; 4] =
        std::array::from_fn(|i| fixture[16 + 8 * i..24 + 8 * i].try_into().unwrap());
    let original_rows: [u8; 16] = fixture[48..64].try_into().unwrap();
    let original_positions: [u8; 16] = fixture[64..80].try_into().unwrap();
    for invalid in 0..4 {
        let mut decoders = original_decoders;
        let mut rows = original_rows;
        let mut positions = original_positions;
        match invalid {
            0 => decoders[0] = [0; 8],
            1 => rows[0] = 4,
            2 => positions[1] = positions[0],
            _ => positions[0] = 16,
        }
        let profile = spc::FinalDecryptKeyProfile {
            round_inputs: inputs,
            decoder_columns: &decoders,
            table_rows: &rows,
            key_positions: &positions,
        };
        assert!(matches!(
            spc::derive_final_decrypt_key(&profile),
            Err(Error::InvalidKeyProfile(_))
        ));
        assert!(matches!(
            spc::derive_digest_key_with_final_profile(&[0; 16], &[0; 16], &[0; 16], &profile),
            Err(Error::InvalidKeyProfile(_))
        ));
    }
}

#[test]
fn both_inverse_profiles_match_independent_digest_chain_vectors() {
    let mut cases = 0;
    for line in include_str!("fixtures/dual_inverse_profile_synthetic.txt").lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<Vec<u8>> = line
            .split_whitespace()
            .map(|hex| {
                (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect()
            })
            .collect();
        let decode = |bytes: &[u8]| -> [[u8; 8]; 4] {
            std::array::from_fn(|i| bytes[16 + 8 * i..24 + 8 * i].try_into().unwrap())
        };
        let first_columns = decode(&fields[0]);
        let final_columns = decode(&fields[1]);
        let first = spc::InverseKeyProfile {
            round_inputs: fields[0][..16].try_into().unwrap(),
            decoder_columns: &first_columns,
            table_rows: fields[0][48..64].try_into().unwrap(),
            key_positions: fields[0][64..80].try_into().unwrap(),
        };
        let last = spc::InverseKeyProfile {
            round_inputs: fields[1][..16].try_into().unwrap(),
            decoder_columns: &final_columns,
            table_rows: fields[1][48..64].try_into().unwrap(),
            key_positions: fields[1][64..80].try_into().unwrap(),
        };
        assert_eq!(
            spc::derive_digest_key_with_inverse_profiles(
                fields[3].as_slice().try_into().unwrap(),
                &first,
                fields[2].as_slice().try_into().unwrap(),
                &last,
            )
            .unwrap()
            .as_slice(),
            fields[4]
        );
        cases += 1;
    }
    assert_eq!(cases, 8);
}

fn three_profile_fixture() -> Vec<Vec<Vec<u8>>> {
    include_str!("fixtures/three_key_profile_synthetic.txt")
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            line.split_whitespace()
                .map(|hex| {
                    (0..hex.len())
                        .step_by(2)
                        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                        .collect()
                })
                .collect()
        })
        .collect()
}

#[test]
fn three_logical_profiles_match_independent_aes_chain_vectors() {
    let fixtures = three_profile_fixture();
    assert_eq!(fixtures.len(), 8);
    for fields in fixtures {
        assert_eq!(fields.len(), 6);
        let decode = |bytes: &[u8]| -> [[u8; 8]; 4] {
            std::array::from_fn(|i| bytes[16 + 8 * i..24 + 8 * i].try_into().unwrap())
        };
        let middle_columns = decode(&fields[0]);
        let first_columns = decode(&fields[2]);
        let final_columns = decode(&fields[3]);
        let middle = spc::MiddleEncryptKeyProfile {
            round_inputs: fields[0][..16].try_into().unwrap(),
            decoder_columns: &middle_columns,
            table_rows: fields[0][48..64].try_into().unwrap(),
            key_positions: fields[0][64..80].try_into().unwrap(),
        };
        let first = spc::InverseKeyProfile {
            round_inputs: fields[2][..16].try_into().unwrap(),
            decoder_columns: &first_columns,
            table_rows: fields[2][48..64].try_into().unwrap(),
            key_positions: fields[2][64..80].try_into().unwrap(),
        };
        let last = spc::InverseKeyProfile {
            round_inputs: fields[3][..16].try_into().unwrap(),
            decoder_columns: &final_columns,
            table_rows: fields[3][48..64].try_into().unwrap(),
            key_positions: fields[3][64..80].try_into().unwrap(),
        };
        assert_eq!(
            spc::derive_middle_encrypt_key(&middle).unwrap().as_slice(),
            fields[1]
        );
        assert_eq!(
            spc::derive_digest_key_with_profiles(
                fields[4].as_slice().try_into().unwrap(),
                &first,
                &middle,
                &last
            )
            .unwrap()
            .as_slice(),
            fields[5]
        );
    }
}

#[test]
fn middle_key_profile_rejects_invalid_decoders_and_routing() {
    let bytes = three_profile_fixture().remove(0).remove(0);
    let original_columns: [[u8; 8]; 4] =
        std::array::from_fn(|i| bytes[16 + 8 * i..24 + 8 * i].try_into().unwrap());
    let original_rows: [u8; 16] = bytes[48..64].try_into().unwrap();
    let original_positions: [u8; 16] = bytes[64..80].try_into().unwrap();
    for invalid in 0..4 {
        let mut columns = original_columns;
        let mut rows = original_rows;
        let mut positions = original_positions;
        match invalid {
            0 => columns[0] = [0; 8],
            1 => rows[0] = 4,
            2 => positions[0] = positions[1],
            _ => positions[0] = 16,
        }
        let profile = spc::MiddleEncryptKeyProfile {
            round_inputs: bytes[..16].try_into().unwrap(),
            decoder_columns: &columns,
            table_rows: &rows,
            key_positions: &positions,
        };
        assert!(matches!(
            spc::derive_middle_encrypt_key(&profile),
            Err(Error::InvalidKeyProfile(_))
        ));
    }
}

#[test]
fn dual_inverse_profiles_validate_both_stages() {
    let bytes = final_key_fixture().remove(0).0;
    let columns: [[u8; 8]; 4] =
        std::array::from_fn(|i| bytes[16 + 8 * i..24 + 8 * i].try_into().unwrap());
    let bad_columns = [[0u8; 8]; 4];
    let valid = spc::InverseKeyProfile {
        round_inputs: bytes[..16].try_into().unwrap(),
        decoder_columns: &columns,
        table_rows: bytes[48..64].try_into().unwrap(),
        key_positions: bytes[64..80].try_into().unwrap(),
    };
    let invalid = spc::InverseKeyProfile {
        decoder_columns: &bad_columns,
        ..valid
    };
    for (first, last) in [(&invalid, &valid), (&valid, &invalid)] {
        assert!(matches!(
            spc::derive_digest_key_with_inverse_profiles(&[0; 16], first, &[0; 16], last,),
            Err(Error::InvalidKeyProfile(_))
        ));
    }
}

#[test]
fn integrity_selection_matches_all_compiled_selector_vectors() {
    let vectors = include_bytes!("fixtures/integrity_synthetic.bin");
    assert_eq!(&vectors[..8], b"TMINTG1\0");
    assert_eq!(vectors.len(), 5128);
    let mut pool: [u8; 512] = vectors[8..520].try_into().unwrap();
    for selector in 0..256 {
        pool[55] = selector as u8;
        assert_eq!(
            spc::select_integrity_material(&pool).unwrap(),
            &vectors[520 + selector * 16..520 + (selector + 1) * 16]
        );
    }
}

#[test]
fn integrity_selection_checks_selector_and_selected_window_separately() {
    assert_eq!(
        spc::select_integrity_material(&[0; 55]),
        Err(Error::Truncated("integrity filler selector"))
    );
    assert_eq!(spc::select_integrity_material(&[0; 56]).unwrap(), &[0; 16]);
    let mut pool = [0u8; 508];
    pool[55] = 123; // The selected window ends at508, including its last byte.
    assert!(spc::select_integrity_material(&pool).is_ok());
    assert_eq!(
        spc::select_integrity_material(&pool[..507]),
        Err(Error::Truncated("selected integrity material"))
    );
}

#[test]
fn integrity_block_matches_independent_aes_cbc_vectors() {
    let vectors = include_bytes!("fixtures/integrity_synthetic.bin");
    for row in vectors[4616..].chunks_exact(64) {
        let key = row[..16].try_into().unwrap();
        let iv = row[16..32].try_into().unwrap();
        let material = row[32..48].try_into().unwrap();
        assert_eq!(spc::integrity_from_material(material, key, iv), row[48..64]);
    }
}
