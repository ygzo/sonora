//! Matching owned sources for the observed initial SPC construction sequence.
use super::spc::{CkcRetainedPool, SpcExchangeMaterial, SpcExchangePool, SpcMaterialPool};
use super::SpcWordPool;
use std::fmt;

/// Sources consumed together before the observed SK_R1 construction.
///
/// Generation consumes six complete filler calls, including the auxiliary
/// eight-byte call with its own rejection rule. It keeps the complete source
/// pools and the two fields whose later semantic roles remain unresolved.
/// Entropy initialization, reseeding and complete SPC record policy are external.
pub struct SpcExchangeSources {
    material: SpcMaterialPool,
    retained_random16: [u8; 16],
    auxiliary8: [u8; 8],
    exchange: SpcExchangePool,
    sk_r1_iv: [u8; 16],
    ckc_selector: CkcRetainedPool,
}

impl SpcExchangeSources {
    /// Consume the observed source sequence from the caller's owned stream.
    ///
    /// The stream must be positioned before the shared587 call. The sequence
    /// is587,16,auxiliary8,187,IV16,53. Each call discards its unused final word
    /// bytes. The auxiliary call rejects after XOR32; the IV decodes after
    /// ordinary zero rejection. Neither call is a fixed word-count advance.
    pub fn generate(words: &mut SpcWordPool) -> Self {
        let material = SpcMaterialPool::generate(words);
        let mut retained_random16 = [0; 16];
        words.fill_nonzero_reverse(&mut retained_random16);
        let mut auxiliary8 = [0; 8];
        words.fill_nonzero_reverse_with_xor(&mut auxiliary8, 0x32);
        let exchange = SpcExchangePool::generate(words);
        let sk_r1_iv = words.next_sk_r1_iv();
        let ckc_selector = CkcRetainedPool::generate(words);
        Self {
            material,
            retained_random16,
            auxiliary8,
            exchange,
            sk_r1_iv,
            ckc_selector,
        }
    }

    pub fn material_pool(&self) -> &SpcMaterialPool {
        &self.material
    }
    pub fn exchange_pool(&self) -> &SpcExchangePool {
        &self.exchange
    }
    pub fn ckc_selector_pool(&self) -> &CkcRetainedPool {
        &self.ckc_selector
    }
    pub fn sk_r1_iv(&self) -> &[u8; 16] {
        &self.sk_r1_iv
    }

    /// Preserve this observed retained field without assigning it a key role.
    pub fn retained_random16(&self) -> &[u8; 16] {
        &self.retained_random16
    }

    /// Preserve the auxiliary output; its later semantic role remains separate.
    pub fn auxiliary8(&self) -> &[u8; 8] {
        &self.auxiliary8
    }

    /// Own the exact selected64 bytes associated with this source sequence.
    pub fn select_exchange_material(&self) -> SpcExchangeMaterial {
        self.exchange.select_material()
    }

    /// Construct the complete cryptographic record while retaining its owners.
    ///
    /// Certificate fields and the identifier must belong to the same request.
    /// The operation derives R1/R2/integrity, processes the selected source64
    /// and uses this sequence's logical IV. It does not assemble or authorize a
    /// complete SPC, authenticate a CKC, or construct a decryption context.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn into_native_sk_r1(
        self,
        modulus: &[u8; 256],
        certificate_suffix: &[u8; 32],
        identifier: &[u8; 20],
    ) -> Result<PreparedSpcSkR1, super::Error> {
        let r1 = self.material.derive_r1()?;
        let r2 = self.material.derive_r2()?;
        let integrity = self.material.derive_integrity()?;
        let selected = self.select_exchange_material();
        let wrapping_key = selected.derive_native_prefix(
            modulus,
            certificate_suffix,
            &r1,
            &r2,
            &integrity,
            identifier,
        )?;
        let wire = selected.encrypt_native_sk_r1(
            modulus,
            certificate_suffix,
            &r1,
            &r2,
            &integrity,
            identifier,
            &self.sk_r1_iv,
        )?;
        Ok(PreparedSpcSkR1 {
            sources: self,
            selected,
            r1,
            r2,
            integrity,
            identifier: *identifier,
            wire,
            wrapping_key,
        })
    }
}

