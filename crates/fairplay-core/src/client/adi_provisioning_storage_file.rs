#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;

/// Encode the observed initial provisioning storage-file format from fresh inputs.
///
/// `prefix` is the complete value returned by `next_initial_storage_prefix`:
/// BE32(1), BE32(count), 16..39 variable bytes, then a separate sixteen-byte span.
/// `logical_body` is the assembled 432-byte initial body. The identity is the
/// same sixteen-byte source used for provisioning start. No Android binary,
/// original runtime address, native registry handle or account snapshot is loaded.
///
/// This computes framing, body processing and the twenty-byte trailer. It makes
/// no filesystem or network calls. Service-response validation, persistence/reload
/// and fresh authenticated endpoint acceptance are separate stages.
pub fn encode_adi_initial_provisioning_storage(
    identity: &[u8; 16],
    logical_body: &[u8; 432],
    prefix: &[u8],
) -> Option<Vec<u8>> {
    if prefix.len() < 40 || prefix[..4] != 1u32.to_be_bytes() {
        return None;
    }
    let count = u32::from_be_bytes(prefix[4..8].try_into().ok()?) as usize;
    if !(16..=39).contains(&count) || prefix.len() != 24 + count {
        return None;
    }
    let digest = super::adi_provisioning_storage_material::initial_storage_digest(
        identity,
        &prefix[8..8 + count],
    )?;
    let material=super::adi_provisioning_storage_material_transform::derive_adi_provisioning_storage_material_from_digest(&digest)?;
    let body = super::adi_provisioning_storage_transform::transform_adi_provisioning_storage_body(
        logical_body,
        &material,
        prefix[8 + count..].try_into().ok()?,
    )?;
    let mut file = Vec::with_capacity(prefix.len() + 452);
    file.extend_from_slice(prefix);
    file.extend_from_slice(&body);
    let trailer = storage_trailer(&file[4..], &digest)?;
    file.extend_from_slice(&trailer);
    Some(file)
}

/// Check and decode the observed initial version-one provisioning storage file.
///
/// The identity is the sixteen-byte source used for provisioning start. The
/// function checks framing, exact size and the complete trailer, derives fresh
/// processing material, then returns all 432 logical body bytes. It performs no
/// filesystem/network/native calls. Logical field parsing and construction of a
/// usable authenticated session remain separate operations.
pub fn decode_adi_initial_provisioning_storage(
    identity: &[u8; 16],
    file: &[u8],
) -> Option<[u8; 432]> {
    if !(492..=515).contains(&file.len()) || file[..4] != 1u32.to_be_bytes() {
        return None;
    }
    let count = u32::from_be_bytes(file[4..8].try_into().ok()?) as usize;
    if !(16..=39).contains(&count) || file.len() != 476 + count {
        return None;
    }
    let prefix = 24 + count;
    let end = prefix + 432;
    let digest = super::adi_provisioning_storage_material::initial_storage_digest(
        identity,
        &file[8..8 + count],
    )?;
    let expected = storage_trailer(&file[4..end], &digest)?;
    if expected
        .iter()
        .zip(&file[end..])
        .fold(0u8, |different, (a, b)| different | (*a ^ *b))
        != 0
    {
        return None;
    }
    let material=super::adi_provisioning_storage_material_transform::derive_adi_provisioning_storage_material_from_digest(&digest)?;
    super::adi_provisioning_storage_inverse::inverse_transform_adi_provisioning_storage_body(
        file[prefix..end].try_into().ok()?,
        &material,
        file[8 + count..prefix].try_into().ok()?,
    )
}

