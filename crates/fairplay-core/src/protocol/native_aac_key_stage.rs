//! Compact typed operations for the observed AAC preparation-key profile.
//! SDK arithmetic is operation data, keeping Rust compilation small. Inputs
//! are logical bytes; all virtual pointers and masking state are constructed.
//! Unsupported paths fail. This does not authenticate/import a fresh keybag.
use super::Error;
use crate::compact_program::{OperationOperand as O, OperationProgram};
type R<T> = Result<T, Error>;
const BASE: u64 = 0x10000000;
const FRAME: u64 = 0x40000000;
const RETAINED: u64 = 0x61000000;
const PARAM: u64 = 0x61010000;
const MANAGER: u64 = 0x61020000;
const MASK_TABLE: u64 = 0x61030000;
const WORKING: u64 = 0x61040000;
static PROGRAM: OperationProgram = OperationProgram::new(
    include_bytes!("data/native_aac_preparation_ops.bin.lz4"),
    76826,
);
const ROM: &[u8] = include_bytes!("data/native_aac_key_stage_rom.bin");
const PAGES: &[u64] = &[
    770048, 774144, 778240, 782336, 786432, 790528, 819200, 823296, 950272, 1093632, 1339392,
    1343488, 1613824, 2183168, 2519040, 3047424,
];
const DISPATCH: u64 = 1345152;
fn invalid() -> Error {
    Error::InvalidMaterialProfile("native AAC preparation-key stage")
}
macro_rules! require {
    ($test:expr,$message:expr) => {
        if !$test {
            return Err(Error::InvalidMaterialProfile($message));
        }
    };
    ($test:expr) => {
        if !$test {
            return Err(invalid());
        }
    };
}
macro_rules! require_eq {
    ($a:expr,$b:expr $(,$message:expr)?) => {
        require!($a == $b)
    };
}
fn rom_byte(off: u64) -> R<u8> {
    let index = PAGES
        .binary_search(&(off & !4095))
        .map_err(|_| Error::InvalidMaterialProfile("native AAC key-stage memory"))?;
    ROM.get(index * 4096 + (off & 4095) as usize)
        .copied()
        .ok_or_else(invalid)
}
fn init(m: &mut std::collections::BTreeMap<u64, u8>, a: u64, data: &[u8]) {
    for (i, &b) in data.iter().enumerate() {
        m.insert(a + i as u64, b);
    }
}
fn source_mask(encoded_address: u64) -> R<u8> {
    let mut x = (encoded_address as u32) & 0x7fffffff;
    x = x.wrapping_mul(0x3d60527b);
    x ^= x >> 16;
    x = x.wrapping_mul(0x3d60527b);
    let j = u64::from(x >> 24);
    Ok((j as u8).wrapping_mul(197)
        ^ (x as u8)
        ^ rom_byte(0x10b550 + j)?
        ^ rom_byte(0x18ae60 + j + 1)?
        ^ rom_byte(0xe8ce0 + j)?)
}
const INPUT_BASIS: [u8; 8] = [1, 71, 178, 27, 19, 52, 158, 197];
const INPUT_CENTER: u8 = 143;
const FIELD_BASIS: [u8; 8] = [176, 201, 118, 38, 23, 234, 22, 241];
const INVERSE_AFFINE: [u8; 8] = [31, 62, 124, 248, 241, 227, 199, 143];
const CORRECTION: [u8; 48] = [
    59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59,
    59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59, 59,
];
const POSITIONS: [[usize; 2]; 48] = [
    [3, 2],
    [1, 0],
    [0, 1],
    [2, 3],
    [0, 3],
    [3, 0],
    [1, 2],
    [2, 1],
    [1, 1],
    [3, 3],
    [0, 2],
    [2, 0],
    [1, 3],
    [3, 1],
    [0, 0],
    [2, 2],
    [3, 2],
    [0, 1],
    [3, 1],
    [1, 3],
    [0, 0],
    [2, 2],
    [1, 0],
    [2, 3],
    [3, 3],
    [1, 1],
    [0, 2],
    [2, 0],
    [1, 2],
    [0, 3],
    [3, 0],
    [2, 1],
    [0, 3],
    [3, 0],
    [1, 1],
    [1, 2],
    [0, 2],
    [3, 3],
    [2, 0],
    [2, 1],
    [1, 0],
    [3, 2],
    [0, 1],
    [2, 3],
    [0, 0],
    [1, 3],
    [3, 1],
    [2, 2],
];

