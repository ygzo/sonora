//! Explicit-input SINF processing for the observed native AAC SDK profile.
//!
//! The caller supplies logical working material, the selected 16-byte header,
//! and its payload. The working material is a distinct boundary from the
//! decoded account disk record; their acquisition/connection remains separate.
//! This module does not authenticate CMS, import account keys, or construct a
//! playback context. No account snapshot, address, or SDK binary is required.

use super::Error;

const PROGRAM: &[u8; 156492] = include_bytes!("data/native_aac_sinf_program.bin");
const INITIAL: &[u8; 18820] = include_bytes!("data/native_aac_sinf_initial_words.bin");
// Opcode 88 can reach every remainder modulo the immutable register3320=19584.
// Export the entire domain, including entries absent from the original trace.
const BYTE_LOOKUP: &[u8; 19584] = include_bytes!("data/native_aac_sinf_byte_lookup.bin");
const MASK: u32 = 0x5c44_c60d;
const REGISTER_COUNT: usize = 4705;
const LENGTH_SLOT: usize = 2190;

/// First logical byte pass over the decoded 384-byte account record.
///
/// Fully expanded symbolic expressions reproduce every native input/output
/// byte and this mapping for all 256 raw values at each of 384 positions.
/// The source XOR decoding matches the independently decoded account record;
/// destination address encoding is excluded from this logical operation.
/// The later 24-block preparation transform is a separate operation.
pub fn prepare_account_record_first_pass(record: &[u8; 384]) -> [u8; 384] {
    std::array::from_fn(|i| record[i].wrapping_add(155u8.wrapping_sub((i as u8).wrapping_mul(37))))
}

/// Logical results before the native context's storage encoding.
///
/// These words are not asserted to be a raw content key or a registered handle.
/// The working material and header reflect the operation's in-place updates.
pub struct SinfProcessingResult {
    pub context_words: [u32; 88],
    pub working_material: [u8; 384],
    pub header: [u8; 16],
}

/// Process a selected supported license record with matching account material.
///
/// The preparation identity is `[license selector, account DSID]`. `source`
/// is the matching 60-byte preparation source, whose acquisition remains
/// separate. This operation does not authenticate or import the license.
pub fn process_sinf_license_record(
    retained_record: &[u8; 384],
    parameter: &[u8; 16],
    account_dsid: u64,
    record: &super::native_aac_license::NativeAacProcessingRecord<'_>,
    source: &[u8; 60],
) -> Result<SinfProcessingResult, Error> {
    let working = super::native_aac_account::build_preparation_working_buffer(
        &[record.selector(), account_dsid],
        source,
    )?;
    process_sinf_account_material(
        retained_record,
        parameter,
        &working,
        record.header(),
        record.payload(),
    )
}

/// Prepare the selected account material and process an observed SINF payload.
///
/// Every argument must belong to the same authenticated account/request. This
/// composes the logical processing stages; it does not validate the license
/// envelope or select an account record, and returns no registered handle.
pub fn process_sinf_account_material(
    retained_record: &[u8; 384],
    parameter: &[u8; 16],
    preparation_working: &[u8; 128],
    header: &[u8; 16],
    payload: &[u8],
) -> Result<SinfProcessingResult, Error> {
    let material = super::native_aac_account::prepare_account_material(
        retained_record,
        parameter,
        preparation_working,
    )?;
    process_sinf_working_material(&material, header, payload)
}

fn invalid() -> Error {
    Error::InvalidMaterialProfile("native AAC SINF processing")
}

fn read_word(bytes: &[u8], index: usize) -> u32 {
    let i = index * 4;
    u32::from_le_bytes(bytes[i..i + 4].try_into().expect("fixed SDK word table"))
}

fn pool_word(index: u32) -> u32 {
    read_word(PROGRAM, (index % 39123) as usize)
}

fn program_word(pc: u32) -> u32 {
    let index = (pc.wrapping_mul(0x32c8) ^ 0x99df_efdd)
        .wrapping_add(pc.wrapping_mul(0x6590) & 0x33bf_dfb0)
        .wrapping_add(0x6bba_d4eb);
    pool_word(index) ^ (pc ^ MASK)
}