impl fmt::Debug for SpcExchangeSources {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SpcExchangeSources([redacted])")
    }
}

/// Complete SK_R1 record and its matching owned exchange inputs.
#[cfg(feature = "protocol-forward-kernel")]
pub struct PreparedSpcSkR1 {
    sources: SpcExchangeSources,
    selected: SpcExchangeMaterial,
    r1: super::RetainedR1,
    r2: [u8; 21],
    integrity: [u8; 16],
    identifier: [u8; 20],
    wire: [u8; 112],
    wrapping_key: [u8; 16],
}

#[cfg(feature = "protocol-forward-kernel")]
impl PreparedSpcSkR1 {
    pub fn wire_body(&self) -> &[u8; 112] {
        &self.wire
    }
    pub fn r2(&self) -> &[u8; 21] {
        &self.r2
    }
    pub fn integrity(&self) -> &[u8; 16] {
        &self.integrity
    }
    pub fn identifier(&self) -> &[u8; 20] {
        &self.identifier
    }
    pub fn retained_r1(&self) -> &super::RetainedR1 {
        &self.r1
    }
    pub fn exchange_material(&self) -> &SpcExchangeMaterial {
        &self.selected
    }
    pub fn sources(&self) -> &SpcExchangeSources {
        &self.sources
    }

    /// Decrypt the candidate CKC payload with this exchange's retained R1 and
    /// selector, then require unique matching R1 and encrypted-key records.
    /// This structural binding does not establish complete CKC authentication.
    pub fn decrypt_ckc_payload_candidate(&self, ckc: &[u8]) -> Result<Vec<u8>, super::Error> {
        let clear = super::forward::decrypt_payload_candidate(
            ckc,
            self.r1.protocol_bytes(),
            self.sources.ckc_selector_pool().selected_window(),
        )?;
        super::ckc::inspect_key_record(&clear, self.r1.protocol_bytes())?;
        Ok(clear)
    }

    /// Unwrap the structurally bound encrypted-key record using the prefix
    /// generated with this exact SPC's certificate and retained sources.
    /// No profile, caller-selected wrapping key or original handle is accepted.
    /// The result remains a candidate until full response validation and trusted
    /// sample verification; it is not a registered kdContext.
    pub fn unwrap_ckc_key_candidate(
        &self,
        ckc: &[u8],
    ) -> Result<super::ckc::KeyCandidate, super::Error> {
        let clear = self.decrypt_ckc_payload_candidate(ckc)?;
        let record = super::ckc::inspect_key_record(&clear, self.r1.protocol_bytes())?;
        Ok(super::ckc::KeyCandidate::from_wrapped(
            record.wrapped_key,
            &self.wrapping_key,
        ))
    }

    /// Build owned sample-decryption state for the observed cbc2 profile.
    /// The first16 encrypted-key-record bytes supply the per-sample CBC IV;
    /// the second16 are unwrapped with this SPC's retained wrapping key.
    /// Unique R1/key records and all44 R1 bytes must match first. This remains
    /// a candidate context: complete CKC authentication is not implemented.
    pub fn cbc2_context_candidate(
        &self,
        ckc: &[u8],
    ) -> Result<super::ckc::Cbc2ContextCandidate, super::Error> {
        let clear = self.decrypt_ckc_payload_candidate(ckc)?;
        let record = super::ckc::inspect_key_record(&clear, self.r1.protocol_bytes())?;
        Ok(super::ckc::Cbc2ContextCandidate::from_wrapped(
            record.wrapped_key,
            &self.wrapping_key,
            record.opaque_prefix,
        ))
    }
}