fn linear(b: &[u8; 8], x: u8) -> u8 {
    let mut r = 0;
    for (i, &c) in b.iter().enumerate() {
        if x >> i & 1 != 0 {
            r ^= c;
        }
    }
    r
}
fn gf(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        a = (a << 1) ^ if a & 128 != 0 { 0x1b } else { 0 };
        b >>= 1;
    }
    r
}
fn sbox(x: u8) -> u8 {
    let mut y = 1;
    let mut a = x;
    let mut e = 254;
    while e != 0 {
        if e & 1 != 0 {
            y = gf(y, a);
        }
        a = gf(a, a);
        e >>= 1;
    }
    if x == 0 {
        y = 0;
    }
    y ^ y.rotate_left(1) ^ y.rotate_left(2) ^ y.rotate_left(3) ^ y.rotate_left(4) ^ 0x63
}
fn forward(k: [u8; 16], rc: u8) -> [u8; 16] {
    let t = [sbox(k[13]) ^ rc, sbox(k[14]), sbox(k[15]), sbox(k[12])];
    let mut out = [0; 16];
    for i in 0..16 {
        out[i] = k[i] ^ if i < 4 { t[i] } else { out[i - 4] };
    }
    out
}
fn backward(k: [u8; 16], rc: u8) -> [u8; 16] {
    let mut p = [0; 16];
    for i in 4..16 {
        p[i] = k[i] ^ k[i - 4];
    }
    let t = [sbox(p[13]) ^ rc, sbox(p[14]), sbox(p[15]), sbox(p[12])];
    for i in 0..4 {
        p[i] = k[i] ^ t[i];
    }
    p
}
fn mix(k: [u8; 16]) -> [u8; 16] {
    let m = [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]];
    let mut out = [0; 16];
    for c in 0..4 {
        for r in 0..4 {
            for s in 0..4 {
                out[4 * c + r] ^= gf(m[r][s], k[4 * c + s]);
            }
        }
    }
    out
}
fn effective_key(constants: &[(u32, u16)]) -> Result<[u8; 16], &'static str> {
    if constants.len() != 64 {
        return Err("key lookup count");
    }
    let mut values = [0; 48];
    for j in 0..48 {
        let (writer, index) = constants[j + 16];
        if writer != 0x4e6862 || index > 255 {
            return Err("key lookup domain");
        }
        let c = linear(&INPUT_BASIS, index as u8 ^ INPUT_CENTER) ^ CORRECTION[j];
        values[j] = linear(&INVERSE_AFFINE, linear(&FIELD_BASIS, c) ^ 5);
    }
    let mut rcons = [1; 10];
    for i in 1..10 {
        rcons[i] = gf(rcons[i - 1], 2);
    }
    let mut found = None;
    for row_shift in 0..4 {
        for column_shift in 0..4 {
            let mut keys = [[0; 16]; 3];
            for j in 0..48 {
                let n = j + 16;
                let [r, c] = POSITIONS[j];
                let r = (r + row_shift) % 4;
                let c = (c + (n / 16) * row_shift + column_shift) % 4;
                keys[n / 16 - 1][4 * c + r] = values[j];
            }
            for inverse in [false, true] {
                let ks = if inverse { keys.map(mix) } else { keys };
                for first in 0..9 {
                    if forward(ks[2], rcons[first]) == ks[1]
                        && forward(ks[1], rcons[first + 1]) == ks[0]
                    {
                        let mut key = ks[2];
                        for rc in rcons[..first].iter().rev() {
                            key = backward(key, *rc);
                        }
                        if found.is_some() {
                            return Err("nonunique AES key schedule");
                        }
                        found = Some(key);
                    }
                }
            }
        }
    }
    found.ok_or("inconsistent AES key schedule")
}
use std::cell::RefCell;
use std::collections::BTreeMap;
#[derive(Default)]
struct F {
    c: bool,
    z: bool,
    s: bool,
    o: bool,
    valid: u8,
}
#[derive(Default)]
struct H {
    slots: BTreeMap<u64, (u32, u16)>,
    bias: BTreeMap<u32, u32>,
    counts: BTreeMap<u32, u16>,
    observed: Vec<(u32, u16)>,
}
const C: u8 = 1;
const Z: u8 = 2;
const S: u8 = 4;
const V: u8 = 8;
fn mask(w: u32) -> u64 {
    if w == 64 {
        u64::MAX
    } else {
        (1u64 << w) - 1
    }
}
fn sx(v: u64, w: u32) -> i128 {
    ((v as i128) << (128 - w)) >> (128 - w)
}
fn rr(r: &[u64; 16], o: O) -> u64 {
    (r[o.r as usize] >> o.s) & mask(u32::from(o.n) * 8)
}
fn addr(o: O, r: &[u64; 16], pc: u64, len: u8) -> u64 {
    let mut a = o.v;
    if o.b == 254 {
        a = a.wrapping_add(pc + u64::from(len));
    } else if o.b != 255 {
        a = a.wrapping_add(r[o.b as usize]);
    }
    if o.i != 255 {
        a = a.wrapping_add(r[o.i as usize].wrapping_mul(u64::from(o.c)));
    }
    a
}

