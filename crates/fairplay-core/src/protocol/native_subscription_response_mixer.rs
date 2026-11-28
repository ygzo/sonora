//! Logical record-decoder mixing, before the separate block-processing stage.
use super::Error;

const INITIAL: &[u8; 304] = include_bytes!("data/native_subscription_decoder_mixer.bin");

fn polynomial(device: u8, local_a: u8, local_b: u8, local_c: u8) -> u8 {
    let a = u32::from(device) << 8 | u32::from(local_c);
    let b = u32::from(local_a) << 8 | u32::from(local_b);
    let value = 0xa14bu32
        .wrapping_mul(a)
        .wrapping_mul(b.wrapping_pow(5))
        .wrapping_add(0xf707u32.wrapping_mul(a.wrapping_pow(5)).wrapping_mul(b))
        .wrapping_add(0x7e0d);
    (value % 0xf6eb) as u8
}

fn substitute(device: u8, local: u8, permutation: &[u8]) -> u8 {
    let d = u32::from(device);
    let c = u32::from(local);
    let value = 231u32
        .wrapping_mul(d.wrapping_pow(2))
        .wrapping_mul(c)
        .wrapping_add(d.wrapping_pow(2).wrapping_mul(c.wrapping_pow(2)))
        .wrapping_add(117u32.wrapping_mul(c.wrapping_pow(4)))
        .wrapping_add(
            11u32
                .wrapping_mul(d.wrapping_pow(3))
                .wrapping_mul(c.wrapping_pow(4)),
        )
        .wrapping_add(d % (c | 1));
    let index = (value % 797).wrapping_mul(129).wrapping_add(201) as u8;
    permutation[usize::from(index)]
}

fn feedback(x: u8, device: u8, middle: u8, low: u8, parameter: &[u8]) -> u8 {
    let packed = u32::from_be_bytes([x, device, middle, low]);
    let mixed = packed.wrapping_mul(0xed120a);
    let index = mixed.wrapping_add(0x08d907ea) as usize % parameter.len();
    let value = mixed
        .wrapping_add(u32::from(parameter[index]))
        .wrapping_add(0x88d907ea);
    let [x, y, z, _] = value.to_le_bytes();
    x.wrapping_pow(3)
        .wrapping_add(y.wrapping_pow(5))
        .wrapping_add(z.wrapping_pow(7))
        .wrapping_add(z)
}

pub(super) fn mix(device: &[u8; 18], parameter: &[u8]) -> Result<[u8; 48], Error> {
    if !(1..=16).contains(&parameter.len()) || usize::from(parameter[0]) != parameter.len() {
        return Err(Error::InvalidMaterialProfile(
            "subscription decoder parameter",
        ));
    }
    let permutation = &INITIAL[..256];
    let mut b: [u8; 16] = INITIAL[256..272].try_into().unwrap();
    let mut c: [u8; 16] = INITIAL[272..288].try_into().unwrap();
    for round in 0..246usize {
        let counter = 0xebb20e39u32.wrapping_add((round as u32).wrapping_mul(0x93ab));
        let selector = u32::from(permutation[round])
            .wrapping_mul(counter)
            .wrapping_add(0xa0295871)
            % 5;
        let i = (9 * round + 15) & 15;
        match selector {
            0 => c[i] = substitute(device[(5 * round + 8) % 18], c[i], permutation),
            1 => {
                c[i] = polynomial(
                    device[(i + 5) % 18],
                    c[i],
                    c[(9 * round + 2) & 15],
                    c[(9 * round + 8) & 15],
                );
            }
            _ => {
                if selector == 2 {
                    c[i] = 29u8.wrapping_sub(3u8.wrapping_mul(permutation[usize::from(c[i])]));
                    c[i] ^= device[(i + round + 11) % 18];
                    b[i] = c[i].wrapping_add(1);
                }
                if selector == 2 || selector == 3 {
                    b[i] = b[i].wrapping_add(1);
                }
                c[i] = feedback(
                    c[i],
                    device[(i + 17) % 18],
                    c[(2 * round + 14) & 15],
                    c[(i * i + 1) & 15],
                    parameter,
                );
            }
        }
    }
    let mut result = [0u8; 48];
    result[..16].copy_from_slice(&b);
    result[16..32].copy_from_slice(&c);
    result[32..].copy_from_slice(&INITIAL[288..]);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_varied_original_instruction_executions() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_decoder_mixer.json"
        ))
        .unwrap();
        fn bytes(v: &serde_json::Value) -> Vec<u8> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u8)
                .collect()
        }
        for vector in vectors.as_array().unwrap() {
            let device: [u8; 18] = bytes(&vector["device"]).try_into().unwrap();
            assert_eq!(
                mix(&device, &bytes(&vector["parameter"]))
                    .unwrap()
                    .as_slice(),
                bytes(&vector["output"])
            );
        }
    }
    #[test]
    fn rejects_invalid_parameter_framing() {
        for parameter in [&[][..], &[0][..], &[2][..], &[1, 0][..], &[17; 17][..]] {
            assert!(mix(&[0; 18], parameter).is_err());
        }
    }
}
