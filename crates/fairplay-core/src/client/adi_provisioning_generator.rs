//! Decoded CoreADI generator arithmetic, with caller-supplied fresh entropy.
//!
//! Stateful source generation follows the verified native draw and reseed
//! policy. Entropy is supplied by the caller. Full provisioning remains separate.

/// Pure logical MT19937 tempering shared by the independently verified callers.
pub(super) fn temper_random_word(mut word: u32) -> u32 {
    word ^= word >> 11;
    word ^= (word << 7) & 0x9d2c_5680;
    word ^= (word << 15) & 0xefc6_0000;
    word ^ (word >> 18)
}

/// Initialize 624 logical generator words from five fresh entropy words.
///
/// Entropy words follow the native `arc4random` call order. `seed_mix_mask` is
/// the explicit 32-bit mixing parameter used by the temporary seed-word update.
/// It replaces the low word of the native scratch allocation; callers can supply
/// a chosen virtual value without allocating memory at an original address.
/// The first key-mixing loop mutates the next seed word on every iteration,
/// so ordinary MT19937 array seeding is not equivalent to this initializer.
///
/// The result contains decoded state words. This function does not fetch random
/// bytes or recover a captured account state. A complete caller must supply fresh
/// entropy. The stateful wrapper implements the separate counter/output contract.
pub fn initialize_adi_provisioning_random_state(
    entropy_words: &[u32; 5],
    seed_mix_mask: u32,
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
        entropy_words[4],
        entropy_words[2],
        entropy_words[3],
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
        j += 1;
        if i == 624 {
            state[0] = state[623];
            i = 1;
        }
        if j == 4 {
            j = 0;
        }
        key[j] ^= if j == 0 {
            seed_mix_mask
        } else {
            seed_mix_mask.wrapping_add(1)
        };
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

/// Advance decoded state by the verified in-place MT19937 twist.
///
/// This changes the word array only. It does not infer or update the native
/// encoded draw counter or serialize provisioning material.
pub fn advance_adi_provisioning_random_state(state: &mut [u32; 624]) {
    for i in 0..624 {
        let joined = (state[i] & 0x8000_0000) | (state[(i + 1) % 624] & 0x7fff_ffff);
        state[i] =
            state[(i + 397) % 624] ^ (joined >> 1) ^ if joined & 1 != 0 { 0x9908_b0df } else { 0 };
    }
}

/// Prepare the initial retained 32-byte source from the generator's source span.
///
/// The native transfer adds `126 + 43 * ordinal` to each byte modulo 256.
/// This is an intermediate encoding before the later 32-byte rewrite, not the
/// pre-mask input accepted by `transform_adi_provisioning_start_material`.
/// No original runtime address or account snapshot is required.
pub fn prepare_adi_provisioning_start_retained_source(source: &[u8; 32]) -> [u8; 32] {
    std::array::from_fn(|i| source[i].wrapping_add(126u8.wrapping_add((i as u8).wrapping_mul(43))))
}

/// Stateful native generator with explicit fresh entropy and reseeding.
///
/// State and counters are owned Rust values. Every source word advances the full
/// 624-word state before selecting and tempering a word. This differs from the
/// usual MT19937 draw policy. Debug hides generator contents.
#[derive(Clone)]
pub struct AdiProvisioningRandomGenerator {
    state: [u32; 624],
    index: usize,
    draws_since_reseed: usize,
}

impl std::fmt::Debug for AdiProvisioningRandomGenerator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AdiProvisioningRandomGenerator([redacted])")
    }
}

impl AdiProvisioningRandomGenerator {
    const RESEED_WORDS: usize = 5121;

    /// Create fresh state using five entropy words in native call order.
    /// The mixing parameter is a caller-selected virtual value, not a pointer.
    pub fn from_entropy_words(entropy_words: &[u32; 5], seed_mix_mask: u32) -> Self {
        Self {
            state: initialize_adi_provisioning_random_state(entropy_words, seed_mix_mask),
            index: 0,
            draws_since_reseed: 0,
        }
    }

    /// Source words available before the native reseed boundary.
    pub fn remaining_words_before_reseed(&self) -> usize {
        Self::RESEED_WORDS - self.draws_since_reseed
    }