fn mr(m: &BTreeMap<u64, u8>, a: u64, n: u8) -> R<u128> {
    let mut v = 0;
    for i in 0..n {
        let address = a.wrapping_add(u64::from(i));
        let byte = if let Some(&b) = m.get(&address) {
            b
        } else {
            rom_byte(address.wrapping_sub(BASE))?
        };
        v |= u128::from(byte) << (8 * i);
    }
    Ok(v)
}
fn mw(m: &mut BTreeMap<u64, u8>, a: u64, n: u8, v: u128) -> R<()> {
    let end = a.checked_add(u64::from(n)).ok_or_else(invalid)?;
    let allowed = [
        (FRAME - 0x60a8, FRAME),
        (FRAME, FRAME + 32),
        (FRAME + 0x1000, FRAME + 0x1008),
        (RETAINED, RETAINED + 384),
        (PARAM, PARAM + 16),
        (MANAGER, MANAGER + 256),
        (MASK_TABLE, MASK_TABLE + 4),
        (WORKING, WORKING + 384),
        (0x62000000, 0x62005000),
    ];
    require!(
        allowed.iter().any(|&(lo, hi)| a >= lo && end <= hi),
        "write outside owned memory"
    );
    for i in 0..n {
        m.insert(a + u64::from(i), (v >> (8 * i)) as u8);
    }
    Ok(())
}
fn rd(
    o: O,
    r: &[u64; 16],
    x: u128,
    m: &BTreeMap<u64, u8>,
    pc: u64,
    len: u8,
    base: u64,
    h: &RefCell<H>,
    full: bool,
) -> R<u128> {
    Ok(match o.k {
        1 => {
            if o.r == 16 {
                x
            } else {
                u128::from(rr(r, o))
            }
        }
        2 => u128::from(o.v),
        3 => {
            let address = addr(o, r, pc, len);
            let forced = {
                let mut q = h.borrow_mut();
                if !full && q.slots.len() == 512 && o.n == 4 {
                    if let Some((writer, index)) = q.slots.get(&address).copied() {
                        let value = *q.bias.get(&writer).ok_or_else(invalid)?;
                        q.observed.push((writer, index));
                        Some(u128::from(value))
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            match forced {
                Some(v) => v,
                None => mr(m, address, o.n)?,
            }
        }
        4 => u128::from(base.wrapping_add(o.v)),
        _ => return Err(invalid()),
    })
}

fn wr(
    o: O,
    v: u128,
    r: &mut [u64; 16],
    x: &mut u128,
    m: &mut BTreeMap<u64, u8>,
    pc: u64,
    len: u8,
) -> R<()> {
    match o.k {
        1 => {
            if o.r == 16 {
                *x = v
            } else {
                let w = u32::from(o.n) * 8;
                let v = v as u64;
                if w >= 32 {
                    r[o.r as usize] = v & mask(w)
                } else {
                    let q = &mut r[o.r as usize];
                    *q = (*q & !(mask(w) << o.s)) | ((v & mask(w)) << o.s)
                }
            }
        }
        3 => mw(m, addr(o, r, pc, len), o.n, v)?,
        _ => return Err(invalid()),
    }
    Ok(())
}
fn flags_logic(f: &mut F, v: u64, w: u32) {
    f.c = false;
    f.o = false;
    f.z = v == 0;
    f.s = v & (1u64 << (w - 1)) != 0;
    f.valid = 15;
}
fn arithmetic(f: &mut F, a: u64, b: u64, w: u32, sub: bool, carry: u64) -> u64 {
    let mm = mask(w);
    let sum = if sub {
        (a as u128).wrapping_sub(b as u128 + carry as u128)
    } else {
        a as u128 + b as u128 + carry as u128
    };
    let v = sum as u64 & mm;
    f.c = if sub {
        (a as u128) < b as u128 + carry as u128
    } else {
        sum >> w != 0
    };
    f.o = if sub {
        (a ^ b) & (a ^ v) & (1u64 << (w - 1)) != 0
    } else {
        (!(a ^ b)) & (a ^ v) & (1u64 << (w - 1)) != 0
    };
    f.z = v == 0;
    f.s = v & (1u64 << (w - 1)) != 0;
    f.valid = 15;
    v
}
fn cond(f: &F, op: u8) -> R<bool> {
    let need = match op {
        21 | 22 | 28 | 29 => Z,
        23 | 27 => C,
        24 => C | Z,
        25 => S | V,
        26 => Z | S | V,
        _ => return Err(invalid()),
    };
    require_eq!(f.valid & need, need, "undefined live condition flags");
    Ok(match op {
        21 | 28 => f.z,
        22 | 29 => !f.z,
        23 | 27 => f.c,
        24 => !f.c && !f.z,
        25 => f.s != f.o,
        26 => !f.z && (f.s == f.o),
        _ => return Err(invalid()),
    })
}

fn execute(retained: &[u8; 384], parameter: &[u8; 16], seed: &[u8; 16], full: bool) -> R<Vec<u8>> {
    let program = PROGRAM.as_slice();
    let base = BASE;
    let working = WORKING;
    let mut pc = BASE + 0x4b9d68;
    let mut r = [0; 16];
    r[0] = u64::from(seed[15] ^ 0x4a);
    r[6] = FRAME;
    r[7] = FRAME - 0x60a0;
    r[13] = BASE + DISPATCH;
    let mut m = BTreeMap::new();
    init(&mut m, BASE + 0x711068, &MANAGER.to_le_bytes());
    init(&mut m, BASE + 0x711a90, &255u32.to_le_bytes());
    init(
        &mut m,
        BASE + 0x7110a8,
        &0x9feda765924170e1u64.to_le_bytes(),
    );
    init(
        &mut m,
        BASE + 0x711a98,
        &(MASK_TABLE ^ 0x706ef8fbc44db258u64).to_le_bytes(),
    );
    init(&mut m, MANAGER, &[0; 256]);
    init(&mut m, MASK_TABLE, &[0; 4]);
    let encoded = RETAINED.wrapping_sub(0xda35075b0c008cec);
    for (i, b) in retained.iter().enumerate() {
        init(
            &mut m,
            RETAINED + i as u64,
            &[b ^ source_mask(encoded.wrapping_add(i as u64))?],
        );
    }
    init(
        &mut m,
        PARAM,
        &parameter.map(|b| b.wrapping_mul(23).wrapping_add(0x62)),
    );
    init(&mut m, FRAME - 0x760, &seed.map(|b| b ^ 0x4a));
    for (off, value) in [
        (0xc90, FRAME - 0x20),
        (
            0xb18,
            0x62000000u64
                .wrapping_sub(FRAME - 0x60a0)
                .wrapping_sub(0x8ee504c7be761fb1)
                .wrapping_add(0xa0),
        ),
        (0xa68, 0),
        (0x190, 0x26ca73f6),
        (0x110, 0x2d212a11),
        (0x118, 0x7c22fd8f),
        (0x108, encoded),
        (0x100, PARAM),
    ] {
        init(&mut m, FRAME - off, &value.to_le_bytes());
    }
    let mut x = 0u128;
    let mut f = F::default();
    let mut tables = Vec::new();
    let hooks = RefCell::new(H::default());
    let mut steps = 0;
    let mut blocks = 0;
    let mut index = program
        .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
        .map_err(|_| invalid())?;
    while if full {
        blocks < 24
    } else {
        hooks.borrow().observed.len() < 64
    } {
        if full && pc - base == 0x50b1ed {
            blocks += 1;
            if blocks == 24 {
                break;
            }
        }
        steps += 1;
        require!(steps < 3000000, "step bound");
        if pc - base == 0x4bcab9 {
            require_eq!(r[5], 384);
            r[0] = working;
            pc = base + 0x4bcabe;
            index = program
                .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
                .map_err(|_| invalid())?;
            continue;
        }
        let ins = program[index];
        require_eq!(pc - base, u64::from(ins.pc));
        let mut next = pc + u64::from(ins.n);
        let op = ins.op;
        let dst = ins.a[0];
        let w = u32::from(dst.n) * 8;
        let read = |o: O| rd(o, &r, x, &m, pc, ins.n, base, &hooks, full);
        let mut value = None;
        match op {
            36 => {
                let a = read(dst)? as u64 & mask(w);
                let count = read(ins.a[1])? as u32 & if w == 64 { 63 } else { 31 };
                let c = count % w;
                if c != 0 {
                    let v = ((a >> c) | (a << (w - c))) & mask(w);
                    f.c = v >> (w - 1) != 0;
                    f.valid |= C;
                    f.valid &= !V;
                    if c == 1 {
                        f.o = ((v >> (w - 1)) ^ (v >> (w - 2))) & 1 != 0;
                        f.valid |= V;
                    }
                    value = Some(u128::from(v));
                }
            }
            37 => {
                let a = (r[0] & mask(w)) as u128;
                let b = read(dst)?;
                let product = a * b;
                let low = product as u64 & mask(w);
                let high = (product >> w) as u64;
                if w == 8 {
                    r[0] = (r[0] & !65535) | (product as u64 & 65535);
                } else if w == 16 {
                    r[0] = (r[0] & !65535) | low;
                    r[3] = (r[3] & !65535) | high;
                } else {
                    r[0] = low;
                    r[3] = high;
                }
                f.c = high != 0;
                f.o = f.c;
                f.valid = C | V;
            }

            0 | 1 | 2 | 35 => value = Some(read(ins.a[1])?),
            3 => value = Some((read(ins.a[1])? as u32 as i32 as i64 as u64) as u128),
            4 => value = Some(u128::from(addr(ins.a[1], &r, pc, ins.n))),
            5 => r[0] = (r[0] as u32 as i32 as i64) as u64,
            6 | 7 | 32 | 33 => {
                let a = read(dst)? as u64 & mask(w);
                let b = read(ins.a[1])? as u64 & mask(w);
                let c = if op >= 32 {
                    require!(f.valid & C != 0, "undefined carry");
                    u64::from(f.c)
                } else {
                    0
                };
                value = Some(u128::from(arithmetic(
                    &mut f,
                    a,
                    b,
                    w,
                    op == 7 || op == 33,
                    c,
                )));
            }
            8 | 9 | 10 => {
                let a = read(dst)? as u64;
                let b = read(ins.a[1])? as u64;
                let v = (match op {
                    8 => a & b,
                    9 => a | b,
                    _ => a ^ b,
                }) & mask(w);
                flags_logic(&mut f, v, w);
                value = Some(u128::from(v));
            }
            11 => value = Some(!read(dst)?),
            12 => {
                let a = read(dst)? as u64 & mask(w);
                value = Some(u128::from(arithmetic(&mut f, 0, a, w, true, 0)));
            }
            13 => {
                let (a, b) = if ins.count == 3 {
                    (read(ins.a[1])?, read(ins.a[2])?)
                } else {
                    (read(dst)?, read(ins.a[1])?)
                };
                let p = sx(a as u64 & mask(w), w) * sx(b as u64 & mask(w), w);
                let v = p as u64 & mask(w);
                f.c = p != sx(v, w);
                f.o = f.c;
                f.valid = C | V;
                value = Some(u128::from(v));
            }
            14 | 15 | 16 | 17 | 18 => {
                let a = read(dst)? as u64 & mask(w);
                let count = read(ins.a[if op == 16 || op == 17 { 2 } else { 1 }])? as u32
                    & if w == 64 { 63 } else { 31 };
                let b = if op == 16 || op == 17 {
                    read(ins.a[1])? as u64 & mask(w)
                } else {
                    0
                };
                if count != 0 {
                    let c = if op == 18 { count % w } else { count };
                    if c != 0 {
                        require!(c <= w, "undefined shift result");
                        let v = match op {
                            14 => (a << c) & mask(w),
                            15 => a >> c,
                            16 => ((a << c) | (b >> (w - c))) & mask(w),
                            17 => ((a >> c) | (b << (w - c))) & mask(w),
                            18 => ((a << c) | (a >> (w - c))) & mask(w),
                            _ => return Err(invalid()),
                        };
                        if op == 18 {
                            f.c = v & 1 != 0;
                            f.valid |= C;
                            f.valid &= !V;
                            if c == 1 {
                                f.o = (v >> (w - 1) & 1) != u64::from(f.c);
                                f.valid |= V;
                            }
                        } else {
                            f.c = if op == 14 || op == 16 {
                                a >> (w - c) & 1 != 0
                            } else {
                                a >> (c - 1) & 1 != 0
                            };
                            f.z = v == 0;
                            f.s = v >> (w - 1) & 1 != 0;
                            f.valid = C | Z | S;
                            if c == 1 {
                                f.o = if op == 14 || op == 16 {
                                    (v >> (w - 1) & 1) != u64::from(f.c)
                                } else {
                                    (a ^ (v)) >> (w - 1) & 1 != 0
                                };
                                f.valid |= V;
                            }
                        }
                        value = Some(u128::from(v));
                    }
                }
            }
            19 => {
                let a = read(dst)? as u64 & mask(w);
                let b = read(ins.a[1])? as u64 & mask(w);
                arithmetic(&mut f, a, b, w, true, 0);
            }
            20 => {
                let v = (read(dst)? & read(ins.a[1])?) as u64 & mask(w);
                flags_logic(&mut f, v, w);
            }
            21..=26 => value = Some(u128::from(cond(&f, op)?)),
            27..=29 => {
                if cond(&f, op)? {
                    value = Some(read(ins.a[1])?);
                }
            }
            30 => next = read(dst)? as u64,
            31 => {
                require!(ins.pc == 0x4b9dbf || ins.pc == 0x4bc94f, "unmodeled call");
                require!(r[5] == 8 || r[5] == 32);
                mw(&mut m, r[7] - 8, 8, u128::from(next))?;
                r[0] = 0x40000000 + if r[5] == 8 { 0x1000 } else { 0 };
            }
            34 => value = Some(read(dst)? ^ read(ins.a[1])?),
            _ => return Err(invalid()),
        }
        if let Some(v) = value {
            wr(dst, v, &mut r, &mut x, &mut m, pc, ins.n)?;
        }
        if ins.pc == 0x4e6862 || ins.pc == 0x4e6931 {
            require_eq!(dst.k, 3);
            let a = addr(dst, &r, pc, ins.n);
            let word = mr(&m, a, 4)? as u32;
            tables.push((ins.pc, a, word));
            let mut q = hooks.borrow_mut();
            let index = *q.counts.get(&ins.pc).unwrap_or(&0);
            q.counts.insert(ins.pc, index + 1);
            if index == 0 {
                q.bias.insert(ins.pc, word);
            }
            q.slots.insert(a, (ins.pc, index));
        }
        pc = next;
        if !full && hooks.borrow().observed.len() == 64 {
            break;
        }
        if pc - base == 0x4bcab9 {
            continue;
        }
        if index + 1 < program.len() && u64::from(program[index + 1].pc) == pc - base {
            index += 1;
        } else {
            index = program
                .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
                .map_err(|_| invalid())?;
        }
    }
    if full {
        let mut out = Vec::with_capacity(384);
        for i in 0..384 {
            out.push(
                mr(&m, WORKING + i, 1)? as u8
                    ^ WORKING.wrapping_add(i).wrapping_mul(225) as u8
                    ^ 0xbb,
            );
        }
        Ok(out)
    } else {
        let result = effective_key(&hooks.borrow().observed).map_err(|_| invalid())?;
        Ok(result.to_vec())
    }
}
pub(super) fn run(retained: &[u8; 384], parameter: &[u8; 16], seed: &[u8; 16]) -> R<[u8; 16]> {
    execute(retained, parameter, seed, false)?
        .try_into()
        .map_err(|_| invalid())
}
pub(super) fn prepare(retained: &[u8; 384], parameter: &[u8; 16], seed: &[u8; 16]) -> R<[u8; 384]> {
    execute(retained, parameter, seed, true)?
        .try_into()
        .map_err(|_| invalid())
}

#[cfg(test)]
#[test]
fn compact_program_matches_original_fields() {
    PROGRAM.assert_matches_original(include_bytes!("data/native_aac_preparation_ops.bin"));
}
