#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;

/// Derive the initial storage processing material from fresh identity and prefix inputs.
///
/// `identity` is the sixteen-byte identity source supplied to provisioning start.
/// `variable_prefix` is the 16..39-byte variable span from the storage-prefix
/// generator, excluding the prefix header and its separate final sixteen bytes.
/// The producer prepares the complete table, runs the shared transformation,
/// computes MD5 and applies the decoded-digest material transform. It loads no
/// Android binary, original runtime addresses or captured account snapshot.
///
/// The result supplies the first input to `transform_adi_provisioning_storage_body`.
/// Trailer framing, persistence and live service acceptance remain separate.
pub fn derive_adi_initial_provisioning_storage_material(
    identity: &[u8; 16],
    variable_prefix: &[u8],
) -> Option<[u8; 16]> {
    let digest = initial_storage_digest(identity, variable_prefix)?;
    super::adi_provisioning_storage_material_transform::derive_adi_provisioning_storage_material_from_digest(&digest)
}

pub(super) fn initial_storage_digest(
    identity: &[u8; 16],
    variable_prefix: &[u8],
) -> Option<[u8; 16]> {
    if !(16..=39).contains(&variable_prefix.len()) {
        return None;
    }
    let message =
        super::adi_provisioning_start_digest::derive_adi_provisioning_start_digest_input(identity)?;
    let mut table = STORAGE_TABLE_SEED;
    for (i, b) in message.iter().enumerate() {
        table[i] ^= b;
    }
    for (i, b) in variable_prefix.iter().enumerate() {
        table[18 + i] ^= b;
    }
    for (i, b) in STORAGE_COUNTER_XOR.iter().enumerate() {
        table[i] ^= b;
    }
    let transformed = run(&table[..26 + variable_prefix.len()]).ok()?;
    table[..16].copy_from_slice(&transformed);
    for (i, b) in table.iter_mut().enumerate() {
        *b ^= STORAGE_MD5_DECODE_XOR[i & 15];
    }
    md5_storage_message(&table)
}

