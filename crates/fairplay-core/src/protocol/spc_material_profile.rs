//! Portable arithmetic profiles for the recovered material-compression stage.
//! Profiles contain typed integer expressions, never guest addresses or code.
use super::Error;

struct Node<'a> {
    op: u8,
    width: u8,
    parameter: u8,
    immediate: u64,
    references: &'a [u8],
}

impl Node<'_> {
    fn references(&self) -> impl Iterator<Item = usize> + '_ {
        self.references.chunks_exact(4).map(|raw| {
            u32::from_le_bytes(raw.try_into().expect("validated reference size")) as usize
        })
    }
}

/// Caller-owned, validated straight-line integer profile for material compression.
///
/// Caller profiles retain their selector, padding and path contracts. The
/// separate `spc::derive_certificate_material` operation bundles its supported
/// five-block arithmetic. This lower-level type does not initialize an exchange
/// or authenticate a CKC.
pub struct MaterialCompressionProfile<'a> {
    nodes: Vec<Node<'a>>,
    outputs: [usize; 4],
}

fn invalid(field: &'static str) -> Error {
    Error::InvalidMaterialProfile(field)
}

fn mask(width: u8) -> u64 {
    u64::MAX >> (64 - width)
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<usize, Error> {
    let raw = bytes
        .get(offset..offset + 4)
        .ok_or(Error::Truncated("material profile"))?;
    Ok(u32::from_le_bytes(raw.try_into().expect("fixed field")) as usize)
}

impl<'a> MaterialCompressionProfile<'a> {
    /// Parse `TMPKERN1`: 20 input words, four outputs, then typed expression nodes.
    /// Every reference must point backward and every operand must have its declared
    /// width. The input buffer must remain immutable for the profile's lifetime.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.get(..8) != Some(b"TMPKERN1".as_slice()) {
            return Err(invalid("header"));
        }
        if u32_at(bytes, 8)? != 20 || u32_at(bytes, 12)? != 4 {
            return Err(invalid("input/output arity"));
        }
        let count = u32_at(bytes, 16)?;
        if bytes.len() < 36 || count == 0 || count > (bytes.len() - 36) / 12 {
            return Err(invalid("node count"));
        }
        let outputs = [
            u32_at(bytes, 20)?,
            u32_at(bytes, 24)?,
            u32_at(bytes, 28)?,
            u32_at(bytes, 32)?,
        ];
        let mut nodes: Vec<Node<'a>> = Vec::with_capacity(count);
        let mut position = 36;
        for index in 0..count {
            let header = bytes
                .get(position..position + 12)
                .ok_or(Error::Truncated("material profile node"))?;
            let (op, width, arguments, parameter) = (header[0], header[1], header[2], header[3]);
            if !(1..=64).contains(&width) {
                return Err(invalid("node width"));
            }
            let immediate = u64::from_le_bytes(header[4..12].try_into().expect("fixed field"));
            position += 12;
            let end = position + usize::from(arguments) * 4;
            let references = bytes
                .get(position..end)
                .ok_or(Error::Truncated("material profile references"))?;
            position = end;
            let node = Node {
                op,
                width,
                parameter,
                immediate,
                references,
            };
            let indices: Vec<_> = node.references().collect();
            if indices.iter().any(|&reference| reference >= index) {
                return Err(invalid("forward reference"));
            }
            let widths: Vec<_> = indices
                .iter()
                .map(|&reference| nodes[reference].width)
                .collect();
            let same_width = widths.iter().all(|&operand| operand == width);
            let valid = match op {
                0 => arguments == 0 && width == 32 && immediate < 20,
                1 => arguments == 0 && immediate & !mask(width) == 0,
                2 | 3 | 5 | 6 | 7 => arguments >= 2 && same_width,
                4 => arguments == 1 && same_width,
                8 => widths.as_slice() == [1, width, width],
                9 => arguments == 2 && width == 1 && widths[0] == widths[1],
                10 => {
                    arguments >= 2
                        && widths.iter().map(|&v| u32::from(v)).sum::<u32>() == u32::from(width)
                }
                11 => {
                    arguments == 1
                        && u16::from(parameter) + u16::from(width) <= u16::from(widths[0])
                }
                12 | 13 => arguments == 1 && widths[0] < width,
                14 | 15 => arguments == 2 && same_width,
                _ => false,
            };
            if !valid || (op != 11 && parameter != 0) || (op > 1 && immediate != 0) {
                return Err(invalid("operand types or opcode"));
            }
            nodes.push(node);
        }
        if position != bytes.len() {
            return Err(invalid("trailing data"));
        }
        if outputs
            .iter()
            .any(|&output| output >= nodes.len() || nodes[output].width != 32)
        {
            return Err(invalid("output types"));
        }
        Ok(Self { nodes, outputs })
    }
}

