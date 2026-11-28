//! Address-free scalar operations for the record decoder's material stage.
use super::Error;

static PROGRAM: crate::compact_program::EmbeddedBytes = crate::compact_program::EmbeddedBytes::new(
    include_bytes!("data/native_subscription_decoder_blocks.bin.lz4"),
    394838,
);
const MAX_TABLE_BYTES: usize = 65536;

fn invalid() -> Error {
    Error::InvalidMaterialProfile("subscription decoder material")
}
fn short(bytes: &[u8], offset: usize) -> usize {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap()) as usize
}
fn mask(bits: u8) -> Result<u128, Error> {
    match bits {
        128 => Ok(u128::MAX),
        1..=127 => Ok((1u128 << bits) - 1),
        _ => Err(invalid()),
    }
}
fn signed(value: u128, bits: u8) -> i128 {
    let shift = 128 - u32::from(bits);
    ((value << shift) as i128) >> shift
}

pub(super) fn transform(input: &[u8; 48]) -> Result<[u8; 48], Error> {
    let program = PROGRAM.as_slice();
    if program.len() < 20 || &program[..8] != b"TDCB\x01\0\0\0" {
        return Err(invalid());
    }
    let count = u32::from_le_bytes(program[8..12].try_into().unwrap()) as usize;
    let slots = short(program, 12);
    let constants = short(program, 14);
    let tables = short(program, 16);
    let table_start = 20 + constants * 16;
    let operations = table_start + tables * 256;
    if slots > 1024 || operations + count * 10 != program.len() {
        return Err(invalid());
    }
    // Slots are storage for a generated SSA plan. Its construction verifies
    // every use follows a definition and reuses slots only after their last use.
    let mut values = vec![0u128; slots];
    let mut output = [0u8; 48];
    let mut written = 0u64;
    for record in program[operations..].chunks_exact(10) {
        let bits = record[1];
        let word_mask = mask(bits)?;
        let get = |offset| -> Result<u128, Error> {
            let operand = short(record, offset);
            if operand & 32768 != 0 {
                let index = operand & 32767;
                if index >= constants {
                    return Err(invalid());
                }
                let offset = 20 + index * 16;
                Ok(u128::from_le_bytes(
                    program[offset..offset + 16].try_into().unwrap(),
                ))
            } else {
                values.get(operand).copied().ok_or_else(invalid)
            }
        };
        let (a, b, c) = (get(4)?, get(6)?, get(8)?);
        if record[0] == 25 {
            if b >= 48 {
                return Err(invalid());
            }
            output[b as usize] = a as u8;
            written |= 1u64 << b;
            continue;
        }
        let result = match record[0] {
            0 => a,
            1 => a.wrapping_add(b),
            2 => a.wrapping_sub(b),
            3 => a.wrapping_mul(b),
            4 => a ^ b,
            5 => a & b,
            6 => a | b,
            7..=9 => {
                if b >= u128::from(bits) {
                    return Err(invalid());
                }
                match record[0] {
                    7 => a << b,
                    8 => a >> b,
                    _ => (signed(a, bits) >> b) as u128,
                }
            }
            10 => {
                if !(1..=128).contains(&b) {
                    return Err(invalid());
                }
                signed(a, b as u8) as u128
            }
            11 => {
                if a != 0 {
                    b
                } else {
                    c
                }
            }
            12 => u128::from(a == b),
            13 => u128::from(a != b),
            14 => u128::from(a < b),
            15 => u128::from(a <= b),
            16 => u128::from(a > b),
            17 => u128::from(a >= b),
            18 => u128::from(signed(a, bits) < signed(b, bits)),
            19 => u128::from(signed(a, bits) <= signed(b, bits)),
            20 => u128::from(signed(a, bits) > signed(b, bits)),
            21 => u128::from(signed(a, bits) >= signed(b, bits)),
            22 => {
                let shift = c % u128::from(bits);
                if shift == 0 {
                    a
                } else {
                    (a << shift) | (b >> (u128::from(bits) - shift))
                }
            }
            23 => *input
                .get(usize::try_from(a).map_err(|_| invalid())?)
                .ok_or_else(invalid)? as u128,
            24 => {
                if a >= tables as u128 || b >= 256 {
                    return Err(invalid());
                }
                program[table_start + a as usize * 256 + b as usize] as u128
            }
            _ => return Err(invalid()),
        } & word_mask;
        *values.get_mut(short(record, 2)).ok_or_else(invalid)? = result;
    }
    if written != (1u64 << 48) - 1 {
        return Err(invalid());
    }
    Ok(output)
}

pub(super) fn table(
    device: &[u8; 18],
    parameter: &[u8],
    constructor_parameter: u32,
) -> Result<Vec<u8>, Error> {
    let n = constructor_parameter as usize;
    let size = n
        .checked_mul(n)
        .and_then(|v| v.checked_mul(10))
        .and_then(|v| v.checked_add(662))
        .ok_or_else(invalid)?;
    if !(48..=MAX_TABLE_BYTES).contains(&size) {
        return Err(invalid());
    }
    let mixed = super::native_subscription_response_mixer::mix(device, parameter)?;
    let initial = transform(&mixed)?;
    let mut result = Vec::with_capacity(size);
    result.extend_from_slice(&initial);
    for i in 48..size {
        let index = i as u8;
        result.push(
            result[i - 28]
                ^ index
                    .wrapping_mul(result[i - 48])
                    .wrapping_add(index)
                    .wrapping_add(1),
        );
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_material_matches_original_instruction_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_decoder_blocks.json"
        ))
        .unwrap();
        for v in vectors.as_array().unwrap() {
            let input = std::array::from_fn(|i| v["input"][i].as_u64().unwrap() as u8);
            let expected: Vec<u8> = v["output"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(transform(&input).unwrap().as_slice(), expected);
        }
    }
    #[test]
    fn composed_tables_match_original_code_references() {
        use sha2::{Digest, Sha256};
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_decoder_table.json"
        ))
        .unwrap();
        for v in vectors.as_array().unwrap() {
            let device = std::array::from_fn(|i| v["device"][i].as_u64().unwrap() as u8);
            let parameter: Vec<u8> = v["parameter"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect();
            let output = table(
                &device,
                &parameter,
                v["constructor_parameter"].as_u64().unwrap() as u32,
            )
            .unwrap();
            assert_eq!(output.len(), v["table_bytes"].as_u64().unwrap() as usize);
            let expected: Vec<u8> = v["table_SHA256"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(Sha256::digest(&output).as_slice(), expected);
        }
    }
    #[test]
    fn table_size_is_bounded_before_allocation() {
        assert!(table(&[0; 18], &[1], u32::MAX).is_err());
        assert!(table(&[0; 18], &[1], 81).is_err());
    }
}

#[cfg(test)]
#[test]
fn compressed_bytes_match_original() {
    assert_eq!(
        PROGRAM.as_slice(),
        include_bytes!("data/native_subscription_decoder_blocks.bin")
    );
}