fn storage_trailer(input: &[u8], first_digest: &[u8; 16]) -> Option<[u8; 20]> {
    use sha1::{Digest, Sha1};
    let message: [u8; 48] = core::array::from_fn(|i| {
        let index = TRAILER_SOURCE_INDICES[i];
        TRAILER_MESSAGE_BASE[i]
            ^ if index >= 0 {
                first_digest[index as usize]
            } else {
                0
            }
    });
    let parameter = super::adi_provisioning_storage_material::md5_storage_message(&message)?;
    let digest = Sha1::digest(input);
    let mut block = [0u8; 32];
    block[..16].copy_from_slice(&digest[..16]);
    block[16..].copy_from_slice(&parameter);
    let first = run(&block).ok()?;
    let mut result = [0u8; 20];
    result[..16].copy_from_slice(&first);
    result[16..].copy_from_slice(&digest[16..]);
    Some(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct Arg {
    kind: u8,
    reg: u8,
    bytes: u8,
    shift: u8,
    base: i8,
    index: i8,
    scale: u8,
    value: u64,
}
const EMPTY: Arg = Arg {
    kind: 0,
    reg: 0,
    bytes: 0,
    shift: 0,
    base: -1,
    index: -1,
    scale: 0,
    value: 0,
};
#[derive(Clone, Copy)]
#[repr(C)]
struct Ins {
    pc: u32,
    next: u32,
    op: u8,
    args: [Arg; 3],
}
#[derive(Clone, Copy)]
struct Val {
    data: u128,
    known: u128,
}
fn mask(n: u32) -> u128 {
    if n == 128 {
        u128::MAX
    } else {
        (1u128 << n) - 1
    }
}
fn known(v: u128, n: u32) -> Val {
    Val {
        data: v & mask(n),
        known: mask(n),
    }
}
fn clip(v: Val, n: u32) -> Val {
    Val {
        data: v.data & mask(n),
        known: v.known & mask(n),
    }
}
fn zero_flag(v: Val, n: u32) -> Option<bool> {
    let v = clip(v, n);
    if v.data & v.known != 0 {
        Some(false)
    } else if v.known == mask(n) {
        Some(true)
    } else {
        None
    }
}
fn concrete(v: Val, n: u32) -> Option<u128> {
    let v = clip(v, n);
    (v.known == mask(n)).then_some(v.data)
}
struct State {
    r: [Val; 32],
    mem: ByteMemory,
    ranges: Vec<(u64, u64)>,
    live: BTreeMap<u64, u64>,
    heap: u64,
    route: u32,
    pc: u64,
    cf: Option<bool>,
    zf: Option<bool>,
    sf: Option<bool>,
    of: Option<bool>,
    last_output_write: [u32; 16],
}
impl State {
    fn reg(&self, i: usize, n: u32, s: u32) -> Val {
        clip(
            Val {
                data: self.r[i].data >> s,
                known: self.r[i].known >> s,
            },
            n,
        )
    }
    fn setreg(&mut self, i: usize, n: u32, s: u32, v: Val) {
        let v = clip(v, n);
        if i < 16 && n == 32 {
            self.r[i] = Val {
                data: v.data,
                known: v.known | (mask(64) ^ mask(32)),
            };
        } else {
            let m = mask(n) << s;
            self.r[i].data = (self.r[i].data & !m) | (v.data << s);
            self.r[i].known = (self.r[i].known & !m) | (v.known << s);
        }
    }
    fn gp(&self, i: usize) -> Option<u64> {
        Some(concrete(self.reg(i, 64, 0), 64)? as u64)
    }
    fn setgp(&mut self, i: usize, x: u64) {
        self.setreg(i, 64, 0, known(x as u128, 64));
    }
    fn address(&self, a: Arg, next: u64) -> Option<u64> {
        let mut p = a.value;
        if a.base >= 0 {
            p = p.wrapping_add(self.gp(a.base as usize)?);
        } else if a.base == -2 {
            p = p.wrapping_add(next);
        }
        if a.index >= 0 {
            p = p.wrapping_add(self.gp(a.index as usize)?.wrapping_mul(a.scale as u64));
        }
        Some(p)
    }
    fn load(&self, p: u64, n: usize) -> Option<Val> {
        let mut v = Val { data: 0, known: 0 };
        for j in 0..n {
            let p = p.checked_add(j as u64)?;
            let (b, k) = if let Some(x) = self.mem.get(&p) {
                *x
            } else {
                (rom_byte(p)?, 255)
            };
            v.data |= (b as u128) << (8 * j);
            v.known |= (k as u128) << (8 * j);
        }
        Some(v)
    }
    fn init(&mut self, p: u64, n: usize, v: Val) {
        for j in 0..n {
            self.mem.insert(
                p + j as u64,
                ((v.data >> (8 * j)) as u8, (v.known >> (8 * j)) as u8),
            );
        }
    }
    fn store(&mut self, p: u64, n: usize, v: Val) -> Option<()> {
        let end = p.checked_add(n as u64)?;
        if !self.ranges.iter().any(|(lo, hi)| *lo <= p && end <= *hi) {
            return None;
        }
        self.init(p, n, v);
        for a in p.max(OUTPUT)..end.min(OUTPUT + 16) {
            self.last_output_write[(a - OUTPUT) as usize] = (self.pc - BASE) as u32;
        }
        Some(())
    }
    fn read(&self, a: Arg, next: u64) -> Option<Val> {
        match a.kind {
            1 => Some(self.reg(a.reg as usize, a.bytes as u32 * 8, a.shift as u32)),
            2 => Some(known(a.value as u128, 128)),
            3 => self.load(self.address(a, next)?, a.bytes as usize),
            _ => None,
        }
    }
    fn write(&mut self, a: Arg, next: u64, v: Val) -> Option<()> {
        match a.kind {
            1 => {
                self.setreg(a.reg as usize, a.bytes as u32 * 8, a.shift as u32, v);
                Some(())
            }
            3 => self.store(self.address(a, next)?, a.bytes as usize, v),
            _ => None,
        }
    }
    fn logic(&mut self, a: Val, b: Val, n: u32, op: u8, flags: bool) -> Val {
        let (a, b) = (clip(a, n), clip(b, n));
        let v = match op {
            0 => Val {
                data: a.data ^ b.data,
                known: a.known & b.known,
            },
            1 => Val {
                data: a.data & b.data,
                known: (a.known & b.known) | (a.known & !a.data) | (b.known & !b.data),
            },
            _ => Val {
                data: a.data | b.data,
                known: (a.known & b.known) | (a.known & a.data) | (b.known & b.data),
            },
        };
        let v = clip(v, n);
        if flags {
            self.cf = Some(false);
            self.zf = zero_flag(v, n);
            self.of = Some(false);
            self.sf = if v.known & (1u128 << (n - 1)) != 0 {
                Some(v.data & (1u128 << (n - 1)) != 0)
            } else {
                None
            };
        }
        v
    }
    fn arithmetic(&mut self, a: Val, b: Val, n: u32, sub: bool) -> Val {
        if let (Some(a), Some(b)) = (concrete(a, n), concrete(b, n)) {
            let d = if sub {
                self.cf = Some(a < b);
                a.wrapping_sub(b)
            } else {
                self.cf = Some(a + b > mask(n));
                a + b
            };
            self.of = Some(if sub {
                ((a ^ b) & (a ^ d) & (1u128 << (n - 1))) != 0
            } else {
                ((!(a ^ b)) & (a ^ d) & (1u128 << (n - 1))) != 0
            });
            self.sf = Some(d & (1u128 << (n - 1)) != 0);
            let v = known(d, n);
            self.zf = Some(v.data == 0);
            v
        } else {
            self.cf = None;
            self.zf = None;
            self.sf = None;
            self.of = None;
            Val { data: 0, known: 0 }
        }
    }
    fn condition(&self, op: u8) -> Option<bool> {
        match op {
            CC_E => self.zf,
            CC_NE => self.zf.map(|v| !v),
            CC_B => self.cf,
            CC_A => Some(!self.cf? && !self.zf?),
            CC_AE => self.cf.map(|v| !v),
            CC_BE => Some(self.cf? || self.zf?),
            CC_L => Some(self.sf? != self.of?),
            CC_G => Some(!self.zf? && self.sf? == self.of?),
            CC_S => self.sf,
            _ => None,
        }
    }
    fn external(&mut self, target: u64, next: u64) -> Option<()> {
        let size = self.gp(5)?;
        let rsp = self.gp(7)?;
        self.store(rsp.checked_sub(8)?, 8, known(next as u128, 64))?;
        let result = if target == MALLOC {
            if size != 1028 && size != 1032 {
                return None;
            }
            let p = self.heap;
            self.heap = p.checked_add(size + 31)? & !15;
            if p % 16 != 0 {
                return None;
            }
            self.ranges.push((p, p + size));
            self.live.insert(p, size);
            Some(p)
        } else if target == FREE {
            let n = self.live.remove(&size)?;
            for a in size..size + n {
                self.mem.remove(&a);
            }
            let i = self.ranges.iter().position(|r| *r == (size, size + n))?;
            self.ranges.swap_remove(i);
            None
        } else {
            return None;
        };
        for i in [0, 2, 3, 4, 5, 8, 9, 10, 11] {
            self.r[i].known = 0;
        }
        for i in 16..32 {
            self.r[i].known = 0;
        }
        self.cf = None;
        self.zf = None;
        self.sf = None;
        self.of = None;
        if let Some(p) = result {
            self.setgp(0, p);
        }
        Some(())
    }
    #[cfg_attr(not(test), inline(always))]
    fn step(&mut self, i: Ins) -> Option<()> {
        let next = BASE + i.next as u64;
        self.pc = next;
        let [a, b, c] = i.args;
        let n = a.bytes as u32 * 8;
        match i.op {
            OP_MOV => {
                let v = self.read(b, next)?;
                self.write(a, next, v)?;
            }
            OP_MOVZX => {
                let bits = b.bytes as u32 * 8;
                let v = clip(self.read(b, next)?, bits);
                self.write(
                    a,
                    next,
                    Val {
                        data: v.data,
                        known: v.known | (mask(n) ^ mask(bits)),
                    },
                )?;
            }
            OP_MOVSXD => {
                let v = self.read(b, next)?;
                let lo = clip(v, 32);
                let sign = 1u128 << 31;
                let k = lo.known
                    | if lo.known & sign != 0 {
                        mask(64) ^ mask(32)
                    } else {
                        0
                    };
                self.write(
                    a,
                    next,
                    Val {
                        data: (lo.data as u32 as i32 as i64 as u64) as u128,
                        known: k,
                    },
                )?;
            }
            OP_LEA => {
                let p = self.address(b, next)?;
                self.write(a, next, known(p as u128, 64))?;
            }
            OP_ADD | OP_SUB | OP_CMP => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let v = self.arithmetic(x, y, n, i.op != OP_ADD);
                if i.op != OP_CMP {
                    self.write(a, next, v)?;
                }
            }
            OP_XOR | OP_AND | OP_OR | OP_TEST | OP_PXOR | OP_PAND | OP_POR => {
                let packed = matches!(i.op, OP_PXOR | OP_PAND | OP_POR);
                let op = match i.op {
                    OP_XOR | OP_PXOR => 0,
                    OP_AND | OP_PAND | OP_TEST => 1,
                    _ => 2,
                };
                let v = if op == 0 && a == b {
                    if !packed {
                        self.cf = Some(false);
                        self.zf = Some(true);
                        self.sf = Some(false);
                        self.of = Some(false);
                    }
                    known(0, n)
                } else {
                    let x = self.read(a, next)?;
                    let y = self.read(b, next)?;
                    self.logic(x, y, n, op, !packed)
                };
                if i.op != OP_TEST {
                    self.write(a, next, v)?;
                }
            }
            OP_NEG => {
                let v = self.read(a, next)?;
                let v = self.arithmetic(known(0, n), v, n, true);
                self.write(a, next, v)?;
            }
            OP_NOT => {
                let mut v = self.read(a, next)?;
                v.data = !v.data;
                self.write(a, next, clip(v, n))?;
            }
            OP_SHL | OP_SHR | OP_ROL | OP_ROR => {
                let x = self.read(a, next)?;
                let count =
                    concrete(self.read(b, next)?, 8)? as u32 & if n == 64 { 63 } else { 31 };
                let k = if i.op == OP_ROL || i.op == OP_ROR {
                    count % n
                } else {
                    count
                };
                if k != 0 {
                    let v = if i.op == OP_ROR {
                        let v = Val {
                            data: ((x.data >> k) | (x.data << (n - k))) & mask(n),
                            known: ((x.known >> k) | (x.known << (n - k))) & mask(n),
                        };
                        self.cf = if v.known & (1u128 << (n - 1)) != 0 {
                            Some(v.data & (1u128 << (n - 1)) != 0)
                        } else {
                            None
                        };
                        self.of = if k == 1 && v.known & (3u128 << (n - 2)) == 3u128 << (n - 2) {
                            Some(((v.data >> (n - 1)) ^ (v.data >> (n - 2))) & 1 != 0)
                        } else {
                            None
                        };
                        v
                    } else if i.op == OP_ROL {
                        let v = Val {
                            data: ((x.data << k) | (x.data >> (n - k))) & mask(n),
                            known: ((x.known << k) | (x.known >> (n - k))) & mask(n),
                        };
                        self.cf = if v.known & 1 != 0 {
                            Some(v.data & 1 != 0)
                        } else {
                            None
                        };
                        self.of = if k == 1 {
                            self.cf.and_then(|cf| {
                                if v.known & (1u128 << (n - 1)) != 0 {
                                    Some((v.data & (1u128 << (n - 1)) != 0) ^ cf)
                                } else {
                                    None
                                }
                            })
                        } else {
                            None
                        };
                        v
                    } else {
                        let bit = if k <= n {
                            Some(if i.op == OP_SHL { n - k } else { k - 1 })
                        } else {
                            None
                        };
                        self.cf = bit.and_then(|p| {
                            if x.known & (1 << p) != 0 {
                                Some(x.data & (1 << p) != 0)
                            } else {
                                None
                            }
                        });
                        let v = if k >= n {
                            known(0, n)
                        } else if i.op == OP_SHL {
                            Val {
                                data: (x.data << k) & mask(n),
                                known: ((x.known << k) | mask(k)) & mask(n),
                            }
                        } else {
                            Val {
                                data: x.data >> k,
                                known: (x.known >> k) | (mask(n) ^ mask(n - k)),
                            }
                        };
                        self.zf = zero_flag(v, n);
                        self.sf = if v.known & (1u128 << (n - 1)) != 0 {
                            Some(v.data & (1u128 << (n - 1)) != 0)
                        } else {
                            None
                        };
                        self.of = None;
                        v
                    };
                    self.write(a, next, v)?;
                }
            }
            OP_IMUL => {
                let (x, y) = if c.kind == 0 {
                    (self.read(a, next)?, self.read(b, next)?)
                } else {
                    (self.read(b, next)?, self.read(c, next)?)
                };
                let v = if let (Some(x), Some(y)) = (concrete(x, n), concrete(y, n)) {
                    let signed = |v: u128| {
                        if v & (1u128 << (n - 1)) != 0 {
                            v as i128 - (1i128 << n)
                        } else {
                            v as i128
                        }
                    };
                    let p = signed(x) * signed(y);
                    self.cf = Some(p < -(1i128 << (n - 1)) || p > ((1i128 << (n - 1)) - 1));
                    known(p as u128, n)
                } else {
                    self.cf = None;
                    Val { data: 0, known: 0 }
                };
                self.zf = None;
                self.sf = None;
                self.of = self.cf;
                self.write(a, next, v)?;
            }
            OP_MUL => {
                if ![8, 16, 32, 64].contains(&n) {
                    return None;
                }
                let x = concrete(self.reg(0, n, 0), n)?;
                let y = concrete(self.read(a, next)?, n)?;
                let p = x * y;
                if n == 8 {
                    self.setreg(0, 16, 0, known(p, 16));
                } else {
                    self.setreg(0, n, 0, known(p, n));
                    self.setreg(3, n, 0, known(p >> n, n));
                }
                self.cf = Some(p >> n != 0);
                self.zf = None;
                self.sf = None;
                self.of = self.cf;
            }
            OP_CDQE => {
                let v = self.reg(0, 32, 0);
                let k = v.known
                    | if v.known & (1 << 31) != 0 {
                        mask(64) ^ mask(32)
                    } else {
                        0
                    };
                self.setreg(
                    0,
                    64,
                    0,
                    Val {
                        data: (v.data as u32 as i32 as i64 as u64) as u128,
                        known: k,
                    },
                );
            }
            OP_JMP => {
                self.pc = concrete(self.read(a, next)?, 64)? as u64;
            }
            OP_JE | OP_JNE | OP_JB | OP_JBE | OP_JA | OP_JAE => {
                let cc = match i.op {
                    OP_JE => CC_E,
                    OP_JNE => CC_NE,
                    OP_JB => CC_B,
                    OP_JBE => CC_BE,
                    OP_JA => CC_A,
                    _ => CC_AE,
                };
                if self.condition(cc)? {
                    self.pc = concrete(self.read(a, next)?, 64)? as u64;
                }
            }
            OP_SETE | OP_SETNE | OP_SETB | OP_SETA | OP_SETL | OP_SETG | OP_SETO | OP_SETAE => {
                let cc = match i.op {
                    OP_SETE => CC_E,
                    OP_SETAE => CC_AE,
                    OP_SETNE => CC_NE,
                    OP_SETB => CC_B,
                    OP_SETL => CC_L,
                    OP_SETG => CC_G,
                    _ => CC_A,
                };
                let v = if let Some(v) = if i.op == OP_SETO {
                    self.of
                } else {
                    self.condition(cc)
                } {
                    known(u128::from(v), 8)
                } else {
                    Val { data: 0, known: 0 }
                };
                self.write(a, next, v)?;
            }
            OP_CMOVE | OP_CMOVNE | OP_CMOVA | OP_CMOVB | OP_CMOVAE | OP_CMOVS => {
                let v = self.read(b, next)?;
                if self.condition(match i.op {
                    OP_CMOVE => CC_E,
                    OP_CMOVNE => CC_NE,
                    OP_CMOVA => CC_A,
                    OP_CMOVAE => CC_AE,
                    OP_CMOVS => CC_S,
                    _ => CC_B,
                })? {
                    self.write(a, next, v)?;
                } else if a.kind == 1 && a.reg < 16 && a.bytes == 4 {
                    let old = self.read(a, next)?;
                    self.write(a, next, old)?;
                }
            }
            OP_PUSH => {
                let v = self.read(a, next)?;
                let p = self.gp(7)?.checked_sub(8)?;
                self.store(p, 8, v)?;
                self.setgp(7, p);
            }
            OP_POP => {
                let p = self.gp(7)?;
                let v = self.load(p, 8)?;
                self.setgp(7, p + 8);
                self.write(a, next, v)?;
            }
            OP_RET => {
                let p = self.gp(7)?;
                self.pc = concrete(self.load(p, 8)?, 64)? as u64;
                self.setgp(7, p + 8);
            }
            OP_CALL => {
                let t = concrete(self.read(a, next)?, 64)? as u64;
                if t == MALLOC || t == FREE {
                    self.external(t, next)?;
                } else {
                    let off = t.checked_sub(BASE)?;
                    PROGRAM.binary_search_pc(&off).ok()?;
                    let rsp = self.gp(7)?.checked_sub(8)?;
                    self.store(rsp, 8, known(next as u128, 64))?;
                    self.setgp(7, rsp);
                    self.pc = t;
                }
            }
            OP_MOVD | OP_MOVQ => {
                let bits = if i.op == OP_MOVD { 32 } else { 64 };
                let v = clip(self.read(b, next)?, bits);
                let dest = n;
                self.write(
                    a,
                    next,
                    Val {
                        data: v.data,
                        known: v.known | (mask(dest) ^ mask(bits.min(dest))),
                    },
                )?;
            }
            OP_PSHUFD => {
                let v = self.read(b, next)?;
                let selector = concrete(self.read(c, next)?, 8)? as u32;
                let mut out = known(0, 128);
                out.known = 0;
                for j in 0..4 {
                    let s = (selector >> (2 * j)) & 3;
                    out.data |= ((v.data >> (32 * s)) & mask(32)) << (32 * j);
                    out.known |= ((v.known >> (32 * s)) & mask(32)) << (32 * j);
                }
                self.write(a, next, out)?;
            }
            OP_PADDD | OP_PSUBD | OP_PMULLD => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    let s = 32 * j;
                    let k = mask(32) << s;
                    if x.known & k == k && y.known & k == k {
                        let u = (x.data >> s) as u32;
                        let v = (y.data >> s) as u32;
                        let r = match i.op {
                            OP_PADDD => u.wrapping_add(v),
                            OP_PSUBD => u.wrapping_sub(v),
                            _ => u.wrapping_mul(v),
                        };
                        out.data |= (r as u128) << s;
                        out.known |= k;
                    }
                }
                self.write(a, next, out)?;
            }
            OP_PMOVZXDQ => {
                let v = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..2 {
                    out.data |= ((v.data >> (32 * j)) & mask(32)) << (64 * j);
                    out.known |=
                        (((v.known >> (32 * j)) & mask(32)) | (mask(64) ^ mask(32))) << (64 * j);
                }
                self.write(a, next, out)?;
            }
            OP_PEXTRD | OP_PEXTRQ => {
                let v = self.read(b, next)?;
                let bits = if i.op == OP_PEXTRD { 32 } else { 64 };
                let lane = concrete(self.read(c, next)?, 8)? as u32 & (128 / bits - 1);
                self.write(
                    a,
                    next,
                    Val {
                        data: (v.data >> (bits * lane)) & mask(bits),
                        known: (v.known >> (bits * lane)) & mask(bits),
                    },
                )?;
            }
            OP_PINSRD => {
                let mut x = self.read(a, next)?;
                let y = clip(self.read(b, next)?, 32);
                let j = concrete(self.read(c, next)?, 8)? as u32 & 3;
                let m = mask(32) << (j * 32);
                x.data = (x.data & !m) | (y.data << (j * 32));
                x.known = (x.known & !m) | (y.known << (j * 32));
                self.write(a, next, x)?;
            }
            OP_PSRLD | OP_PSLLD => {
                let x = self.read(a, next)?;
                let k = concrete(self.read(b, next)?, 8)? as u32;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    let v = clip(
                        Val {
                            data: x.data >> (j * 32),
                            known: x.known >> (j * 32),
                        },
                        32,
                    );
                    let y = if k >= 32 {
                        known(0, 32)
                    } else if i.op == OP_PSLLD {
                        Val {
                            data: (v.data << k) & mask(32),
                            known: ((v.known << k) | mask(k)) & mask(32),
                        }
                    } else {
                        Val {
                            data: v.data >> k,
                            known: (v.known >> k) | (mask(32) ^ mask(32 - k)),
                        }
                    };
                    out.data |= y.data << (j * 32);
                    out.known |= y.known << (j * 32);
                }
                self.write(a, next, out)?;
            }
            OP_SHLD | OP_SHRD => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let k = concrete(self.read(c, next)?, 8)? as u32 & if n == 64 { 63 } else { 31 };
                if k > n {
                    return None;
                }
                if k != 0 {
                    let v = if i.op == OP_SHLD {
                        self.cf = if x.known & (1 << (n - k)) != 0 {
                            Some(x.data & (1 << (n - k)) != 0)
                        } else {
                            None
                        };
                        Val {
                            data: (x.data << k) | (y.data >> (n - k)),
                            known: (x.known << k) | (y.known >> (n - k)),
                        }
                    } else {
                        self.cf = if x.known & (1 << (k - 1)) != 0 {
                            Some(x.data & (1 << (k - 1)) != 0)
                        } else {
                            None
                        };
                        Val {
                            data: (x.data >> k) | (y.data << (n - k)),
                            known: (x.known >> k) | (y.known << (n - k)),
                        }
                    };
                    let v = clip(v, n);
                    self.zf = zero_flag(v, n);
                    self.sf = if v.known & (1u128 << (n - 1)) != 0 {
                        Some(v.data & (1u128 << (n - 1)) != 0)
                    } else {
                        None
                    };
                    self.of = None;
                    self.write(a, next, v)?;
                }
            }
            OP_ADC | OP_SBB => {
                let x = concrete(self.read(a, next)?, n)?;
                let y = concrete(self.read(b, next)?, n)?;
                let carry = u128::from(self.cf?);
                let d = if i.op == OP_ADC {
                    self.cf = Some(x + y + carry > mask(n));
                    x + y + carry
                } else {
                    self.cf = Some(x < y + carry);
                    x.wrapping_sub(y).wrapping_sub(carry)
                };
                let v = known(d, n);
                self.zf = Some(v.data == 0);
                self.sf = Some(v.data & (1u128 << (n - 1)) != 0);
                self.of = Some(if i.op == OP_SBB {
                    ((x ^ y) & (x ^ d) & (1u128 << (n - 1))) != 0
                } else {
                    ((!(x ^ y)) & (x ^ d) & (1u128 << (n - 1))) != 0
                });
                self.write(a, next, v)?;
            }

            OP_RDTSC => {
                self.setgp(0, self.route as u64);
                self.setgp(3, 0);
            }
            OP_PMOVZXBW => {
                let v = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..8 {
                    out.data |= ((v.data >> (8 * j)) & 255) << (16 * j);
                    out.known |= (((v.known >> (8 * j)) & 255) | 0xff00) << (16 * j);
                }
                self.write(a, next, out)?;
            }
            OP_PSHUFB => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..16 {
                    let control = (y.data >> (8 * j)) & 255;
                    let control_known = (y.known >> (8 * j)) & 255;
                    if control_known & 128 != 0 && control & 128 != 0 {
                        out.known |= 255u128 << (8 * j);
                    } else if control_known & 0x8f == 0x8f {
                        let lane = (control & 15) as u32;
                        out.data |= ((x.data >> (8 * lane)) & 255) << (8 * j);
                        out.known |= ((x.known >> (8 * lane)) & 255) << (8 * j);
                    }
                }
                self.write(a, next, out)?;
            }
            OP_PACKUSWB => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..16 {
                    let v = if j < 8 { x } else { y };
                    let shift = 16 * (j % 8);
                    if (v.known >> shift) & 0xffff == 0xffff {
                        let value = ((v.data >> shift) as u16) as i16;
                        let byte = value.clamp(0, 255) as u8;
                        out.data |= (byte as u128) << (8 * j);
                        out.known |= 255u128 << (8 * j);
                    }
                }
                self.write(a, next, out)?;
            }
            OP_SAR => {
                let x = clip(self.read(a, next)?, n);
                let k = concrete(self.read(b, next)?, 8)? as u32 & if n == 64 { 63 } else { 31 };
                if k != 0 {
                    let sign = 1u128 << (n - 1);
                    let sign_known = x.known & sign != 0;
                    let shift = k.min(n);
                    let high = mask(n) ^ mask(n - shift);
                    let v = if k >= n {
                        Val {
                            data: if x.data & sign != 0 { mask(n) } else { 0 },
                            known: if sign_known { mask(n) } else { 0 },
                        }
                    } else {
                        Val {
                            data: (x.data >> k) | if x.data & sign != 0 { high } else { 0 },
                            known: (x.known >> k) | if sign_known { high } else { 0 },
                        }
                    };
                    let bit = (k - 1).min(n - 1);
                    self.cf = if x.known & (1u128 << bit) != 0 {
                        Some(x.data & (1u128 << bit) != 0)
                    } else {
                        None
                    };
                    self.zf = zero_flag(v, n);
                    self.sf = if sign_known {
                        Some(x.data & sign != 0)
                    } else {
                        None
                    };
                    self.of = if k == 1 { Some(false) } else { None };
                    self.write(a, next, v)?;
                }
            }
            OP_MOVSS => {
                let x = clip(self.read(b, next)?, 32);
                if a.kind == 1 && a.reg >= 16 {
                    let old = self.read(a, next)?;
                    let out = if b.kind == 3 {
                        Val {
                            data: x.data,
                            known: x.known | (mask(128) ^ mask(32)),
                        }
                    } else {
                        Val {
                            data: (old.data & !mask(32)) | x.data,
                            known: (old.known & !mask(32)) | x.known,
                        }
                    };
                    self.write(a, next, out)?;
                } else {
                    self.write(a, next, x)?;
                }
            }
            OP_BLENDVPD => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let control = self.reg(16, 128, 0);
                let mut out = Val { data: 0, known: 0 };
                for j in 0..2 {
                    let bit = 1u128 << (j * 64 + 63);
                    if control.known & bit != 0 {
                        let selected = if control.data & bit != 0 { y } else { x };
                        out.data |= ((selected.data >> (j * 64)) & mask(64)) << (j * 64);
                        out.known |= ((selected.known >> (j * 64)) & mask(64)) << (j * 64);
                    }
                }
                self.write(a, next, out)?;
            }
            OP_PCMPEQD | OP_PCMPGTD | OP_PMINUD => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    let shift = j * 32;
                    let k = mask(32);
                    let xd = (x.data >> shift) & k;
                    let yd = (y.data >> shift) & k;
                    if (x.known >> shift) & k == k && (y.known >> shift) & k == k {
                        let value = if i.op == OP_PMINUD {
                            xd.min(yd)
                        } else if i.op == OP_PCMPEQD {
                            if xd == yd {
                                k
                            } else {
                                0
                            }
                        } else {
                            if (xd as u32 as i32) > (yd as u32 as i32) {
                                k
                            } else {
                                0
                            }
                        };
                        out.data |= value << shift;
                        out.known |= k << shift;
                    }
                }
                self.write(a, next, out)?;
            }
            OP_PMOVSXDQ => {
                let x = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..2 {
                    let d = (x.data >> (j * 32)) & mask(32);
                    let k = (x.known >> (j * 32)) & mask(32);
                    let sign = 1u128 << 31;
                    let high = mask(64) ^ mask(32);
                    out.data |= (d | if d & sign != 0 { high } else { 0 }) << (j * 64);
                    out.known |= (k | if k & sign != 0 { high } else { 0 }) << (j * 64);
                }
                self.write(a, next, out)?;
            }
            OP_PMOVZXWD => {
                let x = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    out.data |= ((x.data >> (j * 16)) & mask(16)) << (j * 32);
                    out.known |=
                        (((x.known >> (j * 16)) & mask(16)) | (mask(32) ^ mask(16))) << (j * 32);
                }
                self.write(a, next, out)?;
            }
            OP_PADDQ | OP_PSUBQ => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..2 {
                    let shift = j * 64;
                    let k = mask(64);
                    if (x.known >> shift) & k == k && (y.known >> shift) & k == k {
                        let xd = (x.data >> shift) & k;
                        let yd = (y.data >> shift) & k;
                        let value = if i.op == OP_PADDQ {
                            xd.wrapping_add(yd)
                        } else {
                            xd.wrapping_sub(yd)
                        } & k;
                        out.data |= value << shift;
                        out.known |= k << shift;
                    }
                }
                self.write(a, next, out)?;
            }
            OP_PSLLQ | OP_PSRLQ => {
                let x = self.read(a, next)?;
                let count = concrete(self.read(b, next)?, 64)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..2 {
                    let shift = j * 64;
                    let d = (x.data >> shift) & mask(64);
                    let k = (x.known >> shift) & mask(64);
                    let lane = if count >= 64 {
                        known(0, 64)
                    } else if i.op == OP_PSLLQ {
                        Val {
                            data: (d << count) & mask(64),
                            known: ((k << count) | mask(count as u32)) & mask(64),
                        }
                    } else {
                        Val {
                            data: d >> count,
                            known: (k >> count) | (mask(64) ^ mask(64 - count as u32)),
                        }
                    };
                    out.data |= lane.data << shift;
                    out.known |= lane.known << shift;
                }
                self.write(a, next, out)?;
            }
            OP_PUNPCKHDQ => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    let value = if j % 2 == 0 { x } else { y };
                    let source = 2 + j / 2;
                    out.data |= ((value.data >> (source * 32)) & mask(32)) << (j * 32);
                    out.known |= ((value.known >> (source * 32)) & mask(32)) << (j * 32);
                }
                self.write(a, next, out)?;
            }
            OP_PINSRW => {
                let x = self.read(a, next)?;
                let y = clip(self.read(b, next)?, 16);
                let lane = (concrete(self.read(c, next)?, 8)? & 7) as u32;
                let m = mask(16) << (lane * 16);
                self.write(
                    a,
                    next,
                    Val {
                        data: (x.data & !m) | (y.data << (lane * 16)),
                        known: (x.known & !m) | (y.known << (lane * 16)),
                    },
                )?;
            }
            OP_SHUFPS => {
                let x = self.read(a, next)?;
                let y = self.read(b, next)?;
                let control = concrete(self.read(c, next)?, 8)? as u32;
                let mut out = Val { data: 0, known: 0 };
                for j in 0..4 {
                    let source = (control >> (j * 2)) & 3;
                    let v = if j < 2 { x } else { y };
                    out.data |= ((v.data >> (source * 32)) & mask(32)) << (j * 32);
                    out.known |= ((v.known >> (source * 32)) & mask(32)) << (j * 32);
                }
                self.write(a, next, out)?;
            }
            OP_NOP => {}
            _ => return None,
        }
        Some(())
    }
}
const CC_E: u8 = 0;
const CC_NE: u8 = 1;
const CC_B: u8 = 2;
const CC_A: u8 = 3;
const CC_AE: u8 = 4;
const CC_BE: u8 = 5;
const CC_L: u8 = 6;
const CC_G: u8 = 7;