/// Evaluate the recovered compression coordinate with explicit state and block
/// words. These are the profile's encoded words; this API does not label the
/// operation as a standard digest or construct its message/padding.
pub fn compress_material_words(
    profile: &MaterialCompressionProfile<'_>,
    state: &[u32; 4],
    block: &[u32; 16],
) -> [u32; 4] {
    let mut values: Vec<u64> = Vec::with_capacity(profile.nodes.len());
    for node in &profile.nodes {
        let mut references = node.references();
        let value = match node.op {
            0 => {
                let index = node.immediate as usize;
                u64::from(if index < 4 {
                    state[index]
                } else {
                    block[index - 4]
                })
            }
            1 => node.immediate,
            2 => references.fold(0u64, |total, index| total.wrapping_add(values[index])),
            3 => references.fold(1u64, |total, index| total.wrapping_mul(values[index])),
            4 => !values[references.next().expect("validated operand")],
            5 => references.fold(0u64, |total, index| total | values[index]),
            6 => references.fold(0u64, |total, index| total ^ values[index]),
            7 => references.fold(u64::MAX, |total, index| total & values[index]),
            8 => {
                let condition = values[references.next().expect("validated condition")];
                let yes = values[references.next().expect("validated true value")];
                let no = values[references.next().expect("validated false value")];
                if condition != 0 {
                    yes
                } else {
                    no
                }
            }
            9 => u64::from(
                values[references.next().expect("validated operand")]
                    == values[references.next().expect("validated operand")],
            ),
            10 => references.fold(0u64, |total, index| {
                total.wrapping_shl(u32::from(profile.nodes[index].width)) | values[index]
            }),
            11 => values[references.next().expect("validated operand")] >> node.parameter,
            12 => values[references.next().expect("validated operand")],
            13 => {
                let index = references.next().expect("validated operand");
                let width = profile.nodes[index].width;
                let value = values[index];
                if value & (1u64 << (width - 1)) != 0 {
                    value | !mask(width)
                } else {
                    value
                }
            }
            14 | 15 => {
                let value = values[references.next().expect("validated value")];
                let shift = values[references.next().expect("validated count")];
                if shift >= u64::from(node.width) {
                    0
                } else if node.op == 14 {
                    value << shift
                } else {
                    value >> shift
                }
            }
            _ => unreachable!("profile opcodes were validated"),
        };
        values.push(value & mask(node.width));
    }
    profile.outputs.map(|index| values[index] as u32)
}

