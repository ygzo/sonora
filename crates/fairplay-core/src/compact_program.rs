//! Shared on-disk operand representation. All data is little endian; no layout casts.
pub(crate) struct Operand {
    pub kind: u8,
    pub reg: u8,
    pub bytes: u8,
    pub shift: u8,
    pub base: i8,
    pub index: i8,
    pub scale: u8,
    pub value: u64,
}
pub(crate) fn decode(word: u64, constants: &[u8]) -> Operand {
    let value = if word & (1 << 31) == 0 {
        word >> 32
    } else {
        let offset = ((word >> 32) as usize) * 8;
        u64::from_le_bytes(
            constants[offset..offset + 8]
                .try_into()
                .expect("validated embedded instruction constant index"),
        )
    };
    Operand {
        kind: (word & 7) as u8,
        reg: ((word >> 3) & 31) as u8,
        bytes: ((word >> 8) & 31) as u8,
        shift: ((word >> 13) & 15) as u8,
        base: (((word >> 17) & 31) as i8) - 2,
        index: (((word >> 22) & 31) as i8) - 2,
        scale: ((word >> 27) & 15) as u8,
        value,
    }
}

/// Expanded compact bytes live only while the typed instruction cache is built.
/// Sizes come from checked-in data, never account or network input.
pub(crate) struct ProgramBytes {
    bytes: Vec<u8>,
    instruction_bytes: usize,
}
impl ProgramBytes {
    pub fn inflate(data: &[u8], expected_count: usize) -> Self {
        assert_eq!(
            data.get(..4),
            Some(b"TMP2".as_slice()),
            "embedded program format"
        );
        let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let pool_size = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        assert_eq!(count, expected_count, "embedded program instruction count");
        assert_eq!(pool_size % 8, 0, "embedded program constant alignment");
        assert!(
            pool_size <= count * 3 * 8,
            "embedded program constant bound"
        );
        let instruction_bytes = count * 32;
        let columns = inflate_block(&data[12..], instruction_bytes + pool_size);
        let bytes = restore_rows(&columns, count);
        Self {
            bytes,
            instruction_bytes,
        }
    }
    pub fn rows(&self) -> std::slice::ChunksExact<'_, u8> {
        self.bytes[..self.instruction_bytes].chunks_exact(32)
    }
    pub fn operand(&self, word: u64) -> Operand {
        decode(word, &self.bytes[self.instruction_bytes..])
    }
}

// An 8-by-8 byte transpose uses word masks instead of 64 scalar byte loads.
// Each input word holds eight adjacent rows from one byte column.
#[inline]
fn transpose8(mut words: [u64; 8]) -> [u64; 8] {
    macro_rules! swap {
        ($a:expr, $b:expr, $shift:expr, $mask:expr) => {
            let t = ((words[$a] >> $shift) ^ words[$b]) & $mask;
            words[$a] ^= t << $shift;
            words[$b] ^= t;
        };
    }
    swap!(0, 1, 8, 0x00ff00ff00ff00ff);
    swap!(2, 3, 8, 0x00ff00ff00ff00ff);
    swap!(4, 5, 8, 0x00ff00ff00ff00ff);
    swap!(6, 7, 8, 0x00ff00ff00ff00ff);
    swap!(0, 2, 16, 0x0000ffff0000ffff);
    swap!(1, 3, 16, 0x0000ffff0000ffff);
    swap!(4, 6, 16, 0x0000ffff0000ffff);
    swap!(5, 7, 16, 0x0000ffff0000ffff);
    swap!(0, 4, 32, 0x00000000ffffffff);
    swap!(1, 5, 32, 0x00000000ffffffff);
    swap!(2, 6, 32, 0x00000000ffffffff);
    swap!(3, 7, 32, 0x00000000ffffffff);
    words
}

fn restore_rows(columns: &[u8], count: usize) -> Vec<u8> {
    let instruction_bytes = count * 32;
    let mut bytes = vec![0; columns.len()];
    let full = count / 8 * 8;
    for column in (0..32).step_by(8) {
        for index in (0..full).step_by(8) {
            let words = std::array::from_fn(|i| {
                let start = (column + i) * count + index;
                u64::from_le_bytes(columns[start..start + 8].try_into().unwrap())
            });
            for (i, word) in transpose8(words).iter().enumerate() {
                let start = (index + i) * 32 + column;
                bytes[start..start + 8].copy_from_slice(&word.to_le_bytes());
            }
        }
        for index in full..count {
            for i in 0..8 {
                bytes[index * 32 + column + i] = columns[(column + i) * count + index];
            }
        }
    }
    let mut previous = 0u32;
    for row in bytes[..instruction_bytes].chunks_exact_mut(32) {
        let pc = u32::from_le_bytes(row[..4].try_into().unwrap()).wrapping_add(previous);
        row[..4].copy_from_slice(&pc.to_le_bytes());
        previous = pc;
    }
    bytes[instruction_bytes..].copy_from_slice(&columns[instruction_bytes..]);
    bytes
}

#[cfg(test)]
mod column_tests {
    use super::*;

