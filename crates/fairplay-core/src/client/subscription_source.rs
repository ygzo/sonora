//! Word-stream consumption for the observed subscription auxiliary field.

/// Recover record 7's logical counter from the auxiliary object's first word.
///
/// The reference copies the preincrement source word into the object and then
/// increments that source modulo 2^32. Its consumer's six arithmetic instructions
/// and word serializer reduce to this addition for every possible input word.
/// This conversion does not choose an initial counter, allocate an object, or
/// establish a protocol role for the identifier. Portable callers with an
/// already logical counter can serialize that counter directly as big-endian.
pub fn decode_native_subscription_auxiliary_counter(encoded_word: u32) -> u32 {
    encoded_word.wrapping_add(0x9c9f_1f71)
}

/// Decode the three observed stored words into the sixteen-byte status record.
///
/// Its first word is the program's fixed value 1. The supplied words come
/// from the selected node and its two selected status flags, in that order.
/// This is only a storage conversion; it does not authenticate or import a
/// server update, infer status semantics, or replace existing account state.
pub fn decode_native_subscription_status_record(encoded_words: &[u32; 3]) -> [u8; 16] {
    let mut record = [0u8; 16];
    record[3] = 1;
    for ((word, zero), output) in encoded_words
        .iter()
        .zip([0x1e32_1b37, 0x5208_d7e5, 0x0b51_132e])
        .zip(record[4..].chunks_exact_mut(4))
    {
        output.copy_from_slice(&word.wrapping_sub(zero).to_be_bytes());
    }
    record
}

/// Status record for the observed newly initialized subscription node.
/// Existing imported state must be decoded from its own words instead.
pub fn native_default_subscription_status_record() -> [u8; 16] {
    decode_native_subscription_status_record(&[0x1e32_1b37, 0x5208_d7e5, 0x0b51_132e])
}

/// Fill 144 bytes backwards with encoded-zero rejection, then select [15:63].
///
/// Words supply four candidates each, low byte first. Each candidate is XORed
/// with its destination mask before zero rejection. Unused bytes of the final
/// word are discarded. The native path consumes the full 144-byte span even
/// though only 48 bytes are selected for this field.
///
/// The caller supplies fresh words and matching masks. This helper does not
/// initialize random state, derive a mask policy, or establish a key/IV role.
/// On word-source exhaustion it returns None; consumed words are not rolled back.
pub fn collect_native_subscription_auxiliary(
    next_word: impl FnMut() -> Option<u32>,
    slot_masks: &[u8; 144],
) -> Option<[u8; 48]> {
    let material = super::sap_session_source::collect_source(next_word, slot_masks)?;
    Some(
        material[15..63]
            .try_into()
            .expect("fixed auxiliary selection"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn auxiliary_counter_matches_original_x86_boundary_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "testdata/native_subscription_auxiliary_counter.json"
        ))
        .unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            assert_eq!(
                decode_native_subscription_auxiliary_counter(
                    case["encoded_word"].as_u64().unwrap() as u32
                ),
                case["logical_counter"].as_u64().unwrap() as u32
            );
        }
    }

    #[test]
    fn status_record_matches_original_x86_codecs_and_initializers() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "testdata/native_subscription_status_record.json"
        ))
        .unwrap();
        let initial: Vec<u8> = fixture["default_record"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u8)
            .collect();
        assert_eq!(
            native_default_subscription_status_record().as_slice(),
            initial
        );
        for case in fixture["original_x86_codec_cases"].as_array().unwrap() {
            let index = match case["source"].as_str().unwrap() {
                "node58" => 0,
                "flag1670" => 1,
                "flag1674" => 2,
                _ => panic!("unknown fixture source"),
            };
            let mut words = [0x1e32_1b37, 0x5208_d7e5, 0x0b51_132e];
            words[index] = case["encoded_word"].as_u64().unwrap() as u32;
            let record = decode_native_subscription_status_record(&words);
            let mut expected = initial.clone();
            expected[4 + 4 * index..8 + 4 * index]
                .copy_from_slice(&(case["logical_word"].as_u64().unwrap() as u32).to_be_bytes());
            assert_eq!(record.as_slice(), expected);
        }
    }

    #[test]
    fn original_x86_candidates_match_full_fill_draw_consumption() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("testdata/native_subscription_auxiliary.json"))
                .unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let words: Vec<u32> = case["candidate_words"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            let masks: [u8; 144] = case["slot_masks"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let mut stream = words.iter().copied();
            let output = collect_native_subscription_auxiliary(|| stream.next(), &masks).unwrap();
            let consumed = words.len() - stream.len();
            assert_eq!(consumed, case["words_consumed"].as_u64().unwrap() as usize);
            assert_eq!(stream.next(), Some(words[consumed]));
            assert!(output.iter().all(|&b| b != 0));
            let hash: String = Sha256::digest(output)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hash, case["output_sha256"].as_str().unwrap());
        }
    }

    #[test]
    fn exhausted_source_and_all_zero_candidates_return_none() {
        assert_eq!(
            collect_native_subscription_auxiliary(|| None, &[0; 144]),
            None
        );
        let mut rejected = [0u32; 40].into_iter();
        assert_eq!(
            collect_native_subscription_auxiliary(|| rejected.next(), &[0; 144]),
            None
        );
        let mut insufficient = [u32::MAX; 35].into_iter();
        assert_eq!(
            collect_native_subscription_auxiliary(|| insufficient.next(), &[0; 144]),
            None
        );
    }
}
