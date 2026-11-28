//! Address-independent layout of two SAP signing word tables.
//! The caller supplies the logical source words; their producer is separate.

use std::fmt;

const SOURCE_MODULUS: u64 = 0xfffffffb;

fn next_source_state(state: u64) -> u64 {
    (state * state + 1) % SOURCE_MODULUS
}

/// The 256 logical fillers consumed by source-word construction.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSourceFillers([u32; 256]);

impl SapSourceFillers {
    /// Explicitly borrow the filler words in generation order.
    pub fn expose(&self) -> &[u32; 256] {
        &self.0
    }
}

impl fmt::Debug for SapSourceFillers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSourceFillers([redacted])")
    }
}

fn next_filler_state(state: u64, pool: &[u8; 576]) -> u64 {
    let numerator = ((state >> 4) ^ 6)
        .wrapping_mul(17)
        .wrapping_add(((state & 15) ^ 3) * 3)
        .wrapping_add(176);
    let index = (numerator % 576) as usize;
    let word = u32::from_le_bytes([
        pool[index],
        pool[(index + 1) % 576],
        pool[(index + 2) % 576],
        pool[(index + 3) % 576],
    ]);
    (word as i32 as i64) as u64
}

/// Generate all source fillers from a logical pool and the first filler.
///
/// The initial state zero-extends the first u32. Later states sign-extend each
/// selected little-endian word before the next pool-index calculation. The
/// numerator wraps at 64 bits and the four-byte pool read wraps at 576 bytes.
/// This does not create the logical pool or complete SAP signing.
pub fn derive_sap_source_fillers(pool: &[u8; 576], first_filler: u32) -> SapSourceFillers {
    let mut state = first_filler as u64;
    let mut fillers = [0; 256];
    for (index, filler) in fillers.iter_mut().enumerate() {
        *filler = state as u32;
        if index != 255 {
            state = next_filler_state(state, pool);
        }
    }
    SapSourceFillers(fillers)
}

/// Source-word mask, basis and first filler generated from one logical state.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSourceParameters {
    mask: u32,
    basis: SapSourceBasis,
    first_filler: u32,
}

impl SapSourceParameters {
    /// Explicitly expose the mask, generated basis and first filler word.
    pub fn expose(&self) -> (u32, &SapSourceBasis, u32) {
        (self.mask, &self.basis, self.first_filler)
    }
}

impl fmt::Debug for SapSourceParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSourceParameters([redacted])")
    }
}

/// Derive the source-word parameters from any caller-supplied u32 seed.
///
/// States 0 through 3 select one mask bit in each successive byte. States
/// 4 through 11 supply the columns, state 12 the origin and state 13 the first
/// filler. Each advance squares the state, adds one and reduces modulo
/// 0xFFFFFFFB. This does not obtain the initial seed or the other 255 fillers.
pub fn derive_sap_source_parameters(seed: u32) -> SapSourceParameters {
    let mut state = seed as u64;
    let mut mask = 0;
    for group in 0..4 {
        if group != 0 {
            state = next_source_state(state);
        }
        mask |= 1u32 << (8 * group + (state & 7) as u32);
    }
    let basis = source_basis(state);
    let first_filler = next_source_state(basis.origin as u64) as u32;
    SapSourceParameters {
        mask,
        basis,
        first_filler,
    }
}

/// Derive the source parameters from the 576 logical retained pool bytes.
///
/// The seed is the big-endian word formed by XORing byte pairs at
/// EA/FA, E4/F4, ED/FD and E6/F6. Runtime address masks must already be
/// removed. This function does not create the retained pool or produce the
/// remaining filler sequence. Every assembled u32 seed is accepted.
pub fn derive_sap_source_parameters_from_pool(pool: &[u8; 576]) -> SapSourceParameters {
    let seed = u32::from_be_bytes([
        pool[0xea] ^ pool[0xfa],
        pool[0xe4] ^ pool[0xf4],
        pool[0xed] ^ pool[0xfd],
        pool[0xe6] ^ pool[0xf6],
    ]);
    derive_sap_source_parameters(seed)
}

