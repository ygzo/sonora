//! Offline comparison with explicit binary vectors; no networking or capture generation.
use std::{
    error::Error,
    fs,
    io::{Cursor, Read},
};
use temari::protocol::{exchange_digest, spc, transform_r1};

fn array<const N: usize>(r: &mut Cursor<&[u8]>) -> Result<[u8; N], Box<dyn Error>> {
    let mut out = [0; N];
    r.read_exact(&mut out)?;
    Ok(out)
}

fn blob(r: &mut Cursor<&[u8]>) -> Result<Vec<u8>, Box<dyn Error>> {
    let len = u32::from_be_bytes(array(r)?) as usize;
    if len > 16 * 1024 * 1024 {
        return Err("vector field exceeds 16 MiB".into());
    }
    let mut out = vec![0; len];
    r.read_exact(&mut out)?;
    Ok(out)
}

struct LogicalProfile {
    bytes: [u8; 80],
    decoders: [[u8; 8]; 4],
}
impl LogicalProfile {
    fn read(r: &mut Cursor<&[u8]>) -> Result<Self, Box<dyn Error>> {
        let bytes = array::<80>(r)?;
        let decoders = std::array::from_fn(|i| {
            bytes[16 + 8 * i..24 + 8 * i]
                .try_into()
                .expect("fixed decoder")
        });
        Ok(Self { bytes, decoders })
    }
    fn inverse(&self) -> spc::InverseKeyProfile<'_> {
        spc::InverseKeyProfile {
            round_inputs: self.bytes[..16].try_into().expect("fixed input"),
            decoder_columns: &self.decoders,
            table_rows: self.bytes[48..64].try_into().expect("fixed rows"),
            key_positions: self.bytes[64..80].try_into().expect("fixed positions"),
        }
    }
    fn middle(&self) -> spc::MiddleEncryptKeyProfile<'_> {
        spc::MiddleEncryptKeyProfile {
            round_inputs: self.bytes[..16].try_into().expect("fixed input"),
            decoder_columns: &self.decoders,
            table_rows: self.bytes[48..64].try_into().expect("fixed rows"),
            key_positions: self.bytes[64..80].try_into().expect("fixed positions"),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: protocol_vectors <vector-file>")?;
    let raw = fs::read(path)?;
    let mut r = Cursor::new(raw.as_slice());
    if array::<8>(&mut r)? != *b"TMPROTO1" {
        return Err("invalid vector header".into());
    }
    let mut counts = [0usize; 19];
    while (r.position() as usize) < raw.len() {
        let kind = array::<1>(&mut r)?[0];
        let matches = match kind {
            1 => {
                let key = array(&mut r)?;
                let iv = array(&mut r)?;
                let input = array(&mut r)?;
                let expected = array::<48>(&mut r)?;
                transform_r1(&input, &key, &iv).stored_bytes() == &expected
            }
            2 => {
                let key = array(&mut r)?;
                let iv = array(&mut r)?;
                let input = array::<96>(&mut r)?;
                let expected = array::<112>(&mut r)?;
                spc::SkR1Input {
                    prefix: input[..36].try_into()?,
                    r1: input[36..80].try_into()?,
                    integrity: input[80..].try_into()?,
                }
                .encrypt(&key, &iv)
                    == expected
            }
            3 => {
                let input = array(&mut r)?;
                exchange_digest(&input).as_bytes() == &array::<20>(&mut r)?
            }
            4 => {
                let key = array(&mut r)?;
                let iv = array(&mut r)?;
                let seed = array(&mut r)?;
                let modulus = array(&mut r)?;
                let opaque20 = array(&mut r)?;
                let input = blob(&mut r)?;
                let expected = blob(&mut r)?;
                let parsed = spc::parse_records(&input)?;
                spc::serialize_records(&parsed)? == input
                    && spc::encode_envelope(
                        &input,
                        &spc::EnvelopeParameters {
                            payload_key: &key,
                            iv: &iv,
                            oaep_seed: &seed,
                            modulus: &modulus,
                            opaque20: &opaque20,
                        },
                    )? == expected
            }
            5 => {
                let r2 = array::<21>(&mut r)?;
                let expected_input = array::<48>(&mut r)?;
                let expected_digest = array::<20>(&mut r)?;
                let input = spc::key_input_from_r2(&r2);
                input == expected_input && spc::key_input_digest(&input) == expected_digest
            }
            6 => {
                let key = array(&mut r)?;
                let iv = array(&mut r)?;
                let material = array(&mut r)?;
                spc::r2_from_material(&material, &key, &iv) == array::<21>(&mut r)?
            }
            7 => {
                let inverse_aes_key = array(&mut r)?;
                let inverse_aes_input = array(&mut r)?;
                let initial_states = array(&mut r)?;
                let permutation = array(&mut r)?;
                let r2 = array(&mut r)?;
                let expected = array::<16>(&mut r)?;
                spc::derive_sk_r1_key(
                    &r2,
                    &spc::SkR1KeyProfile {
                        inverse_aes_key: &inverse_aes_key,
                        inverse_aes_input: &inverse_aes_input,
                        reduction: spc::KeyReductionProfile {
                            permutation: &permutation,
                            initial_states: &initial_states,
                        },
                    },
                )? == expected
            }
            8 => {
                let initial_states = array(&mut r)?;
                let permutation = array(&mut r)?;
                let message = array(&mut r)?;
                let expected = array::<16>(&mut r)?;
                spc::reduce_key_input(
                    &message,
                    &spc::KeyReductionProfile {
                        permutation: &permutation,
                        initial_states: &initial_states,
                    },
                )? == expected
            }
            9 => {
                let inverse_aes_key = array(&mut r)?;
                let inverse_aes_input = array(&mut r)?;
                let permutation = array(&mut r)?;
                let r2 = array(&mut r)?;
                let expected = array::<16>(&mut r)?;
                spc::derive_sk_r1_key(
                    &r2,
                    &spc::SkR1KeyProfile {
                        inverse_aes_key: &inverse_aes_key,
                        inverse_aes_input: &inverse_aes_input,
                        reduction: spc::KeyReductionProfile::for_observed_profile(&permutation),
                    },
                )? == expected
            }
            10 => {
                let inverse_aes_key = array(&mut r)?;
                let inverse_aes_input = array(&mut r)?;
                let r2 = array(&mut r)?;
                let expected = array::<16>(&mut r)?;
                spc::derive_sk_r1_key(
                    &r2,
                    &spc::SkR1KeyProfile {
                        inverse_aes_key: &inverse_aes_key,
                        inverse_aes_input: &inverse_aes_input,
                        reduction: spc::KeyReductionProfile::observed(),
                    },
                )? == expected
            }
            11 => {
                let message = array(&mut r)?;
                spc::reduce_key_input(&message, &spc::KeyReductionProfile::observed())?
                    == array::<16>(&mut r)?
            }
            12 | 13 => {
                let first_decrypt_key = array(&mut r)?;
                let encrypt_key = array(&mut r)?;
                let final_decrypt_key = array(&mut r)?;
                let material = array(&mut r)?;
                let digest_key = spc::derive_digest_key(
                    &material,
                    &spc::DigestKeyParameters {
                        first_decrypt_key: &first_decrypt_key,
                        encrypt_key: &encrypt_key,
                        final_decrypt_key: &final_decrypt_key,
                    },
                );
                if kind == 12 {
                    digest_key == array::<16>(&mut r)?
                } else {
                    let r2 = array(&mut r)?;
                    spc::derive_sk_r1_key_with_digest_key(
                        &r2,
                        &digest_key,
                        &spc::KeyReductionProfile::observed(),
                    )? == array::<16>(&mut r)?
                }
            }
            14 | 15 => {
                let round_inputs = array(&mut r)?;
                let decoder_bytes = array::<32>(&mut r)?;
                let decoder_columns: [[u8; 8]; 4] = std::array::from_fn(|i| {
                    decoder_bytes[8 * i..8 * i + 8]
                        .try_into()
                        .expect("fixed decoder")
                });
                let table_rows = array(&mut r)?;
                let key_positions = array(&mut r)?;
                let profile = spc::FinalDecryptKeyProfile {
                    round_inputs: &round_inputs,
                    decoder_columns: &decoder_columns,
                    table_rows: &table_rows,
                    key_positions: &key_positions,
                };
                if kind == 14 {
                    spc::derive_final_decrypt_key(&profile)? == array::<16>(&mut r)?
                } else {
                    let first = array(&mut r)?;
                    let middle = array(&mut r)?;
                    let material = array(&mut r)?;
                    spc::derive_digest_key_with_final_profile(&material, &first, &middle, &profile)?
                        == array::<16>(&mut r)?
                }
            }
            19 => {
                let bytes = blob(&mut r)?;
                let profile = spc::MaterialCompressionProfile::parse(&bytes)?;
                let cases = u32::from_be_bytes(array(&mut r)?) as usize;
                if cases == 0 {
                    return Err("material-compression group contains no cases".into());
                }
                let mut matches = true;
                for _ in 0..cases {
                    let mut state = [0u32; 4];
                    let mut block = [0u32; 16];
                    let mut expected = [0u32; 4];
                    for word in state
                        .iter_mut()
                        .chain(block.iter_mut())
                        .chain(expected.iter_mut())
                    {
                        *word = u32::from_be_bytes(array(&mut r)?);
                    }
                    matches &= spc::compress_material_words(&profile, &state, &block) == expected;
                }
                matches
            }
            17 => {
                let profile = LogicalProfile::read(&mut r)?;
                spc::derive_middle_encrypt_key(&profile.middle())? == array::<16>(&mut r)?
            }
            18 => {
                let first = LogicalProfile::read(&mut r)?;
                let middle = LogicalProfile::read(&mut r)?;
                let last = LogicalProfile::read(&mut r)?;
                let material = array(&mut r)?;
                spc::derive_digest_key_with_profiles(
                    &material,
                    &first.inverse(),
                    &middle.middle(),
                    &last.inverse(),
                )? == array::<16>(&mut r)?
            }
            16 => {
                let first_bytes = array::<80>(&mut r)?;
                let final_bytes = array::<80>(&mut r)?;
                let first_decoders: [[u8; 8]; 4] = std::array::from_fn(|i| {
                    first_bytes[16 + 8 * i..24 + 8 * i]
                        .try_into()
                        .expect("fixed decoder")
                });
                let final_decoders: [[u8; 8]; 4] = std::array::from_fn(|i| {
                    final_bytes[16 + 8 * i..24 + 8 * i]
                        .try_into()
                        .expect("fixed decoder")
                });
                let first_profile = spc::InverseKeyProfile {
                    round_inputs: first_bytes[..16].try_into()?,
                    decoder_columns: &first_decoders,
                    table_rows: first_bytes[48..64].try_into()?,
                    key_positions: first_bytes[64..80].try_into()?,
                };
                let final_profile = spc::InverseKeyProfile {
                    round_inputs: final_bytes[..16].try_into()?,
                    decoder_columns: &final_decoders,
                    table_rows: final_bytes[48..64].try_into()?,
                    key_positions: final_bytes[64..80].try_into()?,
                };
                let middle = array(&mut r)?;
                let material = array(&mut r)?;
                spc::derive_digest_key_with_inverse_profiles(
                    &material,
                    &first_profile,
                    &middle,
                    &final_profile,
                )? == array::<16>(&mut r)?
            }
            _ => return Err("unsupported vector operation".into()),
        };
        if !matches {
            return Err(format!(
                "protocol vector {} failed (operation {kind})",
                counts.iter().sum::<usize>() + 1
            )
            .into());
        }
        counts[(kind - 1) as usize] += 1;
    }
    if counts.iter().sum::<usize>() == 0 {
        return Err("vector file contains no cases".into());
    }
    println!(
        "verified {} R1, {} SK_R1, {} SHA-1, {} SPC, {} R2 key-input, {} R2 transform, {} SK_R1 key, {} logical reduction, {} observed-initializer key, {} observed-reduction key, {} observed-reduction, {} digest-key chain and {} composed SK_R1 key, {} compiled final-key and {} profile digest-key vectors, {} dual inverse-profile digest-key vectors, {} middle-key vectors, {} three-profile digest-key vectors, {} material-compression profile groups",
        counts[0], counts[1], counts[2], counts[3], counts[4], counts[5], counts[6], counts[7], counts[8], counts[9], counts[10], counts[11], counts[12], counts[13], counts[14], counts[15], counts[16], counts[17], counts[18]
    );
    Ok(())
}
