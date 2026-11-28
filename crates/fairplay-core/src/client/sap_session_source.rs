//! Portable generation-storage policy and conversion to setup-import bytes.

#[cfg(test)]
use super::SapSessionSourceReference;

const IMPORT_BASIS: [u8; 16] = [
    0xa6, 0x5e, 0x7e, 0x34, 0xb3, 0xc1, 0x53, 0x76, 0xb5, 0xd1, 0x8c, 0xc7, 0x50, 0xbc, 0xd9, 0x75,
];

const ENCODING_TABLE: &[u8; 32768] = include_bytes!("fixtures/sap_source_encoding_table.bin");

/// Generation-storage encoding selected with explicit portable inputs.
///
/// `virtual_storage_low` represents the low word of a sixteen-byte virtual span,
/// not a pointer to dereference. `encoding_word` replaces the original loader's
/// encoding word. Neither parameter has to come from an original process or
/// account snapshot. This implements the observed encoding; it does not choose
/// a default policy or establish which choices a fresh service flow accepts.
#[derive(Clone)]
pub struct SapSessionSourceEncoding {
    masks: [u8; 16],
}

impl std::fmt::Debug for SapSessionSourceEncoding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapSessionSourceEncoding([redacted])")
    }
}

impl SapSessionSourceEncoding {
    pub fn from_virtual_storage(virtual_storage_low: u32, encoding_word: u32) -> Self {
        Self {
            masks: source_masks(virtual_storage_low, encoding_word),
        }
    }
}

pub(super) fn source_masks<const N: usize>(storage: u32, word: u32) -> [u8; N] {
    std::array::from_fn(|slot| {
        let address = storage.wrapping_add(slot as u32);
        let index = word.wrapping_add(address).wrapping_add(0xc0e7_d735) as usize & 0x7fff;
        address.wrapping_mul(0xffff_fff6) as u8
            ^ ENCODING_TABLE[index]
            ^ ENCODING_TABLE[(index + 2) & 0x7fff]
            ^ 0xc3
    })
}

pub(super) fn mask_seed_masks<const N: usize>(storage: u32, word: u32) -> [u8; N] {
    std::array::from_fn(|slot| {
        let address = storage.wrapping_add(slot as u32);
        let index = word.wrapping_add(address).wrapping_add(0xd77e_0f77) as usize & 0x7fff;
        address.wrapping_mul(0xffff_fffc) as u8
            ^ ENCODING_TABLE[index]
            ^ ENCODING_TABLE[(index + 2) & 0x7fff]
            ^ 0x8b
    })
}

pub(super) fn collect_source<const N: usize>(
    mut next_word: impl FnMut() -> Option<u32>,
    masks: &[u8; N],
) -> Option<[u8; N]> {
    let mut source = [0u8; N];
    let mut remaining = source.len();
    while remaining != 0 {
        let word = next_word()?;
        for candidate in word.to_le_bytes() {
            let stored = candidate ^ masks[remaining - 1];
            if stored != 0 {
                remaining -= 1;
                source[remaining] = stored;
                if remaining == 0 {
                    break;
                }
            }
        }
    }
    Some(source)
}

/// Generate the sixteen-byte nonce placed directly in the signature prefix.
///
/// Uses the recovered seed-fill encoding with encoded-zero rejection and a
/// continuous owned generator. No further byte decoding is applied before the
/// nonce is consumed by the tag calculation. Virtual storage and encoding words
/// are explicit portable policy inputs, not pointers to original memory.
/// Returns None without committing draws when fresh reseeding is required.
pub fn generate_sap_action_nonce(
    generator: &mut super::SapSessionRandomGenerator,
    virtual_storage_low: u32,
    encoding_word: u32,
) -> Option<[u8; 16]> {
    let masks = mask_seed_masks::<16>(virtual_storage_low, encoding_word);
    let mut candidate = generator.clone();
    let nonce = collect_source(|| candidate.next_word(), &masks)?;
    *generator = candidate;
    Some(nonce)
}

