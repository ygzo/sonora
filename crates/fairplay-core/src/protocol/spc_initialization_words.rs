//! Explicit consumer of the existing source for the initialization-word bank.
//!
//! This does not acquire entropy or choose when initialization runs. The native
//! initialized route consumes 128 outputs before its loop finishes. Complete
//! cold initialization and SPC record policy remain separate responsibilities.
use super::SpcWordPool;
use std::fmt;

// Compiled scalar multipliers/codecs, reduced with independent original-code
// and Z3 checks. No captured budget values are stored here.
const GAP_CHAIN: [[u32; 4]; 16] = [
    [0x707516d7, 0x75905842, 0x5d23116f, 0x446ae44b],
    [0x1385563d, 0xfff2afa4, 0x27cae245, 0x7e36e557],
    [0x3ee9688f, 0x08afe1d9, 0x69694997, 0x73a11712],
    [0x01ddea0b, 0xd92fd428, 0x37acdb4d, 0xf7d6ab55],
    [0x0f4df771, 0xacae9f30, 0x016fdbc9, 0x874b02aa],
    [0x51e34095, 0x75be8021, 0x7ea4305f, 0xe4234537],
    [0x3d8a4c99, 0x34417cc4, 0x17d7a25b, 0x8b03fa1f],
    [0x55069d6f, 0x8c0fa101, 0x4c299abb, 0x762ab67f],
    [0x6b9f4f95, 0x451d85b7, 0x4dc5df11, 0xe36f9ec9],
    [0x477c6c1d, 0x1e78888a, 0x56a85c5d, 0xf982add6],
    [0x1663e373, 0x3c3e76ec, 0x3c244d69, 0x72dfc1cd],
    [0x1f2db3a9, 0xbb5deeda, 0x082046e3, 0x6286d746],
    [0x17d6ee03, 0xcdcab61b, 0x7ac4cc2f, 0x952f45ec],
    [0x527aa7b9, 0xbcec88d3, 0x3b5ffe35, 0x5d716451],
    [0x4f433161, 0xc2cad0ca, 0x666bdf0b, 0x6e080b30],
    [0x757fdcb7, 0x489e9b1f, 0x08eacf2d, 0],
];

pub struct SpcInitializationWords {
    words: [u32; 128],
}

impl SpcInitializationWords {
    /// Consume 128 source outputs in the initialization consumer's word basis.
    /// Call explicitly when constructing this state; request preparation does
    /// not silently consume or recreate it.
    pub fn generate(source: &mut SpcWordPool) -> Self {
        let words = std::array::from_fn(|_| source.next_stored_word() ^ 0x75757575);
        Self { words }
    }

    pub fn words(&self) -> &[u32; 128] {
        &self.words
    }

    /// Shared input to the observed first-segment initializer and first-gap
    /// selector. It is generated, never a fixed account or snapshot value.
    pub fn record_initializer_salt(&self) -> u32 {
        self.words[21]
    }

    /// First opaque gap's total 16-byte blocks, including its record headers.
    /// Zero means omitted. Results 2..24 leave room for a positive record body.
    /// Complete record selection and placement remain separate policy.
    pub fn first_opaque_gap_total_blocks(&self) -> u32 {
        self.first_segment_opaque_gap_total_blocks()[0]
    }

    /// First tail opaque gap's total 16-byte blocks, including headers.
    /// Uses initialized word50 without consuming more source words. Zero
    /// omits the gap; the remaining tail layout is separate policy.
    pub fn tail_first_opaque_gap_total_blocks(&self) -> u32 {
        self.tail_opaque_gap_total_blocks()[0]
    }

    /// Three tail gap budgets, each including all generated record headers.
    /// Placement follows each of the three known records in the observed route.
    pub fn tail_opaque_gap_total_blocks(&self) -> [u32; 3] {
        self.tail_layout_blocks().0
    }

    /// Positive padding blocks beyond floor(declared_length/16) for each
    /// of the three known tail records. The middle record has112 declared bytes.
    pub fn tail_known_record_padding_blocks(&self) -> [u32; 3] {
        self.tail_layout_blocks().1
    }

    fn tail_layout_blocks(&self) -> ([u32; 3], [u32; 3]) {
        let parameters = [
            [0x674ff191, 0x5da8455c, 0x46ac7e5f, 0xd1bfb515],
            [0x54b9c6fb, 0x809a06df, 0x3960161f, 0x25007bcb],
            [0x757a92a3, 0x513d28f1, 0x304dc8a9, 0],
        ];
        let mut word = self.words[50] ^ 0x67b710d6;
        let mut gaps = [0; 3];
        let mut padding = [0; 3];
        for (i, [first_multiplier, middle_xor, second_multiplier, next_xor]) in
            parameters.into_iter().enumerate()
        {
            let first = word.wrapping_mul(first_multiplier);
            padding[i] = first % 12 + 1;
            let mixed = (first ^ middle_xor).wrapping_mul(second_multiplier);
            let remainder = mixed % 25;
            gaps[i] = if remainder < 2 { 0 } else { remainder };
            word = mixed ^ next_xor;
        }
        (gaps, padding)
    }

