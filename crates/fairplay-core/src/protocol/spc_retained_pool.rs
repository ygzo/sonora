//! Owned retained selector pool, constructed with the observed filler contract.
use super::SpcWordPool;
use std::fmt;

/// The complete53-byte pool at retained-object offset0x11c in the native path.
///
/// A byte5 modulo23 selector chooses a sixteen-byte window. The selector's
/// domain is not the pool's allocation length. No runtime address is retained.
/// This field is protocol state, not an authenticated context or a payload key.
pub struct CkcRetainedPool([u8; 53]);

impl CkcRetainedPool {
    /// Consume one53-byte nonzero reverse-fill call from the owned word source.
    /// Entropy acquisition, cold inputs and the caller's consumption order are
    /// outside this operation; this does not claim fresh service acceptance.
    pub fn generate(words: &mut SpcWordPool) -> Self {
        let mut bytes = [0; 53];
        words.fill_nonzero_reverse(&mut bytes);
        Self(bytes)
    }

    /// Own a logical pool supplied by its producer, with no pointer decoding.
    pub fn from_logical_bytes(bytes: [u8; 53]) -> Self {
        Self(bytes)
    }

    /// Explicitly expose the full retained field, including unselected bytes.
    pub fn expose_bytes(&self) -> &[u8; 53] {
        &self.0
    }

    /// Derive the logical AR_SEED while preserving the complete matching pool.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_ar_seed(&self) -> Result<[u8; 16], super::Error> {
        super::forward::derive_spc_ar_seed(self.selected_window())
    }

    /// Select the exact window consumed by the retained-record primitive.
    pub fn selected_window(&self) -> &[u8; 16] {
        let offset = usize::from(self.0[5]) % 23;
        self.0[offset..offset + 16]
            .try_into()
            .expect("bounded retained window")
    }
}

impl fmt::Debug for CkcRetainedPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CkcRetainedPool([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SpcColdInputs;

    #[test]
    fn fresh_pool_call_selection_and_next_word_match_independent_model() {
        let fixtures = include_bytes!("fixtures/spc_retained_pool_synthetic.bin");
        assert_eq!(fixtures.len(), 32 * 109);
        for record in fixtures.chunks_exact(109) {
            let words: Vec<u32> = record[..36]
                .chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let pool = CkcRetainedPool::generate(&mut source);
            assert_eq!(pool.expose_bytes().as_slice(), &record[36..89]);
            assert!(pool.expose_bytes().iter().all(|&byte| byte != 0));
            assert_eq!(pool.selected_window().as_slice(), &record[89..105]);
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(record[105..109].try_into().unwrap())
            );
            assert_eq!(format!("{pool:?}"), "CkcRetainedPool([redacted])");
        }
    }

    #[test]
    fn all_selector_bytes_select_the_bounded_native_window() {
        for selector in 0..=255u8 {
            let mut bytes = std::array::from_fn(|i| (3 * i + 1) as u8);
            bytes[5] = selector;
            let pool = CkcRetainedPool::from_logical_bytes(bytes);
            let offset = usize::from(selector) % 23;
            assert_eq!(pool.selected_window(), &bytes[offset..offset + 16]);
        }
    }
}