    /// Whether another word requires five fresh entropy words.
    pub fn needs_entropy(&self) -> bool {
        self.draws_since_reseed == Self::RESEED_WORDS
    }

    /// Reseed at the native boundary and reset the word index to zero.
    /// Returns false without changing state when entropy is not yet required.
    pub fn reseed(&mut self, entropy_words: &[u32; 5], seed_mix_mask: u32) -> bool {
        if !self.needs_entropy() {
            return false;
        }
        self.state = initialize_adi_provisioning_random_state(entropy_words, seed_mix_mask);
        self.index = 0;
        self.draws_since_reseed = 0;
        true
    }

    /// Return a word in the native initial source-span encoding.
    /// Returns None without advancing when fresh entropy is required.
    pub fn next_source_word(&mut self) -> Option<u32> {
        if self.needs_entropy() {
            return None;
        }
        advance_adi_provisioning_random_state(&mut self.state);
        if self.index >= 624 {
            self.index = 0;
        }
        let word = temper_random_word(self.state[self.index]);
        self.index += 1;
        self.draws_since_reseed += 1;
        Some(word ^ 0x6262_6262)
    }

    /// Fill a source span, skipping zero bytes in the encoded word stream.
    /// Candidates are consumed low byte first and stored from its end down to
    /// zero. The unused tail of the final word is discarded by the native loop.
    fn fill_source<const N: usize>(
        &mut self,
        entropy: &mut Option<(&[u32; 5], u32)>,
    ) -> Option<[u8; N]> {
        let mut result = [0u8; N];
        self.fill_source_slice(&mut result, entropy)?;
        Some(result)
    }

    fn fill_source_slice(
        &mut self,
        result: &mut [u8],
        entropy: &mut Option<(&[u32; 5], u32)>,
    ) -> Option<()> {
        let mut remaining = result.len();
        if remaining == 0 {
            return Some(());
        }
        loop {
            if self.needs_entropy() {
                let (words, mask) = entropy.take()?;
                self.reseed(words, mask);
            }
            let word = self.next_source_word()?;
            for byte in word.to_le_bytes() {
                if byte != 0 {
                    remaining -= 1;
                    result[remaining] = byte;
                    if remaining == 0 {
                        return Some(());
                    }
                }
            }
        }
    }

