// Portable integer IR executor for the bounded selector-2 provisioning transform.
// Synthetic addresses are VM labels. No host pointer is dereferenced.
#![allow(dead_code)]
use std::collections::BTreeMap;
use super::byte_memory::ByteMemory;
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
            OP_JE => {
                if self.condition(CC_E)? {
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
            OP_CMOVE | OP_CMOVNE => {
                let v = self.read(b, next)?;
                if self.condition(if i.op == OP_CMOVE { CC_E } else { CC_NE })? {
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
                self.external(t, next)?;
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
const BASE: u64 = 0x20000000;
const FRAME: u64 = 0x600000001008;
const DESCRIPTOR: u64 = 0x400000000020;
const SOURCE: u64 = 0x410000000007;
const OUTPUT: u64 = 0x42000000000b;
const SALT: u64 = 0x430000000001;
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
    if concrete(s.load(DESCRIPTOR + 16, 4)?, 32)? != 0x7f3c7ec0 {
        return None;
    }
    let mut output = [0; 32];
    for (i, b) in output.iter_mut().enumerate() {
        *b = concrete(s.load(OUTPUT + i as u64, 1)?, 8)? as u8;
    }
    Some(output)
}
pub(super) fn run(input: &[u8; 32]) -> Result<[u8; 32], (usize, u64)> {
    let mut s = State {
        r: [Val { data: 0, known: 0 }; 32],
        mem: ByteMemory::new(),
        ranges: vec![
            (FRAME - 0x2000, FRAME + 16),
            (DESCRIPTOR, DESCRIPTOR + 32),
            (SOURCE, SOURCE + 32),
            (OUTPUT, OUTPUT + 32),
            (SALT, SALT + 4),
        ],
        live: BTreeMap::new(),
        heap: 0x500000000010,
        pc: BASE + 0x140100,
        cf: None,
        zf: None,
    };
    for &(p, b) in INITIAL {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    for &(p, b) in RELATIVE {
        s.init(BASE + p, 1, known(b as u128, 8));
    }
    s.setgp(7, FRAME);
    s.setgp(5, DESCRIPTOR);
    s.init(FRAME, 8, known(0x100000, 64));
    s.init(SALT, 4, known(0, 32));
    let m = ((DESCRIPTOR as u32) ^ 0x6af67484).wrapping_mul(0x783c2eed);
    s.init(DESCRIPTOR, 4, known(m.wrapping_add(2) as u128, 32));
    s.init(DESCRIPTOR + 8, 8, known(SOURCE as u128, 64));
    s.init(
        DESCRIPTOR + 20,
        4,
        known(m.wrapping_add(LENGTH_WORD) as u128, 32),
    );
    s.init(DESCRIPTOR + 24, 8, known(OUTPUT as u128, 64));
    for (i, b) in input.iter().enumerate() {
        let h = ((SOURCE + i as u64) as u32 & 0x7fffffff).wrapping_mul(0x0ae78ddb);
        let mid = h ^ (h >> 16);
        let h = mid.wrapping_mul(0x0ae78ddb);
        let index = ((h >> 20) & 0xff0) as usize | (i & 15);
        let encoded = b ^ SOURCE_MASK[index] ^ (mid.wrapping_mul((-37i32) as u32) as u8);
        s.init(SOURCE + i as u64, 1, known(encoded as u128, 8));
    }
    let program = PROGRAM.as_slice();
    for step in 0..150000 {
        if s.pc == 0x100000 {
            return finish_output(&s).ok_or((step, s.pc));
        }
        let pc = s.pc;
        let offset = pc.checked_sub(BASE).ok_or((step, pc))?;
        let index = program.binary_search_by_key(&offset, |i| u64::from(i.pc))
            .map_err(|_| (step, pc))?;
        s.step(program[index]).ok_or((step, pc))?;
    }
    Err((150000, s.pc))
}

/// Transform the 32-byte pre-mask SP-start material representation.
///
/// This recovers the selector-2, length-32 call. Input is the representation
/// before the retained source's address-dependent mask; earlier production and
/// encoding layers remain separate. No cipher/key/IV interpretation is assumed.
/// Output supplies working-record bytes 4..36.
///
/// The bounded integer/SIMD IR runs entirely in safe Rust with fixed algorithm
/// data, synthetic memory labels and explicit validity tracking. It reads no
/// binary, captured state or runtime addresses. Unknown targets, unreadable data,
/// failed native status, violated allocation contracts or exhausted fuel return `None`.
#[must_use]
pub fn transform_adi_provisioning_start_material(input: &[u8; 32]) -> Option<[u8; 32]> {
    run(input).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn blank() -> State {
        State {
            r: [Val { data: 0, known: 0 }; 32],
            mem: ByteMemory::new(),
            ranges: vec![(0x1000, 0x2000)],
            live: BTreeMap::new(),
            heap: 0x5000,
            pc: 0,
            cf: None,
            zf: None,
        }
    }
    #[test]
    fn undefined_inputs_and_unwritten_memory_cannot_drive_execution() {
        let mut s = blank();
        assert!(s.load(0x1400, 1).is_none());
        let (last, _) = ROM.last().unwrap();
        assert!(rom_byte(BASE + last + (1u64 << 32)).is_none());
        assert!(s.gp(0).is_none());
        s.setreg(0, 8, 0, known(7, 8));
        assert!(s.gp(0).is_none());
        s.setreg(0, 32, 0, known(0x10203040, 32));
        assert_eq!(s.gp(0), Some(0x10203040));
        assert!(s.condition(CC_E).is_none());
        assert!(s
            .step(Ins {
                pc: 0,
                next: 1,
                op: OP_JE,
                args: [
                    Arg {
                        kind: 2,
                        value: 0x20001000,
                        ..EMPTY
                    },
                    EMPTY,
                    EMPTY
                ]
            })
            .is_none());
    }
    #[test]
    fn allocation_lifetime_and_import_clobbers_are_enforced() {
        let mut s = blank();
        s.setgp(7, 0x1800);
        s.setgp(5, 1028);
        s.setgp(1, 0x4321);
        s.cf = Some(true);
        s.zf = Some(false);
        s.external(MALLOC, BASE + 0x140000).unwrap();
        let p = s.gp(0).unwrap();
        assert_eq!(p % 16, 0);
        assert_eq!(s.gp(1), Some(0x4321));
        assert!(s.gp(5).is_none());
        assert!(s.cf.is_none() && s.zf.is_none());
        assert!(s.load(p, 1).is_none());
        s.store(p, 1, known(99, 8)).unwrap();
        assert_eq!(concrete(s.load(p, 1).unwrap(), 8), Some(99));
        s.setgp(5, p);
        s.external(FREE, BASE + 0x140000).unwrap();
        assert!(s.load(p, 1).is_none());
        assert!(s.store(p, 1, known(99, 8)).is_none());
        s.setgp(5, p);
        assert!(s.external(FREE, BASE + 0x140000).is_none());
    }
    #[test]
    fn native_failure_status_cannot_publish_written_output() {
        let mut s = blank();
        for i in 0..32 {
            s.init(OUTPUT + i, 1, known(99, 8));
        }
        s.init(DESCRIPTOR + 16, 4, known(0x7f3bcecf, 32));
        assert!(finish_output(&s).is_none());
        s.init(
            DESCRIPTOR + 16,
            4,
            Val {
                data: 0x7f3c7ec0,
                known: 0,
            },
        );
        assert!(finish_output(&s).is_none());
        s.init(DESCRIPTOR + 16, 4, known(0x7f3c7ec0, 32));
        assert_eq!(finish_output(&s), Some([99; 32]));
    }
    #[test]
    fn public_synthetic_inputs_match_original_machine_vectors() {
        assert_eq!(
            transform_adi_provisioning_start_material(&[0; 32]),
            Some([
                211, 145, 171, 42, 138, 16, 175, 140, 13, 133, 200, 2, 95, 195, 212, 73, 129, 111,
                115, 146, 7, 232, 151, 149, 202, 240, 109, 164, 158, 40, 220, 59
            ])
        );
        assert_eq!(
            transform_adi_provisioning_start_material(&[255; 32]),
            Some([
                233, 51, 48, 210, 166, 207, 207, 146, 74, 97, 247, 184, 227, 43, 93, 162, 83, 102,
                223, 231, 25, 90, 50, 33, 67, 40, 209, 16, 82, 120, 209, 49
            ])
        );
    }
}

include!("adi_provisioning_start_transform_data.rs");
