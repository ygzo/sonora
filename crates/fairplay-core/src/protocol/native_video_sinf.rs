//! Explicit logical processing for the native video SINF profile.
//!
//! The caller supplies matching prepared account material and license bytes.
//! This does not authenticate CMS, select account material, or register a key.
//! Unknown opcodes and uninitialized reads fail; no runtime addresses are inputs.
use super::{native_aac_sinf::SinfProcessingResult, Error};
const PROGRAM: &[u8; 156000] = include_bytes!("data/native_video_sinf_program.bin");
const BYTE_LOOKUP: &[u8; 19584] = include_bytes!("data/native_video_sinf_byte_lookup.bin");
const MASK: u32 = 0x5c44_c60d;
const REGISTER_COUNT: usize = 4680;
const BYTE_REGISTER_COUNT: usize = 1936;
const LENGTH_SLOT: usize = 3732;
const MAX_BUFFER_BYTES: usize = 65536;
fn invalid() -> Error {
    Error::InvalidMaterialProfile("native video SINF processing")
}
fn pool_word(index: u32) -> u32 {
    let i = (index as usize % 39000) * 4;
    u32::from_le_bytes(PROGRAM[i..i + 4].try_into().expect("fixed word pool"))
}
fn program_word(pc: u32) -> u32 {
    let x = pc ^ 12;
    let index = x
        .wrapping_mul(0x6aab)
        .wrapping_sub(x.wrapping_mul(0xd556) & 0xb889_8c1a)
        .wrapping_add(MASK)
        ^ MASK;
    pool_word(index) ^ (pc ^ MASK)
}
fn initial_registers(length: u32) -> Box<[u32; REGISTER_COUNT]> {
    let mut words = Box::new(std::array::from_fn(|i| {
        let i = i as u32;
        let x = i ^ 3;
        let delta = (i & 0x0265_0214) ^ (x & 0x67e7_5b37);
        let x = x
            .wrapping_sub(delta.wrapping_mul(2))
            .wrapping_add(0x6582_5923)
            ^ 0x6582_5923;
        let index = (x.wrapping_mul(0x6aab) ^ 0x7ff7_e7f7)
            .wrapping_add(x.wrapping_mul(0xd556) & 0xffef_cfee)
            .wrapping_add(0xb7d3_9a01);
        pool_word(index) ^ 0xfd3c_e28d
    }));
    words[LENGTH_SLOT] = length;
    words
}
fn constant_word(x: u32) -> u32 {
    let x = x ^ 0x13;
    let index = (x.wrapping_mul(0x6aab) ^ 0xcd5b_5ef6)
        .wrapping_add(x.wrapping_mul(0xd556) & 0x9ab6_bdec)
        .wrapping_add(0x5ea3_aee7);
    let value = pool_word(index);
    let c = ((value >> 4) & 0x0f91_b511) ^ 0x0411_0110;
    let c = c
        .wrapping_sub(c.wrapping_mul(2) & 0x0b23_2222)
        .wrapping_add(0xd5f7_dbd5)
        ^ 0x54d3_dba5;
    let c = c
        .wrapping_sub(c.wrapping_mul(2) & 0xe7c2_5628)
        .wrapping_add(0x73e1_2b14);
    c ^ value ^ 0xe07e_2d38 ^ MASK
}
#[derive(Clone, Copy)]
enum StorageOp {
    Allocate,
    Free,
    IsNull,
    Load,
    Store,
}
fn storage_op(op: u32) -> Option<(StorageOp, usize)> {
    use StorageOp::*;
    Some(match op {
        0 => (Free, 15),
        1 => (Load, 7),
        2 => (Free, 14),
        5 => (Free, 9),
        6 => (Allocate, 9),
        7 => (IsNull, 7),
        9 => (Store, 3),
        10 => (Allocate, 6),
        11 => (Free, 11),
        12 => (IsNull, 16),
        15 => (Allocate, 0),
        16 => (Load, 15),
        18 => (Allocate, 12),
        21 => (Free, 6),
        23 => (IsNull, 5),
        24 => (Allocate, 2),
        25 => (Allocate, 4),
        26 => (Store, 11),
        27 => (Free, 3),
        28 => (Load, 4),
        29 => (IsNull, 11),
        30 => (Load, 11),
        32 => (IsNull, 14),
        33 => (Free, 17),
        35 => (Load, 14),
        36 => (Load, 0),
        37 => (Free, 2),
        38 => (Free, 1),
        39 => (Store, 7),
        41 => (IsNull, 0),
        42 => (Store, 1),
        45 => (IsNull, 13),
        46 => (IsNull, 9),
        48 => (Store, 15),
        50 => (Allocate, 5),
        53 => (Store, 14),
        55 => (IsNull, 6),
        56 => (Allocate, 8),
        57 => (Free, 7),
        58 => (Allocate, 10),
        59 => (Store, 17),
        61 => (Store, 9),
        62 => (Free, 5),
        63 => (Store, 2),
        66 => (Allocate, 17),
        67 => (Free, 13),
        68 => (Allocate, 16),
        71 => (IsNull, 12),
        73 => (Store, 4),
        74 => (Free, 10),
        75 => (Load, 9),
        76 => (Free, 0),
        77 => (IsNull, 3),
        79 => (IsNull, 1),
        80 => (Store, 13),
        81 => (Load, 6),
        83 => (Allocate, 11),
        84 => (Store, 10),
        85 => (Store, 12),
        88 => (Load, 1),
        89 => (Store, 0),
        90 => (Store, 5),
        91 => (Load, 5),
        92 => (Free, 16),
        93 => (Allocate, 7),
        96 => (Allocate, 1),
        97 => (Store, 16),
        98 => (IsNull, 2),
        99 => (IsNull, 8),
        112 => (Allocate, 3),
        114 => (Allocate, 13),
        116 => (Free, 4),
        117 => (Free, 8),
        118 => (IsNull, 15),
        119 => (Allocate, 15),
        120 => (Store, 8),
        121 => (IsNull, 10),
        122 => (Allocate, 14),
        123 => (IsNull, 17),
        125 => (Store, 6),
        126 => (IsNull, 4),
        127 => (Free, 12),
        _ => return None,
    })
}
struct Buffer {
    words: Vec<Option<u32>>,
    bytes: bool,
}
impl Buffer {
    fn new(slot: usize, size: usize) -> Result<Self, Error> {
        let bytes = BYTE_SLOTS.contains(&slot);
        if size == 0 || size > MAX_BUFFER_BYTES || (!bytes && size % 4 != 0) {
            return Err(invalid());
        }
        Ok(Self {
            words: vec![None; if bytes { size } else { size / 4 }],
            bytes,
        })
    }
    fn read(&self, index: usize) -> Result<u32, Error> {
        self.words.get(index).copied().flatten().ok_or_else(invalid)
    }
    fn write(&mut self, index: usize, value: u32) -> Result<(), Error> {
        *self.words.get_mut(index).ok_or_else(invalid)? =
            Some(if self.bytes { value & 255 } else { value });
        Ok(())
    }
}
const BYTE_SLOTS: [usize; 2] = [5, 6];
struct Machine {
    registers: Box<[u32; REGISTER_COUNT]>,
    buffers: [Option<Buffer>; 18],
    output: [Option<u32>; 88],
    material: [u8; 384],
    header: [u8; 16],
}
impl Machine {
    fn get(&self, index: usize) -> Result<u32, Error> {
        self.registers.get(index).copied().ok_or_else(invalid)
    }
    fn set(&mut self, index: usize, value: u32) -> Result<(), Error> {
        *self.registers.get_mut(index).ok_or_else(invalid)? = if index < BYTE_REGISTER_COUNT {
            value & 255
        } else {
            value
        };
        Ok(())
    }
    fn run(&mut self, payload: &[u8]) -> Result<(), Error> {
        let mut pc = 24u32;
        for _ in 0..(400000 + payload.len() * 160) {
            if pc == 27024 {
                if self.buffers.iter().any(Option::is_some) {
                    return Err(invalid());
                }
                return Ok(());
            }
            if pc > 27024 || pc % 2 != 0 {
                return Err(invalid());
            }
            let (a, b) = (program_word(pc), program_word(pc + 1));
            let op = (a >> 16) ^ 0xd43c;
            let d = ((a & 65535) ^ 0x8172) as usize;
            let h = ((b >> 16) ^ 0xd42d) as usize;
            let l = ((b & 65535) ^ 0x8172) as usize;
            let mut next = pc + 2;
            let value = match op {
                13 => Some(self.get(h)?.checked_div(self.get(l)?).ok_or_else(invalid)?),
                14 => Some(self.get(h)? | self.get(l)?),
                20 => Some(self.get(h)? ^ self.get(l)?),
                31 => Some(self.get(h)?.wrapping_add(self.get(l)?)),
                40 => Some(u32::from(self.get(h)? == self.get(l)?)),
                43 => Some(self.get(h)?.wrapping_sub(self.get(l)?)),
                51 => Some(self.get(h)?.checked_rem(self.get(l)?).ok_or_else(invalid)?),
                60 => Some(self.get(h)?.wrapping_mul(self.get(l)?)),
                64 => Some(u32::from(self.get(h)? != 0 && self.get(l)? != 0)),
                70 => Some(self.get(h)? & self.get(l)?),
                87 => Some(u32::from(self.get(h)? > self.get(l)?)),
                94 => Some(u32::from(self.get(h)? >= self.get(l)?)),
                95 => Some(self.get(h)?.wrapping_shl(self.get(l)? & 31)),
                124 => Some(self.get(h)? >> (self.get(l)? & 31)),
                69 => {
                    if self.get(h)? == 0 {
                        next = self.get(d)?.checked_add(2).ok_or_else(invalid)?;
                    }
                    None
                }
                47 => Some(u32::from(
                    *payload.get(self.get(h)? as usize).ok_or_else(invalid)?,
                )),
                78 => Some(u32::from(
                    *self.header.get(self.get(h)? as usize).ok_or_else(invalid)?,
                )),
                19 => {
                    let (i, v) = (self.get(d)? as usize, self.get(h)? as u8);
                    *self.header.get_mut(i).ok_or_else(invalid)? = v;
                    None
                }
                22 => Some(u32::from(
                    *self
                        .material
                        .get(self.get(h)? as usize)
                        .ok_or_else(invalid)?,
                )),
                113 => {
                    let (i, v) = (self.get(d)? as usize, self.get(h)? as u8);
                    *self.material.get_mut(i).ok_or_else(invalid)? = v;
                    None
                }
                4 => {
                    let (i, v) = (self.get(d)? as usize, self.get(h)?);
                    *self.output.get_mut(i).ok_or_else(invalid)? = Some(v);
                    None
                }
                72 => Some(constant_word(self.get(h)?)),
                115 => Some(u32::from(
                    *BYTE_LOOKUP.get(self.get(h)? as usize).ok_or_else(invalid)?,
                )),
                _ => {
                    let (kind, slot) = storage_op(op).ok_or_else(invalid)?;
                    match kind {
                        StorageOp::Allocate => {
                            self.buffers[slot] = Some(Buffer::new(slot, self.get(h)? as usize)?);
                            None
                        }
                        StorageOp::Free => {
                            self.buffers[slot] = None;
                            None
                        }
                        StorageOp::IsNull => Some(u32::from(self.buffers[slot].is_none())),
                        StorageOp::Load => Some(
                            self.buffers[slot]
                                .as_ref()
                                .ok_or_else(invalid)?
                                .read(self.get(h)? as usize)?,
                        ),
                        StorageOp::Store => {
                            let (i, v) = (self.get(d)? as usize, self.get(h)?);
                            self.buffers[slot]
                                .as_mut()
                                .ok_or_else(invalid)?
                                .write(i, v)?;
                            None
                        }
                    }
                }
            };
            if let Some(value) = value {
                self.set(d, value)?;
            }
            pc = next;
        }
        Err(invalid())
    }
}
/// Process a video SINF payload from its prepared logical 384-byte input.
/// The material must belong to the same account and selected license record.
/// This operation does not select or authenticate that record.
pub fn process_sinf_working_material(
    material: &[u8; 384],
    header: &[u8; 16],
    payload: &[u8],
) -> Result<SinfProcessingResult, Error> {
    if payload.is_empty() || payload.len() > MAX_BUFFER_BYTES || payload.len() % 16 != 0 {
        return Err(Error::InvalidLength("native video SINF payload"));
    }
    let mut m = Machine {
        registers: initial_registers(payload.len() as u32),
        buffers: std::array::from_fn(|_| None),
        output: [None; 88],
        material: *material,
        header: *header,
    };
    m.run(payload)?;
    let mut context_words = [0; 88];
    for (word, value) in context_words.iter_mut().zip(m.output) {
        *word = value.ok_or_else(invalid)?;
    }
    Ok(SinfProcessingResult {
        context_words,
        working_material: m.material,
        header: m.header,
    })
}
/// Compose the owned account preparation with this video-specific interpreter.
/// Success is a logical context, not CMS or content-key authentication.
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
    let material =
        super::native_aac_account::prepare_account_material(retained_record, parameter, &working)?;
    process_sinf_working_material(&material, record.header(), record.payload())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializer_and_lookup_match_the_independent_native_recipe() {
        use sha2::{Digest, Sha256};
        // Bootstrap words contain immutable algorithm data plus the explicit
        // payload length. All 4,680 matched the native first-dispatch capture.
        let bytes: Vec<u8> = initial_registers(320)
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            "c6f45becbeae88b04e8230c32538eb8d486d219819b910f0eaf331f41e9fb120"
        );
        // Complete index domain computed from the original handler arithmetic
        // and read-only table; no account material participates in this digest.
        assert_eq!(
            format!("{:x}", Sha256::digest(BYTE_LOOKUP)),
            "c3aa3ab3b36ed1dd9c6d109959b53d44362abb0213ad371cfbe1e4fc2bb1db6b"
        );
    }

    #[test]
    fn buffers_keep_uninitialized_cells_as_holes_and_enforce_bounds() {
        let mut words = Buffer::new(0, 8).unwrap();
        assert!(words.read(0).is_err());
        words.write(0, u32::MAX).unwrap();
        assert_eq!(words.read(0).unwrap(), u32::MAX);
        assert!(words.read(1).is_err());
        assert!(words.read(2).is_err());
        assert!(words.write(2, 1).is_err());
        let mut bytes = Buffer::new(BYTE_SLOTS[0], 1).unwrap();
        assert!(bytes.read(0).is_err());
        bytes.write(0, 0x1234).unwrap();
        assert_eq!(bytes.read(0).unwrap(), 0x34);
        for size in [0, 3, MAX_BUFFER_BYTES + 4] {
            assert!(Buffer::new(0, size).is_err());
        }
    }

    #[test]
    fn rejects_partial_and_oversized_encrypted_payloads() {
        for size in [0, 1, 15, 17, 65537] {
            assert!(process_sinf_working_material(&[0; 384], &[0; 16], &vec![0; size]).is_err());
        }
    }
}
