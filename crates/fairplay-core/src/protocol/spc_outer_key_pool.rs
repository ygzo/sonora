//! Complete source pool feeding the observed outer-key input transform.
use super::SpcWordPool;
use std::fmt;

/// Own the complete479-byte nonzero pool, including its selector and tail.
///
/// The selected16 bytes feed the outer-key transform's initial copy. They
/// remain in the generator-byte domain. With `protocol-forward-kernel`,
/// [`Self::derive_outer_key`] transforms them into the logical envelope key.
pub struct SpcOuterKeyPool([u8; 479]);

impl SpcOuterKeyPool {
    /// Consume one complete source call from the caller's coherent word stream.
    /// Entropy acquisition and call order remain external.
    pub fn generate(words: &mut SpcWordPool) -> Self {
        let mut bytes = [0; 479];
        words.fill_nonzero_reverse(&mut bytes);
        Self(bytes)
    }

    pub fn from_logical_bytes(bytes: [u8; 479]) -> Self {
        Self(bytes)
    }

    pub fn expose_bytes(&self) -> &[u8; 479] {
        &self.0
    }

    pub fn selected_material(&self) -> &[u8; 16] {
        let offset = (4 * usize::from(self.0[392])) % 400;
        self.0[offset..offset + 16]
            .try_into()
            .expect("bounded outer-key input")
    }

    /// Derive the logical outer-envelope key using the recovered native unit.
    /// Fresh entropy and full SPC construction/authorization remain external.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_outer_key(&self) -> Result<[u8; 16], super::Error> {
        super::forward::derive_spc_outer_key(self.selected_material())
    }
}

impl fmt::Debug for SpcOuterKeyPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcOuterKeyPool([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SpcColdInputs;

    #[cfg(feature = "protocol-forward-kernel")]
    fn verify_outer_key_vectors() {
        let fixtures = include_bytes!("fixtures/spc_outer_key_transform_synthetic.bin");
        assert_eq!(fixtures.len(), 32 * 32);
        for (index, row) in fixtures.chunks_exact(32).enumerate() {
            let material: &[u8; 16] = row[..16].try_into().unwrap();
            let expected: &[u8; 16] = row[16..].try_into().unwrap();
            assert_eq!(
                &super::super::forward::derive_spc_outer_key(material).unwrap(),
                expected
            );
            let mut bytes = [0x5b; 479];
            bytes[392] = (index + 1) as u8;
            let offset = 4 * (index + 1);
            bytes[offset..offset + 16].copy_from_slice(material);
            let pool = SpcOuterKeyPool::from_logical_bytes(bytes);
            assert_eq!(pool.selected_material(), material);
            assert_eq!(&pool.derive_outer_key().unwrap(), expected);
        }
    }

    #[cfg(feature = "protocol-forward-kernel")]
    #[test]
    fn owned_pool_derives_outer_keys_matching_original_x86() {
        verify_outer_key_vectors();
    }

    #[cfg(feature = "protocol-forward-kernel")]
    #[test]
    fn concurrent_outer_key_calls_keep_owned_state_separate() {
        let threads: Vec<_> = (0..4)
            .map(|_| std::thread::spawn(verify_outer_key_vectors))
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
    }

    #[test]
    fn complete_pool_selection_and_next_word_match_independent_model() {
        let fixtures = include_bytes!("fixtures/spc_outer_key_pool_synthetic.bin");
        assert_eq!(fixtures.len(), 32 * 535);
        for row in fixtures.chunks_exact(535) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let pool = SpcOuterKeyPool::generate(&mut source);
            assert_eq!(pool.expose_bytes().as_slice(), &row[36..515]);
            assert!(pool.expose_bytes().iter().all(|&byte| byte != 0));
            assert_eq!(pool.selected_material().as_slice(), &row[515..531]);
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(row[531..535].try_into().unwrap())
            );
            assert_eq!(format!("{pool:?}"), "SpcOuterKeyPool([redacted])");
        }
    }

    #[test]
    fn all_selector_bytes_choose_the_verified_bounded_input() {
        for selector in 0..=255u8 {
            let mut bytes = std::array::from_fn(|i| (29 * i + 3) as u8);
            bytes[392] = selector;
            let pool = SpcOuterKeyPool::from_logical_bytes(bytes);
            let offset = (4 * usize::from(selector)) % 400;
            assert_eq!(pool.selected_material(), &bytes[offset..offset + 16]);
        }
    }
}