/// Eight generated columns and the following origin word.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSourceBasis {
    columns: [u32; 8],
    origin: u32,
}

impl SapSourceBasis {
    /// Explicitly expose the columns and origin; the origin is the last state.
    pub fn expose(&self) -> (&[u32; 8], u32) {
        (&self.columns, self.origin)
    }
}

impl fmt::Debug for SapSourceBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSourceBasis([redacted])")
    }
}

/// Derive the source-word basis from an explicit generator state below
/// 0xFFFFFFFB. Each draw computes `(state * state + 1) mod 0xFFFFFFFB`.
/// Eight draws supply the columns and the ninth supplies the origin.
///
/// This recovers one parameter-generation stage. It does not obtain the seed,
/// choose the filler mask, or claim cryptographic randomness for the recurrence.
pub fn derive_sap_source_basis(seed: u32) -> Option<SapSourceBasis> {
    if seed as u64 >= SOURCE_MODULUS {
        return None;
    }
    Some(source_basis(seed as u64))
}

fn source_basis(mut state: u64) -> SapSourceBasis {
    let mut columns = [0; 8];
    for column in &mut columns {
        state = next_source_state(state);
        *column = state as u32;
    }
    state = next_source_state(state);
    SapSourceBasis {
        columns,
        origin: state as u32,
    }
}

/// Caller-owned source words for the SAP signing table constructor.
#[derive(Clone, PartialEq, Eq)]
pub struct SapSourceWords([u32; 256]);

impl SapSourceWords {
    /// Explicitly borrow the source words in their logical index order.
    pub fn expose(&self) -> &[u32; 256] {
        &self.0
    }
}

impl fmt::Debug for SapSourceWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapSourceWords([redacted])")
    }
}

/// Build the 256 source words from explicit logical operands.
///
/// Each word combines its masked filler with the origin and the columns
/// selected by its eight index bits. This implements the recovered source-word
/// fill stage. It does not choose protocol-valid operands or recover their
/// upstream producers; callers must supply those inputs explicitly.
pub fn build_sap_source_words(
    fillers: &[u32; 256],
    mask: u32,
    origin: u32,
    columns: &[u32; 8],
) -> SapSourceWords {
    let mut source = [0; 256];
    for (i, (result, filler)) in source.iter_mut().zip(fillers).enumerate() {
        *result = (filler & mask) ^ origin;
        for (bit, column) in columns.iter().enumerate() {
            let selected = 0u32.wrapping_sub(((i >> bit) & 1) as u32);
            *result ^= column & selected;
        }
    }
    SapSourceWords(source)
}

/// Two encoded lookup tables, each containing 256 words.
#[derive(Clone, PartialEq, Eq)]
pub struct SapWordTables {
    first: [u32; 256],
    second: [u32; 256],
}

impl SapWordTables {
    /// Explicitly borrow the first and second encoded tables in lookup order.
    pub fn expose(&self) -> (&[u32; 256], &[u32; 256]) {
        (&self.first, &self.second)
    }
}

impl fmt::Debug for SapWordTables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapWordTables([redacted])")
    }
}

fn index(value: u8, columns: &[u8; 8]) -> usize {
    let mut result = 0;
    for (bit, column) in columns.iter().enumerate() {
        let selected = 0u8.wrapping_sub((value >> bit) & 1);
        result ^= column & selected;
    }
    result as usize
}

/// Build the two tables produced by the recovered SAP word-table fill loop.
///
/// Fixed linear index maps and word XORs replace its encoded pointers and
/// immutable index tables. No source word is supplied by a captured snapshot.
/// This constructs one internal table pair; it does not derive the source
/// material, complete SAP setup, or generate a request signature.
pub fn build_sap_word_tables(source: &[u32; 256]) -> SapWordTables {
    const FIRST_COLUMNS: [u8; 8] = [60, 68, 115, 204, 80, 186, 158, 238];
    const SECOND_COLUMNS: [u8; 8] = [159, 114, 225, 59, 221, 49, 36, 143];
    let mut tables = SapWordTables {
        first: [0; 256],
        second: [0; 256],
    };
    for (i, word) in source.iter().enumerate() {
        tables.first[index(i as u8, &FIRST_COLUMNS)] = word ^ 0x442f47c6;
        tables.second[index(i as u8, &SECOND_COLUMNS)] = word ^ 0x4fb4d6a4;
    }
    tables
}