fn constant_word(x: u32) -> u32 {
    let index = (x.wrapping_mul(0x32c8) ^ 0x777b_ee7f)
        .wrapping_add(x.wrapping_mul(0x6590) & 0xeef7_dcf0)
        .wrapping_add(0x8884_1181);
    let encoded = x ^ MASK;
    let v = (encoded ^ 0xc8ec_0875).wrapping_add(encoded ^ 0x5c44_c633);
    v.wrapping_sub(v.wrapping_mul(2) & 0x5aa0_16dc)
        .wrapping_add(0x2d50_0b6e)
        ^ pool_word(index)
        ^ 0xcae1_23df
        ^ MASK
}

// Only length slot 2190 varies. Original initialization from code/read-only
// tables was checked in fresh synthetic layouts; a symbolic u32 length affects
// no control flow or memory addresses and is copied unchanged into this slot.
fn initial_registers(length: u32) -> Box<[u32; REGISTER_COUNT]> {
    let mut words = Box::new(std::array::from_fn(|i| read_word(INITIAL, i)));
    words[LENGTH_SLOT] = length;
    words
}

enum Buffer {
    Bytes(Vec<Option<u8>>),
    Words(Vec<Option<u32>>),
}

impl Buffer {
    fn new(slot: usize, bytes: usize) -> Result<Self, Error> {
        if bytes == 0 || bytes > 65536 {
            return Err(invalid());
        }
        if matches!(slot, 4 | 8) {
            Ok(Self::Bytes(vec![None; bytes]))
        } else if bytes % 4 == 0 {
            Ok(Self::Words(vec![None; bytes / 4]))
        } else {
            Err(invalid())
        }
    }

    fn read(&self, index: usize) -> Result<u32, Error> {
        match self {
            Self::Bytes(bytes) => bytes.get(index).copied().flatten().map(u32::from),
            Self::Words(words) => words.get(index).copied().flatten(),
        }
        .ok_or_else(invalid)
    }

    fn write(&mut self, index: usize, value: u32) -> Result<(), Error> {
        match self {
            Self::Bytes(bytes) => *bytes.get_mut(index).ok_or_else(invalid)? = Some(value as u8),
            Self::Words(words) => *words.get_mut(index).ok_or_else(invalid)? = Some(value),
        }
        Ok(())
    }
}

enum StorageOp {
    Allocate(usize),
    IsNull(usize),
    Load(usize),
    Store(usize),
    Free(usize),
}

// Slot order follows the eighteen independent native local buffer cells.
fn storage_op(opcode: u32) -> Option<StorageOp> {
    use StorageOp::*;
    Some(match opcode {
        17 => Allocate(0),
        95 => Allocate(1),
        123 => Allocate(2),
        90 => Allocate(3),
        31 => Allocate(4),
        22 => Allocate(5),
        43 => Allocate(6),
        127 => Allocate(7),
        103 => Allocate(8),
        47 => Allocate(9),
        66 => Allocate(10),
        46 => Allocate(11),
        11 => Allocate(12),
        20 => Allocate(13),
        36 => Allocate(14),
        48 => Allocate(15),
        23 => Allocate(16),
        25 => Allocate(17),
        34 => IsNull(0),
        69 => IsNull(1),
        6 => IsNull(2),
        2 => IsNull(3),
        16 => IsNull(4),
        73 => IsNull(5),
        82 => IsNull(6),
        70 => IsNull(7),
        124 => IsNull(8),
        9 => IsNull(9),
        10 => IsNull(10),
        38 => IsNull(11),
        68 => IsNull(12),
        121 => IsNull(13),
        33 => IsNull(14),
        26 => IsNull(15),
        18 => IsNull(16),
        126 => IsNull(17),
        76 => Load(0),
        85 => Load(1),
        40 => Load(2),
        37 => Load(3),
        28 => Load(4),
        113 => Load(5),
        79 => Load(6),
        99 => Load(7),
        91 => Load(8),
        27 => Load(9),
        80 => Load(10),
        112 => Load(11),
        5 => Load(12),
        100 => Load(13),
        13 => Load(14),
        94 => Load(15),
        78 => Load(16),
        104 => Load(17),
        86 => Store(0),
        39 => Store(1),
        49 => Store(2),
        29 => Store(3),
        19 => Store(4),
        101 => Store(5),
        45 => Store(6),
        12 => Store(7),
        50 => Store(8),
        109 => Store(9),
        116 => Store(10),
        98 => Store(11),
        4 => Store(12),
        125 => Store(13),
        102 => Store(14),
        89 => Store(15),
        42 => Store(16),
        108 => Store(17),
        7 => Free(0),
        118 => Free(1),
        92 => Free(2),
        83 => Free(3),
        87 => Free(4),
        1 => Free(5),
        30 => Free(6),
        64 => Free(7),
        75 => Free(8),
        3 => Free(9),
        117 => Free(10),
        110 => Free(11),
        35 => Free(12),
        81 => Free(13),
        93 => Free(14),
        51 => Free(15),
        44 => Free(16),
        114 => Free(17),
        _ => return None,
    })
}

