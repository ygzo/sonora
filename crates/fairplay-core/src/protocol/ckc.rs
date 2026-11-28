//! CKC framing, explicit-key payload decryption and structural exchange binding.
//! These operations do not authenticate the complete CKC or construct a kdContext.
use super::Error;

#[derive(Debug, PartialEq, Eq)]
pub struct Header<'a> {
    pub word_at_4: u32,
    /// CKC[8..24], the IV at the independently verified AES-CBC payload boundary.
    pub header_block: &'a [u8; 16],
    pub payload: &'a [u8],
    /// The observed upper-bound length check permits these bytes.
    pub trailing: &'a [u8],
}

/// Safe local framing inspection. The native route first checks at least24
/// bytes; this API requires28 before reading BE32 at offset24 and rejects
/// overflow rather than reproducing the native wrapping-add edge case.
pub fn inspect_header(ckc: &[u8]) -> Result<Header<'_>, Error> {
    if ckc.len() < 28 {
        return Err(Error::Truncated("CKC header"));
    }
    if u32::from_be_bytes(ckc[..4].try_into().unwrap()) != 1 {
        return Err(Error::UnsupportedVersion);
    }
    let size = u32::from_be_bytes(ckc[24..28].try_into().unwrap());
    let end = size.checked_add(28).ok_or(Error::LengthOverflow)? as usize;
    if end > ckc.len() {
        return Err(Error::Truncated("CKC payload"));
    }
    Ok(Header {
        word_at_4: u32::from_be_bytes(ckc[4..8].try_into().unwrap()),
        header_block: ckc[8..24].try_into().unwrap(),
        payload: &ckc[28..end],
        trailing: &ckc[end..],
    })
}

/// Observed R1 response-record identifier, also matched to the local reference.
pub const R1_RECORD_ID: u64 = 0xea74c4645d5efee9;
/// Observed encrypted-key response-record identifier.
pub const ENCRYPTED_KEY_RECORD_ID: u64 = 0x58b38165af0e3d5a;

/// Decrypt only the advertised payload with an explicit AES-128 key.
///
/// No padding is removed: record storage includes explicit excess bytes. The
/// header's trailing supplied bytes remain unvalidated, matching only the
/// established upper-bound framing boundary. Call `inspect_header` to retain
/// them for additional checks. This operation does not authenticate the CKC.
pub fn decrypt_payload(ckc: &[u8], key: &[u8; 16]) -> Result<Vec<u8>, Error> {
    let header = inspect_header(ckc)?;
    super::crypto::cbc_decrypt(header.payload, key, header.header_block)
}

/// The two halves of the observed32-byte encrypted-key record.
/// In the verified cbc2 profile, the first16 bytes supply the sample CBC IV;
/// the second16 enter key unwrapping. Complete response validation is separate.
pub struct KeyRecord<'a> {
    pub opaque_prefix: &'a [u8; 16],
    pub wrapped_key: &'a [u8; 16],
}