#[cfg(feature = "protocol-forward-kernel")]
impl fmt::Debug for PreparedSpcSkR1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PreparedSpcSkR1([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SpcColdInputs;

    #[test]
    fn complete_joint_sequence_and_following_word_match_independent_model() {
        let fixture = include_bytes!("fixtures/spc_exchange_sources_synthetic.bin");
        assert_eq!(fixture.len(), 64 * 927);
        for row in fixture.chunks_exact(927) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut words = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let source = SpcExchangeSources::generate(&mut words);
            assert_eq!(
                source.material_pool().expose_bytes().as_slice(),
                &row[36..623]
            );
            assert_eq!(source.retained_random16().as_slice(), &row[623..639]);
            assert_eq!(source.auxiliary8().as_slice(), &row[639..647]);
            assert_eq!(
                source.exchange_pool().expose_bytes().as_slice(),
                &row[647..834]
            );
            assert_eq!(source.sk_r1_iv().as_slice(), &row[834..850]);
            assert_eq!(
                source.ckc_selector_pool().expose_bytes().as_slice(),
                &row[850..903]
            );
            assert_eq!(
                source.select_exchange_material().expose_bytes(),
                source.exchange_pool().select_material().expose_bytes()
            );
            assert_eq!(
                words.next_stored_word(),
                u32::from_le_bytes(row[903..907].try_into().unwrap())
            );
            // Five further outputs expose accidental partial-word reuse or
            // fixed-count skipping after variable zero rejection.
            for expected in row[907..927].chunks_exact(4) {
                assert_eq!(
                    words.next_stored_word(),
                    u32::from_le_bytes(expected.try_into().unwrap())
                );
            }
            assert_eq!(format!("{source:?}"), "SpcExchangeSources([redacted])");
        }
    }

    #[cfg(feature = "protocol-forward-kernel")]
    #[test]
    fn prepared_wire_and_retained_owners_match_independent_joint_oracles() {
        let fixture = include_bytes!("fixtures/spc_prepared_exchange_synthetic.bin");
        assert_eq!(&fixture[..8], b"TMSPEX1\0");
        assert_eq!(u32::from_le_bytes(fixture[8..12].try_into().unwrap()), 8);
        assert_eq!(fixture.len(), 300 + 8 * 1208);
        let modulus = fixture[12..268].try_into().unwrap();
        let suffix = fixture[268..300].try_into().unwrap();
        for row in fixture[300..].chunks_exact(1208) {
            let words: Vec<u32> = row[..36]
                .chunks_exact(4)
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
                .collect();
            let mut words = SpcWordPool::from_cold_inputs(SpcColdInputs {
                seed: words[0],
                working: words[1..5].try_into().unwrap(),
                feedback: words[5..9].try_into().unwrap(),
            });
            let prepared = SpcExchangeSources::generate(&mut words)
                .into_native_sk_r1(modulus, suffix, row[927..947].try_into().unwrap())
                .unwrap();
            assert_eq!(prepared.identifier().as_slice(), &row[927..947]);
            assert_eq!(
                prepared.retained_r1().stored_bytes().as_slice(),
                &row[947..995]
            );
            assert_eq!(prepared.r2().as_slice(), &row[995..1016]);
            assert_eq!(prepared.integrity().as_slice(), &row[1016..1032]);
            assert_eq!(
                prepared
                    .exchange_material()
                    .process_native()
                    .unwrap()
                    .as_slice(),
                &row[1032..1096]
            );
            assert_eq!(prepared.wire_body().as_slice(), &row[1096..1208]);
            assert_eq!(&prepared.wire_body()[..16], &row[834..850]);
            assert_eq!(
                prepared.sources().exchange_pool().expose_bytes().as_slice(),
                &row[647..834]
            );
            assert_eq!(
                prepared
                    .sources()
                    .ckc_selector_pool()
                    .expose_bytes()
                    .as_slice(),
                &row[850..903]
            );
            assert_eq!(
                prepared.sources().retained_random16().as_slice(),
                &row[623..639]
            );
            assert_eq!(prepared.sources().auxiliary8().as_slice(), &row[639..647]);
            assert_eq!(
                words.next_stored_word(),
                u32::from_le_bytes(row[903..907].try_into().unwrap())
            );
            assert_eq!(format!("{prepared:?}"), "PreparedSpcSkR1([redacted])");
        }
    }
}