const CC_S: u8 = 8;

const BASE: u64 = 0x20000000;
const STACK: u64 = 0x600000020008;
const DESC: u64 = 0x410000000000;
const SOURCE: u64 = 0x420000000000;
const KEY: u64 = 0x430000000000;
const VECTOR: u64 = KEY + 16;
const OUTPUT: u64 = 0x440000000000;
const HEAP: u64 = 0x500000000010;
fn rom_byte(a: u64) -> Option<u8> {
    let p = a.checked_sub(BASE)?;
    let i = match ROM.binary_search_by_key(&p, |x| x.0) {
        Ok(i) => i,
        Err(i) => i.checked_sub(1)?,
    };
    let (lo, b) = ROM[i];
    b.get(usize::try_from(p - lo).ok()?).copied()
}
fn finish_output(s: &State) -> Option<[u8; 16]> {
    if s.live.len() != 2
        || !s.live.values().all(|n| *n == 1028 || *n == 1032)
        || !s
            .last_output_write
            .iter()
            .all(|pc| FINAL_WRITE_NEXT.contains(pc))
    {
        return None;
    }
    let mut out = [0; 16];
    for (i, b) in out.iter_mut().enumerate() {
        *b = concrete(s.load(OUTPUT + i as u64, 1)?, 8)? as u8;
    }
    Some(out)
}
pub(super) fn run(input: &[u8; 32]) -> Result<[u8; 16], (usize, u64)> {
    run_with_route(input, 0)
}
pub(super) fn run_with_route(input: &[u8; 32], route: u32) -> Result<[u8; 16], (usize, u64)> {
    if route >= 6 {
        return Err((0, BASE + 0x149170));
    }
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![
            (STACK - 0x2000, STACK + 8),
            (DESC, DESC + 32),
            (SOURCE, SOURCE + 16),
            (KEY, KEY + 16),
            (OUTPUT, OUTPUT + 16),
            (BASE + 0x184000, BASE + 0x185000),
        ],
        live: BTreeMap::new(),
        heap: HEAP,
        route,
        pc: BASE + 0x149170,
        cf: None,
        zf: None,
        sf: None,
        of: None,
        last_output_write: [0; 16],
    };
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    s.setgp(7, STACK);
    s.setgp(5, DESC);
    s.init(STACK, 8, known(0x100000, 64));
    for (i, b) in input[..16].iter().enumerate() {
        s.init(SOURCE + i as u64, 1, known(*b as u128, 8));
    }
    for (i, b) in input[16..].iter().enumerate() {
        s.init(KEY + i as u64, 1, known(*b as u128, 8));
    }
    let salt = ((DESC as u32) ^ 0x5bfa7442).wrapping_mul(0x439768d3);
    s.init(DESC, 8, known(OUTPUT as u128, 64));
    s.init(DESC + 12, 4, known(salt as u128, 32));
    for (p, v) in [
        (DESC + 16, SOURCE),
        (DESC + 24, KEY),
        (BASE + 0x184ec0, MALLOC + 0x74e592bf),
        (BASE + 0x184868, FREE + 0x3936939e),
    ] {
        s.init(p, 8, known(v as u128, 64));
    }
    let program = PROGRAM.as_slice();
    for step in 0..500000 {
        if s.pc == BASE + 0x16bded
            && s.last_output_write
                .iter()
                .all(|pc| FINAL_WRITE_NEXT.contains(pc))
        {
            return finish_output(&s).ok_or((step, s.pc));
        }
        let pc = s.pc;
        let off = pc.checked_sub(BASE).ok_or((step, pc))?;
        let index = program.binary_search_by_key(&off, |i| u64::from(i.pc))
            .map_err(|_| (step, pc))?;
        s.step(program[index]).ok_or((step, pc))?;
    }
    Err((500000, s.pc))
}