/// Locate unique R1/key records and compare the first44 physical R1 body bytes
/// with owned state. The tested native consumer ignores the R1 declared-length
/// partition; bytes marked as excess can therefore participate in this check.
/// This safe API requires at least44 physical bytes before comparing them.
///
/// Unknown records and their excess bytes can still be inspected with the
/// shared record parser. These local structural checks are not full native
/// validation or message authentication; native failure statuses are not modeled.
pub fn inspect_key_record<'a>(
    plaintext: &'a [u8],
    expected_r1: &[u8; 44],
) -> Result<KeyRecord<'a>, Error> {
    let mut r1 = None;
    let mut key = None;
    for record in super::spc::parse_records(plaintext)? {
        if record.identifier == R1_RECORD_ID {
            if r1.replace(record).is_some() {
                return Err(Error::InvalidCkc("duplicate R1 record"));
            }
        } else if record.identifier == ENCRYPTED_KEY_RECORD_ID
            && key.replace(record.declared).is_some()
        {
            return Err(Error::InvalidCkc("duplicate encrypted-key record"));
        }
    }
    let r1 = r1.ok_or(Error::InvalidCkc("missing R1 record"))?;
    if r1.declared.len() + r1.excess.len() < 44 {
        return Err(Error::InvalidLength("CKC R1 record"));
    }
    let difference = r1
        .declared
        .iter()
        .chain(r1.excess.iter())
        .take(44)
        .zip(expected_r1)
        .fold(0u8, |result, (a, b)| result | (a ^ b));
    if difference != 0 {
        return Err(Error::ExchangeMismatch);
    }
    let key = key.ok_or(Error::InvalidCkc("missing encrypted-key record"))?;
    if key.len() != 32 {
        return Err(Error::InvalidLength("CKC encrypted-key record"));
    }
    Ok(KeyRecord {
        opaque_prefix: key[..16].try_into().expect("fixed prefix"),
        wrapped_key: key[16..].try_into().expect("fixed wrapped block"),
    })
}

/// A structurally exchange-bound content-key candidate, not an authenticated
/// context. Explicit byte access is required; Debug never prints key bytes.
pub struct KeyCandidate([u8; 16]);
impl KeyCandidate {
    pub(crate) fn from_wrapped(wrapped: &[u8; 16], wrapping_key: &[u8; 16]) -> Self {
        Self(super::crypto::decrypt_block(wrapped, wrapping_key))
    }
    pub fn expose_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}
impl std::fmt::Debug for KeyCandidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KeyCandidate([redacted])")
    }
}

/// Owned key/IV state for the observed cbc2 sample operation. Construction
/// requires structural exchange binding through the prepared SPC owner. Full
/// CKC authentication is still outside this experimental candidate API.
pub struct Cbc2ContextCandidate {
    cipher: aes::Aes128,
    iv: [u8; 16],
    #[cfg(any(feature = "web", feature = "sample-material"))]
    key: [u8; 16],
}
impl Cbc2ContextCandidate {
    pub(crate) fn from_wrapped(wrapped: &[u8; 16], wrapping_key: &[u8; 16], iv: &[u8; 16]) -> Self {
        use aes::cipher::KeyInit;
        let key = super::crypto::decrypt_block(wrapped, wrapping_key);
        Self {
            cipher: aes::Aes128::new_from_slice(&key).expect("AES-128 key"),
            iv: *iv,
            #[cfg(any(feature = "web", feature = "sample-material"))]
            key,
        }
    }

    /// Explicit export of this licensed asset's sample key and IV only.
    /// No exchange state, device secrets or account credentials are included.
    #[cfg(feature = "web")]
    pub fn browser_sample_material(&self) -> ([u8; 16], [u8; 16]) {
        (self.key, self.iv)
    }

    /// Returns the sample key and vector to the audio path.
    #[cfg(feature = "sample-material")]
    pub fn sample_material(&self) -> ([u8; 16], [u8; 16]) {
        (self.key, self.iv)
    }

    /// Reset CBC to the retained IV for each sample, decrypt its complete
    /// blocks and preserve the final partial block. No padding is removed.
    /// The input must be one demuxed sample from the observed cbc2 profile;
    /// this does not parse MP4, authenticate a response or negotiate a scheme.
    pub fn decrypt_sample(&self, sample: &[u8]) -> Vec<u8> {
        let mut output = sample.to_vec();
        self.decrypt_sample_in_place(&mut output);
        output
    }

    /// Decrypt a complete demuxed sample without allocation. The key schedule
    /// is retained by the context; CBC state resets for every sample.
    pub fn decrypt_sample_in_place(&self, sample: &mut [u8]) {
        super::crypto::decrypt_sample_in_place(&self.cipher, &self.iv, sample);
    }
}
impl std::fmt::Debug for Cbc2ContextCandidate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Cbc2ContextCandidate([redacted])")
    }
}

