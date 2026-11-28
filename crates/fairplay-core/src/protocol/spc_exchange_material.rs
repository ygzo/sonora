//! Owned logical source material shared by SPC and later CKC processing.
use super::spc_prefix_profile::{derive_sk_r1_prefix, SkR1PrefixProfile};
use super::Error;
use std::fmt;

/// Complete retained source pool produced by one187-byte nonzero fill call.
///
/// Selection needs at most183 bytes, but shortening generation changes the
/// source stream. Preserve the complete native call, including its unused tail.
/// Cold inputs, entropy, reseeding and global call order remain caller-owned.
pub struct SpcExchangePool([u8; 187]);

impl SpcExchangePool {
    pub fn generate(words: &mut super::SpcWordPool) -> Self {
        let mut bytes = [0; 187];
        words.fill_nonzero_reverse(&mut bytes);
        Self(bytes)
    }

    pub fn from_logical_bytes(bytes: [u8; 187]) -> Self {
        Self(bytes)
    }

    pub fn expose_bytes(&self) -> &[u8; 187] {
        &self.0
    }

    /// Copy the selected64 bytes into the owner used by SPC and CKC operations.
    pub fn select_material(&self) -> SpcExchangeMaterial {
        SpcExchangeMaterial::from_pool(&self.0).expect("complete exchange pool")
    }
}

impl fmt::Debug for SpcExchangePool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcExchangePool([redacted])")
    }
}

/// Select the observed64-byte retained window from a caller-owned record pool.
/// The selector is record[99] modulo120. No opaque native handle or address is
/// interpreted here. Source pool construction and entropy remain caller-owned.
pub fn select_exchange_material(pool: &[u8]) -> Result<&[u8; 64], Error> {
    let selector = *pool
        .get(99)
        .ok_or(Error::Truncated("exchange material selector"))?;
    let offset = usize::from(selector) % 120;
    pool.get(offset..offset + 64)
        .ok_or(Error::Truncated("selected exchange material"))?
        .try_into()
        .map_err(|_| Error::InvalidLength("selected exchange material"))
}

/// Owned selected material retained across an SPC/CKC exchange.
///
/// This preserves the complete selected64-byte span, rather than an address,
/// native registry handle, temporary stack representation or just its16-byte
/// prefix. It does not implement full exchange validation, CKC authentication,
/// context registration or sample decryption. No native profile is bundled.
pub struct SpcExchangeMaterial([u8; 64]);

impl SpcExchangeMaterial {
    /// Select and copy the logical window so the source pool can be discarded.
    pub fn from_pool(pool: &[u8]) -> Result<Self, Error> {
        Ok(Self(*select_exchange_material(pool)?))
    }

    /// Retain an already selected logical span supplied by its owner.
    pub fn from_selected(selected: [u8; 64]) -> Self {
        Self(selected)
    }

    /// Explicitly expose the selected bytes for subsequent protocol operations.
    pub fn expose_bytes(&self) -> &[u8; 64] {
        &self.0
    }

    /// Process this retained source without replacing or shortening its owner.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn process_native(&self) -> Result<[u8; 64], Error> {
        super::forward::process_spc_selected_material(&self.0)
    }

    /// Encrypt the complete SK_R1 body while preserving matching source/R1 owners.
    /// The logical IV and all fields must be supplied from the same exchange.
    #[cfg(feature = "protocol-forward-kernel")]
    #[allow(clippy::too_many_arguments)]
    pub fn encrypt_native_sk_r1(
        &self,
        modulus: &[u8; 256],
        certificate_suffix: &[u8; 32],
        r1: &super::RetainedR1,
        r2: &[u8; 21],
        integrity: &[u8; 16],
        identifier: &[u8; 20],
        iv: &[u8; 16],
    ) -> Result<[u8; 112], Error> {
        let mut processed = self.process_native()?;
        let inputs = super::forward::SpcPrefixMaterialInputs {
            modulus,
            certificate_suffix,
            r1_prefix: r1.protocol_bytes(),
            r2_prefix: r2,
            integrity,
            identifier,
            processed_working: processed[..16].try_into().expect("fixed working prefix"),
        };
        let result = super::forward::encrypt_spc_sk_r1(&inputs, iv);
        processed.fill(0);
        result
    }

    /// Derive the first16 logical SK_R1 bytes from this retained source.
    ///
    /// R1, R2, integrity and identifier must belong to the same exchange. This
    /// method applies source processing before taking its working16 prefix;
    /// passing the raw source prefix to the lower-level producer is incorrect.
    /// It retains all64 original source bytes and all48 bytes in the R1 owner.
    /// This is not complete SPC construction or authenticated CKC processing.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn derive_native_prefix(
        &self,
        modulus: &[u8; 256],
        certificate_suffix: &[u8; 32],
        r1: &super::RetainedR1,
        r2: &[u8; 21],
        integrity: &[u8; 16],
        identifier: &[u8; 20],
    ) -> Result<[u8; 16], Error> {
        let mut processed = self.process_native()?;
        let inputs = super::forward::SpcPrefixMaterialInputs {
            modulus,
            certificate_suffix,
            r1_prefix: r1.protocol_bytes(),
            r2_prefix: r2,
            integrity,
            identifier,
            processed_working: processed[..16].try_into().expect("fixed working prefix"),
        };
        let result = super::forward::derive_spc_sk_r1_prefix(&inputs);
        processed.fill(0);
        result
    }

    /// Produce the first16 SK_R1 bytes without discarding the remaining material.
    /// The logical profile and its independent construction remain caller-owned.
    pub fn derive_prefix(&self, profile: &SkR1PrefixProfile<'_>) -> [u8; 16] {
        derive_sk_r1_prefix(self.0[..16].try_into().expect("fixed prefix"), profile)
    }

    /// Decrypt the observed wrapped16-byte CKC key block into a candidate.
    ///
    /// The key derivation reuses the selected-material prefix operation. The
    /// caller must first validate/authenticate the CKC and locate its actual
    /// encrypted-key record. This transformation alone authenticates nothing
    /// and does not construct a registered context or verify sample decryption.
    pub fn unwrap_key_candidate(
        &self,
        wrapped: &[u8; 16],
        profile: &SkR1PrefixProfile<'_>,
    ) -> [u8; 16] {
        super::crypto::decrypt_block(wrapped, &self.derive_prefix(profile))
    }
}

