//! Generated whole-stage arithmetic and control dispatch. Regenerate with the
//! offline native AAC bulk compiler. Only logical inputs enter this component.
use super::{native_aac_account::PreparationWordPass, Error};
use std::collections::BTreeMap;
const BASE: u64 = 0x10000000;
const FRAME: u64 = 0x40000000;
const WORK: u64 = FRAME - 0x6060;
const PARAM: u64 = 0x50010000;
const ROM: &[u8] = include_bytes!("data/native_aac_seed_stage_rom.bin");
const ROM_PAGES: &[u64] = &[
    0, 4096, 8192, 258048, 262144, 266240, 274432, 278528, 282624, 286720, 290816, 294912, 339968,
    344064, 348160, 577536, 581632, 585728, 618496, 622592, 626688, 741376, 745472, 749568, 811008,
    815104, 819200, 831488, 835584, 839680, 1347584, 1351680, 1355776, 1536000, 1540096, 1544192,
    2600960, 2605056, 2609152, 2613248, 2617344, 2621440, 2625536,
];
#[derive(Clone, Copy)]
struct F {
    c: bool,
    z: bool,
    s: bool,
    o: bool,
    valid: bool,
}
fn mask(w: u32) -> u64 {
    if w == 64 {
        u64::MAX
    } else {
        (1u64 << w) - 1
    }
}
fn rr(r: &[u64; 16], i: usize, w: u32, s: u32) -> u64 {
    (r[i] >> s) & mask(w)
}
fn wr(r: &mut [u64; 16], i: usize, w: u32, s: u32, v: u64) {
    if w >= 32 {
        r[i] = v & mask(w)
    } else {
        r[i] = (r[i] & !(mask(w) << s)) | ((v & mask(w)) << s)
    }
}
fn read_mem(m: &BTreeMap<u64, u8>, a: u64, n: usize) -> Result<u64, Error> {
    let mut v = 0;
    for i in 0..n {
        let address = a.wrapping_add(i as u64);
        let byte = if let Some(b) = m.get(&address) {
            *b
        } else {
            let off = address.wrapping_sub(BASE);
            let page = off & !4095;
            let index = ROM_PAGES
                .binary_search(&page)
                .map_err(|_| Error::InvalidMaterialProfile("native AAC seed-stage memory"))?;
            ROM[index * 4096 + (off & 4095) as usize]
        };
        v |= u64::from(byte) << (8 * i);
    }
    Ok(v)
}
fn write_mem(m: &mut BTreeMap<u64, u8>, a: u64, n: usize, v: u64) -> Result<(), Error> {
    if a < FRAME - 0x60a0
        || a.checked_add(n as u64)
            .filter(|&end| end <= FRAME)
            .is_none()
    {
        return Err(Error::InvalidMaterialProfile("native AAC seed-stage write"));
    }
    for i in 0..n {
        m.insert(a + i as u64, (v >> (8 * i)) as u8);
    }
    Ok(())
}
fn init(m: &mut BTreeMap<u64, u8>, a: u64, data: &[u8]) {
    for (i, b) in data.iter().enumerate() {
        m.insert(a + i as u64, *b);
    }
}
macro_rules! mr {
    ($m:expr,$a:expr,$n:expr,$pc:expr) => {
        read_mem($m, $a, $n)?
    };
}
macro_rules! mw {
    ($m:expr,$a:expr,$n:expr,$v:expr) => {
        write_mem($m, $a, $n, $v)?
    };
}
pub(super) fn run(
    result: &PreparationWordPass,
    parameter: &[u8; 16],
    working: &[u8; 128],
) -> Result<[u8; 16], Error> {
    let mut m = BTreeMap::new();
    let mut r = [0u64; 16];
    let [d, e, a, b] = result.index_states;
    r[1] = WORK;
    r[5] = u64::from(d ^ 0x5362);
    r[6] = FRAME;
    r[9] = u64::from(a);
    r[10] = 0xde5;
    r[11] = u64::from(e);
    r[12] = 0x3bdb;
    r[13] = PARAM;
    let encoded_working = working.map(|b| b.wrapping_mul(23).wrapping_add(0x62));
    let encoded_parameter = parameter.map(|b| b.wrapping_mul(23).wrapping_add(0x62));
    init(&mut m, WORK, &encoded_working);
    init(&mut m, PARAM, &encoded_parameter);
    for (i, word) in result.table.iter().flatten().enumerate() {
        init(
            &mut m,
            FRAME - 0x5fc0 + 4 * i as u64,
            &(word ^ 0x495b1272).to_le_bytes(),
        );
    }
    init(&mut m, FRAME - 0x760, &result.seed.map(|b| b ^ 0x4a));
    for i in 0..16 {
        let byte = read_mem(&m, BASE + 0x1170 + i, 1)?;
        init(&mut m, FRAME - 0x5fe0 + i, &[byte as u8]);
    }
    for (off, value) in [
        (0x30, WORK),
        (0x48, FRAME - 0x5fc0),
        (0x100, PARAM),
        (0xa8, FRAME - 0x5fe0),
        (0x40, u64::from(a)),
        (0x50, u64::from(b ^ 0x7894)),
        (0x90, 0x3bda),
        (0xb18, 0),
    ] {
        init(&mut m, FRAME - off, &value.to_le_bytes());
    }
    let mut f = F {
        c: false,
        z: false,
        s: false,
        o: false,
        valid: false,
    };
    let base = BASE;
    let mut pc = BASE + 0x4b15b8;
    let mut steps = 0;
    while pc - base != 0x4b9d68 {
        steps += 1;
        if steps >= 100000 {
            return Err(Error::InvalidMaterialProfile("native AAC seed-stage bound"));
        }
        match pc - base {
            4916406 => {
                let v = mr!(
                    &m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 12, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4916413 => {
                let a = rr(&r, 12, 32, 0);
                let b = 1u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4916417 => {
                let v = rr(&r, 12, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4916421 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4916423 => {
                let a = rr(&r, 0, 32, 0) & mask(32);
                let b = 15323u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(5);
            }
            4916428 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 2, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4916431 => {
                let v = 1936u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 14, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(8);
            }
            4916439 => {
                r[0] = (r[0] as u32 as i32 as i64) as u64;
                pc = pc.wrapping_add(2);
            }
            4916441 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 9, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4916445 => {
                let v = 18446744073709551516u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4916452 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4916455 => {
                let v = 3557u64;
                wr(&mut r, 10, 16, 0, v);
                pc = pc.wrapping_add(5);
            }
            4916460 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4916464 => {
                let v = mr!(
                    &m,
                    18446744073709551360u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4916471 => {
                pc = rr(&r, 2, 64, 0);
            }
            4920624 => {
                let v = rr(&r, 15, 64, 0);
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920627 => {
                let v = mr!(
                    &m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920631 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920634 => {
                let a = rr(&r, 11, 32, 0);
                let b = 24557u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4920641 => {
                let a = rr(&r, 10, 32, 0);
                let b = 1u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4920645 => {
                let v = rr(&r, 10, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920649 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920651 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920653 => {
                let a = rr(&r, 0, 32, 0) & mask(32);
                let b = 3589u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(5);
            }
            4920658 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920661 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 4, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920665 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920667 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294965349u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4920674 => {
                let a = rr(&r, 14, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920677 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920679 => {
                let v = (rr(&r, 2, 32, 0) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920682 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 5, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920686 => {
                let v = 18446744073709551547u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4920693 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920696 => {
                let v = 952798133u64;
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4920701 => {
                let v = 1176365149u64;
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4920706 => {
                let v = rr(&r, 0, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4920710 => {
                let v = 967080275u64;
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4920715 => {
                let v = rr(&r, 0, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4920719 => {
                let v = 18746u64;
                wr(&mut r, 3, 16, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920723 => {
                let v = 3736698350u64;
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4920729 => {
                let v = 1286692004u64;
                wr(&mut r, 12, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4920735 => {
                let v = mr!(
                    &m,
                    18446744073709551360u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4920742 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920746 => {
                let v = rr(&r, 13, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920749 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920752 => {
                let v = mr!(
                    &m,
                    18446744073709551568u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920756 => {
                pc = rr(&r, 2, 64, 0);
            }
            4920760 => {
                let a = rr(&r, 5, 32, 0);
                let b = 21346u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920766 => {
                let v = rr(&r, 5, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920769 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920771 => {
                let a = rr(&r, 2, 32, 0);
                let b = 9u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920774 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920777 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920780 => {
                let a = rr(&r, 0, 32, 0);
                let b = 7u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920783 => {
                let a = rr(&r, 0, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920786 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4920792 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920795 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920797 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920800 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920802 => {
                let a = rr(&r, 2, 32, 0);
                let b = 108u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920805 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920807 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920809 => {
                let a = rr(&r, 0, 32, 0);
                let b = 19052u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4920814 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294963329u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4920819 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920822 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920824 => {
                let a = rr(&r, 2, 32, 0);
                let b = 23529u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920830 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294958057u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4920835 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920838 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 9, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920842 => {
                let a = rr(&r, 9, 32, 0);
                let b = 4294943767u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4920849 => {
                let v = rr(&r, 9, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4920853 => {
                let v = rr(&r, 9, 16, 0);
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920857 => {
                let a = rr(&r, 8, 32, 0);
                let b = rr(&r, 8, 32, 0);
                let v = a ^ b;
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920860 => {
                let a = rr(&r, 9, 32, 0) & mask(32);
                let b = 9723u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4920867 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.c) as u64;
                wr(&mut r, 8, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920871 => {
                let v = 1671065477u64.wrapping_add(rr(&r, 9, 64, 0));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4920878 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920881 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 1, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920885 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920888 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920890 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920893 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920896 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920898 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920900 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920903 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294944452u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920909 => {
                let a = rr(&r, 3, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920911 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 15, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920915 => {
                let a = rr(&r, 15, 32, 0);
                let b = 21346u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4920922 => {
                let v = 4u64.wrapping_add(rr(&r, 11, 64, 0));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920926 => {
                let a = rr(&r, 0, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920929 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4920935 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4920938 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920940 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920943 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920945 => {
                let a = rr(&r, 3, 32, 0);
                let b = 27838u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920951 => {
                let a = rr(&r, 0, 32, 0);
                let b = 190u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4920956 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920959 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4920962 => {
                let a = rr(&r, 3, 32, 0);
                let b = 8692u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920968 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294937880u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4920974 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920976 => {
                let a = rr(&r, 0, 32, 0);
                let b = 22406u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4920981 => {
                let v = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4920985 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920987 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4920989 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4920991 => {
                let v = rr(&r, 0, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4920995 => {
                let a = rr(&r, 3, 32, 0);
                let b = 15896u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921001 => {
                let v = rr(&r, 3, 16, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921004 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921007 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921009 => {
                let a = rr(&r, 1, 32, 0);
                let b = 2125398007u64;
                let v = a ^ b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921015 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294967287u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921018 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921021 => {
                let a = rr(&r, 0, 32, 0);
                let b = 9u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921024 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921027 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921031 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921034 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921036 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921039 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921041 => {
                let a = rr(&r, 3, 32, 0);
                let b = 75u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921044 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921046 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921048 => {
                let a = rr(&r, 0, 32, 0);
                let b = 8011u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921053 => {
                let a = rr(&r, 11, 32, 0);
                let b = 4294947860u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4921060 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921063 => {
                let v = rr(&r, 11, 32, 0);
                wr(&mut r, 12, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921066 => {
                let a = rr(&r, 12, 32, 0);
                let b = 4294964404u64;
                let v = a ^ b;
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4921073 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 11, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921076 => {
                let a = rr(&r, 11, 32, 0);
                let b = 4294957054u64;
                let v = a & b;
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4921083 => {
                let a = rr(&r, 11, 32, 0);
                let b = 5782u64;
                let v = a ^ b;
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4921090 => {
                let v = rr(&r, 11, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4921094 => {
                let v = 0u64.wrapping_add(
                    rr(&r, 11, 64, 0).wrapping_add(rr(&r, 12, 64, 0).wrapping_mul(1)),
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921098 => {
                let a = rr(&r, 0, 32, 0);
                let b = 5121u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921103 => {
                let v = rr(&r, 0, 16, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921106 => {
                let a = rr(&r, 3, 32, 0);
                let b = 52429u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921112 => {
                let a = rr(&r, 3, 32, 0);
                let b = 18u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921115 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294967292u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921118 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921121 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921123 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921126 => {
                let a = rr(&r, 4, 32, 0);
                let b = 2169569289u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921132 => {
                let v = 2938661835u64;
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4921137 => {
                let v = rr(&r, 4, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921140 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921144 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921148 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921150 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921152 => {
                let a = rr(&r, 5, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921154 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921156 => {
                let a = rr(&r, 5, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921159 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921162 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921165 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 11, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921168 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921171 => {
                let v = rr(&r, 15, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921174 => {
                let a = rr(&r, 3, 32, 0);
                let b = 21346u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921180 => {
                let v = rr(&r, 3, 16, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921183 => {
                let a = rr(&r, 2, 32, 0);
                let b = 52429u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921189 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921192 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294967292u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921195 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921198 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921200 => {
                let a = rr(&r, 8, 32, 0);
                let b = 16u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921204 => {
                let v = rr(&r, 0, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921207 => {
                let a = rr(&r, 0, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921211 => {
                let v = mr!(
                    &m,
                    18446744073709551544u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921215 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 13, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921218 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 9, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(1)));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921222 => {
                let a = rr(&r, 5, 32, 0);
                let b = 4294957573u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921228 => {
                let a = rr(&r, 1, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921232 => {
                let a = rr(&r, 1, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921236 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921238 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 1, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921240 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921242 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 1, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921244 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921247 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(8)));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921250 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921253 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 11, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921257 => {
                let v = rr(&r, 3, 16, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921260 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921262 => {
                let a = rr(&r, 3, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921266 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 13, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921269 => {
                let v = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921273 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921276 => {
                let v = rr(&r, 3, 32, 0);
                mw!(
                    &mut m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 11, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4921280 => {
                let a = rr(&r, 1, 32, 0);
                let b = 18060u64;
                let v = a ^ b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921286 => {
                let v = rr(&r, 8, 32, 0);
                mw!(
                    &mut m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4921290 => {
                let v = 2863311531u64;
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4921295 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921299 => {
                let a = rr(&r, 0, 64, 0);
                let b = 35u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921303 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921306 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921309 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921311 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921313 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1878646719u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921318 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921321 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921323 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921325 => {
                let a = rr(&r, 0, 32, 0) & mask(32);
                let b = 1878646719u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(5);
            }
            4921330 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z) as u64;
                wr(&mut r, 2, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921333 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921336 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1961u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921342 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1947u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921348 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 14, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921351 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921353 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 14, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921357 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1938u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921362 => {
                r[0] = (r[0] as u32 as i32 as i64) as u64;
                pc = pc.wrapping_add(2);
            }
            4921364 => {
                let v = 18446744073705975397u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921371 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 4, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921375 => {
                let v = 18446744073709550994u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921382 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921385 => {
                let v = rr(&r, 4, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921388 => {
                let v = rr(&r, 1, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4921392 => {
                pc = rr(&r, 3, 64, 0);
            }
            4921397 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551602u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921400 => {
                let a = rr(&r, 8, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921404 => {
                let a = rr(&r, 8, 64, 0);
                let b = 2u64;
                let v = a ^ b;
                wr(&mut r, 8, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921408 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(9);
            }
            4921417 => {
                let v = rr(&r, 15, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921420 => {
                let a = rr(&r, 1, 8, 0);
                let b = 56u64;
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921423 => {
                let v = rr(&r, 15, 64, 0);
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921426 => {
                let v = 0u64.wrapping_add(
                    rr(&r, 15, 64, 0).wrapping_add(rr(&r, 15, 64, 0).wrapping_mul(1)),
                );
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921430 => {
                let a = rr(&r, 4, 8, 0);
                let b = 180u64;
                let v = a & b;
                wr(&mut r, 4, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921434 => {
                let a = rr(&r, 4, 8, 0);
                let b = 132u64;
                let v = a ^ b;
                wr(&mut r, 4, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921438 => {
                let a = rr(&r, 4, 8, 0);
                let b = rr(&r, 1, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921441 => {
                let a = rr(&r, 3, 8, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921444 => {
                let a = rr(&r, 3, 8, 0);
                let b = rr(&r, 4, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921447 => {
                let a = rr(&r, 3, 8, 0);
                let b = 30u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921450 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921453 => {
                let a = rr(&r, 4, 8, 0);
                let b = 148u64;
                let v = a & b;
                wr(&mut r, 4, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921457 => {
                let a = rr(&r, 3, 8, 0);
                let b = rr(&r, 4, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921460 => {
                let a = rr(&r, 3, 8, 0);
                let b = 74u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921463 => {
                let v = rr(&r, 3, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    v
                );
                pc = pc.wrapping_add(8);
            }
            4921471 => {
                pc = base.wrapping_add(4920627u64);
            }
            4921488 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921491 => {
                let v = 3435973837u64;
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4921496 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921500 => {
                let a = rr(&r, 0, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921504 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921507 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921510 => {
                let a = rr(&r, 10, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921513 => {
                let v = 18446744072533186467u64.wrapping_add(rr(&r, 14, 64, 0));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921520 => {
                let v = 2938661835u64;
                wr(&mut r, 11, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4921526 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921529 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921533 => {
                let a = rr(&r, 2, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921537 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921539 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921541 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921543 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921545 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921548 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(8)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921551 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921554 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921556 => {
                let a = rr(&r, 10, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921560 => {
                let v = mr!(
                    &m,
                    18446744073709551544u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 10, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921564 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921567 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 8, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921571 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1116537892u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921577 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921579 => {
                let a = rr(&r, 1, 32, 0);
                let b = 2143681534u64;
                let v = a ^ b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921585 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4291165182u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921591 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921594 => {
                let a = rr(&r, 1, 32, 0);
                let b = 2151285769u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921600 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921603 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921607 => {
                let a = rr(&r, 2, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921611 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921614 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921617 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921619 => {
                let v = 1230705266u64;
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4921624 => {
                let a = rr(&r, 2, 32, 0);
                let b = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921627 => {
                let v = mr!(
                    &m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921634 => {
                let a = rr(&r, 4, 32, 0);
                let b = 3506444763u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921640 => {
                let v = rr(&r, 4, 64, 0);
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921643 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921647 => {
                let a = rr(&r, 0, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921651 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921653 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921655 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921657 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921659 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921662 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(8)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921665 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921668 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921670 => {
                let a = rr(&r, 1, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921674 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921677 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921680 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921682 => {
                let a = rr(&r, 3, 32, 0);
                let b = 8u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921685 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1336190310u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921691 => {
                let a = rr(&r, 0, 32, 0);
                let b = 7u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921694 => {
                let a = rr(&r, 0, 32, 0);
                let b = 31194344u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921699 => {
                let a = rr(&r, 0, 32, 0);
                let b = 9614368u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921704 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921706 => {
                let v = rr(&r, 8, 64, 0);
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921709 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921713 => {
                let a = rr(&r, 8, 32, 0);
                let b = 2953970060u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4921720 => {
                let v = mr!(
                    &m,
                    18446744073709551480u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921727 => {
                let v = 0u64.wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(8));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921734 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921736 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3878058002u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921742 => {
                let v = rr(&r, 2, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921745 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921749 => {
                let a = rr(&r, 3, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921753 => {
                let a = rr(&r, 3, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921756 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921759 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921761 => {
                let v = mr!(
                    &m,
                    18446744073709551456u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4921768 => {
                let a = rr(&r, 4, 32, 0);
                let b = 3274769481u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921774 => {
                let v = rr(&r, 4, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921777 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921781 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921785 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921787 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921789 => {
                let a = rr(&r, 1, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921791 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921793 => {
                let a = rr(&r, 1, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921796 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921799 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921802 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921804 => {
                let a = rr(&r, 2, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921808 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921811 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921815 => {
                let a = rr(&r, 0, 32, 0);
                let b = 57u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921818 => {
                let a = rr(&r, 1, 32, 0);
                let b = 3967967291u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921824 => {
                let a = rr(&r, 5, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 5, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921828 => {
                let a = rr(&r, 5, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 5, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921832 => {
                let a = rr(&r, 5, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921835 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921838 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921840 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921844 => {
                let v = 18446744072742471341u64.wrapping_add(rr(&r, 0, 64, 0));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4921850 => {
                let a = rr(&r, 11, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 11, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921854 => {
                let a = rr(&r, 11, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 11, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921858 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921860 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 11, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921863 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921865 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 11, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921868 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921871 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(8)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921874 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921877 => {
                let v = mr!(
                    &m,
                    18446744073709551488u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4921881 => {
                let v = 18446744073709524632u64.wrapping_add(rr(&r, 3, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4921887 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294940666u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921893 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921896 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294913328u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921902 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294942686u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921908 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294938634u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921914 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921916 => {
                let a = rr(&r, 1, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4921920 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921923 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921926 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921929 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294946833u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921934 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 13, 32, 0);
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921937 => {
                let a = rr(&r, 0, 32, 0);
                let b = 15382u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921942 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921945 => {
                let a = rr(&r, 1, 32, 0);
                let b = 4294956164u64;
                let v = a & b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921951 => {
                let a = rr(&r, 1, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921953 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 1, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921955 => {
                let a = rr(&r, 0, 32, 0);
                let b = 27202u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921960 => {
                let a = rr(&r, 0, 32, 0);
                let b = 27202u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4921965 => {
                let v = rr(&r, 0, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921968 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921970 => {
                let a = rr(&r, 1, 32, 0);
                let b = 253u64;
                let v = a ^ b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921976 => {
                let a = rr(&r, 0, 32, 0);
                let b = 125u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921979 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921982 => {
                let v = rr(&r, 9, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4921985 => {
                let a = rr(&r, 3, 32, 0);
                let b = 16u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4921988 => {
                let a = rr(&r, 3, 32, 0);
                let b = 132u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4921994 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4921996 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4921998 => {
                let a = rr(&r, 3, 32, 0);
                let b = 24u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922001 => {
                let a = rr(&r, 3, 32, 0);
                let b = 167u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922007 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922009 => {
                let a = rr(&r, 9, 32, 0);
                let b = 15u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4922013 => {
                let a = rr(&r, 9, 32, 0);
                let b = 122814u64;
                let v = a & b;
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922020 => {
                let a = rr(&r, 9, 32, 0);
                let b = 182u64;
                let v = a ^ b;
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922027 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 9, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922030 => {
                let a = rr(&r, 5, 32, 0);
                let b = 23u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922033 => {
                let a = rr(&r, 5, 32, 0);
                let b = 220u64;
                let v = a & b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922039 => {
                let a = rr(&r, 5, 32, 0);
                let b = 144u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922045 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922047 => {
                let v = rr(&r, 8, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922050 => {
                let a = rr(&r, 3, 32, 0);
                let b = 235u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922056 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922058 => {
                let a = rr(&r, 8, 32, 0);
                let b = 107u64;
                let v = a & b;
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4922062 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922066 => {
                let a = rr(&r, 14, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4922070 => {
                let a = rr(&r, 14, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4922074 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 14, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(9);
            }
            4922083 => {
                let a = rr(&r, 0, 8, 0);
                let b = 75u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922085 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922087 => {
                let a = rr(&r, 1, 8, 0);
                let b = 71u64;
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922090 => {
                let a = rr(&r, 3, 8, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922093 => {
                let a = rr(&r, 3, 8, 0);
                let b = rr(&r, 1, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922095 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922097 => {
                let a = rr(&r, 0, 8, 0);
                let b = 142u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922099 => {
                let a = rr(&r, 3, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922101 => {
                let a = rr(&r, 3, 8, 0);
                let b = 185u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922104 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922107 => {
                let a = rr(&r, 0, 8, 0);
                let b = 148u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922109 => {
                let a = rr(&r, 3, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922111 => {
                let a = rr(&r, 3, 8, 0);
                let b = 74u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922114 => {
                let v = rr(&r, 3, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 14, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    v
                );
                pc = pc.wrapping_add(8);
            }
            4922122 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922125 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294966269u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922130 => {
                let a = rr(&r, 12, 32, 0);
                let b = 1957u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922137 => {
                let v = rr(&r, 13, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922140 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922143 => {
                let a = rr(&r, 5, 32, 0);
                let b = 28532u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922149 => {
                let a = rr(&r, 15, 32, 0);
                let b = 26271u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922156 => {
                let v = rr(&r, 15, 32, 0);
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922159 => {
                let v = mr!(
                    &m,
                    18446744073709551528u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922163 => {
                let a = rr(&r, 3, 32, 0);
                let b = 18746u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922169 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922172 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922175 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294939252u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922180 => {
                let a = rr(&r, 0, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922182 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922184 => {
                let a = rr(&r, 3, 32, 0);
                let b = 18747u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922190 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922192 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18746u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922197 => {
                let v = rr(&r, 0, 16, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922200 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922202 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3736698350u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922208 => {
                let a = rr(&r, 0, 32, 0);
                let b = 32238u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922213 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922217 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922220 => {
                let a = rr(&r, 1, 32, 0);
                let b = 558268946u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922226 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922228 => {
                let a = rr(&r, 1, 32, 0) & mask(32);
                let b = 47u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(3);
            }
            4922231 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.c && !f.z) as u64;
                wr(&mut r, 4, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922235 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922238 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1844960950u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922244 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922246 => {
                let a = rr(&r, 1, 32, 0) & mask(32);
                let b = 48u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(3);
            }
            4922249 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.c) as u64;
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922252 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922254 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294965339u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922261 => {
                let a = rr(&r, 14, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922264 => {
                let a = rr(&r, 12, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922267 => {
                let v = (rr(&r, 12, 32, 0) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922270 => {
                let v = rr(&r, 2, 64, 0);
                wr(&mut r, 12, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922273 => {
                let v = 18446744073705974488u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922280 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922284 => {
                let v = 18446744073709551488u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922291 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922294 => {
                let v = mr!(
                    &m,
                    18446744073709551360u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922301 => {
                let v = mr!(
                    &m,
                    18446744073709551568u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922305 => {
                let v = mr!(
                    &m,
                    18446744073709551496u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922309 => {
                pc = rr(&r, 2, 64, 0);
            }
            4922312 => {
                let v = rr(&r, 11, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4922316 => {
                let v = rr(&r, 8, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551520u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4922320 => {
                let v = rr(&r, 3, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551528u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4922324 => {
                let v = rr(&r, 5, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551440u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4922331 => {
                let v = rr(&r, 9, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4922335 => {
                let v = rr(&r, 12, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922338 => {
                let a = rr(&r, 0, 32, 0);
                let b = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    pc
                );
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922341 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922344 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922347 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922350 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922352 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3841886646u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922358 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922360 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922362 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 3841886647u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4922368 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z) as u64;
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922371 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922374 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1963u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922380 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1951u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922387 => {
                let a = rr(&r, 15, 32, 0);
                let b = rr(&r, 14, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922390 => {
                let a = rr(&r, 15, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922393 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 14, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922397 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1949u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922402 => {
                r[0] = (r[0] as u32 as i32 as i64) as u64;
                pc = pc.wrapping_add(2);
            }
            4922404 => {
                let v = 18446744073705974357u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922411 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922415 => {
                let v = 18446744073709551506u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922422 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922425 => {
                let v = rr(&r, 12, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551480u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4922432 => {
                pc = rr(&r, 2, 64, 0);
            }
            4922435 => {
                let a = rr(&r, 15, 32, 0);
                let b = 18446744073709551599u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4922439 => {
                let v = rr(&r, 15, 32, 0);
                mw!(
                    &mut m,
                    18446744073709551464u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4922446 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922450 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 12, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922454 => {
                let a = rr(&r, 2, 32, 0);
                let b = 9u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922457 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922460 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922463 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4922469 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922472 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922475 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922478 => {
                let v = 8902488358621903351u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922488 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922491 => {
                let a = rr(&r, 2, 32, 0);
                let b = 247u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922497 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922501 => {
                let v = 9544255715087648025u64;
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922511 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922515 => {
                let a = rr(&r, 3, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922522 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922525 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922528 => {
                let v = 18446744073706171321u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922535 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922539 => {
                let v = 18446744073704631502u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922546 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922549 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4922556 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 5, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4922560 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922563 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922565 => {
                let a = rr(&r, 3, 32, 0);
                let b = 32u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922568 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3221221343u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922574 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294967229u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922577 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 15, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922581 => {
                let a = rr(&r, 15, 32, 0);
                let b = 1862268520u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922588 => {
                let v = mr!(
                    &m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922592 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922594 => {
                let a = rr(&r, 0, 32, 0);
                let b = 12u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922597 => {
                let a = rr(&r, 0, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922600 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4922606 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922609 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922611 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922614 => {
                let v = 14249309502101429919u64;
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922624 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a ^ b;
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922627 => {
                let a = rr(&r, 0, 32, 0);
                let b = 159u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922632 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922636 => {
                let v = 4197434571608121505u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922646 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922650 => {
                let a = rr(&r, 2, 64, 0);
                let b = 192u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922657 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922660 => {
                let v = 18446744073705446373u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922667 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 9, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922671 => {
                let v = 18446744073704893786u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 10, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922678 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922681 => {
                let a = rr(&r, 2, 64, 0) & mask(64);
                let b = 192u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4922688 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 3, 64, 0);
                    wr(&mut r, 0, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4922692 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 0, 64, 0)), 1, pc);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922695 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922697 => {
                let a = rr(&r, 3, 32, 0);
                let b = 66u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922700 => {
                let a = rr(&r, 2, 32, 0);
                let b = 971962653u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922706 => {
                let a = rr(&r, 3, 32, 0);
                let b = 95u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922709 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922712 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922715 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4290084852u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922721 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922724 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4922728 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922730 => {
                let a = rr(&r, 2, 32, 0);
                let b = 85u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922733 => {
                let a = rr(&r, 2, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922736 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 11, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4922741 => {
                let v = rr(&r, 11, 64, 0);
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922744 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922747 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922750 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922753 => {
                let v = 14373919461278076913u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922763 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922766 => {
                let a = rr(&r, 2, 32, 0);
                let b = 241u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922772 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922776 => {
                let v = 4072824612431474463u64;
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922786 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922790 => {
                let a = rr(&r, 3, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922797 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922800 => {
                let v = 18446744073707253545u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922807 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 14, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922811 => {
                let v = 18446744073704630702u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922818 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922821 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4922828 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 4, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4922832 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922835 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4922837 => {
                let a = rr(&r, 3, 32, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922840 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3326082837u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4922846 => {
                let a = rr(&r, 3, 32, 0);
                let b = 95u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922849 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922852 => {
                let v = rr(&r, 12, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922855 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 12, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922859 => {
                let a = rr(&r, 12, 32, 0);
                let b = 2145249534u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922866 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922868 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4290084852u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922873 => {
                let v = rr(&r, 15, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922876 => {
                let v = mr!(
                    &m,
                    18446744073709551464u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    pc
                );
                wr(&mut r, 15, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922883 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922885 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922888 => {
                let a = rr(&r, 0, 32, 0);
                let b = 38u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922891 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922894 => {
                let v = rr(&r, 9, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922897 => {
                let v = 18446744073705446136u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922904 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922908 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922911 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4922913 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922916 => {
                let v = 18428729069437681627u64;
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922926 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a ^ b;
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922929 => {
                let a = rr(&r, 0, 32, 0);
                let b = 219u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4922934 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922938 => {
                let v = 18015004271869749u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4922948 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4922952 => {
                let a = rr(&r, 2, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4922959 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922962 => {
                let v = rr(&r, 13, 64, 0);
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4922965 => {
                let v = 18446744073704633092u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922972 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 13, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4922975 => {
                let a = rr(&r, 2, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4922982 => {
                let v = 18446744073704922675u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4922989 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 13, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(5);
            }
            4922994 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 2, 64, 0);
                    wr(&mut r, 0, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4922998 => {
                pc = base.wrapping_add(4923550u64);
            }
            4923008 => {
                let a = rr(&r, 15, 32, 0);
                let b = 18446744073709551611u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923012 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923014 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923017 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 12, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923021 => {
                let a = rr(&r, 2, 32, 0);
                let b = 7u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923024 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923027 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4923033 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923036 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923039 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923042 => {
                let v = 13798881781902472151u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923052 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923055 => {
                let a = rr(&r, 2, 32, 0);
                let b = 215u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923061 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923065 => {
                let v = 4647862291807079401u64;
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923075 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923079 => {
                let a = rr(&r, 3, 64, 0);
                let b = 64u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923083 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923086 => {
                let v = 18446744073705214011u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923093 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923096 => {
                let v = 18446744073705254961u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923103 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923106 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 64u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(4);
            }
            4923110 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 4, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923114 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923117 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923119 => {
                let a = rr(&r, 4, 32, 0);
                let b = 36u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923122 => {
                let a = rr(&r, 3, 32, 0);
                let b = 2936008665u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923128 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294967229u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923131 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923135 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923138 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2147481192u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923144 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923148 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923151 => {
                let v = mr!(
                    &m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923155 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923158 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923160 => {
                let a = rr(&r, 3, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923163 => {
                let a = rr(&r, 3, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923166 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 13, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4923172 => {
                let a = rr(&r, 3, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923175 => {
                let a = rr(&r, 3, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923178 => {
                let v = rr(&r, 3, 8, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923181 => {
                let v = 14627128599446781951u64;
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923191 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a ^ b;
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923194 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923198 => {
                let v = 3819615474262769585u64;
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923208 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923212 => {
                let a = rr(&r, 4, 64, 0);
                let b = 80u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923216 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923219 => {
                let v = 18446744073707245254u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923226 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923229 => {
                let a = rr(&r, 4, 64, 0) & mask(64);
                let b = 80u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(4);
            }
            4923233 => {
                let v = 18446744073704907480u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923240 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923244 => {
                let v = rr(&r, 2, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923247 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 4, 64, 0);
                    wr(&mut r, 3, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923251 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 3, 64, 0)), 1, pc);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923254 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923256 => {
                let a = rr(&r, 4, 32, 0);
                let b = 9u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923259 => {
                let a = rr(&r, 3, 32, 0);
                let b = 3220110322u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923265 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294967291u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923268 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923271 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2041937240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923277 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923279 => {
                let a = rr(&r, 0, 32, 0);
                let b = 5u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923282 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923285 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 1, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923289 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923292 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923294 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923297 => {
                let v = 1647173902134112135u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923307 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923310 => {
                let a = rr(&r, 0, 32, 0);
                let b = 135u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4923315 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923319 => {
                let v = 16799570171575439369u64;
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923329 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923333 => {
                let a = rr(&r, 3, 64, 0);
                let b = 112u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923337 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923340 => {
                let v = 18446744073705374925u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923347 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923350 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 112u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(4);
            }
            4923354 => {
                let v = 18446744073707237247u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923361 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923365 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 3, 64, 0);
                    wr(&mut r, 0, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923369 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 0, 64, 0)), 1, pc);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923372 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923374 => {
                let a = rr(&r, 3, 32, 0);
                let b = 27u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923377 => {
                let a = rr(&r, 0, 32, 0);
                let b = 3604868324u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4923382 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294967263u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923385 => {
                let v = rr(&r, 12, 64, 0);
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923388 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 12, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923392 => {
                let a = rr(&r, 12, 32, 0);
                let b = 1866464126u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4923399 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923403 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2147481192u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4923408 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4923412 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923414 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923417 => {
                let a = rr(&r, 0, 32, 0);
                let b = 7u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923420 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923423 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 1, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923427 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923430 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923432 => {
                let v = rr(&r, 0, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923435 => {
                let v = 4586309240526710639u64;
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923445 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a ^ b;
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923448 => {
                let a = rr(&r, 0, 32, 0);
                let b = 111u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923451 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923455 => {
                let v = 13860434833182840929u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923465 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923469 => {
                let a = rr(&r, 2, 64, 0);
                let b = 48u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923473 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923476 => {
                let v = 18446744073705466005u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923483 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923486 => {
                let a = rr(&r, 2, 64, 0) & mask(64);
                let b = 48u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(4);
            }
            4923490 => {
                let v = 18446744073704972967u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923497 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923501 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 2, 64, 0);
                    wr(&mut r, 0, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923505 => {
                let v = 18446744073706170344u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923512 => {
                let v = 18446744073704630529u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923519 => {
                let v = 18446744073705445514u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923526 => {
                let v = 18446744073704892931u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 10, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923533 => {
                let v = 18446744073704629980u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923540 => {
                let v = rr(&r, 13, 64, 0);
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923543 => {
                let v = 18446744073704922114u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923550 => {
                let a = rr(&r, 15, 32, 0);
                let b = 18446744073709551613u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4923554 => {
                let v = rr(&r, 15, 32, 0);
                mw!(
                    &mut m,
                    18446744073709551464u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4923561 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 0, 64, 0)), 1, pc);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923564 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923566 => {
                let a = rr(&r, 4, 32, 0);
                let b = 22u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923569 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1020197793u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4923574 => {
                let a = rr(&r, 4, 32, 0);
                let b = 4294967223u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923577 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923580 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551456u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4923587 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923590 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4227567614u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923596 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551496u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4923600 => {
                let v = rr(&r, 5, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4923607 => {
                let v = 11u64.wrapping_add(rr(&r, 5, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923610 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923613 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 14, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4923618 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923621 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923624 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923627 => {
                let v = 18156156292008017340u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923637 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923640 => {
                let a = rr(&r, 2, 32, 0);
                let b = 188u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923646 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923650 => {
                let v = 290587781701534036u64;
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923660 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923664 => {
                let a = rr(&r, 3, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4923671 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923674 => {
                let a = rr(&r, 1, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923677 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923680 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4923687 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 1, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923691 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923694 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923696 => {
                let a = rr(&r, 3, 32, 0);
                let b = 98u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923699 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294942108u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923705 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294967294u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923708 => {
                let v = mr!(
                    &m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923712 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923714 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923717 => {
                let a = rr(&r, 2, 32, 0);
                let b = 32638u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923723 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551488u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4923727 => {
                let v = 25090u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4923734 => {
                let v = rr(&r, 5, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4923738 => {
                let v = rr(&r, 12, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4923742 => {
                let v = 35u64.wrapping_add(rr(&r, 12, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4923747 => {
                let a = rr(&r, 2, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923750 => {
                let v = mr!(
                    &m,
                    18446744073709551568u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923754 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 8, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4923759 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923762 => {
                let a = rr(&r, 3, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923765 => {
                let a = rr(&r, 3, 8, 0);
                let b = 4u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923768 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551538u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923771 => {
                let a = rr(&r, 2, 8, 0);
                let b = 26u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923774 => {
                let a = rr(&r, 2, 8, 0);
                let b = 60u64;
                let v = a & b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923777 => {
                let a = rr(&r, 2, 8, 0);
                let b = 203u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923780 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 3, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923782 => {
                let a = rr(&r, 2, 8, 0);
                let b = 31u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923785 => {
                let a = rr(&r, 2, 8, 0);
                let b = 30u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923788 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923791 => {
                let v = 5589655431840499190u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923801 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923804 => {
                let a = rr(&r, 2, 32, 0);
                let b = 246u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923810 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923814 => {
                let v = 12857088641869052234u64;
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923824 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923828 => {
                let a = rr(&r, 3, 64, 0);
                let b = 192u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4923835 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923838 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923841 => {
                let a = rr(&r, 3, 64, 0) & mask(64);
                let b = 192u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4923848 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 9, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923852 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 3, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4923856 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923859 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923861 => {
                let a = rr(&r, 3, 32, 0);
                let b = 66u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923864 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294955114u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923870 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923872 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294967214u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923875 => {
                let v = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923879 => {
                let a = rr(&r, 5, 32, 0);
                let b = 30868u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923885 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923887 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923889 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923892 => {
                let a = rr(&r, 2, 32, 0);
                let b = 24496u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923898 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4923900 => {
                let a = rr(&r, 3, 32, 0);
                let b = 12248u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923906 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294963496u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923912 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4923914 => {
                let a = rr(&r, 3, 32, 0);
                let b = 30868u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923920 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923924 => {
                let a = rr(&r, 2, 32, 0);
                let b = 13u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923927 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923930 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 14, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4923935 => {
                let a = rr(&r, 2, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923938 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923941 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4923944 => {
                let v = 5755377099613905879u64;
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923954 => {
                let a = rr(&r, 1, 64, 0);
                let b = rr(&r, 2, 64, 0);
                let v = a ^ b;
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923957 => {
                let a = rr(&r, 2, 32, 0);
                let b = 215u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4923963 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923967 => {
                let v = 12691366974095645497u64;
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4923977 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4923981 => {
                let a = rr(&r, 1, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4923988 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923991 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4923994 => {
                let a = rr(&r, 1, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4924001 => {
                let v = 18446744073707252344u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924008 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(1)));
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924012 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 1, 64, 0);
                    wr(&mut r, 2, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4924016 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 2, 64, 0)), 1, pc);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924019 => {
                let a = rr(&r, 1, 32, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924022 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924024 => {
                let a = rr(&r, 2, 32, 0);
                let b = 116u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924027 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924029 => {
                let a = rr(&r, 2, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924031 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 1, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924033 => {
                let a = rr(&r, 2, 32, 0);
                let b = 28532u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924039 => {
                let v = mr!(
                    &m,
                    18446744073709551440u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924046 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a ^ b;
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924049 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924052 => {
                let a = rr(&r, 0, 32, 0);
                let b = 73u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924055 => {
                let a = rr(&r, 0, 32, 0);
                let b = 127u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924058 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 8, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4924063 => {
                let a = rr(&r, 0, 32, 0);
                let b = 18446744073709551527u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924066 => {
                let a = rr(&r, 0, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924068 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924070 => {
                let a = rr(&r, 2, 8, 0);
                let b = 77u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924073 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924075 => {
                let a = rr(&r, 0, 8, 0);
                let b = 36u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924077 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924079 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924082 => {
                let a = rr(&r, 2, 8, 0);
                let b = 18u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924085 => {
                let v = rr(&r, 2, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924088 => {
                let v = 18302575828585152303u64;
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4924098 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a ^ b;
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924101 => {
                let a = rr(&r, 0, 32, 0);
                let b = 47u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924104 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924108 => {
                let v = 144168245124399073u64;
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(10);
            }
            4924118 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924122 => {
                let a = rr(&r, 2, 64, 0);
                let b = 240u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924129 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924132 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 13, 64, 0).wrapping_mul(1)));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924136 => {
                let v = 18446744073704631921u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924143 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924146 => {
                let a = rr(&r, 2, 64, 0) & mask(64);
                let b = 240u64 & mask(64);
                let v = a.wrapping_sub(b) & mask(64);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 63) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 63)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(7);
            }
            4924153 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                if f.c {
                    let v = rr(&r, 4, 64, 0);
                    wr(&mut r, 0, 64, 0, v);
                }
                pc = pc.wrapping_add(4);
            }
            4924157 => {
                let v = mr!(&m, 0u64.wrapping_add(rr(&r, 0, 64, 0)), 1, pc);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924160 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924162 => {
                let a = rr(&r, 2, 32, 0);
                let b = 22u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924165 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294954209u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924170 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294967287u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924173 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924177 => {
                let a = rr(&r, 14, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924180 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 14, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 15, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924184 => {
                let a = rr(&r, 15, 32, 0);
                let b = 32637u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 15, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924191 => {
                let v = 13065u64
                    .wrapping_add(rr(&r, 14, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 14, 32, 0, v);
                pc = pc.wrapping_add(8);
            }
            4924199 => {
                let v = mr!(
                    &m,
                    18446744073709551520u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924203 => {
                let v = 558268946u64.wrapping_add(rr(&r, 8, 64, 0));
                wr(&mut r, 10, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924210 => {
                let v = 3435973837u64;
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4924215 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 10, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924219 => {
                let a = rr(&r, 0, 64, 0);
                let b = 34u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924223 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924226 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924229 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924231 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924233 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4017075678u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924238 => {
                let a = rr(&r, 2, 32, 0);
                let b = 6u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924241 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924244 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924246 => {
                let v = rr(&r, 0, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4924250 => {
                let v = rr(&r, 11, 32, 0);
                wr(&mut r, 13, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924253 => {
                let v = rr(&r, 14, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4924257 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924259 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075678u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4924265 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z && (f.s == f.o)) as u64;
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924268 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924270 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075679u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4924276 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.s != f.o) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924279 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924282 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(4)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924285 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924288 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924290 => {
                let v = mr!(
                    &m,
                    18446744073709551464u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    pc
                );
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4924296 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924298 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924300 => {
                let v = (rr(&r, 4, 32, 0) as u32 as i32 as i64) as u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924303 => {
                let v = 18446744073705972458u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924310 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 5, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924314 => {
                let v = 18446744073709551545u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924321 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 3, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924324 => {
                pc = rr(&r, 4, 64, 0);
            }
            4924326 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924328 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924330 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075678u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4924336 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924339 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 4, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924343 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924346 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4294965332u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924353 => {
                let a = rr(&r, 12, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924356 => {
                let a = rr(&r, 12, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924359 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924361 => {
                r[0] = (r[0] as u32 as i32 as i64) as u64;
                pc = pc.wrapping_add(2);
            }
            4924363 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 5, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924367 => {
                let v = 18446744073709551568u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924374 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924377 => {
                let v = mr!(
                    &m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924381 => {
                pc = rr(&r, 2, 64, 0);
            }
            4924384 => {
                let a = rr(&r, 13, 32, 0);
                let b = 15382u64;
                let v = a ^ b;
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924391 => {
                let v = rr(&r, 13, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924394 => {
                let a = rr(&r, 0, 32, 0);
                let b = mr!(
                    &m,
                    18446744073709551488u64.wrapping_add(rr(&r, 6, 64, 0)),
                    4,
                    pc
                );
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924397 => {
                let a = rr(&r, 0, 32, 0);
                let b = 26984u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924402 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924404 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294964918u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924410 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294964918u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924415 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 13, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924418 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924421 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 13, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924425 => {
                let a = rr(&r, 13, 32, 0);
                let b = 2378u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924432 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924435 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4756u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924440 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294944452u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924445 => {
                let a = rr(&r, 13, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924448 => {
                let v = 558268947u64.wrapping_add(rr(&r, 8, 64, 0));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924455 => {
                let v = 3435973837u64;
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4924460 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924464 => {
                let a = rr(&r, 0, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924468 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924471 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924474 => {
                let a = rr(&r, 0, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924476 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 8, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924479 => {
                let a = rr(&r, 0, 32, 0);
                let b = 558268947u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924484 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924488 => {
                let v = 18446744072742471341u64.wrapping_add(rr(&r, 2, 64, 0));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4924494 => {
                let v = 2938661835u64;
                wr(&mut r, 11, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4924500 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924503 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924507 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924511 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924513 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924515 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924517 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924519 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924522 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924525 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924528 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924530 => {
                let a = rr(&r, 0, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924534 => {
                let v = rr(&r, 14, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924537 => {
                let v = mr!(
                    &m,
                    18446744073709551544u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924541 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 14, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924544 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924548 => {
                let v = 558269159u64.wrapping_add(rr(&r, 8, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924555 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924559 => {
                let a = rr(&r, 2, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924563 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924566 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924569 => {
                let a = rr(&r, 2, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924571 => {
                let v = rr(&r, 8, 64, 0);
                wr(&mut r, 10, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924574 => {
                let a = rr(&r, 8, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924577 => {
                let a = rr(&r, 8, 32, 0);
                let b = 558269159u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 8, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924584 => {
                let v = 18446744072533186467u64.wrapping_add(rr(&r, 3, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4924590 => {
                let v = rr(&r, 2, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924593 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924597 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924601 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924603 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924605 => {
                let a = rr(&r, 1, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924607 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924609 => {
                let a = rr(&r, 1, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924612 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924615 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924618 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924620 => {
                let a = rr(&r, 8, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924624 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 14, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924627 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924630 => {
                let v = mr!(
                    &m,
                    18446744073709551480u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924637 => {
                let a = rr(&r, 8, 32, 0);
                let b = 717u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924644 => {
                let a = rr(&r, 1, 32, 0);
                let b = 859801773u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924650 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924653 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924657 => {
                let a = rr(&r, 2, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924661 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924664 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924667 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924669 => {
                let v = mr!(
                    &m,
                    18446744073709551456u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924676 => {
                let a = rr(&r, 5, 32, 0);
                let b = 3274769481u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924682 => {
                let v = rr(&r, 5, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924685 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924689 => {
                let a = rr(&r, 2, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924693 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924695 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924697 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924699 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924701 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924704 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(8)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924707 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924710 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924712 => {
                let a = rr(&r, 1, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924716 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 14, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924719 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924722 => {
                let v = 0u64.wrapping_add(rr(&r, 8, 64, 0).wrapping_mul(8));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(8);
            }
            4924730 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 8, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924733 => {
                let a = rr(&r, 1, 32, 0);
                let b = 3878057869u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924739 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924743 => {
                let a = rr(&r, 4, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924747 => {
                let a = rr(&r, 4, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924750 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924753 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924755 => {
                let v = mr!(
                    &m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4924762 => {
                let a = rr(&r, 5, 32, 0);
                let b = 3506444763u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924768 => {
                let a = rr(&r, 11, 64, 0);
                let b = rr(&r, 5, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 11, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924772 => {
                let a = rr(&r, 11, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 11, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924776 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924778 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 11, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924781 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924783 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 11, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924786 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924789 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(8)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924792 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924795 => {
                let v = mr!(
                    &m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924799 => {
                let v = rr(&r, 11, 16, 0);
                wr(&mut r, 8, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924803 => {
                let a = rr(&r, 13, 32, 0);
                let b = 21346u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924810 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924812 => {
                let a = rr(&r, 1, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924816 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 14, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924819 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924822 => {
                let v = rr(&r, 13, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924825 => {
                let a = rr(&r, 0, 32, 0);
                let b = 21346u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924830 => {
                let v = rr(&r, 0, 16, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924833 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924835 => {
                let a = rr(&r, 0, 32, 0);
                let b = 254u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924840 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 8, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924843 => {
                let a = rr(&r, 1, 32, 0);
                let b = 126u64;
                let v = a & b;
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924846 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(2)));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924849 => {
                let v = rr(&r, 9, 8, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4924853 => {
                let a = rr(&r, 0, 32, 0);
                let b = 3757621128u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924858 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924860 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 9, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924863 => {
                let a = rr(&r, 9, 32, 0);
                let b = 500u64;
                let v = a & b;
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924870 => {
                let a = rr(&r, 9, 32, 0);
                let b = 228u64;
                let v = a ^ b;
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4924877 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 9, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924880 => {
                let v = rr(&r, 3, 8, 8);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924883 => {
                let a = rr(&r, 0, 32, 0);
                let b = 469482925u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924888 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924890 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924892 => {
                let a = rr(&r, 0, 32, 0);
                let b = 16u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924895 => {
                let a = rr(&r, 0, 32, 0);
                let b = 3687693994u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924900 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924902 => {
                let a = rr(&r, 3, 32, 0);
                let b = 7u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924905 => {
                let a = rr(&r, 3, 32, 0);
                let b = 382u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924911 => {
                let a = rr(&r, 3, 32, 0);
                let b = 36u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924914 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924916 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924918 => {
                let a = rr(&r, 0, 32, 0);
                let b = 24u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924921 => {
                let a = rr(&r, 0, 32, 0);
                let b = 254u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4924926 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924928 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924931 => {
                let a = rr(&r, 2, 32, 0);
                let b = 226u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924937 => {
                let a = rr(&r, 2, 32, 0);
                let b = 162u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4924943 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924945 => {
                let a = rr(&r, 4, 32, 0);
                let b = 23u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924948 => {
                let a = rr(&r, 4, 32, 0);
                let b = 110u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924951 => {
                let a = rr(&r, 4, 32, 0);
                let b = 2u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924954 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924956 => {
                let a = rr(&r, 10, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924960 => {
                let a = rr(&r, 10, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924964 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(9);
            }
            4924973 => {
                let a = rr(&r, 5, 8, 0);
                let b = 181u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924977 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4924979 => {
                let a = rr(&r, 2, 8, 0);
                let b = 39u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924982 => {
                let a = rr(&r, 0, 8, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924984 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 2, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4924986 => {
                let a = rr(&r, 5, 8, 0);
                let b = rr(&r, 5, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924989 => {
                let a = rr(&r, 5, 8, 0);
                let b = 78u64;
                let v = a & b;
                wr(&mut r, 5, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4924993 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 5, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4924996 => {
                let v = rr(&r, 13, 64, 0);
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4924999 => {
                let a = rr(&r, 0, 8, 0);
                let b = 217u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925001 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925004 => {
                let a = rr(&r, 2, 8, 0);
                let b = 148u64;
                let v = a & b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925007 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 2, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925009 => {
                let a = rr(&r, 0, 8, 0);
                let b = 74u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925011 => {
                let v = rr(&r, 0, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    v
                );
                pc = pc.wrapping_add(8);
            }
            4925019 => {
                let v = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925023 => {
                let a = rr(&r, 2, 32, 0);
                let b = 30868u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925029 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925032 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294953828u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925037 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294963496u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925042 => {
                let a = rr(&r, 0, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925044 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925046 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294958662u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925052 => {
                let v = rr(&r, 2, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4925056 => {
                let a = rr(&r, 12, 32, 0);
                let b = 18446744073709551606u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925060 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925064 => {
                pc = base.wrapping_add(4922159u64);
            }
            4925072 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925074 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075679u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4925080 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z && (f.s == f.o)) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925083 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925085 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075680u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4925091 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.s != f.o) as u64;
                wr(&mut r, 4, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925095 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 9, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925099 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925101 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925104 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925107 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925110 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925112 => {
                r[0] = (r[0] as u32 as i32 as i64) as u64;
                pc = pc.wrapping_add(2);
            }
            4925114 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 5, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925118 => {
                let v = 18446744073709551563u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925125 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925128 => {
                let v = mr!(
                    &m,
                    18446744073709551512u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925132 => {
                pc = rr(&r, 3, 64, 0);
            }
            4925137 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925140 => {
                let v = 3435973837u64;
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4925145 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925149 => {
                let a = rr(&r, 0, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925153 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925156 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925159 => {
                let a = rr(&r, 10, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925162 => {
                let v = mr!(
                    &m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925169 => {
                let a = rr(&r, 11, 32, 0);
                let b = 3506444763u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925176 => {
                let v = 2938661835u64;
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4925181 => {
                let v = rr(&r, 11, 64, 0);
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925184 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925188 => {
                let a = rr(&r, 0, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925192 => {
                let v = rr(&r, 11, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925195 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925197 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925199 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925201 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925204 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(8)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925207 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925210 => {
                let a = rr(&r, 11, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 11, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925213 => {
                let v = rr(&r, 13, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551440u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4925220 => {
                let v = mr!(
                    &m,
                    18446744073709551480u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925227 => {
                let v = 434891285u64.wrapping_add(
                    rr(&r, 13, 64, 0).wrapping_add(rr(&r, 13, 64, 0).wrapping_mul(2)),
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(8);
            }
            4925235 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925238 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925242 => {
                let a = rr(&r, 2, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925246 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925249 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925252 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925254 => {
                let v = 18446744072533186467u64.wrapping_add(rr(&r, 14, 64, 0));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925261 => {
                let v = rr(&r, 5, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925264 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925268 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925272 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925274 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925276 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925278 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925280 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925283 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925286 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925289 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925291 => {
                let a = rr(&r, 10, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925295 => {
                let v = rr(&r, 8, 64, 0);
                wr(&mut r, 12, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925298 => {
                let v = mr!(
                    &m,
                    18446744073709551544u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925302 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925305 => {
                let a = rr(&r, 0, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925309 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925312 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925315 => {
                let v = 1230705266u64;
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4925320 => {
                let a = rr(&r, 3, 32, 0);
                let b = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 11, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925324 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925326 => {
                let a = rr(&r, 2, 32, 0);
                let b = 8u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925329 => {
                let a = rr(&r, 2, 32, 0);
                let b = 28683305u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925335 => {
                let a = rr(&r, 0, 32, 0);
                let b = 7u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925338 => {
                let a = rr(&r, 0, 32, 0);
                let b = 33156726u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925343 => {
                let a = rr(&r, 0, 32, 0);
                let b = 9479716u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925348 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925350 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(1)));
                wr(&mut r, 10, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925354 => {
                let a = rr(&r, 10, 32, 0);
                let b = 4261611717u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925361 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925365 => {
                let a = rr(&r, 0, 32, 0);
                let b = 3327887021u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925370 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925373 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925377 => {
                let a = rr(&r, 2, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925381 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925383 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925385 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925387 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925389 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925392 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(8)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925395 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925398 => {
                let v = mr!(
                    &m,
                    18446744073709551504u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 15, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925402 => {
                let v = rr(&r, 15, 16, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925406 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925408 => {
                let v = 558268951u64.wrapping_add(rr(&r, 12, 64, 0));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(8);
            }
            4925416 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925420 => {
                let a = rr(&r, 2, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925424 => {
                let a = rr(&r, 2, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925427 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925430 => {
                let a = rr(&r, 2, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925432 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 12, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925435 => {
                let a = rr(&r, 2, 32, 0);
                let b = 558268951u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925441 => {
                let a = rr(&r, 2, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925445 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925448 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925451 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925453 => {
                let a = rr(&r, 2, 32, 0);
                let b = 16u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925456 => {
                let a = rr(&r, 2, 32, 0);
                let b = 207u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925462 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925464 => {
                let a = rr(&r, 13, 32, 0);
                let b = 151u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925471 => {
                let a = rr(&r, 0, 32, 0);
                let b = 3278003019u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925476 => {
                let a = rr(&r, 1, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925480 => {
                let a = rr(&r, 1, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 1, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925484 => {
                let a = rr(&r, 1, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925487 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(4)));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925490 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925492 => {
                let v = mr!(
                    &m,
                    18446744073709551456u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 1, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925499 => {
                let a = rr(&r, 1, 32, 0);
                let b = 3274769481u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925505 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925509 => {
                let a = rr(&r, 4, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925513 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925515 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925517 => {
                let a = rr(&r, 5, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925519 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925521 => {
                let a = rr(&r, 5, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925524 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(8)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925527 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925530 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925532 => {
                let a = rr(&r, 0, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925536 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925539 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925542 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925544 => {
                let a = rr(&r, 4, 32, 0);
                let b = 24u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925547 => {
                let a = rr(&r, 4, 32, 0);
                let b = 163u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925553 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925555 => {
                let a = rr(&r, 3, 32, 0);
                let b = 15u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925558 => {
                let a = rr(&r, 3, 32, 0);
                let b = 21800u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925564 => {
                let a = rr(&r, 3, 32, 0);
                let b = 32u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925567 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925569 => {
                let a = rr(&r, 0, 32, 0);
                let b = 23u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925572 => {
                let a = rr(&r, 0, 32, 0);
                let b = 212u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925577 => {
                let a = rr(&r, 0, 32, 0);
                let b = 144u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925582 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925584 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925587 => {
                let a = rr(&r, 2, 32, 0);
                let b = 254u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925593 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925595 => {
                let a = rr(&r, 10, 32, 0);
                let b = 126u64;
                let v = a & b;
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925599 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925603 => {
                let a = rr(&r, 12, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925607 => {
                let a = rr(&r, 12, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925611 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 12, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(9);
            }
            4925620 => {
                let a = rr(&r, 0, 8, 0);
                let b = 152u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925622 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925624 => {
                let a = rr(&r, 3, 8, 0);
                let b = 97u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925627 => {
                let a = rr(&r, 2, 8, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925630 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 3, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925632 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925634 => {
                let a = rr(&r, 0, 8, 0);
                let b = 194u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925636 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925638 => {
                let a = rr(&r, 2, 8, 0);
                let b = 159u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925641 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925644 => {
                let a = rr(&r, 0, 8, 0);
                let b = 148u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925646 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925648 => {
                let a = rr(&r, 2, 8, 0);
                let b = 74u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925651 => {
                let v = rr(&r, 2, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 12, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    v
                );
                pc = pc.wrapping_add(8);
            }
            4925659 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 14, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925663 => {
                let v = mr!(
                    &m,
                    18446744073709551488u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925667 => {
                let a = rr(&r, 14, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925670 => {
                let a = rr(&r, 14, 32, 0);
                let b = 4294940312u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 14, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925677 => {
                let v = mr!(
                    &m,
                    18446744073709551440u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925684 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4294952139u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925690 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925693 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925696 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294944452u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925701 => {
                let a = rr(&r, 0, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925703 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(1)));
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925706 => {
                let a = rr(&r, 5, 32, 0);
                let b = 21347u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925712 => {
                let v = rr(&r, 15, 64, 0);
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925715 => {
                let a = rr(&r, 9, 32, 0);
                let b = 18446744073709551611u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925719 => {
                let v = rr(&r, 9, 32, 0);
                wr(&mut r, 12, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925722 => {
                let v = rr(&r, 14, 64, 0);
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925725 => {
                pc = base.wrapping_add(4922159u64);
            }
            4925744 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925746 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925748 => {
                let a = rr(&r, 2, 32, 0) & mask(32);
                let b = 4017075680u64 & mask(32);
                let v = a.wrapping_sub(b) & mask(32);
                f = F {
                    c: a < b,
                    z: a == b,
                    s: v & (1u64 << 31) != 0,
                    o: ((a ^ b) & (a ^ v) & (1u64 << 31)) != 0,
                    valid: true,
                };
                pc = pc.wrapping_add(6);
            }
            4925754 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (!f.z) as u64;
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925757 => {
                if !f.valid {
                    return Err(Error::InvalidMaterialProfile("native AAC seed-stage flags"));
                }
                let v = (f.z) as u64;
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925760 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925763 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(4)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925766 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294965343u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925773 => {
                let a = rr(&r, 12, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925776 => {
                let a = rr(&r, 12, 32, 0);
                let b = rr(&r, 9, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925779 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925782 => {
                let v = (rr(&r, 9, 32, 0) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925785 => {
                let v = (mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 5, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                ) as u32 as i32 as i64) as u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925789 => {
                let v = 18446744073709551564u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925796 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 0, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925799 => {
                pc = rr(&r, 2, 64, 0);
            }
            4925804 => {
                let v = mr!(
                    &m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925808 => {
                let a = rr(&r, 9, 32, 0);
                let b = 30868u64;
                let v = a ^ b;
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925815 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 9, 64, 0).wrapping_add(rr(&r, 15, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925819 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 15, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925822 => {
                let a = rr(&r, 9, 32, 0);
                let b = 4294938001u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4925829 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925831 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294908706u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925836 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294963496u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925841 => {
                let a = rr(&r, 9, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925844 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925847 => {
                let v = 3435973837u64;
                wr(&mut r, 11, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4925853 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925857 => {
                let a = rr(&r, 0, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925861 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925864 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(4)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925867 => {
                let a = rr(&r, 10, 32, 0);
                let b = rr(&r, 0, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925870 => {
                let v = rr(&r, 10, 32, 0);
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925873 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1734949869u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925878 => {
                let a = rr(&r, 10, 32, 0);
                let b = 13u64;
                let v = a & b;
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925882 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 0, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925886 => {
                let a = rr(&r, 0, 32, 0);
                let b = 2560017427u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4925891 => {
                let v = mr!(
                    &m,
                    18446744073709551472u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4925898 => {
                let a = rr(&r, 5, 32, 0);
                let b = 3506444763u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4925904 => {
                let v = 2938661835u64;
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4925909 => {
                let v = rr(&r, 5, 64, 0);
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925912 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925916 => {
                let a = rr(&r, 2, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925920 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925922 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925924 => {
                let a = rr(&r, 3, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925926 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925928 => {
                let a = rr(&r, 3, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925931 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(8)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925934 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925937 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925939 => {
                let v = mr!(
                    &m,
                    18446744073709551560u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 2, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925943 => {
                let v = 18446744072742471341u64.wrapping_add(rr(&r, 2, 64, 0));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(6);
            }
            4925949 => {
                let v = rr(&r, 1, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925952 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925956 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925960 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4925962 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925964 => {
                let a = rr(&r, 2, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925966 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925968 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925971 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925974 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925977 => {
                let a = rr(&r, 0, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4925981 => {
                let v = rr(&r, 8, 64, 0);
                wr(&mut r, 10, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4925984 => {
                let v = mr!(
                    &m,
                    18446744073709551544u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 8, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4925988 => {
                let a = rr(&r, 0, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4925991 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4925993 => {
                let v = 1230705266u64;
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(5);
            }
            4925998 => {
                let a = rr(&r, 2, 32, 0);
                let b = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926001 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 0, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926004 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926006 => {
                let a = rr(&r, 3, 32, 0);
                let b = 8u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926009 => {
                let a = rr(&r, 3, 32, 0);
                let b = 3891652339u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926015 => {
                let a = rr(&r, 0, 32, 0);
                let b = 7u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926018 => {
                let a = rr(&r, 0, 32, 0);
                let b = 24738754u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4926023 => {
                let a = rr(&r, 0, 32, 0);
                let b = 1061376u64;
                let v = a ^ b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4926028 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926030 => {
                let a = rr(&r, 0, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926032 => {
                let a = rr(&r, 0, 32, 0);
                let b = 407061023u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4926037 => {
                let v = mr!(
                    &m,
                    18446744073709551480u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926044 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926046 => {
                let a = rr(&r, 2, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926049 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926051 => {
                let a = rr(&r, 2, 32, 0);
                let b = 3896039880u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926057 => {
                let v = rr(&r, 2, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926060 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926064 => {
                let a = rr(&r, 3, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926068 => {
                let a = rr(&r, 3, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926071 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926074 => {
                let a = rr(&r, 2, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926076 => {
                let v = mr!(
                    &m,
                    18446744073709551456u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 5, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926083 => {
                let a = rr(&r, 5, 32, 0);
                let b = 3274769481u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926089 => {
                let v = rr(&r, 5, 64, 0);
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926092 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 4, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926096 => {
                let a = rr(&r, 3, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926100 => {
                let v = rr(&r, 5, 32, 0);
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926102 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926104 => {
                let a = rr(&r, 1, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926106 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926108 => {
                let a = rr(&r, 1, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926111 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(8)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926114 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 1, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(2)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926117 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926119 => {
                let a = rr(&r, 2, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926123 => {
                let a = rr(&r, 2, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926126 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 2, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926129 => {
                let v = 558269045u64.wrapping_add(rr(&r, 10, 64, 0));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926136 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 11, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926140 => {
                let v = 18446744072533186467u64.wrapping_add(rr(&r, 14, 64, 0));
                wr(&mut r, 1, 32, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926147 => {
                let a = rr(&r, 4, 64, 0);
                let b = rr(&r, 1, 64, 0);
                let v = a.wrapping_mul(b);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926151 => {
                let a = rr(&r, 4, 64, 0);
                let b = 32u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 4, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926155 => {
                let v = rr(&r, 1, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926157 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926159 => {
                let a = rr(&r, 5, 32, 0);
                let b = 1u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926161 => {
                let a = rr(&r, 5, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926163 => {
                let a = rr(&r, 5, 32, 0);
                let b = 4u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926166 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 5, 64, 0).wrapping_mul(8)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926169 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926172 => {
                let a = rr(&r, 9, 32, 0);
                let b = 30868u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 9, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4926179 => {
                let a = rr(&r, 3, 64, 0);
                let b = 36u64;
                let v = a.wrapping_shr((b & 63) as u32);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926183 => {
                let a = rr(&r, 3, 32, 0);
                let b = 2u64;
                let v = a.wrapping_shl((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926186 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 3, 64, 0).wrapping_add(rr(&r, 3, 64, 0).wrapping_mul(4)));
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926189 => {
                let a = rr(&r, 3, 32, 0);
                let v = 0u64.wrapping_sub(a);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926191 => {
                let a = rr(&r, 3, 32, 0);
                let b = rr(&r, 10, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926194 => {
                let a = rr(&r, 3, 32, 0);
                let b = 558269045u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926200 => {
                let a = rr(&r, 1, 32, 0);
                let b = rr(&r, 4, 32, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 1, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926202 => {
                let a = rr(&r, 3, 64, 0);
                let b = 76u64;
                let v = a.wrapping_mul(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926206 => {
                let a = rr(&r, 3, 64, 0);
                let b = rr(&r, 8, 64, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 3, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926209 => {
                let v = mr!(
                    &m,
                    0u64.wrapping_add(
                        rr(&r, 3, 64, 0).wrapping_add(rr(&r, 1, 64, 0).wrapping_mul(4))
                    ),
                    4,
                    pc
                );
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926212 => {
                let v = rr(&r, 9, 64, 0);
                mw!(
                    &mut m,
                    18446744073709551536u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(4);
            }
            4926216 => {
                let v = rr(&r, 9, 32, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926219 => {
                let a = rr(&r, 4, 32, 0);
                let b = 30868u64;
                let v = a ^ b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926225 => {
                let v = rr(&r, 4, 16, 0);
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926228 => {
                let v = rr(&r, 4, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926230 => {
                let a = rr(&r, 5, 32, 0);
                let b = 181u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926236 => {
                let a = rr(&r, 4, 32, 0);
                let b = 53u64;
                let v = a & b;
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926239 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 5, 64, 0).wrapping_add(rr(&r, 4, 64, 0).wrapping_mul(2)));
                wr(&mut r, 4, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926242 => {
                let v = rr(&r, 2, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926244 => {
                let a = rr(&r, 5, 32, 0);
                let b = 16u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926247 => {
                let a = rr(&r, 5, 32, 0);
                let b = 227u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926253 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926255 => {
                let v = rr(&r, 3, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926257 => {
                let a = rr(&r, 5, 32, 0);
                let b = 24u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926260 => {
                let a = rr(&r, 5, 32, 0);
                let b = 183u64;
                let v = a ^ b;
                wr(&mut r, 5, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926266 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 5, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926268 => {
                let a = rr(&r, 2, 32, 0);
                let b = 15u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926271 => {
                let a = rr(&r, 2, 32, 0);
                let b = 118640u64;
                let v = a & b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926277 => {
                let a = rr(&r, 2, 32, 0);
                let b = 48u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926280 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926282 => {
                let a = rr(&r, 3, 32, 0);
                let b = 23u64;
                let v = a.wrapping_shr((b & 31) as u32);
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926285 => {
                let a = rr(&r, 3, 32, 0);
                let b = 252u64;
                let v = a & b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926291 => {
                let a = rr(&r, 3, 32, 0);
                let b = 144u64;
                let v = a ^ b;
                wr(&mut r, 3, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926297 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926299 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926301 => {
                let a = rr(&r, 2, 32, 0);
                let b = 183u64;
                let v = a ^ b;
                wr(&mut r, 2, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4926307 => {
                let a = rr(&r, 4, 32, 0);
                let b = rr(&r, 2, 32, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 4, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926309 => {
                let a = rr(&r, 0, 32, 0);
                let b = 55u64;
                let v = a & b;
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926312 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 4, 64, 0).wrapping_add(rr(&r, 0, 64, 0).wrapping_mul(2)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926315 => {
                let a = rr(&r, 10, 32, 0);
                let b = 2u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926319 => {
                let a = rr(&r, 10, 32, 0);
                let b = 15u64;
                let v = a & b;
                wr(&mut r, 10, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926323 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    pc
                );
                wr(&mut r, 2, 32, 0, v);
                pc = pc.wrapping_add(9);
            }
            4926332 => {
                let a = rr(&r, 0, 8, 0);
                let b = 222u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926334 => {
                let v = rr(&r, 0, 32, 0);
                wr(&mut r, 3, 32, 0, v);
                pc = pc.wrapping_add(2);
            }
            4926336 => {
                let a = rr(&r, 3, 8, 0);
                let b = 220u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926339 => {
                let a = rr(&r, 2, 8, 0);
                let b = 74u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926342 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 3, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926344 => {
                let a = rr(&r, 0, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926346 => {
                let a = rr(&r, 0, 8, 0);
                let b = 184u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926348 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926350 => {
                let a = rr(&r, 2, 8, 0);
                let b = 36u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926353 => {
                let v = 0u64
                    .wrapping_add(rr(&r, 2, 64, 0).wrapping_add(rr(&r, 2, 64, 0).wrapping_mul(1)));
                wr(&mut r, 0, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926356 => {
                let a = rr(&r, 0, 8, 0);
                let b = 148u64;
                let v = a & b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926358 => {
                let a = rr(&r, 2, 8, 0);
                let b = rr(&r, 0, 8, 0);
                let v = a.wrapping_sub(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4926360 => {
                let a = rr(&r, 2, 8, 0);
                let b = 74u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926363 => {
                let v = rr(&r, 2, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(
                        rr(&r, 6, 64, 0).wrapping_add(rr(&r, 10, 64, 0).wrapping_mul(1))
                    ),
                    1,
                    v
                );
                pc = pc.wrapping_add(8);
            }
            4926371 => {
                let a = rr(&r, 12, 32, 0);
                let b = 18446744073709551607u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 12, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4926375 => {
                let v = mr!(
                    &m,
                    18446744073709551528u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 3, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4926379 => {
                let a = rr(&r, 13, 32, 0);
                let b = rr(&r, 3, 32, 0);
                let v = a ^ b;
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4926382 => {
                let a = rr(&r, 13, 32, 0);
                let b = 9806u64;
                let v = a ^ b;
                wr(&mut r, 13, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4926389 => {
                let v = mr!(
                    &m,
                    18446744073709551488u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4926393 => {
                let a = rr(&r, 0, 32, 0);
                let b = 4294959749u64;
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 32, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(5);
            }
            4926398 => {
                let v = rr(&r, 13, 32, 0);
                wr(&mut r, 5, 32, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926401 => {
                let v = rr(&r, 0, 64, 0);
                wr(&mut r, 11, 64, 0, v);
                pc = pc.wrapping_add(3);
            }
            4926404 => {
                let v = mr!(
                    &m,
                    18446744073709551552u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 9, 64, 0, v);
                pc = pc.wrapping_add(4);
            }
            4926408 => {
                pc = base.wrapping_add(4922163u64);
            }
            4926920 => {
                let v = 18446744073709550096u64;
                wr(&mut r, 0, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926927 => {
                let a = rr(&r, 0, 64, 0);
                let b = mr!(
                    &m,
                    18446744073709548776u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                let v = a.wrapping_add(b);
                wr(&mut r, 0, 64, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4926934 => {
                let v = mr!(
                    &m,
                    18446744073709551448u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    pc
                );
                wr(&mut r, 4, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926941 => {
                let v = 18446744073705969820u64.wrapping_add(pc.wrapping_add(7));
                wr(&mut r, 13, 64, 0, v);
                pc = pc.wrapping_add(7);
            }
            4926948 => {
                pc = base.wrapping_add(4955184u64);
            }
            4955184 => {
                let v = rr(&r, 0, 64, 0);
                mw!(
                    &mut m,
                    18446744073709548776u64.wrapping_add(rr(&r, 6, 64, 0)),
                    8,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955191 => {
                let v = mr!(
                    &m,
                    18446744073709549734u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 2, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955197 => {
                let v = mr!(
                    &m,
                    18446744073709549741u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 8, 8, 0, v);
                pc = pc.wrapping_add(7);
            }
            4955204 => {
                let v = mr!(&m, 7u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 10, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4955208 => {
                let v = mr!(&m, 11u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 11, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4955212 => {
                let a = rr(&r, 2, 8, 0);
                let b = mr!(&m, 6u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955215 => {
                let a = rr(&r, 2, 8, 0);
                let b = 37u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955218 => {
                let v = rr(&r, 2, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549734u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955224 => {
                let v = mr!(
                    &m,
                    18446744073709549742u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 12, 8, 0, v);
                pc = pc.wrapping_add(7);
            }
            4955231 => {
                let v = mr!(&m, 5u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 5, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4955235 => {
                let v = mr!(&m, 8u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 9, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4955239 => {
                let v = mr!(
                    &m,
                    18446744073709549737u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 2, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955245 => {
                let v = mr!(
                    &m,
                    18446744073709549729u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 1, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955251 => {
                let v = mr!(
                    &m,
                    18446744073709549731u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955257 => {
                let v = mr!(&m, 10u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 15, 8, 0, v);
                pc = pc.wrapping_add(4);
            }
            4955261 => {
                let v = mr!(
                    &m,
                    18446744073709549732u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 3, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955267 => {
                let a = rr(&r, 1, 8, 0);
                let b = mr!(&m, 1u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955270 => {
                let a = rr(&r, 1, 8, 0);
                let b = 18u64;
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955273 => {
                let v = rr(&r, 1, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549729u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955279 => {
                let a = rr(&r, 2, 8, 0);
                let b = mr!(&m, 9u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955282 => {
                let a = rr(&r, 2, 8, 0);
                let b = 162u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955285 => {
                let v = rr(&r, 2, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549737u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955291 => {
                let a = rr(&r, 0, 8, 0);
                let b = mr!(&m, 3u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955294 => {
                let a = rr(&r, 0, 8, 0);
                let b = 240u64;
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4955296 => {
                let v = rr(&r, 0, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549731u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955302 => {
                let v = mr!(
                    &m,
                    18446744073709549740u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955308 => {
                let v = mr!(
                    &m,
                    18446744073709549728u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 1, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955314 => {
                let v = mr!(
                    &m,
                    18446744073709549730u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                wr(&mut r, 2, 8, 0, v);
                pc = pc.wrapping_add(6);
            }
            4955320 => {
                let a = rr(&r, 1, 8, 0);
                let b = mr!(&m, 0u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4955322 => {
                let a = rr(&r, 1, 8, 0);
                let b = 253u64;
                let v = a ^ b;
                wr(&mut r, 1, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955325 => {
                let v = rr(&r, 1, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549728u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955331 => {
                let a = rr(&r, 11, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549739u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 11, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4955338 => {
                let a = rr(&r, 11, 8, 0);
                let b = 176u64;
                let v = a ^ b;
                wr(&mut r, 11, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955342 => {
                let v = rr(&r, 11, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549739u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955349 => {
                let a = rr(&r, 3, 8, 0);
                let b = mr!(&m, 4u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955352 => {
                let a = rr(&r, 3, 8, 0);
                let b = 155u64;
                let v = a ^ b;
                wr(&mut r, 3, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955355 => {
                let v = rr(&r, 3, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549732u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955361 => {
                let a = rr(&r, 15, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549738u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 15, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4955368 => {
                let a = rr(&r, 15, 8, 0);
                let b = 138u64;
                let v = a ^ b;
                wr(&mut r, 15, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955372 => {
                let v = rr(&r, 15, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549738u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955379 => {
                let a = rr(&r, 10, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549735u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 10, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4955386 => {
                let a = rr(&r, 10, 8, 0);
                let b = 41u64;
                let v = a ^ b;
                wr(&mut r, 10, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955390 => {
                let v = rr(&r, 10, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549735u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955397 => {
                let a = rr(&r, 0, 8, 0);
                let b = mr!(&m, 12u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955400 => {
                let a = rr(&r, 0, 8, 0);
                let b = 110u64;
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            4955402 => {
                let v = rr(&r, 0, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549740u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955408 => {
                let a = rr(&r, 9, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549736u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 9, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4955415 => {
                let a = rr(&r, 9, 8, 0);
                let b = 208u64;
                let v = a ^ b;
                wr(&mut r, 9, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955419 => {
                let v = rr(&r, 9, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549736u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955426 => {
                let a = rr(&r, 8, 8, 0);
                let b = mr!(&m, 13u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 8, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955430 => {
                let a = rr(&r, 8, 8, 0);
                let b = 122u64;
                let v = a ^ b;
                wr(&mut r, 8, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955434 => {
                let v = rr(&r, 8, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549741u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955441 => {
                let a = rr(&r, 2, 8, 0);
                let b = mr!(&m, 2u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955444 => {
                let a = rr(&r, 2, 8, 0);
                let b = 54u64;
                let v = a ^ b;
                wr(&mut r, 2, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(3);
            }
            4955447 => {
                let v = rr(&r, 2, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549730u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(6);
            }
            4955453 => {
                let a = rr(&r, 5, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549733u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 5, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(7);
            }
            4955460 => {
                let a = rr(&r, 5, 8, 0);
                let v = !a;
                wr(&mut r, 5, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4955463 => {
                let v = rr(&r, 5, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549733u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955470 => {
                let a = rr(&r, 12, 8, 0);
                let b = mr!(&m, 14u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                let v = a ^ b;
                wr(&mut r, 12, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955474 => {
                let a = rr(&r, 12, 8, 0);
                let b = 245u64;
                let v = a ^ b;
                wr(&mut r, 12, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(4);
            }
            4955478 => {
                let v = rr(&r, 12, 8, 0);
                mw!(
                    &mut m,
                    18446744073709549742u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    v
                );
                pc = pc.wrapping_add(7);
            }
            4955485 => {
                let v = mr!(&m, 15u64.wrapping_add(rr(&r, 4, 64, 0)), 1, pc);
                wr(&mut r, 0, 8, 0, v);
                pc = pc.wrapping_add(3);
            }
            4955488 => {
                let a = rr(&r, 0, 8, 0);
                let b = mr!(
                    &m,
                    18446744073709549743u64.wrapping_add(rr(&r, 6, 64, 0)),
                    1,
                    pc
                );
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(6);
            }
            4955494 => {
                let a = rr(&r, 0, 8, 0);
                let b = 62u64;
                let v = a ^ b;
                wr(&mut r, 0, 8, 0, v);
                f.valid = false;
                pc = pc.wrapping_add(2);
            }
            _ => {
                return Err(Error::InvalidMaterialProfile(
                    "native AAC seed-stage branch",
                ))
            }
        }
    }
    // The preceding dispatch leaves the final byte in AL. The first
    // instruction at 0x4b9d68 commits it to the sixteenth seed slot.
    write_mem(&mut m, FRAME - 0x751, 1, rr(&r, 0, 8, 0))?;
    let mut seed = [0; 16];
    for (i, byte) in seed.iter_mut().enumerate() {
        *byte = (read_mem(&m, FRAME - 0x760 + i as u64, 1)? as u8) ^ 0x4a;
    }
    Ok(seed)
}
