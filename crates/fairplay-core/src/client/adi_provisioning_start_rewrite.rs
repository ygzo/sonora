// Portable integer IR executor for the bounded source32 preparation and rewrite.
// Synthetic addresses are VM labels. No host pointer is dereferenced.
#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;

/// Prepare the input consumed by `transform_adi_provisioning_start_material`.
///
/// `source` is the initial 32-byte span returned by
/// `AdiProvisioningRandomGenerator::next_source32`. This includes the initial
/// retained-state transfer and following two-block rewrite. The result is the
/// representation before its outer in-place address mask; the existing transform
/// consumes this representation directly.
///
/// The bounded integer/SIMD IR uses fixed algorithm data and checked synthetic
/// memory labels. It loads no Android binary, original addresses or account
/// snapshot. Unknown state, unsupported paths or exhausted fuel return None.
/// This stage does not establish complete provisioning or endpoint acceptance.
pub fn prepare_adi_provisioning_start_transform_input(source: &[u8; 32]) -> Option<[u8; 32]> {
    run(source).ok()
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
    last_output_write: [u32; 32],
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
        for a in p.max(OUTPUT)..end.min(OUTPUT + 32) {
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
            OP_MUL => {
                if n != 64 {
                    return None;
                }
                let x = concrete(self.reg(0, 64, 0), 64)?;
                let y = concrete(self.read(a, next)?, 64)?;
                let p = x * y;
                self.setgp(0, p as u64);
                self.setgp(3, (p >> 64) as u64);
                self.cf = Some(p >> 64 != 0);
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
            OP_SETE | OP_SETNE | OP_SETB | OP_SETA => {
                let cc = match i.op {
                    OP_SETE => CC_E,
                    OP_SETNE => CC_NE,
                    OP_SETB => CC_B,
                    _ => CC_A,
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
const FRAME: u64 = 0x600000010000;
const RECORD: u64 = 0x420000000000;
const SLOT: u64 = 0x430000000000;
const SOURCE: u64 = FRAME - 0x44b0;
const OUTPUT: u64 = RECORD + 100;
fn rom_byte(a: u64) -> Option<u8> {
    let p = a.checked_sub(BASE)?;
    let i = match ROM.binary_search_by_key(&p, |x| x.0) {
        Ok(i) => i,
        Err(i) => i.checked_sub(1)?,
    };
    let (lo, raw) = ROM[i];
    raw.get(usize::try_from(p - lo).ok()?).copied()
}
fn finish_output(s: &State) -> Option<[u8; 32]> {
    if !s.live.is_empty()
        || !s
            .last_output_write
            .iter()
            .all(|pc| FINAL_WRITE_NEXT.contains(pc))
    {
        return None;
    }
    let mut result = [0; 32];
    for (i, b) in result.iter_mut().enumerate() {
        *b = concrete(s.load(OUTPUT + i as u64, 1)?, 8)? as u8;
    }
    Some(result)
}
pub(super) fn run(input: &[u8; 32]) -> Result<[u8; 32], (usize, u64)> {
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![
            (FRAME - 0x8000, FRAME + 0x100),
            (RECORD, RECORD + 176),
            (SLOT, SLOT + 8),
        ],
        live: BTreeMap::new(),
        heap: 0x500000000010,
        pc: BASE + 0xa7840,
        cf: None,
        zf: None,
        last_output_write: [0; 32],
    };
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    s.setgp(6, FRAME);
    s.setgp(7, FRAME - 0x7000);
    s.setgp(10, BASE + 0x48c0);
    s.setgp(12, BASE + 0x186000);
    for (i, b) in input.iter().enumerate() {
        s.init(SOURCE + i as u64, 1, known(*b as u128, 8));
    }
    for (p, v) in [
        (FRAME - 0x1710, SOURCE),
        (FRAME - 0x5c8, SLOT.wrapping_sub(0xda0f2646499f8680)),
        (SLOT, (RECORD + 96).wrapping_sub(0x9ad190b89af4d5c0)),
        (FRAME - 0x908, 0x30),
        (FRAME - 0x170, 0x40u64.wrapping_sub(0xc5f79fa873601950)),
        (FRAME - 0x168, MALLOC),
        (FRAME - 0x230, FREE),
        (FRAME - 0x258, BASE + 0x186108),
        (FRAME - 0x270, BASE + 0x186158),
    ] {
        s.init(p, 8, known(v as u128, 64));
    }
    s.init(RECORD + 96, 4, known(0x128fae66, 32));
    let program = PROGRAM.as_slice();
    for step in 0..160000 {
        if s.pc == BASE + 0xb3043 {
            return finish_output(&s).ok_or((step, s.pc));
        }
        let pc = s.pc;
        let off = pc.checked_sub(BASE).ok_or((step, pc))?;
        let index = program.binary_search_by_key(&off, |i| u64::from(i.pc))
            .map_err(|_| (step, pc))?;
        s.step(program[index]).ok_or((step, pc))?;
    }
    Err((160000, s.pc))
}

include!("adi_provisioning_start_rewrite_data.rs");

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(FRAME - 0x8000, FRAME + 0x100), (RECORD, RECORD + 176)],
            live: BTreeMap::new(),
            heap: 0x500000000010,
            pc: BASE + 0xa7840,
            cf: None,
            zf: None,
            last_output_write: [0; 32],
        }
    }
    fn reg(i: u8, bytes: u8) -> Arg {
        Arg {
            kind: 1,
            reg: i,
            bytes,
            ..EMPTY
        }
    }
    fn immediate(value: u64) -> Arg {
        Arg {
            kind: 2,
            bytes: 1,
            value,
            ..EMPTY
        }
    }

    #[test]
    fn zero_source_matches_complete_machine_reference() {
        assert_eq!(
            prepare_adi_provisioning_start_transform_input(&[0; 32]),
            Some([
                0x64, 0x22, 0xc5, 0xc5, 0x27, 0x56, 0x45, 0xb5, 0x47, 0xea, 0x8c, 0xb2, 0x03, 0x6a,
                0xdd, 0x2f, 0xb0, 0x44, 0x00, 0x21, 0xfd, 0xd0, 0x29, 0xe0, 0xa8, 0x4f, 0xe3, 0x9f,
                0x01, 0xa8, 0x38, 0x42
            ])
        );
    }

    #[test]
    fn all_ones_source_matches_complete_machine_reference() {
        assert_eq!(
            prepare_adi_provisioning_start_transform_input(&[255; 32]),
            Some([
                0x84, 0x5a, 0x70, 0xdc, 0xd2, 0x3a, 0x38, 0x82, 0x74, 0x68, 0x56, 0x14, 0x13, 0xaa,
                0x07, 0x14, 0xa7, 0xe5, 0x28, 0x99, 0x95, 0xdc, 0xba, 0xff, 0xb9, 0x9c, 0x70, 0xd3,
                0xea, 0x1f, 0x42, 0xc0
            ])
        );
    }

    #[test]
    fn output_requires_final_rewrite_writes_and_released_allocations() {
        let mut s = state();
        for i in 0..32 {
            s.init(OUTPUT + i, 1, known(0, 8));
        }
        // The initial transfer can fill every byte without completing the rewrite.
        assert!(finish_output(&s).is_none());
        s.last_output_write = [FINAL_WRITE_NEXT[0]; 32];
        assert_eq!(finish_output(&s), Some([0; 32]));
        s.last_output_write[31] = 0;
        assert!(finish_output(&s).is_none());
        s.last_output_write[31] = FINAL_WRITE_NEXT[0];
        s.live.insert(0x500000000010, 1028);
        assert!(finish_output(&s).is_none());
    }

    #[test]
    fn double_shifts_preserve_bits_and_unknown_carry_rejects() {
        let mut s = state();
        s.setgp(0, 0x1122334455667788);
        s.setgp(1, 0x99aabbccddeeff00);
        s.step(Ins {
            pc: 0,
            next: 1,
            op: OP_SHLD,
            args: [reg(0, 8), reg(1, 8), immediate(8)],
        })
        .unwrap();
        assert_eq!(s.gp(0), Some(0x2233445566778899));
        s.setgp(0, 0x1122334455667788);
        s.step(Ins {
            pc: 1,
            next: 2,
            op: OP_SHRD,
            args: [reg(0, 8), reg(1, 8), immediate(8)],
        })
        .unwrap();
        assert_eq!(s.gp(0), Some(0x0011223344556677));
        s.cf = None;
        assert!(s
            .step(Ins {
                pc: 2,
                next: 3,
                op: OP_ADC,
                args: [reg(0, 4), immediate(1), EMPTY]
            })
            .is_none());
        s.cf = Some(false);
        s.step(Ins {
            pc: 3,
            next: 4,
            op: OP_CMOVB,
            args: [reg(0, 4), reg(1, 4), EMPTY],
        })
        .unwrap();
        assert_eq!(s.gp(0), Some(0x44556677));
    }

    #[test]
    fn holes_and_high_addresses_do_not_alias_readonly_data() {
        let mut s = state();
        assert!(s.load(OUTPUT, 1).is_none());
        s.init(OUTPUT, 1, known(0x42, 8));
        assert_eq!(concrete(s.load(OUTPUT, 1).unwrap(), 8), Some(0x42));
        assert!(s.load(OUTPUT, 2).is_none());
        let address = BASE + ROM[0].0;
        assert!(rom_byte(address).is_some());
        assert!(rom_byte(address + (1u64 << 32)).is_none());
    }
}