    /// Generate the variable prefix of the observed initial account-storage file.
    ///
    /// Three separate filtered spans are consumed: four count-selection bytes,
    /// `16 + BE32(selection) % 24` bytes, then sixteen bytes. Each span discards
    /// its unused final-word tail. The prefix is BE32(1), BE32(count), followed
    /// by the latter two spans. One optional fresh reseed packet is shared by
    /// the transaction; failure leaves the generator unchanged. This produces
    /// framing material, not a complete encoded account file or authentication.
    pub fn next_initial_storage_prefix(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<Vec<u8>> {
        let mut pending = self.clone();
        let mut entropy = reseed;
        let selection = pending.fill_source::<4>(&mut entropy)?;
        let count = 16 + u32::from_be_bytes(selection) % 24;
        let mut prefix = vec![0; 8 + count as usize + 16];
        prefix[..4].copy_from_slice(&1u32.to_be_bytes());
        prefix[4..8].copy_from_slice(&count.to_be_bytes());
        pending.fill_source_slice(&mut prefix[8..8 + count as usize], &mut entropy)?;
        let last = pending.fill_source::<16>(&mut entropy)?;
        prefix[8 + count as usize..].copy_from_slice(&last);
        *self = pending;
        Some(prefix)
    }

    /// Produce the 32-byte span consumed by the initial retained-state transfer.
    /// Zero encoded byte candidates are skipped, so this can consume more than
    /// eight words. This is not the final pre-mask transform input.
    ///
    /// Supply entropy if generation crosses a reseed boundary. Supplied entropy
    /// is used at most once. If more entropy is needed, None leaves the entire
    /// state and counters unchanged, including work done before a skipped byte.
    pub fn next_source32(&mut self, reseed: Option<(&[u32; 5], u32)>) -> Option<[u8; 32]> {
        if self.remaining_words_before_reseed() < 8 && reseed.is_none() {
            return None;
        }
        let mut pending = Self {
            state: self.state,
            index: self.index,
            draws_since_reseed: self.draws_since_reseed,
        };
        let mut entropy = reseed;
        let result = pending.fill_source::<32>(&mut entropy)?;
        *self = pending;
        Some(result)
    }

    /// Produce the two random source spans consumed by provisioning start.
    /// The first feeds `prepare_adi_provisioning_start_transform_input`; the
    /// second is copied unchanged into working-record offsets 40..72.
    ///
    /// Zero candidates are rejected independently in each span, and unused final
    /// word bytes are discarded between spans. Missing required entropy leaves
    /// both spans' state changes uncommitted. Fresh entropy is consumed at most
    /// once across the pair, including a boundary inside either span.
    pub fn next_start_source_pair(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<[[u8; 32]; 2]> {
        if self.remaining_words_before_reseed() < 16 && reseed.is_none() {
            return None;
        }
        let mut pending = Self {
            state: self.state,
            index: self.index,
            draws_since_reseed: self.draws_since_reseed,
        };
        let mut entropy = reseed;
        let first = pending.fill_source::<32>(&mut entropy)?;
        let copied = pending.fill_source::<32>(&mut entropy)?;
        *self = pending;
        Some([first, copied])
    }

    /// Produce the two random fields at logical retained-material offsets 20..60.
    ///
    /// Native provisioning start draws these after `next_start_source_pair`.
    /// Each field contains 20 accepted, nonzero encoded bytes, stored in reverse
    /// candidate order. Unused final-word bytes are discarded separately for
    /// each field. These are generator outputs; their size does not make them
    /// digest results. The preceding 20 retained bytes have a separate producer.
    ///
    /// Required reseed entropy is consumed at most once across the pair. Missing
    /// entropy leaves the entire generator unchanged, including when rejection
    /// exhausts available words partway through the second field.
    pub fn next_start_random20_pair(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<[[u8; 20]; 2]> {
        if self.remaining_words_before_reseed() < 10 && reseed.is_none() {
            return None;
        }
        let mut pending = Self {
            state: self.state,
            index: self.index,
            draws_since_reseed: self.draws_since_reseed,
        };
        let mut entropy = reseed;
        let first = pending.fill_source::<20>(&mut entropy)?;
        let second = pending.fill_source::<20>(&mut entropy)?;
        *self = pending;
        Some([first, second])
    }

    /// Produce all four random spans used by the start working-input producer.
    ///
    /// Returns the initial/copy source32 pair and then the two random20 fields,
    /// in native draw order. Intervening deterministic transformations consume
    /// no generator words. All spans share at most one fresh reseed packet and
    /// commit together. Zero rejection can require more than 26 words; missing
    /// required entropy leaves state and counters unchanged.
    pub fn next_start_source_material(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<([[u8; 32]; 2], [[u8; 20]; 2])> {
        if self.remaining_words_before_reseed() < 26 && reseed.is_none() {
            return None;
        }
        let mut pending = self.clone();
        let mut entropy = reseed;
        let first = pending.fill_source::<32>(&mut entropy)?;
        let copied = pending.fill_source::<32>(&mut entropy)?;
        let random_first = pending.fill_source::<20>(&mut entropy)?;
        let random_second = pending.fill_source::<20>(&mut entropy)?;
        *self = pending;
        Some(([first, copied], [random_first, random_second]))
    }

    /// Produce the two separate random16 sources following the working input.
    ///
    /// The native client stage keeps the first span for subsequent processing
    /// and copies the second into clientData bytes 4..20. Their cryptographic
    /// roles are separate from this generator contract. Each span rejects zero
    /// encoded bytes and discards its own final-word tail. Missing required
    /// entropy rolls back both spans; supplied entropy is consumed at most once.
    pub fn next_start_client_sources(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<[[u8; 16]; 2]> {
        if self.remaining_words_before_reseed() < 8 && reseed.is_none() {
            return None;
        }
        let mut pending = self.clone();
        let mut entropy = reseed;
        let first = pending.fill_source::<16>(&mut entropy)?;
        let second = pending.fill_source::<16>(&mut entropy)?;
        *self = pending;
        Some([first, second])
    }

    /// Produce all six start spans with a single shared reseed allowance.
    pub(super) fn next_start_session_source_material(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<([[u8; 32]; 2], [[u8; 20]; 2], [[u8; 16]; 2])> {
        if self.remaining_words_before_reseed() < 34 && reseed.is_none() {
            return None;
        }
        let mut pending = self.clone();
        let mut entropy = reseed;
        let first = pending.fill_source::<32>(&mut entropy)?;
        let copied = pending.fill_source::<32>(&mut entropy)?;
        let random_first = pending.fill_source::<20>(&mut entropy)?;
        let random_second = pending.fill_source::<20>(&mut entropy)?;
        let client_first = pending.fill_source::<16>(&mut entropy)?;
        let client_second = pending.fill_source::<16>(&mut entropy)?;
        *self = pending;
        Some((
            [first, copied],
            [random_first, random_second],
            [client_first, client_second],
        ))
    }

    /// Produce the initial retained source through the verified byte transfer.
    /// This composes source generation and transfer only; the subsequent rewrite
    /// and final transform are separate. Missing required entropy leaves state
    /// unchanged, with the same boundary semantics as `next_source32`.
    pub fn next_initial_retained_source32(
        &mut self,
        reseed: Option<(&[u32; 5], u32)>,
    ) -> Option<[u8; 32]> {
        self.next_source32(reseed)
            .map(|bytes| prepare_adi_provisioning_start_retained_source(&bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDICES: [usize; 6] = [0, 1, 226, 227, 397, 623];

    fn check(entropy: &[u32; 5], mask: u32, initial: [u32; 6], next: [u32; 6]) {
        let mut state = initialize_adi_provisioning_random_state(entropy, mask);
        assert_eq!(INDICES.map(|i| state[i]), initial);
        advance_adi_provisioning_random_state(&mut state);
        assert_eq!(INDICES.map(|i| state[i]), next);
    }

    #[test]
    fn zero_entropy_reference() {
        check(
            &[0; 5],
            0,
            [
                0x80000000, 0x258438ba, 0x6dcb68ab, 0x12615b54, 0xde69a850, 0x04158118,
            ],
            [
                0x8cabb40d, 0xd8f63f34, 0x0d252cb2, 0x2fef464b, 0x864a2678, 0x50ff57b1,
            ],
        );
    }

    #[test]
    fn all_ones_entropy_reference() {
        check(
            &[u32::MAX; 5],
            32,
            [
                0x80000000, 0x0fa95c8d, 0x79e51fff, 0x13b29e8c, 0x0f0810c3, 0xb60cfe34,
            ],
            [
                0xd1d40e5a, 0x70cfc720, 0xbfd5b172, 0x4f99de14, 0x47e42dda, 0xe8c0b2ef,
            ],
        );
    }
    #[test]
    fn fresh_source32_matches_natural_dispatch() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        assert_eq!(
            generator.next_source32(None),
            Some([
                0xd3, 0xfc, 0x59, 0xa9, 0x09, 0xdd, 0x76, 0xae, 0x93, 0x71, 0x1a, 0x79, 0xf4, 0xbc,
                0x51, 0x28, 0x95, 0x5a, 0x69, 0x74, 0x93, 0x6a, 0x9d, 0xe8, 0xc5, 0x4b, 0xf5, 0x67,
                0xf9, 0x1c, 0x71, 0x46
            ])
        );
        assert_eq!(generator.index, 8);
        assert_eq!(generator.remaining_words_before_reseed(), 5113);
    }

    #[test]
    fn draw_index_wraps_and_debug_hides_state() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.index = 623;
        assert!(generator.next_source_word().is_some());
        assert_eq!(generator.index, 624);
        assert!(generator.next_source_word().is_some());
        assert_eq!(generator.index, 1);
        assert_eq!(
            format!("{generator:?}"),
            "AdiProvisioningRandomGenerator([redacted])"
        );
    }

    #[test]
    fn source32_crossing_reseed_is_atomic_without_entropy() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.draws_since_reseed = 5120;
        generator.index = 623;
        let state_before = generator.state;
        assert_eq!(generator.next_source32(None), None);
        assert_eq!(generator.state, state_before);
        assert_eq!(generator.index, 623);
        assert_eq!(generator.draws_since_reseed, 5120);
        assert_eq!(
            generator.next_source32(Some((&[u32::MAX; 5], 32))),
            Some([
                0x8a, 0x9c, 0x80, 0x32, 0x19, 0xd5, 0x8f, 0x41, 0xf0, 0x23, 0x64, 0xe5, 0x2b, 0xa1,
                0x7f, 0x51, 0x13, 0xfe, 0xf7, 0xcd, 0xb2, 0xb0, 0x05, 0x65, 0x1e, 0xa0, 0x0d, 0x09,
                0x8c, 0xf7, 0x15, 0x1c
            ])
        );
        assert_eq!(generator.index, 7);
        assert_eq!(generator.draws_since_reseed, 7);
    }

    #[test]
    fn exhausted_generator_requires_entropy_before_advancing() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        assert!(!generator.reseed(&[u32::MAX; 5], 32));
        generator.draws_since_reseed = 5113;
        assert!(generator.next_source32(None).is_some());
        assert!(generator.needs_entropy());
        let state_before = generator.state;
        assert_eq!(generator.next_source_word(), None);
        assert_eq!(generator.state, state_before);
        assert!(generator.reseed(&[u32::MAX; 5], 32));
        assert_eq!(generator.index, 0);
        assert_eq!(generator.draws_since_reseed, 0);
    }
    #[test]
    fn fresh_initial_retained_source_matches_native_transfer() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        assert_eq!(
            generator.next_initial_retained_source32(None),
            Some([
                0x51, 0xa5, 0x2d, 0xa8, 0x33, 0x32, 0xf6, 0x59, 0x69, 0x72, 0x46, 0xd0, 0x76, 0x69,
                0x29, 0x2b, 0xc3, 0xb3, 0xed, 0x23, 0x6d, 0x6f, 0xcd, 0x43, 0x4b, 0xfc, 0xd1, 0x6e,
                0x2b, 0x79, 0xf9, 0xf9
            ])
        );
        assert_eq!(generator.index, 8);
        assert_eq!(generator.draws_since_reseed, 8);
    }

    #[test]
    fn initial_retained_source_preserves_state_when_entropy_is_missing() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.draws_since_reseed = 5120;
        generator.index = 623;
        let state_before = generator.state;
        assert_eq!(generator.next_initial_retained_source32(None), None);
        assert_eq!(generator.state, state_before);
        assert_eq!(generator.index, 623);
        assert_eq!(generator.draws_since_reseed, 5120);
    }
    #[test]
    fn second_source_rejects_zero_candidates_from_machine_reference() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[u32::MAX; 5], 32);
        assert!(generator.next_source32(None).is_some());
        assert_eq!(
            generator.next_source32(None),
            Some([
                0x53, 0xf4, 0x2b, 0x9e, 0x7f, 0x92, 0x1f, 0x0e, 0x12, 0xd1, 0x8f, 0xc8, 0x5a, 0x71,
                0x0d, 0x70, 0xa7, 0x6c, 0xe5, 0x21, 0x8e, 0x53, 0x21, 0xfa, 0x4d, 0xe2, 0x18, 0x11,
                0x11, 0x44, 0x4b, 0xaf
            ])
        );
        assert_eq!(generator.index, 17);
        assert_eq!(generator.draws_since_reseed, 17);
    }

    #[test]
    fn filtered_source_rolls_back_if_eight_words_do_not_suffice() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[u32::MAX; 5], 32);
        generator.next_source32(None).unwrap();
        generator.draws_since_reseed = 5113;
        let state_before = generator.state;
        assert_eq!(generator.next_source32(None), None);
        assert_eq!(generator.state, state_before);
        assert_eq!(generator.index, 8);
        assert_eq!(generator.draws_since_reseed, 5113);
        assert!(generator.next_source32(Some((&[0; 5], 0))).is_some());
        assert_eq!(generator.index, 1);
        assert_eq!(generator.draws_since_reseed, 1);
    }

    #[test]
    fn fresh_pair_contains_the_native_copied_span() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        let pair = generator.next_start_source_pair(None).unwrap();
        assert_eq!(
            pair[1],
            [
                0x26, 0x4e, 0x45, 0x3a, 0x28, 0x1c, 0xff, 0xf8, 0xbf, 0x54, 0x12, 0xd2, 0xc6, 0x30,
                0xae, 0x68, 0xe5, 0x44, 0xd3, 0xfc, 0xa4, 0x70, 0x08, 0xe1, 0x98, 0xa6, 0x95, 0xba,
                0xad, 0xe7, 0xf2, 0x77
            ]
        );
        assert!(pair.iter().flatten().all(|byte| *byte != 0));
        assert_eq!(generator.index, 16);
    }

    #[test]
    fn source_pair_failure_does_not_commit_first_span() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[u32::MAX; 5], 32);
        generator.draws_since_reseed = 5105;
        let before = generator.state;
        assert_eq!(generator.next_start_source_pair(None), None);
        assert_eq!(generator.state, before);
        assert_eq!(generator.index, 0);
        assert_eq!(generator.draws_since_reseed, 5105);
        assert!(generator
            .next_start_source_pair(Some((&[0; 5], 0)))
            .is_some());
        assert_eq!(generator.draws_since_reseed, 1);
    }

    #[test]
    fn random20_pair_matches_fresh_machine_path_with_rejection() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.next_start_source_pair(None).unwrap();
        assert_eq!(
            generator.next_start_random20_pair(None),
            Some([
                [
                    0x18, 0x35, 0x84, 0xdc, 0xc8, 0x27, 0x39, 0xf9, 0x43, 0x85, 0xd7, 0x53, 0x7c,
                    0x02, 0x1e, 0xcb, 0x46, 0x47, 0xa9, 0xec,
                ],
                [
                    0x83, 0xa6, 0x07, 0x4e, 0x40, 0x3f, 0x82, 0xe6, 0x22, 0xa0, 0xcd, 0xb0, 0x66,
                    0x4a, 0xd5, 0x92, 0x37, 0x44, 0x40, 0xb3,
                ],
            ])
        );
        assert_eq!(generator.index, 27);
        assert_eq!(generator.draws_since_reseed, 27);
    }

    #[test]
    fn random20_pair_rolls_back_when_rejection_requires_reseed() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.next_start_source_pair(None).unwrap();
        generator.draws_since_reseed = 5111;
        let before = generator.state;
        assert_eq!(generator.next_start_random20_pair(None), None);
        assert_eq!(generator.state, before);
        assert_eq!(generator.index, 16);
        assert_eq!(generator.draws_since_reseed, 5111);
        let output = generator
            .next_start_random20_pair(Some((&[0; 5], 0)))
            .unwrap();
        assert!(output.iter().flatten().all(|byte| *byte != 0));
        assert_eq!(generator.index, 1);
        assert_eq!(generator.draws_since_reseed, 1);
    }

    #[test]
    fn complete_random_material_rolls_back_after_partial_span_generation() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.draws_since_reseed = 5095;
        let before = generator.clone();
        assert_eq!(generator.next_start_source_material(None), None);
        assert_eq!(generator.state, before.state);
        assert_eq!(generator.index, before.index);
        assert_eq!(generator.draws_since_reseed, before.draws_since_reseed);
        assert!(generator
            .next_start_source_material(Some((&[0; 5], 0)))
            .is_some());
        assert_eq!(generator.index, 1);
        assert_eq!(generator.draws_since_reseed, 1);
    }

    #[test]
    fn complete_working_input_preserves_generator_on_missing_entropy() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[0; 5], 0);
        generator.draws_since_reseed = 5095;
        let before = generator.clone();
        assert_eq!(
            super::super::prepare_adi_provisioning_start_working_input(
                &mut generator,
                &[b'0'; 16],
                u64::MAX,
                1,
                None,
            ),
            None
        );
        assert_eq!(generator.state, before.state);
        assert_eq!(generator.index, before.index);
        assert_eq!(generator.draws_since_reseed, before.draws_since_reseed);
    }

    #[test]
    fn client_sources_match_native_separate_spans_and_filtered_word_tail() {
        for (entropy, expected, words) in [
            (
                [0; 5],
                [
                    [
                        0xeb, 0x3e, 0xdb, 0xf1, 0xf8, 0xae, 0xb0, 0x8b, 0xd4, 0x4c, 0x71, 0xbc,
                        0x12, 0xd3, 0x43, 0x82,
                    ],
                    [
                        0xc8, 0xc3, 0x65, 0xa7, 0xf1, 0x3f, 0x1e, 0x5e, 0xa5, 0x4f, 0x20, 0x09,
                        0x08, 0xe7, 0x47, 0x49,
                    ],
                ],
                8,
            ),
            (
                [9, 0, 0, 0, 0],
                [
                    [
                        0x7a, 0x6b, 0xe7, 0xb5, 0x61, 0xb2, 0x93, 0x8f, 0x9c, 0x6d, 0x2d, 0x5a,
                        0x25, 0xd8, 0xc9, 0xc6,
                    ],
                    [
                        0x34, 0x27, 0xf5, 0x67, 0x53, 0x84, 0x80, 0x10, 0x66, 0x69, 0x7d, 0x58,
                        0xaa, 0x80, 0xb8, 0x46,
                    ],
                ],
                9,
            ),
        ] {
            let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&entropy, 0);
            generator.next_start_source_material(None).unwrap();
            let before = generator.draws_since_reseed;
            assert_eq!(generator.next_start_client_sources(None), Some(expected));
            assert_eq!(generator.draws_since_reseed, before + words);
        }
    }

    #[test]
    fn combined_session_sources_preserve_span_boundaries_and_reseed_once() {
        for seed in [[0; 5], [9, 0, 0, 0, 0]] {
            let mut combined = AdiProvisioningRandomGenerator::from_entropy_words(&seed, 0);
            let mut separate = combined.clone();
            let (sources, random20) = separate.next_start_source_material(None).unwrap();
            let random16 = separate.next_start_client_sources(None).unwrap();
            assert_eq!(
                combined.next_start_session_source_material(None),
                Some((sources, random20, random16))
            );
            assert_eq!(combined.state, separate.state);
            assert_eq!(combined.index, separate.index);
            assert_eq!(combined.draws_since_reseed, separate.draws_since_reseed);
        }
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[9, 0, 0, 0, 0], 0);
        generator.draws_since_reseed = 5087;
        let before = generator.clone();
        assert!(generator.next_start_session_source_material(None).is_none());
        assert_eq!(generator.state, before.state);
        assert_eq!(generator.index, before.index);
        assert_eq!(generator.draws_since_reseed, before.draws_since_reseed);
        assert!(generator
            .next_start_session_source_material(Some((&[0; 5], 0)))
            .is_some());
        assert_eq!(generator.index, 1);
        assert_eq!(generator.draws_since_reseed, 1);
    }

    #[test]
    fn filtered_client_sources_require_fresh_entropy_atomically() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[9, 0, 0, 0, 0], 0);
        generator.next_start_source_material(None).unwrap();
        generator.draws_since_reseed = 5113;
        let before = generator.clone();
        assert_eq!(generator.next_start_client_sources(None), None);
        assert_eq!(generator.state, before.state);
        assert_eq!(generator.index, before.index);
        assert_eq!(generator.draws_since_reseed, before.draws_since_reseed);
        assert!(generator
            .next_start_client_sources(Some((&[0; 5], 0)))
            .is_some());
        assert_eq!(generator.index, 1);
        assert_eq!(generator.draws_since_reseed, 1);
    }
    #[test]
    fn initial_storage_prefix_reseed_is_atomic() {
        let mut generator = AdiProvisioningRandomGenerator::from_entropy_words(&[9, 0, 0, 0, 0], 0);
        generator.draws_since_reseed = 5120;
        let before = generator.clone();
        assert!(generator.next_initial_storage_prefix(None).is_none());
        assert_eq!(generator.state, before.state);
        assert_eq!(generator.index, before.index);
        assert_eq!(generator.draws_since_reseed, before.draws_since_reseed);
        let prefix = generator
            .next_initial_storage_prefix(Some((&[0; 5], 0)))
            .unwrap();
        let count = u32::from_be_bytes(prefix[4..8].try_into().unwrap()) as usize;
        assert!((16..40).contains(&count));
        assert_eq!(prefix.len(), 8 + count + 16);
        assert_eq!(&prefix[..4], &1u32.to_be_bytes());
        assert!(prefix[8..].iter().all(|byte| *byte != 0));
        assert!(generator.draws_since_reseed < 20);
    }
}