struct Machine {
    registers: Box<[u32; REGISTER_COUNT]>,
    buffers: [Option<Buffer>; 18],
    output: [Option<u32>; 88],
    material: [u8; 384],
    header: [u8; 16],
}

impl Machine {
    fn get(&self, i: usize) -> Result<u32, Error> {
        self.registers.get(i).copied().ok_or_else(invalid)
    }

    fn set(&mut self, i: usize, value: u32) -> Result<(), Error> {
        let value = if i < 1970 { value & 255 } else { value };
        *self.registers.get_mut(i).ok_or_else(invalid)? = value;
        Ok(())
    }

    fn run(&mut self, payload: &[u8]) -> Result<(), Error> {
        let mut pc = 14u32;
        let limit = 400_000 + payload.len() * 160;
        for _ in 0..limit {
            if pc == 27122 {
                return Ok(());
            }
            if pc > 27122 || pc % 2 != 0 {
                return Err(invalid());
            }
            let (first, second) = (program_word(pc), program_word(pc + 1));
            let op = (first >> 16) ^ 0x59e9;
            let d = ((first & 65535) ^ 0x48b2) as usize;
            let h = ((second >> 16) ^ 0x59aa) as usize;
            let l = ((second & 65535) ^ 0x48b2) as usize;
            let mut next = pc + 2;
            match op {
                0 => {
                    let i = self.get(d)? as usize;
                    let value = self.get(h)?;
                    *self.output.get_mut(i).ok_or_else(invalid)? = Some(value);
                }
                71 => {
                    let i = self.get(h)? as usize;
                    let value = self.output.get(i).copied().flatten().ok_or_else(invalid)?;
                    self.set(d, value)?;
                }
                8 => self.set(d, self.get(h)?.wrapping_add(self.get(l)?))?,
                96 => self.set(d, self.get(h)?.wrapping_sub(self.get(l)?))?,
                84 => self.set(d, self.get(h)? & self.get(l)?)?,
                106 => self.set(d, self.get(h)? ^ self.get(l)?)?,
                32 => self.set(d, self.get(h)? | self.get(l)?)?,
                119 => self.set(d, self.get(h)?.wrapping_mul(self.get(l)?))?,
                65 => self.set(d, self.get(h)?.wrapping_shr(self.get(l)?))?,
                77 => self.set(d, self.get(h)?.wrapping_shl(self.get(l)?))?,
                24 => self.set(d, u32::from(self.get(h)? == self.get(l)?))?,
                111 => self.set(d, u32::from(self.get(h)? != 0 && self.get(l)? != 0))?,
                115 => self.set(d, u32::from(self.get(l)? < self.get(h)?))?,
                120 => self.set(d, u32::from(self.get(l)? <= self.get(h)?))?,
                15 | 74 => {
                    let (a, b) = (self.get(h)?, self.get(l)?);
                    if b == 0 {
                        return Err(invalid());
                    }
                    self.set(d, if op == 15 { a / b } else { a % b })?;
                }
                14 => {
                    if self.get(h)? == 0 {
                        next = self.get(d)?.wrapping_add(2);
                    }
                }
                41 => {
                    let value = *self
                        .material
                        .get(self.get(h)? as usize)
                        .ok_or_else(invalid)?;
                    self.set(d, value.into())?;
                }
                107 => {
                    let (i, value) = (self.get(d)? as usize, self.get(h)? as u8);
                    *self.material.get_mut(i).ok_or_else(invalid)? = value;
                }
                21 | 72 => {
                    let source = if op == 21 { payload } else { &self.header };
                    let value = *source.get(self.get(h)? as usize).ok_or_else(invalid)?;
                    self.set(d, value.into())?;
                }
                97 => {
                    let (i, value) = (self.get(d)? as usize, self.get(h)? as u8);
                    *self.header.get_mut(i).ok_or_else(invalid)? = value;
                }
                88 => {
                    let value = *BYTE_LOOKUP.get(self.get(h)? as usize).ok_or_else(invalid)?;
                    self.set(d, value.into())?;
                }
                105 => self.set(d, constant_word(self.get(h)?))?,
                122 => {}
                _ => match storage_op(op).ok_or_else(invalid)? {
                    StorageOp::Allocate(slot) => {
                        self.buffers[slot] = Some(Buffer::new(slot, self.get(h)? as usize)?);
                    }
                    StorageOp::IsNull(slot) => {
                        self.set(d, u32::from(self.buffers[slot].is_none()))?
                    }
                    StorageOp::Load(slot) => {
                        let value = self.buffers[slot]
                            .as_ref()
                            .ok_or_else(invalid)?
                            .read(self.get(h)? as usize)?;
                        self.set(d, value)?;
                    }
                    StorageOp::Store(slot) => {
                        let (i, value) = (self.get(d)? as usize, self.get(h)?);
                        self.buffers[slot]
                            .as_mut()
                            .ok_or_else(invalid)?
                            .write(i, value)?;
                    }
                    StorageOp::Free(slot) => self.buffers[slot] = None,
                },
            }
            pc = next;
        }
        Err(invalid())
    }
}

