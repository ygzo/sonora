// Portable integer IR executor for the bounded processed144 provisioning transform.
// Synthetic addresses are VM labels. No host pointer is dereferenced.
#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;

/// Process the 144-byte provisioning-start working input into its digest-record prefix.
///
/// `payload` is the retained 240-byte action-data payload; `clear_span` is the
/// second generated random16 span, also serialized in clientData bytes 4..20.
/// This covers map-source generation, map/scalar/table setup and nine output
/// blocks. It requires no original binary, native address or captured account
/// snapshot. Singular/non-affine maps, unknown reads, unsupported paths or
/// exhausted fuel return None. It does not validate the complete envelope,
/// construct wire clientData, register a session or authenticate an account.
pub fn transform_adi_provisioning_start_working_input(
    payload: &[u8; 240],
    working: &[u8; 144],
    clear_span: &[u8; 16],
) -> Option<[u8; 144]> {
    let source = super::prepare_adi_provisioning_service_map_source(payload)?;
    super::derive_adi_provisioning_service_byte_maps(&source)?;
    let mut input = [0; 400];
    input[..240].copy_from_slice(payload);
    input[240..384].copy_from_slice(working);
    input[384..].copy_from_slice(clear_span);
    run(&input).ok()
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
    sf: Option<bool>,
    of: Option<bool>,
    last_output_write: [u32; 144],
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
        for a in p.max(OUTPUT)..end.min(OUTPUT + 144) {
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
            _ => None,
        }
    }
    fn external(&mut self, target: u64, next: u64) -> Option<()> {
        let size = self.gp(5)?;
        let rsp = self.gp(7)?;
        self.store(rsp.checked_sub(8)?, 8, known(next as u128, 64))?;
        let result = if target == MALLOC {
            if size != 176 && size != 184 {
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
            OP_SETE | OP_SETNE | OP_SETB | OP_SETA | OP_SETL | OP_SETG => {
                let cc = match i.op {
                    OP_SETE => CC_E,
                    OP_SETNE => CC_NE,
                    OP_SETB => CC_B,
                    OP_SETL => CC_L,
                    OP_SETG => CC_G,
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
const BASE: u64 = 0x20000000;
const FRAME: u64 = 0x600000010000;
const SOURCE: u64 = 0x410000000000;
const OWNER: u64 = 0x420000000000;
const WORK: u64 = 0x430000000000;
const OUTPUT: u64 = 0x500000000010;
fn rom_byte(a: u64) -> Option<u8> {
    let p = a.checked_sub(BASE)?;
    let i = match ROM.binary_search_by_key(&p, |x| x.0) {
        Ok(i) => i,
        Err(i) => i.checked_sub(1)?,
    };
    let (lo, raw) = ROM[i];
    raw.get(usize::try_from(p - lo).ok()?).copied()
}
fn finish_output(s: &State) -> Option<[u8; 144]> {
    if s.live.len() != 2
        || s.live.get(&OUTPUT) != Some(&176)
        || !s.live.values().all(|n| *n == 176 || *n == 184)
        || !s
            .last_output_write
            .iter()
            .all(|pc| FINAL_WRITE_NEXT.contains(pc))
    {
        return None;
    }
    let mut result = [0; 144];
    for (i, b) in result.iter_mut().enumerate() {
        *b = concrete(s.load(OUTPUT + i as u64, 1)?, 8)? as u8;
    }
    Some(result)
}
pub(super) fn run(input: &[u8; 400]) -> Result<[u8; 144], (usize, u64)> {
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![
            (FRAME - 0x5000, FRAME + 8),
            (SOURCE, SOURCE + 240),
            (OWNER, OWNER + 96),
            (WORK, WORK + 144),
            (BASE + 0x186000, BASE + 0x190000),
        ],
        live: BTreeMap::new(),
        heap: OUTPUT,
        pc: BASE + 0xdd4c8,
        cf: None,
        zf: None,
        sf: None,
        of: None,
        last_output_write: [0; 144],
    };
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    for (reg, value) in [
        (6, FRAME),
        (7, FRAME - 0x44d0),
        (1, FRAME - 0xe18),
        (2, FRAME - 0x44c0),
        (3, WORK),
        (4, OWNER.wrapping_sub(0xda0f2646499f8680)),
        (8, FRAME - 0xc34),
        (9, BASE + 0xdc32a),
        (13, FRAME - 0xe20),
        (14, BASE + 0x48c0),
        (15, 0x4cc),
        (10, 0x128fae56),
        (11, 0xc74d469d2fadbbb9),
    ] {
        s.setgp(reg, value);
    }
    for (i, b) in input[..240].iter().enumerate() {
        s.init(SOURCE + i as u64, 1, known(*b as u128, 8));
    }
    for (i, b) in input[240..384].iter().enumerate() {
        s.init(WORK + i as u64, 1, known(*b as u128, 8));
    }
    for (i, b) in input[384..].iter().enumerate() {
        s.init(FRAME - 0x44d0 + i as u64, 1, known(*b as u128, 8));
    }
    for (p, v) in [
        (FRAME - 0xe18, FRAME - 0x44d0),
        (FRAME - 0x650, 0x78324ac5 + 144),
        (FRAME - 0x170, 0x40u64.wrapping_sub(0xc5f79fa873601950)),
        (FRAME - 0x168, MALLOC),
        (OWNER + 16, SOURCE.wrapping_add(0x38b2b962d0524447)),
    ] {
        s.init(p, 8, known(v as u128, 64));
    }
    s.init(FRAME - 0x770, 4, known(0x3d7fb3a, 32));
    s.init(OWNER + 8, 4, known(0x128fae46 + 240, 32));
    let program = PROGRAM.as_slice();
    for step in 0..600000 {
        if s.pc == BASE + 0xe7026 && s.last_output_write.iter().all(|pc| *pc != 0) {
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

include!("adi_provisioning_start_processing_data.rs");

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(OUTPUT, OUTPUT + 176)],
            live: BTreeMap::new(),
            heap: 0,
            pc: BASE,
            cf: None,
            zf: None,
            sf: None,
            of: None,
            last_output_write: [0; 144],
        }
    }
    #[test]
    fn singular_payload_maps_reject_without_producing_output() {
        for byte in [0, 255] {
            assert!(transform_adi_provisioning_start_working_input(
                &[byte; 240],
                &[0; 144],
                &[0; 16]
            )
            .is_none());
        }
    }
    #[test]
    fn output_requires_all_final_stores_and_expected_allocations() {
        let mut s = state();
        for i in 0..144 {
            s.init(OUTPUT + i, 1, known(0, 8));
        }
        assert!(finish_output(&s).is_none());
        s.last_output_write = [FINAL_WRITE_NEXT[0]; 144];
        s.live.insert(OUTPUT, 176);
        s.live.insert(OUTPUT + 0x1000, 184);
        assert_eq!(finish_output(&s), Some([0; 144]));
        s.last_output_write[143] = 0;
        assert!(finish_output(&s).is_none());
        s.last_output_write[143] = FINAL_WRITE_NEXT[0];
        s.live.insert(OUTPUT, 144);
        assert!(finish_output(&s).is_none());
    }
    #[test]
    fn signed_comparison_flags_match_all_byte_pairs_and_word_boundaries() {
        let mut s = state();
        for a in 0..256u128 {
            for b in 0..256u128 {
                s.arithmetic(known(a, 8), known(b, 8), 8, true);
                assert_eq!(s.condition(CC_L), Some((a as u8 as i8) < (b as u8 as i8)));
                assert_eq!(s.condition(CC_G), Some((a as u8 as i8) > (b as u8 as i8)));
            }
        }
        for n in [16, 32, 64] {
            let values = [0, 1, (1u128 << (n - 1)) - 1, 1u128 << (n - 1), mask(n)];
            for a in values {
                for b in values {
                    s.arithmetic(known(a, n), known(b, n), n, true);
                    let signed = |v: u128| {
                        if v & (1u128 << (n - 1)) != 0 {
                            v as i128 - (1i128 << n)
                        } else {
                            v as i128
                        }
                    };
                    assert_eq!(s.condition(CC_L), Some(signed(a) < signed(b)));
                    assert_eq!(s.condition(CC_G), Some(signed(a) > signed(b)));
                }
            }
        }
    }
    #[test]
    fn byte_multiply_preserves_upper_register_and_sets_carry() {
        let mut s = state();
        for a in 0..256u64 {
            for b in 0..256u64 {
                s.setgp(0, 0x1234567800000000 | a);
                s.setgp(2, b);
                let ins = Ins {
                    pc: 0,
                    next: 1,
                    op: OP_MUL,
                    args: [
                        Arg {
                            kind: 1,
                            reg: 2,
                            bytes: 1,
                            shift: 0,
                            ..EMPTY
                        },
                        EMPTY,
                        EMPTY,
                    ],
                };
                assert!(s.step(ins).is_some());
                assert_eq!(s.gp(0), Some(0x1234567800000000 | (a * b)));
                assert_eq!(s.cf, Some(a * b > 255));
                assert_eq!(s.of, s.cf);
            }
        }
    }
    #[test]
    fn unwritten_bytes_and_unowned_stores_reject() {
        let mut s = state();
        assert!(s.load(OUTPUT, 1).is_none());
        s.init(OUTPUT, 1, known(1, 8));
        assert!(s.load(OUTPUT, 2).is_none());
        assert!(s.store(OUTPUT + 176, 1, known(0, 8)).is_none());
    }
}