/// Generate the encoded 29-byte record retained during the first SAP exchange.
///
/// The observed creator fills 33 bytes with the same encoding as the OAEP seed,
/// then copies only the first 29 through `23*x + 0x62`. All 33 bytes must be
/// generated to preserve draw consumption and encoded-zero rejection. The
/// virtual storage word and encoding word are explicit portable parameters;
/// selecting their matching session policy remains the caller's responsibility.
/// This is the initial retained encoding, not the logical action-signature
/// metadata: later processing of its first sixteen bytes remains separate.
/// Returns None without committing partial draws when reseeding is required.
pub fn generate_sap_retained_metadata_record(
    generator: &mut super::SapSessionRandomGenerator,
    virtual_storage_low: u32,
    encoding_word: u32,
) -> Option<[u8; 29]> {
    let masks = mask_seed_masks::<33>(virtual_storage_low, encoding_word);
    let mut candidate = generator.clone();
    let span = collect_source(|| candidate.next_word(), &masks)?;
    let record = std::array::from_fn(|index| span[index].wrapping_mul(23).wrapping_add(0x62));
    *generator = candidate;
    Some(record)
}

fn collect_session_source(
    next_word: impl FnMut() -> Option<u32>,
    encoding: &SapSessionSourceEncoding,
) -> Option<[u8; 16]> {
    collect_source(next_word, &encoding.masks)
}

/// Generate sixteen storage bytes using decoded draws and encoded-zero rejection.
///
/// Fills slot 15 down to slot 0, consuming four low-byte-first candidates per
/// word. A rejected candidate consumes its byte but leaves the destination slot
/// unchanged. Unused bytes of the final word are discarded. The returned span
/// feeds `import_sap_setup_session_source`; it is not a request envelope.
///
/// Returns `None` without advancing the supplied generator if fresh inputs are
/// needed before completion. The caller must manage the generator's explicit
/// reseed boundary before retrying; partial source construction is not committed. This is
/// transactional behavior of this API, not a claim about the original wrapper's
/// automatic reseed behavior.
pub fn generate_sap_setup_session_source(
    generator: &mut super::SapSessionRandomGenerator,
    encoding: &SapSessionSourceEncoding,
) -> Option<[u8; 16]> {
    let mut candidate = generator.clone();
    let source = collect_session_source(|| candidate.next_word(), encoding)?;
    *generator = candidate;
    Some(source)
}