/// Compress the observed certificate-derived initial-material message.
///
/// The message is the RSA modulus followed by the 32-byte certificate extension
/// suffix. It uses big-endian message words and the observed little-endian bit
/// length in its final block. The arithmetic profile and compiled initial state
/// remain explicit caller inputs. The result is four compression state words;
/// byte conversion/encoding and subsequent key derivation are separate stages.
pub fn compress_certificate_material(
    profile: &MaterialCompressionProfile<'_>,
    initial_state: &[u32; 4],
    modulus: &[u8; 256],
    suffix: &[u8; 32],
) -> [u32; 4] {
    fn words(bytes: &[u8]) -> [u32; 16] {
        std::array::from_fn(|i| {
            u32::from_be_bytes(bytes[4 * i..4 * i + 4].try_into().expect("fixed block"))
        })
    }
    let mut state = *initial_state;
    for block in modulus.chunks_exact(64) {
        state = compress_material_words(profile, &state, &words(block));
    }
    let mut final_block = [0u8; 64];
    final_block[..32].copy_from_slice(suffix);
    final_block[32] = 0x80;
    final_block[56..].copy_from_slice(&(288u64 * 8).to_le_bytes());
    compress_material_words(profile, &state, &words(&final_block))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_message_chaining_word_order_and_padding() {
        let profile = MaterialCompressionProfile::parse(include_bytes!(
            "fixtures/material_rolling_synthetic.bin"
        ))
        .unwrap();
        // Python generates the oracle with a closed weighted-sum expression,
        // independently of this routine's iterative block construction.
        let case = include_bytes!("fixtures/material_certificate_synthetic.bin");
        let state = std::array::from_fn(|i| {
            u32::from_be_bytes(case[288 + 4 * i..292 + 4 * i].try_into().unwrap())
        });
        let expected = std::array::from_fn(|i| {
            u32::from_be_bytes(case[304 + 4 * i..308 + 4 * i].try_into().unwrap())
        });
        assert_eq!(
            compress_certificate_material(
                &profile,
                &state,
                case[..256].try_into().unwrap(),
                case[256..288].try_into().unwrap(),
            ),
            expected,
        );
    }

    #[test]
    fn arithmetic_select_and_signed_extension() {
        let profile = MaterialCompressionProfile::parse(include_bytes!(
            "fixtures/material_arithmetic_synthetic.bin"
        ))
        .unwrap();
        for (a, b, c) in [
            (0u32, 0u32, 0u32),
            (u32::MAX, 1, 2),
            (0x8000_0000, 0x8000_0000, 3),
            (7, 7, 11),
        ] {
            let mut block = [0u32; 16];
            block[0] = c;
            let sum = a.wrapping_add(b.wrapping_mul(c));
            assert_eq!(
                compress_material_words(&profile, &[a, b, 0, 0], &block),
                [
                    sum,
                    a & 255,
                    if b >> 31 != 0 { u32::MAX } else { 0 },
                    if a == b { sum } else { a & 255 }
                ]
            );
        }
    }

    #[test]
    fn bit_operations_concat_and_total_shift_counts() {
        let profile = MaterialCompressionProfile::parse(include_bytes!(
            "fixtures/material_bitops_synthetic.bin"
        ))
        .unwrap();
        let (a, b, c) = (0xf1c3_a509u32, 0x8457_21d6u32, 0x1746_2298u32);
        for count in [0u32, 1, 7, 15, 31, 32, 63, 64, u32::MAX] {
            let mut block = [0u32; 16];
            block[0] = c;
            block[1] = count;
            assert_eq!(
                compress_material_words(&profile, &[a, b, 0, 0], &block),
                [
                    if count < 32 {
                        ((a | b) ^ !c) << count
                    } else {
                        0
                    },
                    if count < 32 { (a & b) >> count } else { 0 },
                    (a & 0xffff_0000) | (b & 0xffff),
                    a.wrapping_sub(1)
                ]
            );
        }
        let wide = MaterialCompressionProfile::parse(include_bytes!(
            "fixtures/material_wide_synthetic.bin"
        ))
        .unwrap();
        for a in [0u32, 2, u32::MAX] {
            for shift in [0u32, 31, 32, 63, 64, u32::MAX] {
                let mut block = [0u32; 16];
                block[0] = shift;
                let left = if shift < 64 {
                    1u64.wrapping_sub(u64::from(a)) << shift
                } else {
                    0
                };
                let right = if shift < 64 {
                    u64::from(a).wrapping_sub(1) >> shift
                } else {
                    0
                };
                assert_eq!(
                    compress_material_words(&wide, &[a, 0, 0, 0], &block),
                    [
                        left as u32,
                        (left >> 32) as u32,
                        right as u32,
                        (right >> 32) as u32
                    ]
                );
            }
        }
    }

    #[test]
    fn reject_truncation_forward_references_and_invalid_types() {
        let valid = include_bytes!("fixtures/material_arithmetic_synthetic.bin");
        for length in 0..valid.len() {
            assert!(MaterialCompressionProfile::parse(&valid[..length]).is_err());
        }
        for (offset, value) in [(36usize, 255u8), (37, 0)] {
            let mut invalid = valid.to_vec();
            invalid[offset] = value;
            assert!(MaterialCompressionProfile::parse(&invalid).is_err());
        }
        let mut invalid = valid.to_vec();
        invalid[84..88].copy_from_slice(&3u32.to_le_bytes());
        assert!(MaterialCompressionProfile::parse(&invalid).is_err());
        let mut invalid = valid.to_vec();
        invalid.push(0);
        assert!(MaterialCompressionProfile::parse(&invalid).is_err());
    }
}
