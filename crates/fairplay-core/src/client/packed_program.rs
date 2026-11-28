//! Compact embedded tables, decoded once into immutable typed instructions.
//! The execution loop uses the original instruction layout without per-step decoding.
macro_rules! packed_program {
    ($path:literal, $count:expr) => {
        static PROGRAM_STORAGE: &[u8] = include_bytes!(concat!($path, ".lz4"));
        static DECODED_PROGRAM: std::sync::OnceLock<Box<[Ins]>> = std::sync::OnceLock::new();
        #[derive(Clone, Copy)]
        struct PackedProgram;
        impl PackedProgram {
            #[inline(always)]
            fn as_slice(self) -> &'static [Ins] {
                DECODED_PROGRAM.get_or_init(|| {
                    let data =
                        crate::compact_program::ProgramBytes::inflate(PROGRAM_STORAGE, $count);
                    data.rows()
                        .map(|row| {
                            let pc = u32::from_le_bytes(row[..4].try_into().unwrap());
                            let next_op = u32::from_le_bytes(row[4..8].try_into().unwrap());
                            Ins {
                                pc,
                                next: next_op & 0xff_ffff,
                                op: (next_op >> 24) as u8,
                                args: std::array::from_fn(|index| {
                                    let start = 8 + index * 8;
                                    let word = u64::from_le_bytes(
                                        row[start..start + 8].try_into().unwrap(),
                                    );
                                    let decoded = data.operand(word);
                                    Arg {
                                        kind: decoded.kind,
                                        reg: decoded.reg,
                                        bytes: decoded.bytes,
                                        shift: decoded.shift,
                                        base: decoded.base,
                                        index: decoded.index,
                                        scale: decoded.scale,
                                        value: decoded.value,
                                    }
                                }),
                            }
                        })
                        .collect()
                })
            }
            #[inline(always)]
            fn binary_search_pc(self, pc: &u64) -> std::result::Result<usize, usize> {
                self.as_slice()
                    .binary_search_by_key(pc, |instruction| u64::from(instruction.pc))
            }
            #[inline(always)]
            fn instruction(self, index: usize) -> Ins {
                self.as_slice()[index]
            }
        }
        static PROGRAM: PackedProgram = PackedProgram;

        // Preserve the original tables as a test oracle, not runtime data.
        // This verifies every represented field, including unused operands and
        // negative register sentinels, rather than relying only on path fixtures.
        #[cfg(test)]
        #[test]
        fn compact_program_matches_original_fields() {
            let original: &[u8] = include_bytes!($path);
            assert_eq!(original.len(), $count * 64);
            for (index, row) in original.chunks_exact(64).enumerate() {
                let instruction = PROGRAM.instruction(index);
                assert_eq!(
                    instruction.pc,
                    u32::from_le_bytes(row[0..4].try_into().unwrap())
                );
                assert_eq!(
                    instruction.next,
                    u32::from_le_bytes(row[4..8].try_into().unwrap())
                );
                assert_eq!(instruction.op, row[8]);
                assert_eq!(
                    PROGRAM.binary_search_pc(&u64::from(instruction.pc)),
                    Ok(index)
                );
                for (a, raw) in instruction.args.iter().zip(row[16..].chunks_exact(16)) {
                    assert_eq!(
                        (a.kind, a.reg, a.bytes, a.shift, a.base, a.index, a.scale),
                        (
                            raw[0],
                            raw[1],
                            raw[2],
                            raw[3],
                            raw[4] as i8,
                            raw[5] as i8,
                            raw[6]
                        )
                    );
                    assert_eq!(a.value, u64::from_le_bytes(raw[8..16].try_into().unwrap()));
                }
            }
            assert_eq!(PROGRAM.binary_search_pc(&u64::MAX), Err($count));
        }
    };
}