include!("adi_provisioning_storage_file_data.rs");

#[cfg(test)]
mod tests {
    use super::*;
    fn bare() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(STACK - 0x2000, STACK + 8)],
            live: BTreeMap::new(),
            heap: HEAP,
            route: 0,
            pc: BASE,
            cf: Some(true),
            zf: Some(false),
            sf: Some(true),
            of: Some(false),
            last_output_write: [0; 16],
        }
    }
    fn reg(n: u8) -> Arg {
        Arg {
            kind: 1,
            reg: 16 + n,
            bytes: 16,
            ..EMPTY
        }
    }
    fn instruction(op: u8, a: Arg, b: Arg, c: Arg) -> Ins {
        Ins {
            pc: 0,
            next: 1,
            op,
            args: [a, b, c],
        }
    }
    fn packed(values: [u32; 4]) -> u128 {
        values
            .iter()
            .enumerate()
            .fold(0, |a, (i, v)| a | ((*v as u128) << (i * 32)))
    }
    #[test]
    fn complete_public_file_matches_independent_machine_fingerprint() {
        use sha2::{Digest, Sha256};
        let mut prefix = Vec::new();
        prefix.extend_from_slice(&1u32.to_be_bytes());
        prefix.extend_from_slice(&16u32.to_be_bytes());
        prefix.extend(1u8..=32);
        let output =
            encode_adi_initial_provisioning_storage(b"0000000000000000", &[0; 432], &prefix)
                .unwrap();
        assert_eq!(output.len(), 492);
        assert_eq!(&output[..40], &prefix);
        assert_eq!(
            Sha256::digest(output).as_slice(),
            &[
                3, 12, 166, 220, 132, 242, 5, 191, 197, 1, 118, 50, 184, 102, 115, 66, 191, 164,
                255, 146, 154, 228, 10, 196, 140, 18, 114, 190, 245, 246, 59, 92
            ]
        );
    }
    #[test]
    fn malformed_prefixes_reject_before_processing() {
        for prefix in [
            vec![],
            vec![0; 40],
            {
                let mut p = vec![0; 40];
                p[..4].copy_from_slice(&1u32.to_be_bytes());
                p[4..8].copy_from_slice(&15u32.to_be_bytes());
                p
            },
            {
                let mut p = vec![0; 41];
                p[..4].copy_from_slice(&1u32.to_be_bytes());
                p[4..8].copy_from_slice(&16u32.to_be_bytes());
                p
            },
        ] {
            assert!(encode_adi_initial_provisioning_storage(
                b"0000000000000000",
                &[0; 432],
                &prefix
            )
            .is_none());
        }
    }
    #[test]
    fn scalar_moves_and_blends_keep_architectural_upper_bits_and_masks() {
        let mut s = bare();
        s.init(STACK - 16, 4, known(0xdeadbeef, 32));
        s.setreg(16, 128, 0, known(u128::MAX, 128));
        let mem = Arg {
            kind: 3,
            bytes: 4,
            base: -1,
            index: -1,
            value: STACK - 16,
            scale: 1,
            ..EMPTY
        };
        assert!(s.step(instruction(OP_MOVSS, reg(0), mem, EMPTY)).is_some());
        assert_eq!(s.r[16].data, 0xdeadbeef);
        assert_eq!(s.r[16].known, u128::MAX);
        s.setreg(16, 128, 0, known(1u128 << 127, 128));
        s.setreg(17, 128, 0, known(0x1111u128 | (0x2222u128 << 64), 128));
        s.setreg(18, 128, 0, known(0xaaaau128 | (0xbbbbu128 << 64), 128));
        assert!(s
            .step(instruction(OP_BLENDVPD, reg(1), reg(2), EMPTY))
            .is_some());
        assert_eq!(s.r[17].data, 0x1111u128 | (0xbbbbu128 << 64));
        s.r[16].known &= !(1u128 << 127);
        assert!(s
            .step(instruction(OP_BLENDVPD, reg(1), reg(2), EMPTY))
            .is_some());
        assert_eq!(s.r[17].known >> 64, 0);
        assert_eq!(
            (s.cf, s.zf, s.sf, s.of),
            (Some(true), Some(false), Some(true), Some(false))
        );
    }
    #[test]
    fn signed_unsigned_packed_comparisons_and_extensions_are_distinct() {
        let mut s = bare();
        let a = packed([u32::MAX, 0x80000000, 1, 5]);
        let b = packed([0, 0x7fffffff, 1, 4]);
        s.setreg(16, 128, 0, known(a, 128));
        s.setreg(17, 128, 0, known(b, 128));
        assert!(s
            .step(instruction(OP_PCMPGTD, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, packed([0, 0, 0, u32::MAX]));
        s.setreg(16, 128, 0, known(a, 128));
        assert!(s
            .step(instruction(OP_PMINUD, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, packed([0, 0x7fffffff, 1, 4]));
        s.setreg(16, 128, 0, known(a, 128));
        assert!(s
            .step(instruction(OP_PCMPEQD, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, packed([0, 0, u32::MAX, 0]));
        s.setreg(17, 128, 0, known(packed([0x80000000, u32::MAX, 0, 0]), 128));
        assert!(s
            .step(instruction(OP_PMOVSXDQ, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(
            s.r[16].data,
            0xffffffff80000000u128 | (u64::MAX as u128) << 64
        );
        s.setreg(17, 128, 0, known(0xffff12348000ffff, 128));
        assert!(s
            .step(instruction(OP_PMOVZXWD, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, packed([0xffff, 0x8000, 0x1234, 0xffff]));
    }
    #[test]
    fn packed_shuffles_inserts_and_quadword_arithmetic_match_lane_rules() {
        let mut s = bare();
        s.setreg(16, 128, 0, known(packed([1, 2, 3, 4]), 128));
        s.setreg(17, 128, 0, known(packed([10, 20, 30, 40]), 128));
        let control = Arg {
            kind: 2,
            bytes: 1,
            value: 0x88,
            ..EMPTY
        };
        assert!(s
            .step(instruction(OP_SHUFPS, reg(0), reg(1), control))
            .is_some());
        assert_eq!(s.r[16].data, packed([1, 3, 10, 30]));
        s.setreg(16, 128, 0, known(packed([1, 2, 3, 4]), 128));
        assert!(s
            .step(instruction(OP_PUNPCKHDQ, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, packed([3, 30, 4, 40]));
        s.init(STACK - 8, 2, known(0xbeef, 16));
        let mem = Arg {
            kind: 3,
            bytes: 2,
            base: -1,
            index: -1,
            value: STACK - 8,
            scale: 1,
            ..EMPTY
        };
        assert!(s
            .step(instruction(
                OP_PINSRW,
                reg(0),
                mem,
                Arg {
                    kind: 2,
                    bytes: 1,
                    value: 2,
                    ..EMPTY
                }
            ))
            .is_some());
        assert_eq!((s.r[16].data >> 32) & 0xffff, 0xbeef);
        s.setreg(16, 128, 0, known(u64::MAX as u128 | (10u128 << 64), 128));
        s.setreg(17, 128, 0, known(1u128 | ((u64::MAX as u128) << 64), 128));
        assert!(s
            .step(instruction(OP_PADDQ, reg(0), reg(1), EMPTY))
            .is_some());
        assert_eq!(s.r[16].data, 9u128 << 64);
        assert!(s
            .step(instruction(
                OP_PSLLQ,
                reg(0),
                Arg {
                    kind: 2,
                    bytes: 1,
                    value: 64,
                    ..EMPTY
                },
                EMPTY
            ))
            .is_some());
        assert_eq!(s.r[16].data, 0);
        assert_eq!(s.r[16].known, u128::MAX);
    }
}

#[cfg(test)]
mod decode_file_tests {
    use super::*;
    #[test]
    fn complete_file_round_trip_rejects_corruption_and_wrong_identity() {
        let mut prefix = Vec::new();
        prefix.extend_from_slice(&1u32.to_be_bytes());
        prefix.extend_from_slice(&16u32.to_be_bytes());
        prefix.extend(1u8..=32);
        let file = encode_adi_initial_provisioning_storage(b"0000000000000000", &[0; 432], &prefix)
            .unwrap();
        assert_eq!(
            decode_adi_initial_provisioning_storage(b"0000000000000000", &file),
            Some([0; 432])
        );
        for offset in [0, 4, 8, 24, 40, 471, 472, 491] {
            let mut corrupt = file.clone();
            corrupt[offset] ^= 1;
            assert!(
                decode_adi_initial_provisioning_storage(b"0000000000000000", &corrupt).is_none(),
                "offset {}",
                offset
            );
        }
        assert!(decode_adi_initial_provisioning_storage(b"0000000000000001", &file).is_none());
        let mut extra = file.clone();
        extra.push(0);
        assert!(decode_adi_initial_provisioning_storage(b"0000000000000000", &extra).is_none());
        assert!(
            decode_adi_initial_provisioning_storage(b"0000000000000000", &file[..491]).is_none()
        );
    }
    #[test]
    fn invalid_initial_file_lengths_versions_and_counts_reject() {
        for length in [0, 3, 7, 491, 516] {
            assert!(
                decode_adi_initial_provisioning_storage(b"0000000000000000", &vec![0; length])
                    .is_none()
            );
        }
        for count in [0u32, 15, 40, u32::MAX] {
            let mut file = vec![0; 492];
            file[..4].copy_from_slice(&1u32.to_be_bytes());
            file[4..8].copy_from_slice(&count.to_be_bytes());
            assert!(decode_adi_initial_provisioning_storage(b"0000000000000000", &file).is_none());
        }
    }
}
