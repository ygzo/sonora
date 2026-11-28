use super::Error;
use aes::cipher::{BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
use aes::Aes128;
use sha1::{Digest, Sha1};
use sha2::Sha256;

/// One explicit AES-128 block decryption; authentication belongs to the caller.
pub(super) fn decrypt_block(input: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    let cipher = Aes128::new_from_slice(key).expect("AES-128 key");
    let mut result = *input;
    cipher.decrypt_block((&mut result).try_into().expect("complete AES block"));
    result
}

pub(super) fn cbc_encrypt(input: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Result<Vec<u8>, Error> {
    if input.is_empty() || input.len() % 16 != 0 {
        return Err(Error::InvalidLength("unpadded CBC input"));
    }
    let cipher = Aes128::new_from_slice(key).expect("AES-128 key");
    let mut chain = *iv;
    let mut output = Vec::with_capacity(input.len());
    for block in input.chunks_exact(16) {
        for (dst, src) in chain.iter_mut().zip(block) {
            *dst ^= src;
        }
        cipher.encrypt_block((&mut chain).try_into().expect("complete AES block"));
        output.extend_from_slice(&chain);
    }
    Ok(output)
}

pub(super) fn cbc_decrypt(input: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> Result<Vec<u8>, Error> {
    if input.is_empty() || input.len() % 16 != 0 {
        return Err(Error::InvalidLength("unpadded CBC input"));
    }
    let cipher = Aes128::new_from_slice(key).expect("AES-128 key");
    let mut chain = *iv;
    let mut output = Vec::with_capacity(input.len());
    for block in input.chunks_exact(16) {
        let mut clear: [u8; 16] = block.try_into().expect("fixed ciphertext block");
        cipher.decrypt_block((&mut clear).try_into().expect("complete AES block"));
        for (byte, previous) in clear.iter_mut().zip(&chain) {
            *byte ^= previous;
        }
        output.extend_from_slice(&clear);
        chain.copy_from_slice(block);
    }
    Ok(output)
}

/// The 48 retained output bytes and their 44-byte protocol R1 prefix.
/// This is unrelated to the sample round's `R1Entry` or the wrapper hook named R1.
#[derive(Clone, PartialEq, Eq)]
pub struct RetainedR1([u8; 48]);

impl RetainedR1 {
    pub fn from_logical_bytes(bytes: [u8; 48]) -> Self {
        Self(bytes)
    }

    pub fn stored_bytes(&self) -> &[u8; 48] {
        &self.0
    }

    pub fn protocol_bytes(&self) -> &[u8; 44] {
        self.0[..44].try_into().expect("fixed R1 prefix")
    }
}

/// Encrypt the caller-selected material. Material selection and profile key/IV
/// production are deliberately outside this logical boundary.
pub fn transform_r1(material: &[u8; 48], key: &[u8; 16], iv: &[u8; 16]) -> RetainedR1 {
    let bytes = cbc_encrypt(material, key, iv).expect("fixed aligned R1 input");
    RetainedR1(bytes.try_into().expect("fixed R1 output"))
}

/// Select the observed 48-byte window from an explicitly supplied filler pool.
/// This does not generate the pool or reproduce its entropy source.
pub fn select_r1_material(pool: &[u8]) -> Result<&[u8; 48], Error> {
    let selector = *pool.first().ok_or(Error::Truncated("R1 filler selector"))? as usize;
    let offset = (4 * selector) % 503;
    let bytes = pool
        .get(offset..offset + 48)
        .ok_or(Error::Truncated("selected R1 material"))?;
    Ok(bytes.try_into().expect("fixed selected window"))
}

#[derive(Clone, PartialEq, Eq)]
pub struct ExchangeDigest([u8; 20]);

impl ExchangeDigest {
    pub fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }

    /// Known downstream span. Its cryptographic role must be established by use.
    pub fn prefix16(&self) -> &[u8; 16] {
        self.0[..16].try_into().expect("fixed digest prefix")
    }
}

/// SHA-1 over exactly 44 logical, already unmasked exchange-material bytes.
pub fn exchange_digest(logical_material: &[u8; 44]) -> ExchangeDigest {
    ExchangeDigest(Sha1::digest(logical_material).into())
}

fn mgf1_sha256(seed: &[u8], length: usize) -> Vec<u8> {
    let mut result = Vec::with_capacity(length);
    for counter in 0..((length + 31) / 32) {
        let mut h = Sha256::new();
        h.update(seed);
        h.update((counter as u32).to_be_bytes());
        result.extend_from_slice(&h.finalize());
    }
    result.truncate(length);
    result
}

/// Fixed 2048-bit OAEP representative: SHA-256, MGF1-SHA-256, empty label.
pub(super) fn oaep_key(key: &[u8; 16], seed: &[u8; 32]) -> [u8; 256] {
    let mut db = [0u8; 223];
    db[..32].copy_from_slice(&Sha256::digest([]));
    db[206] = 1;
    db[207..].copy_from_slice(key);
    for (byte, mask) in db.iter_mut().zip(mgf1_sha256(seed, 223)) {
        *byte ^= mask;
    }
    let seed_mask = mgf1_sha256(&db, 32);
    let mut out = [0u8; 256];
    for i in 0..32 {
        out[1 + i] = seed[i] ^ seed_mask[i];
    }
    out[33..].copy_from_slice(&db);
    out
}

/// Reset CBC per demuxed sample, batch full blocks and preserve a partial tail.
pub(super) fn decrypt_sample_in_place(cipher: &Aes128, iv: &[u8; 16], sample: &mut [u8]) {
    use aes::cipher::{Array, BlockCipherDecrypt};
    let mut previous = *iv;
    // AES decryption is independent across CBC blocks. Feed eight blocks
    // to the hardware backend together, then apply the chaining XOR.
    let mut groups = sample.chunks_exact_mut(128);
    for group in &mut groups {
        let mut blocks = [Array::default(); 8];
        for (block, input) in blocks.iter_mut().zip(group.chunks_exact(16)) {
            block.copy_from_slice(input);
        }
        cipher.decrypt_blocks(&mut blocks);
        for (output, plaintext) in group.chunks_exact_mut(16).zip(blocks) {
            let encrypted: [u8; 16] = (&*output).try_into().expect("complete block");
            for ((out, plain), iv) in output.iter_mut().zip(plaintext).zip(previous) {
                *out = plain ^ iv;
            }
            previous = encrypted;
        }
    }
    for block in groups.into_remainder().chunks_exact_mut(16) {
        let encrypted: [u8; 16] = block.try_into().expect("complete block");
        cipher.decrypt_block((block).try_into().expect("complete AES block"));
        for (byte, iv) in block.iter_mut().zip(previous) {
            *byte ^= iv;
        }
        previous = encrypted;
    }
}
