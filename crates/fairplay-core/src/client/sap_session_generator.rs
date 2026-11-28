//! Decoded SAP session-generator state transition.
//! Initialization accepts explicit entropy, clock words and seed-word mutations.
//! The stateful wrapper enforces the verified draw/reseed lifecycle.
//! Encoded source-byte acceptance remains separate.

/// Initialize logical SAP state from explicit fresh inputs.
///
/// `entropy_words` follows the three observed random-call results. Clock inputs
/// are the low 32 bits of seconds and microseconds. The four `seed_word_xors`
/// describe the mutations of the next seed word after each key-mixing step.
/// The first replaces the low word of the native scratch allocation address;
/// the other three are logical decoded scratch words. They are explicit values,
/// not pointers or captured account state.
///
/// This kernel does not select those mutation parameters, fetch entropy/time,
/// enforce reseeding, or establish acceptance by the service. In particular, it
/// does not assume the single-parameter ADI seed mutation applies to SAP.
pub fn initialize_sap_session_random_state(
    entropy_words: &[u32; 3],
    seconds_low: u32,
    microseconds_low: u32,
    seed_word_xors: &[u32; 4],
) -> [u32; 624] {
    let mut state = [0u32; 624];
    state[0] = entropy_words[0];
    for i in 1..624 {
        let previous = state[i - 1];
        state[i] = (previous ^ (previous >> 30))
            .wrapping_mul(1_812_433_253)
            .wrapping_add(i as u32);
    }
    let mut key = [
        entropy_words[2],
        microseconds_low,
        seconds_low,
        entropy_words[1],
    ];
    let mut i = 1usize;
    let mut j = 0usize;
    for _ in 0..624 {
        let previous = state[i - 1];
        state[i] = (state[i] ^ (previous ^ (previous >> 30)).wrapping_mul(1_664_525))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
        i += 1;
        j = (j + 1) % 4;
        if i == 624 {
            state[0] = state[623];
            i = 1;
        }
        key[j] ^= seed_word_xors[j];
    }
    for _ in 0..623 {
        let previous = state[i - 1];
        state[i] = (state[i] ^ (previous ^ (previous >> 30)).wrapping_mul(1_566_083_941))
            .wrapping_sub(i as u32);
        i += 1;
        if i == 624 {
            state[0] = state[623];
            i = 1;
        }
    }
    state[0] = 0x8000_0000;
    state
}

/// Advance the 624 logical SAP generator words by one complete in-place twist.
///
/// CoreFP's three update fragments match the MT19937 recurrence, as does the
/// existing native ADI state kernel. The word at each position is updated before
/// proceeding to the next, including wrapped reads of already updated words.
/// No original binary, runtime address, encoded counter or captured state is used.
///
/// This changes only the supplied word array. It does not seed the generator,
/// select or temper a draw, update draw/reseed counters, encode storage, filter
/// candidate bytes or generate a complete session source span. Equivalence of
/// this transition does not establish equivalence of the complete SAP and ADI
/// generator policies.
pub fn advance_sap_session_random_state(state: &mut [u32; 624]) {
    super::advance_adi_provisioning_random_state(state);
}

/// Temper a logical SAP state word, without the source-storage XOR encoding.
/// This pure transform does not advance the generator or update counters.
pub fn temper_sap_session_random_word(word: u32) -> u32 {
    super::adi_provisioning_generator::temper_random_word(word)
}

/// Draw one decoded word using the verified SAP state/index operation.
///
/// Advances the complete state before selecting a word. An index at or above
/// 624 resets to zero; selection and tempering follow, then the index advances.
/// Input/output words and the index are logical values, independent of addresses.
///
/// This does not seed or reseed state, maintain the separate reseed/draw counter,
/// apply the source-storage XOR encoding, or perform encoded-byte acceptance.
/// A complete caller must enforce those separate policies before using a draw.
pub fn draw_sap_session_random_word(state: &mut [u32; 624], index: &mut u32) -> u32 {
    advance_sap_session_random_state(state);
    if *index >= 624 {
        *index = 0;
    }
    let word = temper_sap_session_random_word(state[*index as usize]);
    *index += 1;
    word
}

/// SAP generator with owned logical state and an explicit fresh-input boundary.
///
/// Every draw advances all 624 words. After 5121 words, new random/clock/seed
/// inputs are required. Original addresses and Android loader globals are not
/// stored. Debug hides state. Encoded source bytes and session construction
/// remain separate from this logical word generator.
#[derive(Clone)]
pub struct SapSessionRandomGenerator {
    state: [u32; 624],
    index: u32,
    draws_since_reseed: usize,
}

impl std::fmt::Debug for SapSessionRandomGenerator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapSessionRandomGenerator([redacted])")
    }
}

impl SapSessionRandomGenerator {
    const RESEED_WORDS: usize = 5121;

    /// Initialize with fresh caller-supplied inputs in their logical form.
    /// This does not choose a virtual scratch value or decoded scratch contents.
    pub fn from_fresh_inputs(
        entropy_words: &[u32; 3],
        seconds_low: u32,
        microseconds_low: u32,
        seed_word_xors: &[u32; 4],
    ) -> Self {
        Self {
            state: initialize_sap_session_random_state(
                entropy_words,
                seconds_low,
                microseconds_low,
                seed_word_xors,
            ),
            index: 0,
            draws_since_reseed: 0,
        }
    }