/// Convert the sixteen stored generation bytes into the first setup-import basis.
///
/// The input is the completed generation span before its retained-session
/// transfer. It is not interchangeable with the decoded bytes of the random
/// generator's words. This conversion composes retained storage encoding and
/// setup import, without requiring either original storage address.
///
/// The result can be supplied to session-word/material derivation and setup
/// payload processing. Generation's stored-byte rejection and word consumption
/// remain separate: this pure conversion accepts all byte values and does not
/// replace that policy with a decoded-zero filter. It does not generate a
/// session request or establish acceptance by the service.
pub fn import_sap_setup_session_source(stored_source: &[u8; 16]) -> [u8; 16] {
    std::array::from_fn(|i| stored_source[i] ^ IMPORT_BASIS[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonce_matches_fresh_original_draws_and_index_reset_boundaries() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_nonce_source_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let input = &case["initial_five_inputs"];
            let words = |name: &str| -> Vec<u32> {
                input[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u32)
                    .collect()
            };
            let mut state = super::super::initialize_sap_session_random_state(
                &words("entropy").try_into().unwrap(),
                input["seconds_low"].as_u64().unwrap() as u32,
                input["microseconds_low"].as_u64().unwrap() as u32,
                &words("seed_word_xors").try_into().unwrap(),
            );
            let mut index = case["initial_index"].as_u64().unwrap() as u32;
            let masks = mask_seed_masks::<16>(
                case["virtual_storage_low"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            );
            let mut draws = 0;
            let nonce = collect_source(
                || {
                    draws += 1;
                    Some(super::super::draw_sap_session_random_word(
                        &mut state, &mut index,
                    ))
                },
                &masks,
            )
            .unwrap();
            let expected: Vec<u8> = case["nonce"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(nonce.as_slice(), expected);
            assert_eq!(draws, case["seed_words"].as_u64().unwrap());
            if case["initial_index"].as_u64().unwrap() == 0 {
                let mut generator = super::super::SapSessionRandomGenerator::from_fresh_inputs(
                    &words("entropy").try_into().unwrap(),
                    input["seconds_low"].as_u64().unwrap() as u32,
                    input["microseconds_low"].as_u64().unwrap() as u32,
                    &words("seed_word_xors").try_into().unwrap(),
                );
                assert_eq!(
                    generate_sap_action_nonce(
                        &mut generator,
                        case["virtual_storage_low"].as_u64().unwrap() as u32,
                        case["encoding_word"].as_u64().unwrap() as u32
                    ),
                    Some(nonce)
                );
                assert_eq!(
                    generator.remaining_words_before_reseed(),
                    5121 - draws as usize
                );
                while generator.remaining_words_before_reseed() > 3 {
                    generator.next_word().unwrap();
                }
                let mut before = generator.clone();
                assert_eq!(generate_sap_action_nonce(&mut generator, 1, 2), None);
                assert_eq!(
                    generator.remaining_words_before_reseed(),
                    before.remaining_words_before_reseed()
                );
                for _ in 0..3 {
                    assert_eq!(generator.next_word(), before.next_word());
                }
            }
        }
    }

    #[test]
    fn retained_metadata_matches_fresh_original_fills_and_consumes_all_33_bytes() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_metadata_source_fresh_vectors.json"
        ))
        .unwrap();
        for case in vectors.as_array().unwrap() {
            let input = &case["initial_five_inputs"];
            let words = |name: &str| -> Vec<u32> {
                input[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u32)
                    .collect()
            };
            let mut generator = super::super::SapSessionRandomGenerator::from_fresh_inputs(
                &words("entropy").try_into().unwrap(),
                input["seconds_low"].as_u64().unwrap() as u32,
                input["microseconds_low"].as_u64().unwrap() as u32,
                &words("seed_word_xors").try_into().unwrap(),
            );
            let record = generate_sap_retained_metadata_record(
                &mut generator,
                case["virtual_storage_low"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            )
            .unwrap();
            let span = case["metadata_encoded"].as_array().unwrap();
            assert_eq!(span.len(), 33);
            let expected: Vec<u8> = span[..29]
                .iter()
                .map(|v| {
                    (v.as_u64().unwrap() as u8)
                        .wrapping_mul(23)
                        .wrapping_add(0x62)
                })
                .collect();
            assert_eq!(record.as_slice(), expected);
            assert_eq!(
                generator.remaining_words_before_reseed(),
                5121 - case["seed_words"].as_u64().unwrap() as usize
            );
            while generator.remaining_words_before_reseed() > 8 {
                generator.next_word().unwrap();
            }
            let mut before = generator.clone();
            assert_eq!(
                generate_sap_retained_metadata_record(&mut generator, 123, 456),
                None
            );
            assert_eq!(
                generator.remaining_words_before_reseed(),
                before.remaining_words_before_reseed()
            );
            for _ in 0..8 {
                assert_eq!(generator.next_word(), before.next_word());
            }
        }
    }

    #[test]
    fn source_import_matches_original_transfer_and_import_at_fresh_addresses() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_session_source_import_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 32);
        for case in cases {
            let position = case["position"].as_u64().unwrap() as usize;
            let byte = u8::try_from(case["input"].as_u64().unwrap()).unwrap();
            let expected = u8::try_from(case["output"].as_u64().unwrap()).unwrap();
            let mut source = [0; 16];
            source[position] = byte;
            assert_eq!(import_sap_setup_session_source(&source)[position], expected);
        }
    }

    #[test]
    fn encoding_matches_original_instructions_with_fresh_portable_inputs() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_source_encoding_policy_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let encoding = SapSessionSourceEncoding::from_virtual_storage(
                case["virtual_storage_low"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            );
            let slot = case["slot"].as_u64().unwrap() as usize;
            let candidate = case["candidate"].as_u64().unwrap() as u8;
            assert_eq!(
                candidate ^ encoding.masks[slot],
                case["stored"].as_u64().unwrap() as u8
            );
        }
    }

    #[test]
    fn source_assembly_matches_composed_original_candidate_control() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_source_assembly_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let encoding = SapSessionSourceEncoding::from_virtual_storage(
                case["virtual_storage_low"].as_u64().unwrap() as u32,
                case["encoding_word"].as_u64().unwrap() as u32,
            );
            let mut words = case["words"].as_array().unwrap().iter();
            let actual = collect_session_source(
                || words.next().map(|v| v.as_u64().unwrap() as u32),
                &encoding,
            )
            .unwrap();
            let expected: Vec<u8> = case["stored"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(actual.as_slice(), expected);
            assert!(words.next().is_none());
            assert!(actual.iter().all(|byte| *byte != 0));
        }
    }

    #[test]
    fn integrated_generation_consumes_only_required_draws_and_rolls_back_on_exhaustion() {
        let encoding = SapSessionSourceEncoding::from_virtual_storage(0xffff_fff8, 0x1234_5678);
        let mut generator = super::super::SapSessionRandomGenerator::from_fresh_inputs(
            &[1, 2, 3],
            4,
            5,
            &[6, 7, 8, 9],
        );
        let mut reference = generator.clone();
        let expected = collect_session_source(|| reference.next_word(), &encoding).unwrap();
        assert_eq!(
            generate_sap_setup_session_source(&mut generator, &encoding),
            Some(expected)
        );
        assert_eq!(
            generator.remaining_words_before_reseed(),
            reference.remaining_words_before_reseed()
        );
        assert_eq!(generator.next_word(), reference.next_word());
        while generator.remaining_words_before_reseed() > 3 {
            generator.next_word().unwrap();
        }
        let mut before = generator.clone();
        assert_eq!(
            generate_sap_setup_session_source(&mut generator, &encoding),
            None
        );
        assert_eq!(generator.remaining_words_before_reseed(), 3);
        for _ in 0..3 {
            assert_eq!(generator.next_word(), before.next_word());
        }
        assert!(generator.needs_fresh_inputs());
        assert_eq!(
            generate_sap_setup_session_source(&mut generator, &encoding),
            None
        );
        assert!(generator.reseed(&[11, 12, 13], 14, 15, &[16, 17, 18, 19]));
        assert!(generate_sap_setup_session_source(&mut generator, &encoding).is_some());
        assert_eq!(
            format!("{:?}", encoding),
            "SapSessionSourceEncoding([redacted])"
        );
    }

    #[test]
    fn source_reference_matches_original_retained_and_comparison_instructions() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_second_source_validation_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 512);
        for case in cases.as_array().unwrap() {
            let generated = case["generated_byte"].as_u64().unwrap() as u8;
            let retained = case["retained_byte"].as_u64().unwrap() as u8;
            let candidate = case["candidate_byte"].as_u64().unwrap() as u8;
            let reference = SapSessionSourceReference::from_generated_source(&[generated; 16]);
            assert_eq!(reference.retained_record(), [retained; 16]);
            assert_eq!(
                SapSessionSourceReference::from_retained_record(&[retained; 16]),
                reference
            );
            assert_eq!(
                reference.matches_setup_value(&[candidate; 16]),
                case["accepted"].as_bool().unwrap()
            );
        }
    }

    #[test]
    fn source_reference_checks_every_position_and_redacts_debug() {
        let source = std::array::from_fn(|i| (i as u8).wrapping_mul(19));
        let reference = SapSessionSourceReference::from_generated_source(&source);
        let valid = source.map(|byte| byte.wrapping_add(24));
        assert!(reference.matches_setup_value(&valid));
        assert_eq!(
            SapSessionSourceReference::from_retained_record(&reference.retained_record()),
            reference
        );
        for i in 0..16 {
            let mut changed = valid;
            changed[i] ^= 1;
            assert!(!reference.matches_setup_value(&changed));
        }
        assert_eq!(
            format!("{:?}", reference),
            "SapSessionSourceReference([redacted])"
        );
    }
}