/// Build the encoded signing table pair from a logical retained pool.
///
/// This composes parameter derivation, filler generation, source-word filling
/// and table layout. It does not produce the retained pool, execute the block
/// transform or generate an authenticated request signature.
pub fn build_sap_word_tables_from_pool(pool: &[u8; 576]) -> SapWordTables {
    let parameters = derive_sap_source_parameters_from_pool(pool);
    let (mask, basis, first_filler) = parameters.expose();
    let (columns, origin) = basis.expose();
    let fillers = derive_sap_source_fillers(pool, first_filler);
    let source = build_sap_source_words(fillers.expose(), mask, origin, columns);
    build_sap_word_tables(source.expose())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha1::{Digest, Sha1};

    fn hash(words: &[u32; 256]) -> String {
        let mut digest = Sha1::new();
        for word in words {
            digest.update(word.to_le_bytes());
        }
        format!("{:x}", digest.finalize())
    }

    #[test]
    fn fresh_source_tables_match_original_instruction_vectors() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sap_word_table_fresh_vectors.json"))
                .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 15);
        for case in cases {
            let source: Vec<u32> = case["source"]
                .as_array()
                .unwrap()
                .iter()
                .map(|word| u32::try_from(word.as_u64().unwrap()).unwrap())
                .collect();
            let source: [u32; 256] = source.try_into().unwrap();
            let result = build_sap_word_tables(&source);
            let (first, second) = result.expose();
            assert_eq!(hash(first), case["output_sha1"][0].as_str().unwrap());
            assert_eq!(hash(second), case["output_sha1"][1].as_str().unwrap());
        }
    }

    #[test]
    fn synthetic_source_parameters_match_original_instruction_vectors() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sap_source_word_fresh_vectors.json"))
                .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let words = |name: &str| -> Vec<u32> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|word| u32::try_from(word.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let fillers: [u32; 256] = words("fillers").try_into().unwrap();
            let columns: [u32; 8] = words("columns").try_into().unwrap();
            let source = build_sap_source_words(
                &fillers,
                u32::try_from(case["mask"].as_u64().unwrap()).unwrap(),
                u32::try_from(case["origin"].as_u64().unwrap()).unwrap(),
                &columns,
            );
            assert_eq!(hash(source.expose()), case["source_sha1"].as_str().unwrap());
        }
    }

    #[test]
    fn generated_basis_matches_original_instruction_seed_vectors() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sap_source_basis_fresh_vectors.json"))
                .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 515);
        for case in cases {
            let seed = u32::try_from(case["seed"].as_u64().unwrap()).unwrap();
            let basis = derive_sap_source_basis(seed).unwrap();
            let (columns, origin) = basis.expose();
            let expected: Vec<u32> = case["columns"]
                .as_array()
                .unwrap()
                .iter()
                .map(|word| u32::try_from(word.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(columns.as_slice(), expected.as_slice());
            assert_eq!(origin, case["origin"].as_u64().unwrap() as u32);
        }
    }

    #[test]
    fn basis_seed_must_be_a_reduced_state() {
        for seed in 0xfffffffb..=u32::MAX {
            assert!(derive_sap_source_basis(seed).is_none());
        }
        assert!(derive_sap_source_basis(0xfffffffa).is_some());
    }

    #[test]
    fn generated_source_parameters_match_original_instruction_vectors() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_source_parameter_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 520);
        for case in cases {
            let seed = u32::try_from(case["seed"].as_u64().unwrap()).unwrap();
            let parameters = derive_sap_source_parameters(seed);
            let (mask, basis, first_filler) = parameters.expose();
            let (columns, origin) = basis.expose();
            assert_eq!(mask, case["mask"].as_u64().unwrap() as u32);
            assert_eq!(mask.count_ones(), 4);
            for group in 0..4 {
                assert_eq!(((mask >> (8 * group)) & 255).count_ones(), 1);
            }
            assert_eq!(origin, case["origin"].as_u64().unwrap() as u32);
            assert_eq!(first_filler, case["first_filler"].as_u64().unwrap() as u32);
            for (column, expected) in columns.iter().zip(case["columns"].as_array().unwrap()) {
                assert_eq!(*column, expected.as_u64().unwrap() as u32);
            }
        }
    }

    #[test]
    fn logical_pool_pairs_match_original_instruction_seed_vectors() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_source_seed_pool_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 128);
        for case in cases {
            let mut pool = [0; 576];
            let pairs = [(0xea, 0xfa), (0xe4, 0xf4), (0xed, 0xfd), (0xe6, 0xf6)];
            for ((left, right), bytes) in
                pairs.iter().zip(case["logical_bytes"].as_array().unwrap())
            {
                pool[*left] = u8::try_from(bytes[0].as_u64().unwrap()).unwrap();
                pool[*right] = u8::try_from(bytes[1].as_u64().unwrap()).unwrap();
            }
            let seed = u32::try_from(case["seed"].as_u64().unwrap()).unwrap();
            assert_eq!(
                derive_sap_source_parameters_from_pool(&pool),
                derive_sap_source_parameters(seed)
            );
        }
    }

    #[test]
    fn logical_pool_accepts_top_seed_words_like_original_code() {
        for seed in 0xfffffffb..=u32::MAX {
            let mut pool = [0; 576];
            let bytes = seed.to_be_bytes();
            for (offset, value) in [0xea, 0xe4, 0xed, 0xe6].iter().zip(bytes) {
                pool[*offset] = value;
            }
            let parameters = derive_sap_source_parameters_from_pool(&pool);
            assert_eq!(parameters, derive_sap_source_parameters(seed));
            let (mask, _, _) = parameters.expose();
            assert_eq!(mask & 255, 1 << (seed & 7));
        }
    }

    #[test]
    fn fresh_filler_sequences_match_original_instructions() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_source_filler_fresh_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 2);
        for case in cases {
            let bytes: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
                .collect();
            let pool: [u8; 576] = bytes.try_into().unwrap();
            let first = u32::try_from(case["first_filler"].as_u64().unwrap()).unwrap();
            let actual = derive_sap_source_fillers(&pool, first);
            let expected: Vec<u32> = case["fillers"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| u32::try_from(value.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(actual.expose().as_slice(), expected.as_slice());
        }
    }

    #[test]
    fn filler_state_width_boundaries_match_original_instructions() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sap_source_filler_edge_vectors.json"))
                .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 7);
        for case in cases {
            let bytes: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
                .collect();
            let pool: [u8; 576] = bytes.try_into().unwrap();
            assert_eq!(
                next_filler_state(case["initial_state"].as_u64().unwrap(), &pool),
                case["next_state"].as_u64().unwrap()
            );
        }
    }

    #[test]
    fn debug_redacts_both_tables() {
        let result = build_sap_word_tables(&[0; 256]);
        assert_eq!(format!("{result:?}"), "SapWordTables([redacted])");
        let source = build_sap_source_words(&[0; 256], 0, 0, &[0; 8]);
        assert_eq!(format!("{source:?}"), "SapSourceWords([redacted])");
        let basis = derive_sap_source_basis(0).unwrap();
        assert_eq!(format!("{basis:?}"), "SapSourceBasis([redacted])");
        let parameters = derive_sap_source_parameters(0);
        assert_eq!(format!("{parameters:?}"), "SapSourceParameters([redacted])");
        let fillers = derive_sap_source_fillers(&[0; 576], 0);
        assert_eq!(format!("{fillers:?}"), "SapSourceFillers([redacted])");
    }
}