pub(super) fn md5_storage_message(message: &[u8]) -> Option<[u8; 16]> {
    crate::digest::md5_255(message)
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
            OP_SETE | OP_SETNE | OP_SETB | OP_SETA | OP_SETL | OP_SETG | OP_SETO => {
                let cc = match i.op {
                    OP_SETE => CC_E,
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

            OP_DIV => {
                if ![32, 64].contains(&n) {
                    return None;
                }
                let divisor = concrete(self.read(a, next)?, n)?;
                if divisor == 0 {
                    return None;
                }
                let dividend =
                    (concrete(self.reg(3, n, 0), n)? << n) | concrete(self.reg(0, n, 0), n)?;
                let quotient = dividend / divisor;
                let remainder = dividend % divisor;
                if quotient > mask(n) {
                    return None;
                }
                self.setreg(0, n, 0, known(quotient, n));
                self.setreg(3, n, 0, known(remainder, n));
                self.cf = None;
                self.zf = None;
                self.sf = None;
                self.of = None;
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
const FRAME: u64 = 0x600000010000;
const OUTPUT: u64 = FRAME - 0x4440;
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
    if !s.live.is_empty()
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
fn word(s: &mut State, offset: u64, value: u64, size: usize) {
    s.init(FRAME - offset, size, known(value as u128, size as u32 * 8));
}
pub(super) fn run(source: &[u8]) -> Result<[u8; 16], (usize, u64)> {
    if !(42..=65).contains(&source.len()) {
        return Err((0, BASE + 0x13b12e));
    }
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![(FRAME - 0x8000, FRAME + 0x100)],
        live: BTreeMap::new(),
        heap: HEAP,
        route: 0,
        pc: BASE + 0x13b12e,
        cf: None,
        zf: None,
        sf: None,
        of: None,
        last_output_write: [0; 16],
    };
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    s.setgp(6, FRAME);
    s.setgp(10, BASE + 0x48c0);
    for (offset, delta) in [
        (0x1868, 0x4440),
        (0xe78, 0x4330),
        (0x6c0, 0x40c0),
        (0x630, 0x4100),
        (0x2d8, 0x4440),
        (0x160, 0x4240),
    ] {
        word(&mut s, offset, FRAME - delta, 8);
    }
    for (offset, delta) in [
        (0xd18, 0x13b12e),
        (0x6b0, 0x38a10),
        (0x658, 0x3ac80),
        (0x618, 0xb40),
        (0x550, 0x32d0),
        (0x548, 0x322a0),
        (0x2e8, 0x8ee0),
    ] {
        word(&mut s, offset, BASE + delta, 8);
    }
    word(
        &mut s,
        0x1134,
        (source.len() as u32).wrapping_sub(0x45a5fc17) as u64,
        4,
    );
    word(&mut s, 0x1130, 0x185, 4);
    word(&mut s, 0x1dc, 0x3a91536e, 4);
    word(&mut s, 0x170, 0x450u64.wrapping_sub(0xc5f79fa873601950), 8);
    for (i, b) in source.iter().enumerate() {
        s.init(OUTPUT + i as u64, 1, known(*b as u128, 8));
    }
    for i in 0..64 {
        let p = BASE + 0x1e230 + i;
        let b = rom_byte(p).ok_or((0, p))?;
        s.init(FRAME - 0x40c0 + i, 1, known(b as u128, 8));
    }
    let program = PROGRAM.as_slice();
    for step in 0..300000 {
        if s.pc == BASE + 0x13e62e {
            return finish_output(&s).ok_or((step, s.pc));
        }
        let pc = s.pc;
        let off = pc.checked_sub(BASE).ok_or((step, pc))?;
        let index = program.binary_search_by_key(&off, |i| u64::from(i.pc))
            .map_err(|_| (step, pc))?;
        s.step(program[index]).ok_or((step, pc))?;
    }
    Err((300000, s.pc))
}

include!("adi_provisioning_storage_material_data.rs");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_public_identity_and_prefix_match_independent_machine_reference() {
        let prefix: [u8; 16] = core::array::from_fn(|i| i as u8 + 1);
        assert_eq!(
            derive_adi_initial_provisioning_storage_material(b"0000000000000000", &prefix),
            Some([117, 250, 226, 167, 200, 52, 94, 164, 159, 209, 89, 108, 101, 116, 96, 229])
        );
    }
    #[test]
    fn md5_255_byte_padding_matches_independent_digest() {
        assert_eq!(
            md5_storage_message(&[0; 255]).unwrap(),
            [109, 249, 1, 43, 43, 124, 179, 197, 89, 99, 73, 154, 38, 48, 155, 186]
        );
    }
    #[test]
    fn invalid_prefix_lengths_reject_before_processing() {
        for n in [0, 15, 40] {
            assert_eq!(
                derive_adi_initial_provisioning_storage_material(b"0000000000000000", &vec![1; n]),
                None
            );
        }
    }
    fn bare() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(FRAME - 0x8000, FRAME + 0x100)],
            live: BTreeMap::new(),
            heap: HEAP,
            route: 0,
            pc: BASE,
            cf: None,
            zf: None,
            sf: None,
            of: None,
            last_output_write: [0; 16],
        }
    }
    #[test]
    fn division_handles_wide_dividends_and_rejects_faults_or_unknowns() {
        let mut s = bare();
        s.setgp(0, 0);
        s.setgp(3, 1);
        s.setgp(1, 3);
        let ins = Ins {
            pc: 0,
            next: 1,
            op: OP_DIV,
            args: [
                Arg {
                    kind: 1,
                    reg: 1,
                    bytes: 4,
                    ..EMPTY
                },
                EMPTY,
                EMPTY,
            ],
        };
        assert!(s.step(ins).is_some());
        assert_eq!(s.gp(0), Some(0x55555555));
        assert_eq!(s.gp(3), Some(1));
        assert_eq!((s.cf, s.zf, s.sf, s.of), (None, None, None, None));
        s.setgp(1, 0);
        assert!(s.step(ins).is_none());
        s.setgp(1, 3);
        s.setgp(3, 3);
        s.setgp(0, 0);
        assert!(s.step(ins).is_none());
        s.r[3].known = 0;
        assert!(s.step(ins).is_none());
    }
}
