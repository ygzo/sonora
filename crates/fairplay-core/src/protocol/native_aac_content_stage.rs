//! Native audio/video context-to-key conversion for the recovered profiles.
//! The compact decoder creates all runtime state from logical context words.
//! It validates consecutive AES expansion recurrences before returning a key.
//! This operation does not authenticate SINF or perform account selection.
use super::Error;
use crate::compact_program::{OperationOperand as O, OperationProgram};
type R<T> = Result<T, Error>;
const BASE: u64 = 0x10000000;
const FRAME: u64 = 0x40000000;
const DESCRIPTOR: u64 = 0x60000000;
const STATE: u64 = DESCRIPTOR + 0x10000;
const HOLDER: u64 = DESCRIPTOR + 0x20000;
const NESTED: u64 = DESCRIPTOR + 0x30000;
const SAMPLE: u64 = DESCRIPTOR + 0x40000;
const IV: u64 = DESCRIPTOR + 0x50000;
const MANAGER: u64 = DESCRIPTOR + 0x60000;
const TABLE: u64 = DESCRIPTOR + 0x70000;
static VIDEO_PROGRAM: OperationProgram = OperationProgram::new(
    include_bytes!("data/native_video_content_ops.bin.lz4"),
    5950,
);
const VIDEO_CUTS: &[Cut] = &[
    Cut {
        site: 4876035,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876053,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876098,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876108,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876115,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876137,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876154,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876170,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876182,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876186,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876201,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876210,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876214,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876246,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876253,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876278,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876349,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876360,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876390,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876400,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876416,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876423,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876430,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876448,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876455,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876469,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876473,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876485,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876507,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876517,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876528,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876532,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876553,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876563,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876570,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876587,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876609,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876619,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876626,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876636,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876654,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876662,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876674,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876681,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876693,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876703,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876711,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876728,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876745,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876761,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876771,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876795,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876805,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876815,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876839,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876849,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876859,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876872,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876879,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876889,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876893,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876900,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876923,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4876934,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876948,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876955,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4876970,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4876982,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4876986,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877001,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877019,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877031,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877043,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877057,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877069,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877080,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877100,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877110,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877118,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877122,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877129,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877140,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877153,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877171,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877186,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877196,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877206,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877210,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877233,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877243,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877250,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877254,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
    Cut {
        site: 4877314,
        width: 4,
        affine_delta: 18446744073709547648,
        coordinate_xor: 173,
    },
    Cut {
        site: 4877324,
        width: 4,
        affine_delta: 3408,
        coordinate_xor: 12,
    },
    Cut {
        site: 4877328,
        width: 4,
        affine_delta: 2128,
        coordinate_xor: 217,
    },
    Cut {
        site: 4877332,
        width: 4,
        affine_delta: 18446744073709544736,
        coordinate_xor: 3,
    },
];
const VIDEO_POSITIONS: [[usize; 2]; 80] = [
    [9, 1],
    [9, 4],
    [9, 12],
    [9, 3],
    [9, 9],
    [9, 6],
    [9, 14],
    [9, 11],
    [9, 0],
    [9, 7],
    [9, 10],
    [9, 13],
    [9, 2],
    [9, 8],
    [9, 5],
    [9, 15],
    [8, 14],
    [8, 1],
    [8, 11],
    [8, 4],
    [8, 13],
    [8, 0],
    [8, 10],
    [8, 12],
    [8, 9],
    [8, 6],
    [8, 3],
    [8, 7],
    [8, 15],
    [8, 8],
    [8, 2],
    [8, 5],
    [7, 4],
    [7, 1],
    [7, 14],
    [7, 9],
    [7, 12],
    [7, 6],
    [7, 0],
    [7, 13],
    [7, 7],
    [7, 10],
    [7, 8],
    [7, 2],
    [7, 3],
    [7, 11],
    [6, 4],
    [6, 1],
    [6, 14],
    [6, 3],
    [6, 6],
    [7, 5],
    [7, 15],
    [6, 11],
    [6, 12],
    [6, 9],
    [6, 0],
    [6, 7],
    [6, 13],
    [6, 10],
    [6, 8],
    [6, 2],
    [6, 15],
    [6, 5],
    [5, 3],
    [5, 6],
    [5, 9],
    [5, 12],
    [5, 1],
    [5, 4],
    [5, 11],
    [5, 14],
    [5, 13],
    [5, 0],
    [5, 10],
    [5, 7],
    [5, 5],
    [5, 8],
    [5, 2],
    [5, 15],
];

static AAC_PROGRAM: OperationProgram =
    OperationProgram::new(include_bytes!("data/native_aac_content_ops.bin.lz4"), 7409);
const ROM: &[u8] = include_bytes!("data/native_aac_content_rom.bin");
const PAGES: &[u64] = &[
    212992, 225280, 229376, 290816, 299008, 311296, 327680, 606208, 626688, 684032, 688128, 757760,
    831488, 860160, 888832, 897024, 929792, 950272, 958464, 983040, 991232, 995328, 1028096,
    1089536, 1597440, 2203648, 2519040, 2560000, 2723840, 2727936, 3112960,
];
fn invalid() -> Error {
    Error::InvalidMaterialProfile("native AAC context decoder")
}
macro_rules! require {
    ($a:expr,$msg:expr) => {
        if !$a {
            return Err(Error::InvalidMaterialProfile($msg));
        }
    };
    ($a:expr) => {
        if !$a {
            return Err(invalid());
        }
    };
}
macro_rules! require_eq {
    ($a:expr,$b:expr $(,$msg:expr)?) => {
        require!($a == $b)
    };
}
fn rom_byte(off: u64) -> R<u8> {
    let index = PAGES.binary_search(&(off & !4095)).map_err(|_| invalid())?;
    ROM.get(index * 4096 + (off & 4095) as usize)
        .copied()
        .ok_or_else(invalid)
}
fn init(m: &mut std::collections::BTreeMap<u64, u8>, a: u64, data: &[u8]) {
    for (i, &b) in data.iter().enumerate() {
        m.insert(a + i as u64, b);
    }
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
    let mut v = 1;
    let mut a = x;
    let mut n = 254;
    while n != 0 {
        if n & 1 != 0 {
            v = gf(v, a);
        }
        a = gf(a, a);
        n >>= 1;
    }
    if x == 0 {
        v = 0;
    }
    v ^ v.rotate_left(1) ^ v.rotate_left(2) ^ v.rotate_left(3) ^ v.rotate_left(4) ^ 0x63
}
fn rc(n: usize) -> u8 {
    let mut v = 1;
    for _ in 1..n {
        v = gf(v, 2);
    }
    v
}
fn advance(k: [u8; 16], n: usize) -> [u8; 16] {
    let t = [sbox(k[13]) ^ rc(n), sbox(k[14]), sbox(k[15]), sbox(k[12])];
    let mut v = [0; 16];
    for i in 0..16 {
        v[i] = k[i] ^ if i < 4 { t[i] } else { v[i - 4] };
    }
    v
}
fn prior(k: [u8; 16], n: usize) -> [u8; 16] {
    let mut p = [0; 16];
    for i in 4..16 {
        p[i] = k[i] ^ k[i - 4];
    }
    let t = [sbox(p[13]) ^ rc(n), sbox(p[14]), sbox(p[15]), sbox(p[12])];
    for i in 0..4 {
        p[i] = k[i] ^ t[i];
    }
    p
}
fn mix(k: [u8; 16]) -> [u8; 16] {
    let matrix = [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]];
    let mut out = [0; 16];
    for c in 0..4 {
        for r in 0..4 {
            for j in 0..4 {
                out[4 * c + r] ^= gf(matrix[r][j], k[4 * c + j]);
            }
        }
    }
    out
}
fn decode_key(values: &[u8], video: bool) -> R<[u8; 16]> {
    let (start, length, bias_round, positions): (usize, usize, usize, &[[usize; 2]]) = if video {
        (5, 96, 9, &VIDEO_POSITIONS)
    } else {
        (3, 128, 4, &POSITIONS)
    };
    require_eq!(values.len(), length);
    let mut keys = [[0; 16]; 10];
    for (i, &[round, pos]) in positions.iter().enumerate() {
        keys[round][pos] = values[i + 16];
    }
    for k in &mut keys[start..10] {
        *k = mix(*k);
    }
    let bias: [u8; 4] = std::array::from_fn(|i| {
        keys[bias_round][4 + i] ^ keys[bias_round - 1][4 + i] ^ keys[bias_round][i]
    });
    for k in &mut keys[start..10] {
        for (i, b) in k.iter_mut().enumerate() {
            *b ^= bias[i % 4];
        }
    }
    for n in start + 1..10 {
        require_eq!(advance(keys[n - 1], n), keys[n]);
    }
    let mut key = keys[start];
    for n in (1..=start).rev() {
        key = prior(key, n);
    }
    Ok(key)
}
struct Cut {
    site: u32,
    width: u8,
    affine_delta: u64,
    coordinate_xor: u8,
}
const CUTS: &[Cut] = &[
    Cut {
        site: 4819700,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4819718,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4819754,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4819788,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819808,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4819818,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819828,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4819839,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4819852,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819862,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4819866,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4819874,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4819886,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819903,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4819917,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4819921,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4819939,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819949,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4819959,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4819969,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4819982,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820027,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820047,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820070,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820085,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820095,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820100,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820115,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820129,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820139,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820170,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820181,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820191,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820204,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820221,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820231,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820244,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820253,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820265,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820292,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820302,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820310,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820315,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820333,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820344,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820355,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820359,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820363,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820375,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820385,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820400,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820441,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820451,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820465,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820469,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820479,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820492,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820502,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820506,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820517,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820524,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820538,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820574,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820584,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820591,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820607,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820617,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820625,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820637,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820671,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820675,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820682,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820699,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820709,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820716,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820724,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820732,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820742,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820762,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820784,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820807,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820823,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820830,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820841,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820869,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820879,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820883,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820888,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820898,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820908,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820912,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820925,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4820955,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4820965,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4820980,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4820995,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821045,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821052,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821078,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821086,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821131,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821135,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821148,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821166,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821230,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821234,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821244,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821255,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821266,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821284,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821321,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821340,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821357,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821370,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821393,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821400,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821420,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821424,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821441,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821461,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821471,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821476,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821499,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821546,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
    Cut {
        site: 4821563,
        width: 4,
        affine_delta: 18446744073709541760,
        coordinate_xor: 35,
    },
    Cut {
        site: 4821573,
        width: 4,
        affine_delta: 18446744073709548144,
        coordinate_xor: 219,
    },
    Cut {
        site: 4821586,
        width: 4,
        affine_delta: 18446744073709546304,
        coordinate_xor: 233,
    },
    Cut {
        site: 4821598,
        width: 4,
        affine_delta: 3712,
        coordinate_xor: 114,
    },
];
const POSITIONS: [[usize; 2]; 112] = [
    [9, 4],
    [9, 1],
    [9, 14],
    [9, 0],
    [9, 10],
    [9, 13],
    [9, 7],
    [9, 11],
    [9, 8],
    [9, 2],
    [9, 15],
    [9, 5],
    [9, 9],
    [9, 12],
    [9, 6],
    [8, 0],
    [8, 7],
    [8, 10],
    [8, 8],
    [8, 5],
    [8, 2],
    [9, 3],
    [8, 13],
    [8, 12],
    [8, 9],
    [8, 6],
    [8, 3],
    [8, 14],
    [8, 1],
    [8, 4],
    [8, 11],
    [8, 15],
    [7, 7],
    [7, 0],
    [7, 13],
    [7, 10],
    [7, 4],
    [7, 11],
    [7, 1],
    [7, 14],
    [7, 3],
    [7, 12],
    [7, 6],
    [7, 9],
    [7, 8],
    [7, 2],
    [6, 4],
    [6, 1],
    [6, 14],
    [6, 13],
    [6, 0],
    [7, 15],
    [7, 5],
    [6, 7],
    [6, 11],
    [6, 10],
    [6, 15],
    [6, 5],
    [6, 2],
    [6, 8],
    [6, 12],
    [6, 9],
    [6, 3],
    [6, 6],
    [5, 0],
    [5, 13],
    [5, 10],
    [5, 7],
    [5, 8],
    [5, 5],
    [5, 2],
    [5, 15],
    [5, 11],
    [5, 4],
    [5, 14],
    [5, 1],
    [5, 3],
    [5, 6],
    [5, 12],
    [5, 9],
    [4, 7],
    [4, 10],
    [4, 13],
    [4, 0],
    [4, 4],
    [4, 1],
    [4, 14],
    [4, 11],
    [4, 15],
    [4, 5],
    [4, 2],
    [4, 3],
    [4, 6],
    [4, 8],
    [4, 12],
    [3, 4],
    [3, 1],
    [4, 9],
    [3, 14],
    [3, 8],
    [3, 2],
    [3, 10],
    [3, 7],
    [3, 0],
    [3, 13],
    [3, 11],
    [3, 5],
    [3, 15],
    [3, 6],
    [3, 12],
    [3, 9],
    [3, 3],
];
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
    let mut value = 0;
    for i in 0..n {
        let address = a.wrapping_add(u64::from(i));
        let b = if let Some(&b) = m.get(&address) {
            b
        } else {
            rom_byte(address.wrapping_sub(BASE))?
        };
        value |= u128::from(b) << (8 * i);
    }
    Ok(value)
}
fn mw(m: &mut BTreeMap<u64, u8>, a: u64, n: u8, v: u128) -> R<()> {
    let end = a.checked_add(u64::from(n)).ok_or_else(invalid)?;
    let allowed = [
        (FRAME - 0x8820, FRAME + 16),
        (DESCRIPTOR, DESCRIPTOR + 88),
        (STATE, STATE + 352),
        (HOLDER, HOLDER + 32),
        (NESTED, NESTED + 8),
        (SAMPLE, SAMPLE + 752),
        (IV, IV + 16),
        (MANAGER, MANAGER + 256),
        (TABLE, TABLE + 4),
    ];
    require!(
        allowed.iter().any(|&(lo, hi)| a >= lo && end <= hi),
        "native AAC content write"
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
    h: &RefCell<Vec<u8>>,
    cuts: &[Cut],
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
            let a = addr(o, r, pc, len);
            if let Some(c) = cuts
                .iter()
                .find(|c| u64::from(c.site) == pc - base && o.n == c.width)
            {
                let table_base = addr(O { i: 255, ..o }, r, pc, len);
                let offset = a.checked_sub(table_base).ok_or_else(invalid)?;
                require_eq!(offset % u64::from(c.width), 0);
                let index = offset / u64::from(c.width);
                require!(index < 256);
                let affine = table_base.wrapping_add(c.affine_delta);
                let canonical = mr(m, affine + index, 1)? as u8 ^ c.coordinate_xor;
                h.borrow_mut().push(canonical);
                let mut zero = None;
                for i in 0..256 {
                    if mr(m, affine + i, 1)? as u8 ^ c.coordinate_xor == 0x63 {
                        require!(zero.is_none());
                        zero = Some(i);
                    }
                }
                let zero = zero.ok_or_else(invalid)?;
                mr(m, table_base + zero * u64::from(c.width), c.width)?
            } else {
                mr(m, a, o.n)?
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

pub(super) fn run(words: &[u32; 88]) -> R<[u8; 16]> {
    run_profile(words, false)
}
pub(super) fn run_video(words: &[u32; 88]) -> R<[u8; 16]> {
    run_profile(words, true)
}
fn run_profile(words: &[u32; 88], video: bool) -> R<[u8; 16]> {
    let (program, cuts, coordinate_count) = if video {
        (VIDEO_PROGRAM.as_slice(), VIDEO_CUTS, 96)
    } else {
        (AAC_PROGRAM.as_slice(), CUTS, 128)
    };
    let base = BASE;
    let mut pc = BASE + 0x492a70;
    let mut r = [0; 16];
    r[5] = DESCRIPTOR;
    r[7] = FRAME + 8;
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
        &(TABLE ^ 0x706ef8fbc44db258u64).to_le_bytes(),
    );
    init(&mut m, BASE + 0x7108d8, &(BASE + 0x993d0).to_le_bytes());
    init(&mut m, MANAGER, &[0; 256]);
    init(&mut m, TABLE, &[0; 4]);
    init(&mut m, SAMPLE, &[0; 752]);
    init(&mut m, IV, &[0; 16]);
    init(&mut m, DESCRIPTOR, &[0; 88]);
    init(&mut m, HOLDER, &[0; 32]);
    init(&mut m, HOLDER, &NESTED.to_le_bytes());
    init(&mut m, HOLDER + 24, &0x426e1367u32.to_le_bytes());
    init(&mut m, NESTED, &STATE.to_le_bytes());
    for (i, &word) in words.iter().enumerate() {
        let a = STATE + 4 * i as u64;
        let encoded = word ^ (a.wrapping_mul(0x76baa657) as u32) ^ 0x54c030c9;
        init(&mut m, a, &encoded.to_le_bytes());
    }
    let hash = (DESCRIPTOR ^ 0xea52fd4770278c2u64).wrapping_mul(0xc0680d7) as u32;
    for (off, v) in [
        (8, 752u32.wrapping_add(hash)),
        (0x18, 0x4f1a24f5u32.wrapping_add(hash)),
        (
            0x30,
            (if video { 0x6419c16du32 } else { 0x6419c16eu32 }).wrapping_sub(hash),
        ),
        (0x50, 8u32.wrapping_sub(hash)),
    ] {
        init(&mut m, DESCRIPTOR + off, &v.to_le_bytes());
    }
    for (off, v) in [
        (0x10, SAMPLE),
        (0x28, IV),
        (0x38, HOLDER.wrapping_add(0xd5980e0d2c3631c0)),
        (0x48, SAMPLE),
    ] {
        init(&mut m, DESCRIPTOR + off, &v.to_le_bytes());
    }
    let mut x = 0u128;
    let mut f = F::default();
    let hooks = RefCell::new(Vec::new());
    let mut steps = 0;
    let mut index = program
        .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
        .map_err(|_| invalid())?;
    while hooks.borrow().len() < coordinate_count {
        steps += 1;
        require!(steps < 2000000, "step bound");
        let ins = program[index];
        require_eq!(pc - base, u64::from(ins.pc));
        let mut next = pc + u64::from(ins.n);
        let op = ins.op;
        let dst = ins.a[0];
        let w = u32::from(dst.n) * 8;
        let read = |o: O| rd(o, &r, x, &m, pc, ins.n, base, &hooks, cuts);
        let mut value = None;
        match op {
            46 => {
                if cond(&f, 21)? {
                    next = read(dst)? as u64;
                }
            }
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
                let product = u128::from(r[0] & mask(w)) * read(dst)?;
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
            38 => {
                let v = read(dst)?;
                r[7] -= 8;
                mw(&mut m, r[7], 8, v)?;
            }
            39 => {
                let v = mr(&m, r[7], 8)?;
                r[7] += 8;
                value = Some(v);
            }
            40 => {
                next = mr(&m, r[7], 8)? as u64;
                r[7] += 8;
            }
            41 => {
                require!(f.valid & C != 0);
                value = Some(u128::from(!f.c));
            }
            42 => {
                let a = read(dst)? as u64 & mask(w);
                let c = read(ins.a[1])? as u32 & if w == 64 { 63 } else { 31 };
                if c != 0 {
                    require!(c <= w);
                    let v = (sx(a, w) >> c) as u64 & mask(w);
                    f.c = a >> (c - 1) & 1 != 0;
                    f.z = v == 0;
                    f.s = v >> (w - 1) != 0;
                    f.valid = C | Z | S;
                    if c == 1 {
                        f.o = false;
                        f.valid |= V;
                    }
                    value = Some(u128::from(v));
                }
            }
            43 | 44 => {
                require!(f.valid & S != 0);
                if f.s == (op == 43) {
                    value = Some(read(ins.a[1])?);
                }
            }
            45 => {}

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
                let target = read(dst)? as u64;
                r[7] -= 8;
                mw(&mut m, r[7], 8, u128::from(next))?;
                next = target;
            }
            34 => value = Some(read(dst)? ^ read(ins.a[1])?),
            _ => return Err(invalid()),
        }
        if let Some(v) = value {
            wr(dst, v, &mut r, &mut x, &mut m, pc, ins.n)?;
        }
        pc = next;
        if hooks.borrow().len() == coordinate_count {
            break;
        }
        if index + 1 < program.len() && u64::from(program[index + 1].pc) == pc - base {
            index += 1;
        } else {
            index = program
                .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
                .map_err(|_| invalid())?;
        }
    }
    let result = decode_key(&hooks.borrow(), video);
    result
}

#[cfg(test)]
#[test]
fn compact_program_matches_original_fields() {
    AAC_PROGRAM.assert_matches_original(include_bytes!("data/native_aac_content_ops.bin"));
    VIDEO_PROGRAM.assert_matches_original(include_bytes!("data/native_video_content_ops.bin"));
}