    /// Number of logical words available before fresh initialization is required.
    pub fn remaining_words_before_reseed(&self) -> usize {
        Self::RESEED_WORDS - self.draws_since_reseed
    }

    /// Whether the next draw requires fresh random, clock and seed inputs.
    pub fn needs_fresh_inputs(&self) -> bool {
        self.draws_since_reseed == Self::RESEED_WORDS
    }

    /// Replace the state only at the verified reseed boundary.
    /// Returns false without changing state if no fresh inputs are needed yet.
    pub fn reseed(
        &mut self,
        entropy_words: &[u32; 3],
        seconds_low: u32,
        microseconds_low: u32,
        seed_word_xors: &[u32; 4],
    ) -> bool {
        if !self.needs_fresh_inputs() {
            return false;
        }
        *self =
            Self::from_fresh_inputs(entropy_words, seconds_low, microseconds_low, seed_word_xors);
        true
    }

    /// Draw a decoded word, or return None without advancing at the boundary.
    /// Source-storage encoding and encoded-byte filtering are not performed.
    pub fn next_word(&mut self) -> Option<u32> {
        if self.needs_fresh_inputs() {
            return None;
        }
        let word = draw_sap_session_random_word(&mut self.state, &mut self.index);
        self.draws_since_reseed += 1;
        Some(word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha1::{Digest, Sha1};

    #[test]
    fn sap_lifecycle_requires_fresh_inputs_after_5121_words() {
        let entropy = [0x12345678, 0x89abcdef, 0x10203040];
        let seed = [0x1000, 0x11111111, 0x22222222, 0x33333333];
        let mut generator =
            SapSessionRandomGenerator::from_fresh_inputs(&entropy, 1_700_000_000, 123_456, &seed);
        let before = generator.state;
        assert!(!generator.reseed(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]));
        assert_eq!(generator.state, before);
        assert_eq!(generator.remaining_words_before_reseed(), 5121);
        for remaining in (1..=5121).rev() {
            assert!(!generator.needs_fresh_inputs());
            assert_eq!(generator.remaining_words_before_reseed(), remaining);
            assert!(generator.next_word().is_some());
        }
        assert!(generator.needs_fresh_inputs());
        let last_state = generator.state;
        let last_index = generator.index;
        assert_eq!(generator.next_word(), None);
        assert_eq!(generator.next_word(), None);
        assert_eq!(generator.state, last_state);
        assert_eq!(generator.index, last_index);
        assert_eq!(generator.remaining_words_before_reseed(), 0);
        assert!(generator.reseed(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]));
        let mut fresh =
            SapSessionRandomGenerator::from_fresh_inputs(&[1, 2, 3], 4, 5, &[6, 7, 8, 9]);
        assert_eq!(generator.remaining_words_before_reseed(), 5121);
        assert_eq!(generator.next_word(), fresh.next_word());
        assert_eq!(generator.state, fresh.state);
        assert_eq!(generator.index, fresh.index);
        assert_eq!(
            format!("{:?}", generator),
            "SapSessionRandomGenerator([redacted])"
        );
    }

    #[test]
    fn sap_initialization_matches_complete_original_instruction_replays() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_generator_init_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 2);
        for case in cases {
            let entropy: [u32; 3] =
                std::array::from_fn(|i| case["entropy_words"][i].as_u64().unwrap() as u32);
            let mutations: [u32; 4] =
                std::array::from_fn(|i| case["seed_word_xors"][i].as_u64().unwrap() as u32);
            let state = initialize_sap_session_random_state(
                &entropy,
                case["seconds_low"].as_u64().unwrap() as u32,
                case["microseconds_low"].as_u64().unwrap() as u32,
                &mutations,
            );
            let mut digest = Sha1::new();
            for word in state {
                digest.update(word.to_le_bytes());
            }
            assert_eq!(
                format!("{:x}", digest.finalize()),
                case["state_output_sha1"].as_str().unwrap()
            );
        }
    }

    #[test]
    fn complete_sap_state_transition_matches_fresh_corefp_instruction_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_generator_twist_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 7);
        for case in cases {
            let mut state: [u32; 624] = case["state"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            advance_sap_session_random_state(&mut state);
            let mut digest = Sha1::new();
            for word in state {
                digest.update(word.to_le_bytes());
            }
            assert_eq!(
                format!("{:x}", digest.finalize()),
                case["output_sha1"].as_str().unwrap()
            );
        }
    }
    #[test]
    fn sap_tempering_matches_fresh_original_instruction_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_generator_tempering_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 512);
        for case in cases {
            let input = u32::try_from(case["input"].as_u64().unwrap()).unwrap();
            assert_eq!(
                temper_sap_session_random_word(input),
                case["output"].as_u64().unwrap() as u32
            );
        }
    }

    #[test]
    fn sap_draw_matches_original_state_word_and_index_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_generator_word_draw_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 7);
        for case in cases {
            let mut state: [u32; 624] = case["state"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let mut index = u32::try_from(case["index"].as_u64().unwrap()).unwrap();
            let word = draw_sap_session_random_word(&mut state, &mut index);
            assert_eq!(word, case["word"].as_u64().unwrap() as u32);
            assert_eq!(index, case["next_index"].as_u64().unwrap() as u32);
            let mut digest = Sha1::new();
            for word in state {
                digest.update(word.to_le_bytes());
            }
            assert_eq!(
                format!("{:x}", digest.finalize()),
                case["state_output_sha1"].as_str().unwrap()
            );
        }
    }
}