/// Owned SPC-produced inputs retained for the later CKC payload operation.
///
/// This retains all48 logical R1 bytes and the complete53-byte selector pool.
/// It is not a registered native context. The caller must use the same R1 in
/// the SPC it sends; the returned CKC is checked against its44-byte prefix.
pub struct ExchangeState {
    r1: super::RetainedR1,
    retained_pool: super::spc::CkcRetainedPool,
}

impl ExchangeState {
    /// Take ownership after the SPC builder has produced these matching fields.
    pub fn new(r1: super::RetainedR1, retained_pool: super::spc::CkcRetainedPool) -> Self {
        Self { r1, retained_pool }
    }

    /// Borrow the complete retained R1, including its four additional bytes.
    pub fn retained_r1(&self) -> &super::RetainedR1 {
        &self.r1
    }

    /// Borrow the complete retained selector pool for explicit protocol use.
    pub fn retained_pool(&self) -> &super::spc::CkcRetainedPool {
        &self.retained_pool
    }

    /// Decrypt and structurally bind the candidate payload to this exchange.
    ///
    /// This checks the unique R1/key records before returning plaintext. It
    /// does not provide full CKC authentication, create a kdContext, unwrap the
    /// content key, or verify sample decryption.
    #[cfg(feature = "protocol-forward-kernel")]
    pub fn decrypt_payload_candidate(&self, ckc: &[u8]) -> Result<Vec<u8>, Error> {
        let plaintext = super::forward::decrypt_payload_candidate(
            ckc,
            self.r1.protocol_bytes(),
            self.retained_pool.selected_window(),
        )?;
        inspect_key_record(&plaintext, self.r1.protocol_bytes())?;
        Ok(plaintext)
    }
}