    #[test]
    fn columns_restore_rows_constants_and_wrapping_addresses() {
        let mut random = 0x67452301efcdab89u64;
        for count in (0..=33).chain([63, 64, 65, 257, 1025]) {
            let mut original: Vec<u8> = (0..count * 32 + count.min(8) * 8)
                .map(|_| {
                    random ^= random << 13;
                    random ^= random >> 7;
                    random ^= random << 17;
                    random as u8
                })
                .collect();
            // The inverse is lossless even across a u32 PC wrap.
            let mut pc = u32::MAX - 4;
            for row in original[..count * 32].chunks_exact_mut(32) {
                row[..4].copy_from_slice(&pc.to_le_bytes());
                pc = pc.wrapping_add(7);
            }
            let mut rows = original[..count * 32].to_vec();
            let mut previous = 0u32;
            for row in rows.chunks_exact_mut(32) {
                let pc = u32::from_le_bytes(row[..4].try_into().unwrap());
                row[..4].copy_from_slice(&pc.wrapping_sub(previous).to_le_bytes());
                previous = pc;
            }
            let mut columns = Vec::new();
            for column in 0..32 {
                columns.extend(rows.chunks_exact(32).map(|row| row[column]));
            }
            columns.extend_from_slice(&original[count * 32..]);
            let mut packed = b"TMP2".to_vec();
            packed.extend_from_slice(&(count as u32).to_le_bytes());
            packed.extend_from_slice(&((original.len() - count * 32) as u32).to_le_bytes());
            packed.extend(lz4_flex::block::compress(&columns));
            let program = ProgramBytes::inflate(&packed, count);
            assert_eq!(program.bytes, original, "count {count}");
            assert_eq!(program.rows().count(), count);
        }
    }
}

// Protocol operation fields retain the evaluator's compact notation:
// operand kind/register/width/shift/base/index/scale/value; then instruction
// site/opcode/length/operand count. Client programs use a different header.
#[cfg(feature = "protocol")]
#[derive(Clone, Copy, Default)]
pub(crate) struct OperationOperand {
    pub k: u8,
    pub r: u8,
    pub n: u8,
    pub s: u8,
    pub b: u8,
    pub i: u8,
    pub c: u8,
    pub v: u64,
}
#[cfg(feature = "protocol")]
#[derive(Clone, Copy)]
pub(crate) struct Operation {
    pub pc: u32,
    pub op: u8,
    pub n: u8,
    pub count: u8,
    pub a: [OperationOperand; 3],
}
/// Only immutable instructions are cached; callers own all execution state.
#[cfg(feature = "protocol")]
pub(crate) struct OperationProgram {
    packed: &'static [u8],
    count: usize,
    decoded: std::sync::OnceLock<Box<[Operation]>>,
}
#[cfg(feature = "protocol")]
impl OperationProgram {
    pub const fn new(packed: &'static [u8], count: usize) -> Self {
        Self {
            packed,
            count,
            decoded: std::sync::OnceLock::new(),
        }
    }
    pub fn as_slice(&self) -> &[Operation] {
        self.decoded.get_or_init(|| {
            let data = ProgramBytes::inflate(self.packed, self.count);
            data.rows()
                .map(|row| Operation {
                    pc: u32::from_le_bytes(row[..4].try_into().unwrap()),
                    op: row[4],
                    n: row[5],
                    count: row[6],
                    a: std::array::from_fn(|index| {
                        let start = 8 + index * 8;
                        let a = data.operand(u64::from_le_bytes(
                            row[start..start + 8].try_into().unwrap(),
                        ));
                        OperationOperand {
                            k: a.kind,
                            r: a.reg,
                            n: a.bytes,
                            s: a.shift,
                            b: a.base as u8,
                            i: a.index as u8,
                            c: a.scale,
                            v: a.value,
                        }
                    }),
                })
                .collect()
        })
    }
    #[cfg(test)]
    pub fn assert_matches_original(&self, original: &[u8]) {
        let program = self.as_slice();
        assert_eq!(original.len(), program.len() * 56);
        for (instruction, row) in program.iter().zip(original.chunks_exact(56)) {
            assert_eq!(
                (
                    instruction.pc,
                    instruction.op,
                    instruction.n,
                    instruction.count
                ),
                (
                    u32::from_le_bytes(row[..4].try_into().unwrap()),
                    row[4],
                    row[5],
                    row[6]
                )
            );
            for (a, q) in instruction.a.iter().zip(row[8..].chunks_exact(16)) {
                assert_eq!(
                    (a.k, a.r, a.n, a.s, a.b, a.i, a.c, a.v),
                    (
                        q[0],
                        q[1],
                        q[2],
                        q[3],
                        q[4],
                        q[5],
                        q[6],
                        u64::from_le_bytes(q[8..16].try_into().unwrap())
                    )
                );
            }
        }
    }
}

fn inflate_block(data: &[u8], length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    let written = lz4_flex::block::decompress_into(data, &mut bytes)
        .expect("validated embedded program compression");
    assert_eq!(written, bytes.len(), "embedded program expanded length");
    bytes
}
/// Scalar programs keep their original format and borrow one immutable expansion.
#[cfg(feature = "protocol")]
pub(crate) struct EmbeddedBytes {
    packed: &'static [u8],
    length: usize,
    decoded: std::sync::OnceLock<Box<[u8]>>,
}
#[cfg(feature = "protocol")]
impl EmbeddedBytes {
    pub const fn new(packed: &'static [u8], length: usize) -> Self {
        Self {
            packed,
            length,
            decoded: std::sync::OnceLock::new(),
        }
    }
    pub fn as_slice(&self) -> &[u8] {
        self.decoded.get_or_init(|| {
            assert_eq!(
                self.packed.get(..4),
                Some(b"TMB1".as_slice()),
                "embedded byte program format"
            );
            let length = u32::from_le_bytes(self.packed[4..8].try_into().unwrap()) as usize;
            assert_eq!(length, self.length, "embedded byte program length");
            inflate_block(&self.packed[8..], self.length).into_boxed_slice()
        })
    }
}