    /// Generate the16 potential gap sizes in observed first-segment record
    /// order. Each includes its headers; zero omits that gap. Record ordering,
    /// coordinate lifecycle and the tail segment remain separate construction
    /// policy. This consumes no further source words.
    pub fn first_segment_opaque_gap_total_blocks(&self) -> [u32; 16] {
        self.first_segment_layout_blocks().0
    }

    /// Positive padding blocks beyond floor(declared_length/16) for each
    /// known record in the observed first segment. Even a block-aligned
    /// declared body retains one padding block. Complete tag/body policy
    /// remains separate; these values do not include the record headers.
    pub fn first_segment_known_record_padding_blocks(&self) -> [u32; 16] {
        self.first_segment_layout_blocks().1
    }

    fn first_segment_layout_blocks(&self) -> ([u32; 16], [u32; 16]) {
        // Stored selector XOR4F0E5E79 followed by scalar XOR9102D7A2.
        let mut word = self.record_initializer_salt() ^ 0xde0c89db;
        let mut padding = [0; 16];
        let gaps = std::array::from_fn(|i| {
            let [first_multiplier, middle_xor, second_multiplier, next_xor] = GAP_CHAIN[i];
            let first = word.wrapping_mul(first_multiplier);
            padding[i] = first % 12 + 1;
            let mixed = (first ^ middle_xor).wrapping_mul(second_multiplier);
            word = mixed ^ next_xor;
            match mixed % 25 {
                0 | 1 => 0,
                blocks => blocks,
            }
        });
        (gaps, padding)
    }
}

impl fmt::Debug for SpcInitializationWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcInitializationWords([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SpcColdInputs;

    #[test]
    fn initialization_bank_and_following_movie_id_match_independent_models() {
        let fixture = include_bytes!("fixtures/spc_initialization_words_synthetic.bin");
        assert_eq!(fixture.len(), 32 * 684);
        for row in fixture.chunks_exact(684) {
            let input: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: input[0],
                working: input[1..5].try_into().unwrap(),
                feedback: input[5..9].try_into().unwrap(),
            });
            let bank = SpcInitializationWords::generate(&mut source);
            for (actual, expected) in bank.words().iter().zip(row[36..548].chunks_exact(4)) {
                assert_eq!(*actual, u32::from_le_bytes(expected.try_into().unwrap()));
            }
            assert_eq!(bank.record_initializer_salt(), bank.words()[21]);
            assert_eq!(
                bank.first_opaque_gap_total_blocks(),
                u32::from_le_bytes(row[548..552].try_into().unwrap())
            );
            let gaps = bank.first_segment_opaque_gap_total_blocks();
            for (actual, expected) in gaps.iter().zip(row[548..612].chunks_exact(4)) {
                assert_eq!(*actual, u32::from_le_bytes(expected.try_into().unwrap()));
                assert!(*actual == 0 || (2..=24).contains(actual));
            }
            for (actual, expected) in bank
                .first_segment_known_record_padding_blocks()
                .iter()
                .zip(row[612..676].chunks_exact(4))
            {
                assert_eq!(*actual, u32::from_le_bytes(expected.try_into().unwrap()));
                assert!((1..=12).contains(actual));
            }
            assert_eq!(source.next_movie_id().to_be_bytes(), row[676..684]);
        }
    }

    #[test]
    fn tail_initial_gap_matches_independent_original_instruction_vectors() {
        let fixture = include_bytes!("fixtures/spc_tail_initial_gap_synthetic.bin");
        assert_eq!(fixture.len(), 1087 * 8);
        for row in fixture.chunks_exact(8) {
            let mut words = [0; 128];
            words[50] = u32::from_le_bytes(row[..4].try_into().unwrap());
            let bank = SpcInitializationWords { words };
            let expected = u32::from_le_bytes(row[4..].try_into().unwrap());
            assert_eq!(bank.tail_first_opaque_gap_total_blocks(), expected);
        }
    }

    #[test]
    fn complete_tail_layout_matches_independent_original_instruction_vectors() {
        let fixture = include_bytes!("fixtures/spc_tail_layout_synthetic.bin");
        assert_eq!(fixture.len(), 1087 * 28);
        for row in fixture.chunks_exact(28) {
            let expected: Vec<u32> = row
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut words = [0; 128];
            words[50] = expected[0];
            let bank = SpcInitializationWords { words };
            assert_eq!(
                bank.tail_opaque_gap_total_blocks().as_slice(),
                &expected[1..4]
            );
            assert_eq!(
                bank.tail_known_record_padding_blocks().as_slice(),
                &expected[4..7]
            );
        }
    }

    #[test]
    fn initialization_word_debug_redacts_material() {
        let bank = SpcInitializationWords {
            words: [0x12345678; 128],
        };
        assert_eq!(format!("{bank:?}"), "SpcInitializationWords([redacted])");
    }
}