impl std::fmt::Debug for ExchangeState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ExchangeState([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture-free throughput harness; explicit opt-in so normal tests stay deterministic.
    #[test]
    #[ignore = "performance benchmark; run explicitly in release mode"]
    fn benchmark_cbc2_sample_throughput() {
        use std::{hint::black_box, time::Instant};
        println!("hardware_AES={}", aes::hardware_accelerated());
        let context = Cbc2ContextCandidate::from_wrapped(black_box(&[42; 16]), &[17; 16], &[5; 16]);
        let input = vec![0x5a; 16384];
        let mut sample = input.clone();
        for _ in 0..3 {
            let started = Instant::now();
            for _ in 0..16384 {
                sample.copy_from_slice(&input);
                context.decrypt_sample_in_place(black_box(&mut sample));
                black_box(&sample);
            }
            println!(
                "CBC2 bytes=268435456 elapsed_seconds={:.9}",
                started.elapsed().as_secs_f64()
            );
        }
    }
    #[test]
    fn exchange_owns_complete_r1_and_retained_pool_without_debug_disclosure() {
        let mut r1 = std::array::from_fn(|i| (7 * i + 3) as u8);
        let mut pool = std::array::from_fn(|i| (3 * i + 1) as u8);
        let expected_r1 = r1;
        let expected_pool = pool;
        let exchange = ExchangeState::new(
            super::super::RetainedR1::from_logical_bytes(r1),
            super::super::spc::CkcRetainedPool::from_logical_bytes(pool),
        );
        r1.fill(0);
        pool.fill(0);
        assert_eq!(exchange.retained_r1().stored_bytes(), &expected_r1);
        assert_eq!(exchange.retained_pool().expose_bytes(), &expected_pool);
        assert_eq!(format!("{exchange:?}"), "ExchangeState([redacted])");
    }

    #[test]
    fn owned_cbc2_context_matches_independent_wrapped_key_and_sample_vectors() {
        let mut input = include_bytes!("fixtures/cbc2_context_synthetic.bin").as_slice();
        assert_eq!(take(&mut input, 8), b"TMCBC2V1");
        let count = u32::from_le_bytes(take(&mut input, 4).try_into().unwrap());
        assert_eq!(count, 112);
        for _ in 0..count {
            let wrapping = take(&mut input, 16).try_into().unwrap();
            let iv = take(&mut input, 16).try_into().unwrap();
            let wrapped = take(&mut input, 16).try_into().unwrap();
            let size = u32::from_le_bytes(take(&mut input, 4).try_into().unwrap()) as usize;
            let cipher = take(&mut input, size);
            let expected = take(&mut input, size);
            let context = Cbc2ContextCandidate::from_wrapped(wrapped, wrapping, iv);
            assert_eq!(context.decrypt_sample(cipher), expected);
            let mut inplace = cipher.to_vec();
            context.decrypt_sample_in_place(&mut inplace);
            assert_eq!(
                inplace, expected,
                "in-place must preserve partial-block tails"
            );
            assert_eq!(
                context.decrypt_sample(cipher),
                expected,
                "CBC must reset per sample"
            );
            assert_eq!(format!("{context:?}"), "Cbc2ContextCandidate([redacted])");
            assert_eq!(
                format!("{:?}", KeyCandidate::from_wrapped(wrapped, wrapping)),
                "KeyCandidate([redacted])"
            );
        }
        assert!(input.is_empty());
    }

    fn take<'a>(input: &mut &'a [u8], size: usize) -> &'a [u8] {
        let (head, tail) = input.split_at(size);
        *input = tail;
        head
    }

    #[test]
    fn payload_cbc_and_key_records_match_independent_synthetic_envelopes() {
        let mut input = include_bytes!("fixtures/ckc_payload_synthetic.bin").as_slice();
        assert_eq!(take(&mut input, 8), b"TMCKCP1\0");
        let wrapped = include_bytes!("fixtures/exchange_unwrap_synthetic.bin");
        let mut cases = 0;
        while !input.is_empty() {
            let size = u32::from_le_bytes(take(&mut input, 4).try_into().unwrap()) as usize;
            let envelope = take(&mut input, size);
            let key = take(&mut input, 16).try_into().unwrap();
            let r1 = take(&mut input, 44).try_into().unwrap();
            let clear_len = u32::from_le_bytes(take(&mut input, 4).try_into().unwrap()) as usize;
            let expected = take(&mut input, clear_len);
            let plaintext = decrypt_payload(envelope, key).unwrap();
            assert_eq!(plaintext, expected);
            let header = inspect_header(envelope).unwrap();
            assert_eq!(header.word_at_4, cases as u32);
            assert_eq!(header.trailing.len(), cases % 3);
            let record = inspect_key_record(&plaintext, r1).unwrap();
            let oracle_start = 8 + cases * 4240;
            assert_eq!(
                record.wrapped_key,
                &wrapped[oracle_start + 4208..oracle_start + 4224]
            );
            assert_eq!(record.opaque_prefix.len(), 16);
            // Unknown records remain available with their original excess bytes.
            let records = super::super::spc::parse_records(&plaintext).unwrap();
            assert_eq!(records.len(), 4);
            assert_eq!(records[0].excess.len(), 16);
            cases += 1;
        }
        assert_eq!(cases, 8);
    }

    fn record(identifier: u64, declared: &[u8]) -> Vec<u8> {
        let excess = [0u8; 16];
        let padding = (16 - declared.len() % 16) % 16;
        super::super::spc::serialize_records(&[super::super::spc::Record {
            identifier,
            declared,
            excess: &excess[..padding],
        }])
        .unwrap()
    }

    #[test]
    fn key_record_inspection_checks_exchange_unique_fields_and_lengths() {
        let r1 = [7u8; 44];
        let key = [9u8; 32];
        let mut valid = record(0x42, &[3; 16]);
        valid.extend(record(R1_RECORD_ID, &r1));
        valid.extend(record(ENCRYPTED_KEY_RECORD_ID, &key));
        assert!(inspect_key_record(&valid, &r1).is_ok());
        let mut wrong = r1;
        wrong[43] ^= 1;
        assert!(matches!(
            inspect_key_record(&valid, &wrong),
            Err(Error::ExchangeMismatch)
        ));
        let mut duplicate_r1 = valid.clone();
        duplicate_r1.extend(record(R1_RECORD_ID, &r1));
        assert!(matches!(
            inspect_key_record(&duplicate_r1, &r1),
            Err(Error::InvalidCkc("duplicate R1 record"))
        ));
        let mut duplicate_key = valid.clone();
        duplicate_key.extend(record(ENCRYPTED_KEY_RECORD_ID, &key));
        assert!(matches!(
            inspect_key_record(&duplicate_key, &r1),
            Err(Error::InvalidCkc("duplicate encrypted-key record"))
        ));
        let mut short_r1 = record(R1_RECORD_ID, &r1[..43]);
        short_r1.extend(record(ENCRYPTED_KEY_RECORD_ID, &key));
        assert!(matches!(
            inspect_key_record(&short_r1, &r1),
            Err(Error::ExchangeMismatch)
        ));
        let mut short_key = record(R1_RECORD_ID, &r1);
        short_key.extend(record(ENCRYPTED_KEY_RECORD_ID, &key[..31]));
        assert!(matches!(
            inspect_key_record(&short_key, &r1),
            Err(Error::InvalidLength("CKC encrypted-key record"))
        ));
        assert!(matches!(
            inspect_key_record(&record(R1_RECORD_ID, &r1), &r1),
            Err(Error::InvalidCkc("missing encrypted-key record"))
        ));
        assert!(matches!(
            inspect_key_record(&record(ENCRYPTED_KEY_RECORD_ID, &key), &r1),
            Err(Error::InvalidCkc("missing R1 record"))
        ));
    }

    #[test]
    fn r1_binding_uses_physical_prefix_independently_of_declared_partition() {
        let r1 = std::array::from_fn(|i| (i * 73 + 11) as u8);
        let key = [9u8; 32];
        let mut physical = [0xa5; 96];
        physical[..44].copy_from_slice(&r1);
        for declared in [0, 1, 16, 43, 44, 45, 48, 64, 96] {
            let build = |body: &[u8; 96]| {
                let mut stream =
                    super::super::spc::serialize_records(&[super::super::spc::Record {
                        identifier: R1_RECORD_ID,
                        declared: &body[..declared],
                        excess: &body[declared..],
                    }])
                    .unwrap();
                stream.extend(record(ENCRYPTED_KEY_RECORD_ID, &key));
                stream
            };
            assert!(inspect_key_record(&build(&physical), &r1).is_ok());
            let mut wrong = physical;
            wrong[43] ^= 1;
            assert!(matches!(
                inspect_key_record(&build(&wrong), &r1),
                Err(Error::ExchangeMismatch)
            ));
            let mut unbound_tail = physical;
            unbound_tail[44] ^= 1;
            assert!(inspect_key_record(&build(&unbound_tail), &r1).is_ok());
        }
        let mut too_short = record(R1_RECORD_ID, &r1[..32]);
        too_short.extend(record(ENCRYPTED_KEY_RECORD_ID, &key));
        assert!(matches!(
            inspect_key_record(&too_short, &r1),
            Err(Error::InvalidLength("CKC R1 record"))
        ));
    }

    #[test]
    fn payload_rejects_empty_and_partial_ciphertext_without_padding_invention() {
        let mut envelope = vec![0u8; 28];
        envelope[..4].copy_from_slice(&1u32.to_be_bytes());
        assert!(matches!(
            decrypt_payload(&envelope, &[0; 16]),
            Err(Error::InvalidLength("unpadded CBC input"))
        ));
        envelope[24..28].copy_from_slice(&15u32.to_be_bytes());
        envelope.extend([0u8; 15]);
        assert!(matches!(
            decrypt_payload(&envelope, &[0; 16]),
            Err(Error::InvalidLength("unpadded CBC input"))
        ));
    }
}
