//! The observed SPC word pool and byte filler, with explicit cold inputs.
//!
//! A complete in-place 624-word twist precedes every output word. This differs
//! from standard MT19937 extraction cadence. Entropy acquisition, reseed timing
//! and shared-state synchronization remain the caller's responsibility.

/// Logical inputs to the recovered cold mixing schedule.
///
/// `working` is `[random2, clock_subseconds, clock_seconds, random1]` on the
/// observed successful-clock route. `feedback` contains four already decoded
/// XOR feedback words; no allocation address or captured heap is read here.
#[derive(Clone)]
pub struct SpcColdInputs {
    pub seed: u32,
    pub working: [u32; 4],
    pub feedback: [u32; 4],
}

/// Owned generator state constructed from explicit seed/mixing inputs.
///
/// This type does not acquire entropy or claim cryptographic randomness. It
/// implements the recovered pool/filler operations for protocol reconstruction.
pub struct SpcWordPool {
    state: [u32; 624],
    index: usize,
}

impl SpcWordPool {
    pub fn from_cold_inputs(inputs: SpcColdInputs) -> Self {
        let mut state = [0u32; 624];
        state[0] = inputs.seed;
        for i in 1..624 {
            let previous = state[i - 1];
            state[i] = (previous ^ (previous >> 30))
                .wrapping_mul(1_812_433_253)
                .wrapping_add(i as u32);
        }
        let mut working = inputs.working;
        let (mut i, mut j) = (1, 0);
        for _ in 0..624 {
            let previous = state[i - 1];
            state[i] = (state[i] ^ (previous ^ (previous >> 30)).wrapping_mul(0x19660d))
                .wrapping_add(working[j])
                .wrapping_add(j as u32);
            i += 1;
            j = (j + 1) % 4;
            if i >= 624 {
                state[0] = state[623];
                i = 1;
            }
            working[j] ^= inputs.feedback[j];
        }
        for _ in 0..623 {
            let previous = state[i - 1];
            state[i] = (state[i] ^ (previous ^ (previous >> 30)).wrapping_mul(0x5d588b65))
                .wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                state[0] = state[623];
                i = 1;
            }
        }
        state[0] = 0x80000000;
        Self { state, index: 624 }
    }

    /// Advance the whole pool and return the observed stored-word encoding.
    pub fn next_stored_word(&mut self) -> u32 {
        for i in 0..624 {
            let following = self.state[(i + 1) % 624];
            let mixed = (self.state[i] & 0x80000000) | (following & 0x7fffffff);
            self.state[i] = self.state[(i + 397) % 624]
                ^ (mixed >> 1)
                ^ if following & 1 != 0 { 0x9908b0df } else { 0 };
        }
        if self.index >= 624 {
            self.index = 0;
        }
        let mut x = self.state[self.index];
        self.index += 1;
        x ^= x >> 11;
        x ^= (x << 7) & 0x9d2c5680;
        x ^= (x << 15) & 0xefc60000;
        x ^= x >> 18;
        x ^ 0x75757575
    }

    /// Generate a movie-ID value from this initialized source's auxiliary
    /// eight-byte consumer. Zero rejection occurs after XOR32; the complete
    /// reversed buffer is interpreted as BE64. Consume this before the SPC
    /// source sequence when preparing a new movie and its matching request.
    /// Certificate validation, token registration and complete SPC policy are
    /// separate operations; this method only generates the logical value.
    pub fn next_movie_id(&mut self) -> u64 {
        let mut bytes = [0u8; 8];
        self.fill_nonzero_reverse_with_xor(&mut bytes, 0x32);
        u64::from_be_bytes(bytes)
    }

    /// Generate the logical16-byte IV consumed by the native SK_R1 producer.
    ///
    /// The observed call follows the187-byte exchange pool and precedes the
    ///53-byte retained CKC pool. It fills in the standard stored-byte basis,
    /// rejecting zero BEFORE XOR32 decoding. Logical zero IV bytes are valid.
    /// This consumes the owned source; entropy and lifecycle remain explicit.
    pub fn next_sk_r1_iv(&mut self) -> [u8; 16] {
        let mut iv = [0; 16];
        self.fill_nonzero_reverse(&mut iv);
        for byte in &mut iv {
            *byte ^= 0x32;
        }
        iv
    }

    /// Fill backwards, consuming each word low-byte first and rejecting zero.
    /// Unused bytes of the last word are discarded at the end of each call.
    pub fn fill_nonzero_reverse(&mut self, output: &mut [u8]) {
        self.fill_nonzero_reverse_with_xor(output, 0);
    }

    /// Fill with an additional byte XOR before zero rejection and storage.
    /// The auxiliary helper observed at0x1A3E20 uses0x32 relative to the
    /// existing stored-word basis. Its eight-byte call can consume more than
    /// two words, because rejection tests the byte after this XOR.
    /// This changes the byte consumer only; the word source is unchanged.
    pub fn fill_nonzero_reverse_with_xor(&mut self, output: &mut [u8], byte_xor: u8) {
        let mut remaining = output.len();
        while remaining != 0 {
            for byte in self.next_stored_word().to_le_bytes() {
                let byte = byte ^ byte_xor;
                if byte == 0 {
                    continue;
                }
                remaining -= 1;
                output[remaining] = byte;
                if remaining == 0 {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn movie_id_and_following_shared_pool_match_independent_sources() {
        let fixture = include_bytes!("fixtures/spc_movie_id_synthetic.bin");
        assert_eq!(fixture.len(), 256 * 80);
        for row in fixture.chunks_exact(80) {
            let input: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: input[0],
                working: input[1..5].try_into().unwrap(),
                feedback: input[5..9].try_into().unwrap(),
            });
            let movie_id = source.next_movie_id();
            assert_eq!(movie_id.to_be_bytes().as_slice(), &row[36..44]);
            assert!(movie_id.to_be_bytes().iter().all(|&b| b != 0));
            let mut shared = [0u8; 587];
            source.fill_nonzero_reverse(&mut shared);
            assert_eq!(Sha256::digest(shared).as_slice(), &row[44..76]);
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(row[76..80].try_into().unwrap())
            );
        }
    }

    #[test]
    fn sk_r1_iv_decodes_after_rejection_and_preserves_next_word() {
        let fixture = include_bytes!("fixtures/spc_sk_r1_iv_source_synthetic.bin");
        assert_eq!(fixture.len(), 256 * 56);
        let mut logical_zeroes = 0;
        for row in fixture.chunks_exact(56) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let iv = source.next_sk_r1_iv();
            assert_eq!(iv.as_slice(), &row[36..52]);
            logical_zeroes += iv.iter().filter(|&&v| v == 0).count();
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(row[52..56].try_into().unwrap())
            );
        }
        assert!(logical_zeroes > 0);
    }

    struct Fill {
        hex: &'static str,
        next_index: usize,
        rejected_zeroes: usize,
    }
    struct Case {
        seed: u32,
        working: [u32; 4],
        feedback: [u32; 4],
        cold_pool_sha256: &'static str,
        next_words: &'static [u32],
        fills: &'static [Fill],
        final_pool_sha256: &'static str,
    }
    include!("fixtures/spc_word_pool_synthetic.rs");

    fn state_digest(pool: &SpcWordPool) -> String {
        let bytes: Vec<u8> = pool
            .state
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        format!("{:x}", Sha256::digest(bytes))
    }

    #[test]
    fn auxiliary_fill_and_next_word_match_independent_model_with_zero_rejection() {
        let fixtures = include_bytes!("fixtures/spc_auxiliary_filler_synthetic.bin");
        assert_eq!(fixtures.len(), 256 * 48);
        for row in fixtures.chunks_exact(48) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let mut output = [0; 8];
            source.fill_nonzero_reverse_with_xor(&mut output, 0x32);
            assert_eq!(output.as_slice(), &row[36..44]);
            assert!(output.iter().all(|&byte| byte != 0));
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(row[44..48].try_into().unwrap())
            );
        }
    }

    #[test]
    fn cold_schedule_and_fills_match_independent_synthetic_vectors() {
        let mut rejected_zero_cases = 0;
        for case in CASES {
            let mut pool = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: case.seed,
                working: case.working,
                feedback: case.feedback,
            });
            assert_eq!(state_digest(&pool), case.cold_pool_sha256);
            for &word in case.next_words {
                assert_eq!(pool.next_stored_word(), word);
            }
            for fill in case.fills {
                let mut actual = vec![0; fill.hex.len() / 2];
                pool.fill_nonzero_reverse(&mut actual);
                let hex: String = actual.iter().map(|byte| format!("{byte:02x}")).collect();
                assert_eq!(hex, fill.hex);
                assert!(actual.iter().all(|&byte| byte != 0));
                assert_eq!(pool.index, fill.next_index);
                rejected_zero_cases += usize::from(fill.rejected_zeroes != 0);
            }
            assert_eq!(state_digest(&pool), case.final_pool_sha256);
        }
        assert!(rejected_zero_cases > 0);
    }
}