/// Execute the recovered SINF processing core on explicit logical inputs.
///
/// `working_material` is the 384-byte material at the native processor's input
/// boundary. It must not be substituted with an encrypted disk span or an
/// address-masked allocation. Deriving this boundary from account state remains
/// separate. The selected payload must contain complete 16-byte blocks.
///
/// This bounded operation rejects unknown instructions, uninitialized reads,
/// invalid indices and incomplete output. Its result does not itself establish
/// successful CMS authentication or provide a registered decryption context.
pub fn process_sinf_working_material(
    working_material: &[u8; 384],
    header: &[u8; 16],
    payload: &[u8],
) -> Result<SinfProcessingResult, Error> {
    if payload.is_empty() || payload.len() > 65536 || payload.len() % 16 != 0 {
        return Err(Error::InvalidLength("native AAC SINF payload"));
    }
    let mut machine = Machine {
        registers: initial_registers(payload.len() as u32),
        buffers: std::array::from_fn(|_| None),
        output: [None; 88],
        material: *working_material,
        header: *header,
    };
    machine.run(payload)?;
    let mut context_words = [0; 88];
    for (word, value) in context_words.iter_mut().zip(machine.output) {
        *word = value.ok_or_else(invalid)?;
    }
    Ok(SinfProcessingResult {
        context_words,
        working_material: machine.material,
        header: machine.header,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_static_lookup_domain_matches_original_instruction_oracle() {
        use sha2::{Digest, Sha256};
        // All 19,584 outputs were independently computed by the original
        // x86 opcode handler, including the fresh SINF's index 19,574.
        assert_eq!(initial_registers(320)[3320] as usize, BYTE_LOOKUP.len());
        assert_eq!(
            format!("{:x}", Sha256::digest(BYTE_LOOKUP)),
            "6115233b9c7b8813d8f8c01af891278546e248d53cc5b2f0b3462e7450361f31"
        );
    }

    #[test]
    fn initialization_matches_original_capture_free_vectors() {
        use sha2::{Digest, Sha256};
        // Original x86 initialization, independently run from unknown synthetic
        // stack/heap memory in two layouts. No native account data was used.
        for (length, expected) in [
            (
                320,
                "632ced5616df3586805e9f361a7221c1f9e23cb4c2a0f83573a4db4778731275",
            ),
            (
                321,
                "493cecddf7001df7b25d74dd502a4ab7e232e92a24eb87f36a816a5e8f42e32b",
            ),
        ] {
            let words = initial_registers(length);
            let mut digest = Sha256::new();
            for word in words.iter() {
                digest.update(word.to_le_bytes());
            }
            assert_eq!(format!("{:x}", digest.finalize()), expected);
        }
    }

    #[test]
    fn uninitialized_words_cannot_be_read() {
        let mut buffer = Buffer::new(0, 16).unwrap();
        assert!(buffer.read(0).is_err());
        buffer.write(1, 0x1234).unwrap();
        assert_eq!(buffer.read(1), Ok(0x1234));
        assert!(buffer.read(0).is_err());
        assert!(buffer.write(4, 0).is_err());
    }
}