impl fmt::Debug for SpcExchangeMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcExchangeMaterial([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_pool_generation_and_next_word_match_independent_model() {
        use crate::protocol::{SpcColdInputs, SpcWordPool};
        let fixtures = include_bytes!("fixtures/spc_exchange_pool_synthetic.bin");
        assert_eq!(fixtures.len(), 32 * 291);
        for row in fixtures.chunks_exact(291) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
                .collect();
            let mut source = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let pool = SpcExchangePool::generate(&mut source);
            assert_eq!(pool.expose_bytes().as_slice(), &row[36..223]);
            assert!(pool.expose_bytes().iter().all(|&byte| byte != 0));
            assert_eq!(
                pool.select_material().expose_bytes().as_slice(),
                &row[223..287]
            );
            assert_eq!(
                source.next_stored_word(),
                u32::from_le_bytes(row[287..291].try_into().unwrap())
            );
            assert_eq!(format!("{pool:?}"), "SpcExchangePool([redacted])");
        }
    }

    #[test]
    fn complete_pool_selection_copies_material_for_all_selectors() {
        for selector in 0..=255u8 {
            let mut bytes = std::array::from_fn(|i| (7 * i + 3) as u8);
            bytes[99] = selector;
            let offset = usize::from(selector) % 120;
            let expected: [u8; 64] = bytes[offset..offset + 64].try_into().unwrap();
            let pool = SpcExchangePool::from_logical_bytes(bytes);
            let material = pool.select_material();
            drop(pool);
            bytes.fill(0);
            assert_eq!(material.expose_bytes(), &expected);
        }
    }

    #[test]
    fn selected_material_is_owned_and_debug_is_redacted() {
        let mut pool: Vec<u8> = (0..184).map(|i| (73 * i + 11) as u8).collect();
        pool[99] = 184; //184 mod120 =64.
        let expected: [u8; 64] = pool[64..128].try_into().unwrap();
        let retained = SpcExchangeMaterial::from_pool(&pool).unwrap();
        pool.fill(0);
        drop(pool);
        assert_eq!(retained.expose_bytes(), &expected);
        assert_eq!(format!("{retained:?}"), "SpcExchangeMaterial([redacted])");
    }

    #[test]
    fn selection_handles_modulo_wrap_and_exact_window_bounds() {
        assert_eq!(
            select_exchange_material(&[0; 99]),
            Err(Error::Truncated("exchange material selector"))
        );
        let mut pool = [0u8; 183];
        pool[99] = 120;
        assert_eq!(select_exchange_material(&pool).unwrap(), &pool[..64]);
        pool[99] = 239;
        assert_eq!(select_exchange_material(&pool).unwrap(), &pool[119..183]);
        assert_eq!(
            select_exchange_material(&pool[..182]),
            Err(Error::Truncated("selected exchange material"))
        );
        pool[99] = 255;
        assert_eq!(select_exchange_material(&pool).unwrap(), &pool[15..79]);
    }

    #[test]
    fn wrapped_key_candidates_match_independent_synthetic_oracles() {
        let vectors = include_bytes!("fixtures/exchange_unwrap_synthetic.bin");
        assert_eq!(&vectors[..8], b"TMUNWR1\0");
        assert_eq!(vectors.len(), 8 + 8 * 4240);
        for row in vectors[8..].chunks_exact(4240) {
            let input_columns =
                std::array::from_fn(|i| row[16 + 16 * i..32 + 16 * i].try_into().unwrap());
            let output_columns =
                std::array::from_fn(|i| row[2096 + 16 * i..2112 + 16 * i].try_into().unwrap());
            let profile = SkR1PrefixProfile {
                input_bias: row[..16].try_into().unwrap(),
                input_columns: &input_columns,
                encrypt_key: row[2064..2080].try_into().unwrap(),
                output_bias: row[2080..2096].try_into().unwrap(),
                output_columns: &output_columns,
            };
            let retained = SpcExchangeMaterial::from_selected(row[4144..4208].try_into().unwrap());
            let wrapped = row[4208..4224].try_into().unwrap();
            assert_eq!(
                retained.unwrap_key_candidate(wrapped, &profile),
                row[4224..4240]
            );
        }
    }
}
