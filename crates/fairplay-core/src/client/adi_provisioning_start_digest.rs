// Portable bounded integer IR for the prefix digest-input producer.
// Synthetic addresses label owned memory; no host pointer is dereferenced.
#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;

/// Derive the 18-byte message consumed by the provisioning-start SHA-1 stage.
///
/// `source` is the explicit 16-byte span copied by the native caller. This
/// executes the recovered two-stage producer using fixed algorithm data and
/// owned synthetic memory. The source's upstream construction remains separate.
/// No original binary, process addresses, account snapshot or native call is
/// required. Unknown state, unsupported paths or exhausted fuel return None.
pub fn derive_adi_provisioning_start_digest_input(source: &[u8; 16]) -> Option<[u8; 18]> {
    run(source).ok()
}

/// Compute the logical SHA-1 source for the earlier 20 retained-material bytes.
///
/// The final four digest bytes are logical60 offsets 16..20. Its first sixteen
/// bytes still require the separate prefix rewrite before record assembly.
/// This helper does not establish complete provisioning or endpoint acceptance.
pub fn derive_adi_provisioning_start_digest(source: &[u8; 16]) -> Option<[u8; 20]> {
    use sha1::{Digest, Sha1};
    let message = derive_adi_provisioning_start_digest_input(source)?;
    Some(Sha1::digest(message).into())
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
    pc: u64,
    cf: Option<bool>,
    zf: Option<bool>,
    last_output_write: [u32; 18],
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
        for a in p.max(OUTPUT)..end.min(OUTPUT + 18) {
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
            let v = known(d, n);
            self.zf = Some(v.data == 0);
            v
        } else {
            self.cf = None;
            self.zf = None;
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
            _ => None,
        }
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
            OP_SHL | OP_SHR | OP_ROL => {
                let x = self.read(a, next)?;
                let count =
                    concrete(self.read(b, next)?, 8)? as u32 & if n == 64 { 63 } else { 31 };
                let k = if i.op == OP_ROL { count % n } else { count };
                if k != 0 {
                    let v = if i.op == OP_ROL {
                        let v = Val {
                            data: ((x.data << k) | (x.data >> (n - k))) & mask(n),
                            known: ((x.known << k) | (x.known >> (n - k))) & mask(n),
                        };
                        self.cf = if v.known & 1 != 0 {
                            Some(v.data & 1 != 0)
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
                self.write(a, next, v)?;
            }
            OP_DIV => {
                if n != 32 && n != 64 {
                    return None;
                }
                let divisor = concrete(self.read(a, next)?, n)?;
                if divisor == 0 {
                    return None;
                }
                let lo = concrete(self.reg(0, n, 0), n)?;
                let hi = concrete(self.reg(3, n, 0), n)?;
                let dividend = (hi << n) | lo;
                let quotient = dividend / divisor;
                if quotient > mask(n) {
                    return None;
                }
                self.setreg(0, n, 0, known(quotient, n));
                self.setreg(3, n, 0, known(dividend % divisor, n));
                self.cf = None;
                self.zf = None;
            }
            OP_MUL => {
                if !matches!(n, 8 | 16 | 32 | 64) {
                    return None;
                }
                let x = concrete(self.reg(0, n, 0), n)?;
                let y = concrete(self.read(a, next)?, n)?;
                let product = x * y;
                if n == 8 {
                    self.setreg(0, 16, 0, known(product, 16));
                } else {
                    self.setreg(0, n, 0, known(product, n));
                    self.setreg(3, n, 0, known(product >> n, n));
                }
                self.cf = Some(product >> n != 0);
                self.zf = None;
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
            OP_SETE | OP_SETNE | OP_SETB | OP_SETA | OP_SETAE => {
                let cc = match i.op {
                    OP_SETE => CC_E,
                    OP_SETNE => CC_NE,
                    OP_SETB => CC_B,
                    OP_SETA => CC_A,
                    _ => CC_AE,
                };
                let v = if let Some(v) = self.condition(cc) {
                    known(u128::from(v), 8)
                } else {
                    Val { data: 0, known: 0 }
                };
                self.write(a, next, v)?;
            }
            OP_CMOVE | OP_CMOVNE | OP_CMOVA | OP_CMOVB => {
                let v = self.read(b, next)?;
                if self.condition(match i.op {
                    OP_CMOVE => CC_E,
                    OP_CMOVNE => CC_NE,
                    OP_CMOVA => CC_A,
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
                let target = concrete(self.read(a, next)?, 64)? as u64;
                let off = target.checked_sub(BASE)?;
                PROGRAM.binary_search_pc(&off).ok()?;
                let rsp = self.gp(7)?.checked_sub(8)?;
                self.store(rsp, 8, known(next as u128, 64))?;
                self.setgp(7, rsp);
                self.pc = target;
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
                self.write(a, next, v)?;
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

const BASE: u64 = 0x20000000;
const STACK: u64 = 0x600000030008;
const OUTER: u64 = 0x400000000020;
const INNER: u64 = OUTER + 0x100;
const SOURCE: u64 = 0x410000000003;
const OUTPUT: u64 = 0x420000000007;
const RETURN: u64 = 0x100000;
fn rom_byte(a: u64) -> Option<u8> {
    let p = a.checked_sub(BASE)?;
    let i = match ROM.binary_search_by_key(&p, |x| x.0) {
        Ok(i) => i,
        Err(i) => i.checked_sub(1)?,
    };
    let (lo, raw) = ROM[i];
    raw.get(usize::try_from(p - lo).ok()?).copied()
}
fn finish_output(s: &State) -> Option<[u8; 18]> {
    if concrete(s.load(OUTER, 4)?, 32)? != 0x7f3c7ec0 {
        return None;
    }
    if !s
        .last_output_write
        .iter()
        .all(|p| FINAL_WRITE_NEXT.contains(p))
    {
        return None;
    }
    let mut output = [0; 18];
    for (i, b) in output.iter_mut().enumerate() {
        *b = concrete(s.load(OUTPUT + i as u64, 1)?, 8)? as u8;
    }
    Some(output)
}
pub(super) fn run(input: &[u8; 16]) -> Result<[u8; 18], (usize, u64)> {
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![
            (STACK - 0x4000, STACK + 16),
            (OUTER, OUTER + 24),
            (INNER, INNER + 56),
            (SOURCE, SOURCE + 16),
            (OUTPUT, OUTPUT + 30),
            (BASE + 0x183068, BASE + 0x183070),
        ],
        live: BTreeMap::new(),
        heap: 0,
        pc: BASE + 0x58970,
        cf: None,
        zf: None,
        last_output_write: [0; 18],
    };
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    for &(p, b) in MODULE_CONTROL {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    s.setgp(7, STACK);
    s.setgp(5, OUTER);
    for (p, v) in [
        (STACK, RETURN),
        (OUTER + 8, INNER),
        (INNER + 16, SOURCE),
        (INNER + 32, OUTPUT),
    ] {
        s.init(p, 8, known(v as u128, 64));
    }
    // Unused fields of this newly owned descriptor are initialized explicitly.
    for p in [
        INNER + 4,
        INNER + 8,
        INNER + 12,
        INNER + 28,
        INNER + 40,
        INNER + 44,
        INNER + 48,
        INNER + 52,
    ] {
        s.init(p, 4, known(0, 32));
    }
    s.init(
        OUTER + 16,
        4,
        known(
            (((OUTER ^ 0xbc80ac35).wrapping_mul(0x348e800f)) as u32 ^ 8) as u128,
            32,
        ),
    );
    s.init(INNER, 4, known(0x97b, 32));
    s.init(INNER + 24, 4, known(0x2ca6c072, 32));
    for (i, b) in input.iter().enumerate() {
        s.init(SOURCE + i as u64, 1, known(*b as u128, 8));
    }
    let program = PROGRAM.as_slice();
    for step in 0..600000 {
        if s.pc == RETURN {
            return finish_output(&s).ok_or((step, s.pc));
        }
        let pc = s.pc;
        let off = pc.checked_sub(BASE).ok_or((step, pc))?;
        let index = program.binary_search_by_key(&off, |i| u64::from(i.pc))
            .map_err(|_| (step, pc))?;
        s.step(program[index]).ok_or((step, pc))?;
    }
    Err((600000, s.pc))
}

include!("adi_provisioning_start_digest_data.rs");

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(OUTER, OUTER + 24), (OUTPUT, OUTPUT + 30)],
            live: BTreeMap::new(),
            heap: 0,
            pc: BASE,
            cf: None,
            zf: None,
            last_output_write: [0; 18],
        }
    }
    fn reg(index: u8, bytes: u8) -> Arg {
        Arg {
            kind: 1,
            reg: index,
            bytes,
            ..EMPTY
        }
    }
    #[test]
    fn public_sources_match_machine_messages_and_independent_sha1() {
        for (source, message, digest) in VECTORS {
            assert_eq!(
                derive_adi_provisioning_start_digest_input(&source),
                Some(message)
            );
            assert_eq!(derive_adi_provisioning_start_digest(&source), Some(digest));
        }
    }
    #[test]
    fn byte_multiply_and_dword_division_follow_native_register_widths() {
        let mut s = state();
        s.setgp(0, 0x1122334455660011);
        s.setgp(1, 0x21);
        s.step(Ins {
            pc: 0,
            next: 1,
            op: OP_MUL,
            args: [reg(1, 1), EMPTY, EMPTY],
        })
        .unwrap();
        assert_eq!(s.gp(0), Some(0x1122334455660231));
        assert_eq!(s.cf, Some(true));
        assert_eq!(s.zf, None);
        s.setgp(0, 0xffffffff0000000a);
        s.setgp(3, 0xaaaaaaaa00000000);
        s.setgp(1, 3);
        s.step(Ins {
            pc: 1,
            next: 2,
            op: OP_DIV,
            args: [reg(1, 4), EMPTY, EMPTY],
        })
        .unwrap();
        assert_eq!(s.gp(0), Some(3));
        assert_eq!(s.gp(3), Some(1));
        assert_eq!(s.cf, None);
        assert_eq!(s.zf, None);
        s.setgp(1, 0);
        assert!(s
            .step(Ins {
                pc: 2,
                next: 3,
                op: OP_DIV,
                args: [reg(1, 4), EMPTY, EMPTY]
            })
            .is_none());
        s.setgp(1, 3);
        s.setgp(3, 3);
        assert!(s
            .step(Ins {
                pc: 2,
                next: 3,
                op: OP_DIV,
                args: [reg(1, 4), EMPTY, EMPTY]
            })
            .is_none());
    }
    #[test]
    fn result_requires_success_and_known_final_output_writes() {
        let mut s = state();
        s.init(OUTER, 4, known(0x7f3c7ec0, 32));
        for i in 0..18 {
            s.init(OUTPUT + i, 1, known(0, 8));
        }
        assert!(finish_output(&s).is_none());
        s.last_output_write = [FINAL_WRITE_NEXT[0]; 18];
        assert_eq!(finish_output(&s), Some([0; 18]));
        s.init(OUTPUT + 17, 1, Val { data: 0, known: 0 });
        assert!(finish_output(&s).is_none());
        s.init(OUTPUT + 17, 1, known(0, 8));
        s.init(OUTER, 4, known(0x7f3c7ec1, 32));
        assert!(finish_output(&s).is_none());
        assert!(s.store(OUTPUT + 30, 1, known(0, 8)).is_none());
    }
    const VECTORS: [([u8; 16], [u8; 18], [u8; 20]); 2] = [
        (
            [
                0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30,
                0x30, 0x30,
            ],
            [
                0x4b, 0x2c, 0xde, 0xdf, 0x4d, 0xd1, 0xaa, 0xf0, 0xa7, 0xde, 0x2a, 0x37, 0x80, 0x4e,
                0xb0, 0x23, 0x95, 0x9e,
            ],
            [
                0x1c, 0x6f, 0x91, 0x2e, 0x72, 0xdb, 0x73, 0xc8, 0xd1, 0x32, 0x03, 0x62, 0xe5, 0x7e,
                0x75, 0x6e, 0xc5, 0xe6, 0x86, 0x4f,
            ],
        ),
        (
            [
                0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
                0x66, 0x66,
            ],
            [
                0x50, 0x22, 0x62, 0x74, 0x5d, 0x11, 0xa0, 0x5d, 0xb8, 0x71, 0x7d, 0x53, 0x28, 0xe2,
                0x15, 0xb4, 0x4a, 0xf2,
            ],
            [
                0x99, 0xeb, 0x27, 0x56, 0x80, 0x70, 0x23, 0x78, 0xa9, 0x76, 0xac, 0xce, 0x6f, 0x0b,
                0xfd, 0x6e, 0x10, 0x5e, 0xac, 0x9a,
            ],
        ),
    ];
}
