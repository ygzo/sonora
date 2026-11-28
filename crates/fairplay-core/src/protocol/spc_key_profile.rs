//! Key production from compiled logical inputs and canonical byte routing.
use super::Error;

/// Binary-profile constants for the final inverse AES stage of the digest-key
/// chain. These are logical algorithm data, not G tables, addresses or sessions.
/// Native licensing profiles should remain private; no default is bundled.
pub struct FinalDecryptKeyProfile<'a> {
    /// Sixteen compiled logical inputs after table bias/center cancellation.
    pub round_inputs: &'a [u8; 16],
    /// Four canonical byte decoders, represented by images of the eight bits.
    pub decoder_columns: &'a [[u8; 8]; 4],
    pub table_rows: &'a [u8; 16],
    /// Routing to the equivalent-inverse round-key byte positions.
    pub key_positions: &'a [u8; 16],
}

/// Logical round-two profile for either inverse AES stage of the digest chain.
/// The caller must verify its stage-specific decoder and routing constants.
pub type InverseKeyProfile<'a> = FinalDecryptKeyProfile<'a>;

/// Logical round-eight profile for the middle forward AES stage.
/// No session data or default native profile is bundled.
pub struct MiddleEncryptKeyProfile<'a> {
    pub round_inputs: &'a [u8; 16],
    pub decoder_columns: &'a [[u8; 8]; 4],
    pub table_rows: &'a [u8; 16],
    /// Routing to standard forward round-key byte positions.
    pub key_positions: &'a [u8; 16],
}

/// Recover an inverse-stage key from a caller-owned logical algorithm profile.
pub fn derive_inverse_key(profile: &InverseKeyProfile<'_>) -> Result<[u8; 16], Error> {
    derive_final_decrypt_key(profile)
}

fn linear(columns: &[u8; 8], byte: u8) -> u8 {
    let mut result = 0;
    for (bit, column) in columns.iter().enumerate() {
        if byte & (1 << bit) != 0 {
            result ^= column;
        }
    }
    result
}

fn full_rank(columns: &[u8; 8]) -> bool {
    let mut basis = [0u8; 8];
    let mut rank = 0;
    for &column in columns {
        let mut value = column;
        for bit in (0..8).rev() {
            if value & (1 << bit) == 0 {
                continue;
            }
            if basis[bit] == 0 {
                basis[bit] = value;
                rank += 1;
                break;
            }
            value ^= basis[bit];
        }
    }
    rank == 8
}

fn multiply(mut a: u8, mut b: u8) -> u8 {
    let mut product = 0;
    for _ in 0..8 {
        if b & 1 != 0 {
            product ^= a;
        }
        a = (a << 1) ^ if a & 0x80 != 0 { 0x1b } else { 0 };
        b >>= 1;
    }
    product
}

fn substitute(byte: u8) -> u8 {
    let mut inverse = 1;
    let mut base = byte;
    let mut power = 254u8;
    while power != 0 {
        if power & 1 != 0 {
            inverse = multiply(inverse, base);
        }
        base = multiply(base, base);
        power >>= 1;
    }
    inverse
        ^ inverse.rotate_left(1)
        ^ inverse.rotate_left(2)
        ^ inverse.rotate_left(3)
        ^ inverse.rotate_left(4)
        ^ 0x63
}

fn key_from_round(round_key: [u8; 16], round: usize) -> [u8; 16] {
    let mut words: [[u8; 4]; 4] =
        std::array::from_fn(|i| round_key[4 * i..4 * i + 4].try_into().expect("fixed word"));
    for &round_constant in [1, 2, 4, 8, 16, 32, 64, 128][..round].iter().rev() {
        let mut previous = [[0u8; 4]; 4];
        for word in 1..4 {
            for byte in 0..4 {
                previous[word][byte] = words[word][byte] ^ words[word - 1][byte];
            }
        }
        for byte in 0..4 {
            previous[0][byte] = words[0][byte] ^ substitute(previous[3][(byte + 1) % 4]);
        }
        previous[0][0] ^= round_constant;
        words = previous;
    }
    std::array::from_fn(|i| words[i / 4][i % 4])
}

/// Produce the final decrypt key without native code, runtime G encoding,
/// captured normalization coordinates or exchange state. The caller supplies
/// verified constants for the intended binary profile. This computes only one
/// key in the three-block chain and does not authenticate or decrypt a CKC.
pub fn derive_final_decrypt_key(profile: &FinalDecryptKeyProfile<'_>) -> Result<[u8; 16], Error> {
    let equivalent = decode_round_bytes(
        profile.round_inputs,
        profile.decoder_columns,
        profile.table_rows,
        profile.key_positions,
    )?;
    // Undo the equivalent-inverse key's InvMixColumns to get standard round2.
    const MIX: [[u8; 4]; 4] = [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]];
    let standard = std::array::from_fn(|i| {
        let column = i / 4;
        let row = i % 4;
        (0..4).fold(0, |value, j| {
            value ^ multiply(MIX[row][j], equivalent[4 * column + j])
        })
    });
    Ok(key_from_round(standard, 2))
}

/// Produce the middle encryption key from caller-verified logical algorithm data.
/// This recovers a standard round-eight anchor and reverses AES128 expansion.
pub fn derive_middle_encrypt_key(profile: &MiddleEncryptKeyProfile<'_>) -> Result<[u8; 16], Error> {
    let standard = decode_round_bytes(
        profile.round_inputs,
        profile.decoder_columns,
        profile.table_rows,
        profile.key_positions,
    )?;
    Ok(key_from_round(standard, 8))
}

fn decode_round_bytes(
    inputs: &[u8; 16],
    decoders: &[[u8; 8]; 4],
    rows: &[u8; 16],
    positions: &[u8; 16],
) -> Result<[u8; 16], Error> {
    if decoders.iter().any(|columns| !full_rank(columns)) {
        return Err(Error::InvalidKeyProfile("byte decoder"));
    }
    let mut seen = [false; 16];
    let mut equivalent = [0u8; 16];
    for i in 0..16 {
        let row = rows[i] as usize;
        let position = positions[i] as usize;
        if row >= 4 {
            return Err(Error::InvalidKeyProfile("table row"));
        }
        if position >= 16 || seen[position] {
            return Err(Error::InvalidKeyProfile("byte routing"));
        }
        seen[position] = true;
        equivalent[position] = linear(&decoders[row], inputs[i]) ^ 0x63;
    }
    Ok(equivalent)
}
