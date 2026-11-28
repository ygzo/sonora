// Generated bounded scalar lift. Unknown reads, targets and exhausted fuel reject.
// Algorithm constants only; no account values, captured memory or native calls.
// Control seed derives from immutable loop/exit targets and proved counter algebra.
#![allow(dead_code, unused_parens)]
const FRAME: u64 = 1u64 << 40;
const KEY: u64 = 2u64 << 40;
fn mask(n: u32) -> u64 {
    if n == 64 {
        u64::MAX
    } else {
        (1u64 << n) - 1
    }
}
struct State {
    r: [u64; 16],
    known: [u64; 16],
    mem: [u8; 0x700],
    valid: [bool; 0x700],
    cf: Option<bool>,
    zf: Option<bool>,
}
impl State {
    fn read(&self, i: usize, n: u32, s: u32) -> Option<u64> {
        let m = mask(n) << s;
        if self.known[i] & m != m {
            return None;
        }
        Some((self.r[i] >> s) & mask(n))
    }
    fn write(&mut self, i: usize, n: u32, s: u32, v: u64) {
        if n == 32 {
            self.r[i] = v & mask(32);
            self.known[i] = u64::MAX;
        } else {
            let m = mask(n) << s;
            self.r[i] = (self.r[i] & !m) | ((v << s) & m);
            self.known[i] |= m;
        }
    }
    fn load<const N: usize>(&self, a: u64, n: usize, key: &[u8; N]) -> Option<u64> {
        let mut out = 0u64;
        for j in 0..n {
            let p = a.checked_add(j as u64)?;
            let b = if (KEY..KEY + N as u64).contains(&p) {
                key[(p - KEY) as usize]
            } else if (FRAME - 0x700..FRAME).contains(&p) {
                let k = (p - (FRAME - 0x700)) as usize;
                if !self.valid[k] {
                    return None;
                }
                self.mem[k]
            } else {
                immutable(p)?
            };
            out |= u64::from(b) << (8 * j);
        }
        Some(out)
    }
    fn store(&mut self, a: u64, n: usize, v: u64) -> Option<()> {
        if a < FRAME - 0x700 || a.checked_add(n as u64)? > FRAME {
            return None;
        }
        for j in 0..n {
            let k = (a - (FRAME - 0x700)) as usize + j;
            self.mem[k] = (v >> (8 * j)) as u8;
            self.valid[k] = true;
        }
        Some(())
    }
    fn arith(&mut self, a: u64, b: u64, n: u32, sub: bool, carry: bool) -> u64 {
        let a = a & mask(n);
        let b = b & mask(n);
        let c = u128::from(carry);
        let v = if sub {
            self.cf = Some((a as u128) < b as u128 + c);
            a.wrapping_sub(b).wrapping_sub(c as u64)
        } else {
            let v = a as u128 + b as u128 + c;
            self.cf = Some(v > mask(n) as u128);
            v as u64
        } & mask(n);
        self.zf = Some(v == 0);
        v
    }
    fn logic(&mut self, v: u64, n: u32) -> u64 {
        let v = v & mask(n);
        self.cf = Some(false);
        self.zf = Some(v == 0);
        v
    }
}

fn immutable(a: u64) -> Option<u8> {
    Some(match a {
        23588 => 103,
        23589 => 1,
        23590 => 0,
        23591 => 0,
        23592 => 96,
        23593 => 0,
        23594 => 0,
        23595 => 0,
        23596 => 0,
        23597 => 0,
        23598 => 0,
        23599 => 0,
        23600 => 62,
        23601 => 0,
        23602 => 0,
        23603 => 0,
        23604 => 172,
        23605 => 13,
        23606 => 0,
        23607 => 0,
        23608 => 62,
        23609 => 9,
        23610 => 0,
        23611 => 0,
        23952 => 194,
        23953 => 246,
        23954 => 255,
        23955 => 255,
        _ => return None,
    })
}
pub(super) fn derive<const N: usize>(key: &[u8; N]) -> Option<([u32; 4], [u8; 5])> {
    let fuel = match N {
        16 => 15000,
        144 => 160000,
        _ => return None,
    };
    let mut s = State {
        r: [0; 16],
        known: [0; 16],
        mem: [0; 0x700],
        valid: [false; 0x700],
        cf: None,
        zf: None,
    };
    s.write(1, 32, 0, 1244);
    s.write(6, 64, 0, FRAME);
    s.write(8, 64, 0, KEY);
    s.store(
        FRAME - 0x650,
        8,
        (N as u32).wrapping_sub(0x87cd_b53b) as u64,
    )?;
    let mut pc = 927464u64;
    for _ in 0..fuel {
        match pc {
            927464 => {
                let v = s.load((2u64).wrapping_add(s.read(8, 64, 0)?), 1, key)?;
                s.write(14, 32, 0, v);
                pc = 927469;
            }
            927469 => {
                let a = s.read(14, 32, 0)?;
                let b = 3202587859u64;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 927476;
            }
            927476 => {
                let v = ((s.read(1, 32, 0)?) as u32 as i32 as i64) as u64;
                s.write(2, 64, 0, v);
                pc = 927479;
            }
            927479 => {
                let a = s.read(1, 32, 0)?;
                let b = 18446744073709551614u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 927482;
            }
            927482 => {
                let v = (18446744073708642751u64).wrapping_add(927489u64);
                s.write(5, 64, 0, v);
                pc = 927489;
            }
            927489 => {
                let v = ((s.load(
                    ((0u64).wrapping_add(s.read(5, 64, 0)?))
                        .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(4)),
                    4,
                    key,
                )?) as u32 as i32 as i64) as u64;
                s.write(2, 64, 0, v);
                pc = 927493;
            }
            927493 => {
                let v = (18446744073709551573u64).wrapping_add(927500u64);
                s.write(3, 64, 0, v);
                pc = 927500;
            }
            927500 => {
                let a = s.read(3, 64, 0)?;
                let b = s.read(2, 64, 0)?;
                let carry = false;
                let v = s.arith(a, b, 64, false, carry);
                s.write(3, 64, 0, v);
                pc = 927503;
            }
            927503 => {
                let v = 3267749414u64;
                s.write(0, 32, 0, v);
                pc = 927508;
            }
            927508 => {
                let v = 1070272237u64;
                s.write(2, 32, 0, v);
                pc = 927513;
            }
            927513 => {
                let v = s.read(5, 64, 0)?;
                s.write(9, 64, 0, v);
                pc = 927516;
            }
            927516 => {
                pc = s.read(3, 64, 0)?;
                continue;
            }
            927519 => {
                let v = s.read(1, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 927521;
            }
            927521 => {
                let v = (18446744072639279379u64).wrapping_add(s.read(2, 64, 0)?);
                s.write(4, 32, 0, v);
                pc = 927527;
            }
            927527 => {
                let v = s.load(
                    ((0u64).wrapping_add(s.read(8, 64, 0)?))
                        .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1)),
                    1,
                    key,
                )?;
                s.write(4, 32, 0, v);
                pc = 927532;
            }
            927532 => {
                let a = s.read(0, 32, 0)?;
                let b = 825939661u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 927537;
            }
            927537 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 927539;
            }
            927539 => {
                let v = s.read(14, 64, 0)?;
                s.write(5, 64, 0, v);
                pc = 927542;
            }
            927542 => {
                let a = s.read(5, 32, 0)?;
                let b = 964977667u64;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 927548;
            }
            927548 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(1));
                s.write(4, 32, 0, v);
                pc = 927551;
            }
            927551 => {
                let a = s.read(4, 32, 0)?;
                let b = 2u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 927554;
            }
            927554 => {
                let a = s.read(4, 32, 0)?;
                let b = 1929955334u64;
                let v = s.logic(a & b, 32);
                s.write(4, 32, 0, v);
                pc = 927560;
            }
            927560 => {
                let a = s.read(4, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(4, 32, 0, v);
                pc = 927562;
            }
            927562 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(5, 32, 0, v);
                pc = 927565;
            }
            927565 => {
                let a = s.read(5, 32, 0)?;
                let b = 964977668u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 927571;
            }
            927571 => {
                let a = s.read(0, 32, 0)?;
                let b = 1039643364u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 927576;
            }
            927576 => {
                let v = s.read(5, 64, 0)?;
                s.write(14, 64, 0, v);
                pc = 927579;
            }
            927579 => {
                let v = s.read(5, 32, 0)?;
                s.write(4, 32, 0, v);
                pc = 927581;
            }
            927581 => {
                let a = s.read(4, 32, 0)?;
                let b = 1u64;
                let v = s.logic(a & b, 32);
                s.write(4, 32, 0, v);
                pc = 927584;
            }
            927584 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(1, 32, 0, v);
                pc = 927586;
            }
            927586 => {
                let a = s.read(2, 32, 0)?;
                let b = 1u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 927589;
            }
            927589 => {
                let a = s.read(4, 32, 0)?;
                let b = 1u64;
                let carry = false;
                let _ = s.arith(a, b, 32, true, carry);
                pc = 927592;
            }
            927592 => {
                let a = s.read(3, 32, 0)?;
                let b = 0u64;
                let carry = s.cf?;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 927595;
            }
            927595 => {
                let v = ((s.read(3, 32, 0)?) as u32 as i32 as i64) as u64;
                s.write(3, 64, 0, v);
                pc = 927598;
            }
            927598 => {
                let v = ((s.load(
                    ((0u64).wrapping_add(s.read(9, 64, 0)?))
                        .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(4)),
                    4,
                    key,
                )?) as u32 as i32 as i64) as u64;
                s.write(3, 64, 0, v);
                pc = 927602;
            }
            927602 => {
                let v = (18446744073709551526u64).wrapping_add(927609u64);
                s.write(4, 64, 0, v);
                pc = 927609;
            }
            927609 => {
                let a = s.read(4, 64, 0)?;
                let b = s.read(3, 64, 0)?;
                let carry = false;
                let v = s.arith(a, b, 64, false, carry);
                s.write(4, 64, 0, v);
                pc = 927612;
            }
            927612 => {
                pc = s.read(4, 64, 0)?;
                continue;
            }
            927615 => {
                let v = s.load(
                    (18446744073709550000u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 927622;
            }
            927622 => {
                let a = s.read(2, 32, 0)?;
                let b = 3270340336u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 927628;
            }
            927628 => {
                let v = s.read(2, 32, 0)?;
                s.store(
                    (18446744073709551288u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 927634;
            }
            927634 => {
                let v = ((s.read(1, 32, 0)?) as u32 as i32 as i64) as u64;
                s.write(2, 64, 0, v);
                pc = 927637;
            }
            927637 => {
                let a = s.read(1, 32, 0)?;
                let b = 4u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 927640;
            }
            927640 => {
                let v = s.read(1, 64, 0)?;
                s.store(
                    (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927647;
            }
            927647 => {
                let v = ((s.load(
                    ((0u64).wrapping_add(s.read(9, 64, 0)?))
                        .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(4)),
                    4,
                    key,
                )?) as u32 as i32 as i64) as u64;
                s.write(3, 64, 0, v);
                pc = 927651;
            }
            927651 => {
                let v = (18446744073709551573u64).wrapping_add(927658u64);
                s.write(2, 64, 0, v);
                pc = 927658;
            }
            927658 => {
                let a = s.read(2, 64, 0)?;
                let b = s.read(3, 64, 0)?;
                let carry = false;
                let v = s.arith(a, b, 64, false, carry);
                s.write(2, 64, 0, v);
                pc = 927661;
            }
            927661 => {
                let v = 211337613u64;
                s.write(3, 32, 0, v);
                pc = 927666;
            }
            927666 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927673;
            }
            927673 => {
                let v = 3882700689u64;
                s.write(15, 32, 0, v);
                pc = 927679;
            }
            927679 => {
                let v = 3187053771u64;
                s.write(3, 32, 0, v);
                pc = 927684;
            }
            927684 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927691;
            }
            927691 => {
                let v = 802006071u64;
                s.write(3, 32, 0, v);
                pc = 927696;
            }
            927696 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927703;
            }
            927703 => {
                let v = 1346276914u64;
                s.write(3, 32, 0, v);
                pc = 927708;
            }
            927708 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927715;
            }
            927715 => {
                let v = 3738317994u64;
                s.write(10, 32, 0, v);
                pc = 927721;
            }
            927721 => {
                let v = 2807765754u64;
                s.write(3, 32, 0, v);
                pc = 927726;
            }
            927726 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927730;
            }
            927730 => {
                let v = 1869746633u64;
                s.write(3, 32, 0, v);
                pc = 927735;
            }
            927735 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927742;
            }
            927742 => {
                let v = 1923887193u64;
                s.write(3, 32, 0, v);
                pc = 927747;
            }
            927747 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927754;
            }
            927754 => {
                let v = 4130723604u64;
                s.write(3, 32, 0, v);
                pc = 927759;
            }
            927759 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927763;
            }
            927763 => {
                let v = 2787570304u64;
                s.write(3, 32, 0, v);
                pc = 927768;
            }
            927768 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927775;
            }
            927775 => {
                let v = 3970081810u64;
                s.write(3, 32, 0, v);
                pc = 927780;
            }
            927780 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927784;
            }
            927784 => {
                let v = 569265534u64;
                s.write(3, 32, 0, v);
                pc = 927789;
            }
            927789 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927793;
            }
            927793 => {
                let v = 953723996u64;
                s.write(3, 32, 0, v);
                pc = 927798;
            }
            927798 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927805;
            }
            927805 => {
                let v = 3574942815u64;
                s.write(3, 32, 0, v);
                pc = 927810;
            }
            927810 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927817;
            }
            927817 => {
                let v = 3289534286u64;
                s.write(3, 32, 0, v);
                pc = 927822;
            }
            927822 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927829;
            }
            927829 => {
                let v = 2731506583u64;
                s.write(1, 32, 0, v);
                pc = 927834;
            }
            927834 => {
                let v = 3202816091u64;
                s.write(4, 32, 0, v);
                pc = 927839;
            }
            927839 => {
                let v = 2487782045u64;
                s.write(3, 32, 0, v);
                pc = 927844;
            }
            927844 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927851;
            }
            927851 => {
                let v = 220551709u64;
                s.write(3, 32, 0, v);
                pc = 927856;
            }
            927856 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927863;
            }
            927863 => {
                let v = 1213630981u64;
                s.write(3, 32, 0, v);
                pc = 927868;
            }
            927868 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927872;
            }
            927872 => {
                let v = 299097626u64;
                s.write(3, 32, 0, v);
                pc = 927877;
            }
            927877 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927884;
            }
            927884 => {
                let v = 4015477049u64;
                s.write(12, 32, 0, v);
                pc = 927890;
            }
            927890 => {
                let v = 2546367560u64;
                s.write(3, 32, 0, v);
                pc = 927895;
            }
            927895 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927902;
            }
            927902 => {
                let v = 3617468426u64;
                s.write(3, 32, 0, v);
                pc = 927907;
            }
            927907 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927914;
            }
            927914 => {
                let v = 3413817061u64;
                s.write(9, 32, 0, v);
                pc = 927920;
            }
            927920 => {
                let v = 4142962395u64;
                s.write(3, 32, 0, v);
                pc = 927925;
            }
            927925 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927929;
            }
            927929 => {
                let v = 3076435905u64;
                s.write(11, 32, 0, v);
                pc = 927935;
            }
            927935 => {
                let v = 301597648u64;
                s.write(3, 32, 0, v);
                pc = 927940;
            }
            927940 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927944;
            }
            927944 => {
                let v = 2215394304u64;
                s.write(3, 32, 0, v);
                pc = 927949;
            }
            927949 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927956;
            }
            927956 => {
                let v = 324742001u64;
                s.write(13, 32, 0, v);
                pc = 927962;
            }
            927962 => {
                let v = s.read(8, 64, 0)?;
                s.store(
                    (18446744073709551112u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927969;
            }
            927969 => {
                pc = s.read(2, 64, 0)?;
                continue;
            }
            927974 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551304u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927981;
            }
            927981 => {
                let v = s.read(12, 64, 0)?;
                s.store(
                    (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927988;
            }
            927988 => {
                let v = s.read(9, 64, 0)?;
                s.store(
                    (18446744073709551280u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 927995;
            }
            927995 => {
                let v = s.logic(0, 32);
                s.write(2, 32, 0, v);
                pc = 927997;
            }
            927997 => {
                let a = s.load(
                    (18446744073709551288u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let b = 991934901u64;
                let carry = false;
                let _ = s.arith(a, b, 32, true, carry);
                pc = 928007;
            }
            928007 => {
                let v = u64::from(s.cf?);
                s.write(2, 8, 0, v);
                pc = 928010;
            }
            928010 => {
                let v = s.read(2, 32, 0)?;
                s.store(
                    (18446744073709551296u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 928016;
            }
            928016 => {
                let v = s.load(
                    (18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 928023;
            }
            928023 => {
                let v = (18446744071785664423u64).wrapping_add(s.read(3, 64, 0)?);
                s.write(2, 32, 0, v);
                pc = 928029;
            }
            928029 => {
                let v = s.load(
                    ((0u64).wrapping_add(s.read(8, 64, 0)?))
                        .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1)),
                    1,
                    key,
                )?;
                s.write(2, 32, 0, v);
                pc = 928034;
            }
            928034 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928036;
            }
            928036 => {
                let a = s.read(2, 32, 0)?;
                let b = 81594785u64;
                let v = a.wrapping_mul(b);
                s.cf = None;
                s.zf = None;
                s.write(2, 32, 0, v);
                pc = 928042;
            }
            928042 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928045;
            }
            928045 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928048;
            }
            928048 => {
                let a = s.read(2, 32, 0)?;
                let b = 1601171994u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928054;
            }
            928054 => {
                let v = 4278255361u64;
                s.write(4, 32, 0, v);
                pc = 928059;
            }
            928059 => {
                let a = s.read(4, 64, 0)?;
                let b = s.read(2, 64, 0)?;
                let v = a.wrapping_mul(b);
                s.cf = None;
                s.zf = None;
                s.write(4, 64, 0, v);
                pc = 928063;
            }
            928063 => {
                let a = s.read(4, 64, 0)?;
                let count = (40u64 & 63) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 64 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(4, 64, 0, v);
                pc = 928067;
            }
            928067 => {
                let v = s.read(4, 32, 0)?;
                s.write(5, 32, 0, v);
                pc = 928069;
            }
            928069 => {
                let a = s.read(5, 32, 0)?;
                let count = (8u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (32 - count)) & 1 != 0)
                    } else {
                        None
                    };
                    v = (a.wrapping_shl(count)) & mask(32);
                    s.zf = Some(v == 0);
                }
                s.write(5, 32, 0, v);
                pc = 928072;
            }
            928072 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 928074;
            }
            928074 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(5, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928076;
            }
            928076 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928078;
            }
            928078 => {
                let a = s.read(2, 32, 0)?;
                let b = 2693795302u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928084;
            }
            928084 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928087;
            }
            928087 => {
                let a = s.read(3, 32, 0)?;
                let b = 236613820u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928093;
            }
            928093 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928095;
            }
            928095 => {
                let v = s.read(9, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928098;
            }
            928098 => {
                let a = s.read(3, 32, 0)?;
                let b = 1741072360u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928104;
            }
            928104 => {
                let a = s.read(11, 32, 0)?;
                let b = 1700011340u64;
                let v = s.logic(a ^ b, 32);
                s.write(11, 32, 0, v);
                pc = 928111;
            }
            928111 => {
                let v = s.read(11, 32, 0)?;
                s.write(4, 32, 0, v);
                pc = 928114;
            }
            928114 => {
                let v = s.read(13, 64, 0)?;
                s.store(
                    (18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928121;
            }
            928121 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(13, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928124;
            }
            928124 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928126;
            }
            928126 => {
                let v = s.read(0, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928128;
            }
            928128 => {
                let a = s.read(3, 32, 0)?;
                let b = 825939661u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928134;
            }
            928134 => {
                let v = s.load(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(8, 64, 0, v);
                pc = 928141;
            }
            928141 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(8, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928144;
            }
            928144 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928146;
            }
            928146 => {
                let v = s.load(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 928153;
            }
            928153 => {
                let v = s.read(0, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928155;
            }
            928155 => {
                let a = s.read(3, 32, 0)?;
                let b = 944246792u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928161;
            }
            928161 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928163;
            }
            928163 => {
                let a = s.read(2, 32, 0)?;
                let b = 118306910u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928169;
            }
            928169 => {
                let v = s.read(15, 32, 0)?;
                s.store(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 928176;
            }
            928176 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(15, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928179;
            }
            928179 => {
                let a = s.read(4, 32, 0)?;
                let b = s.load(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 928185;
            }
            928185 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928188;
            }
            928188 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928191;
            }
            928191 => {
                let a = s.read(2, 32, 0)?;
                let b = 1015568418u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928197;
            }
            928197 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928200;
            }
            928200 => {
                let a = s.read(3, 32, 0)?;
                let b = 2031136836u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928206;
            }
            928206 => {
                let a = s.read(3, 32, 0)?;
                let b = 699239534u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928212;
            }
            928212 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928214;
            }
            928214 => {
                let a = s.read(2, 32, 0)?;
                let b = 349619767u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928220;
            }
            928220 => {
                let v = s.read(10, 32, 0)?;
                s.write(0, 32, 0, v);
                pc = 928223;
            }
            928223 => {
                let a = s.read(0, 32, 0)?;
                let b = 107900337u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 928228;
            }
            928228 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928235;
            }
            928235 => {
                let a = s.read(10, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(10, 32, 0, v);
                pc = 928238;
            }
            928238 => {
                let a = s.read(2, 32, 0)?;
                let b = 349619767u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928244;
            }
            928244 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 928246;
            }
            928246 => {
                let a = s.read(10, 32, 0)?;
                let b = 314092422u64;
                let v = s.logic(a ^ b, 32);
                s.write(10, 32, 0, v);
                pc = 928253;
            }
            928253 => {
                let v = ((0u64).wrapping_add(s.read(10, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 928257;
            }
            928257 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928260;
            }
            928260 => {
                let a = s.read(3, 32, 0)?;
                let b = 2916416506u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928266;
            }
            928266 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928268;
            }
            928268 => {
                let a = s.read(2, 32, 0)?;
                let b = 1458208253u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928274;
            }
            928274 => {
                let v = s.read(1, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928276;
            }
            928276 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928278;
            }
            928278 => {
                let a = s.read(3, 32, 0)?;
                let b = 2057647304u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928284;
            }
            928284 => {
                let a = s.read(2, 32, 0)?;
                let b = 1458208253u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928290;
            }
            928290 => {
                let a = s.read(1, 32, 0)?;
                let b = 743393589u64;
                let v = s.logic(a ^ b, 32);
                s.write(1, 32, 0, v);
                pc = 928296;
            }
            928296 => {
                let v = s.read(1, 64, 0)?;
                s.store(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928300;
            }
            928300 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 928302;
            }
            928302 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 928305;
            }
            928305 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928308;
            }
            928308 => {
                let a = s.read(3, 32, 0)?;
                let b = 4239798960u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928314;
            }
            928314 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928316;
            }
            928316 => {
                let v = s.load(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 928320;
            }
            928320 => {
                let v = s.read(0, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928322;
            }
            928322 => {
                let a = s.read(3, 32, 0)?;
                let b = 266027256u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928328;
            }
            928328 => {
                let v = s.load(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 928335;
            }
            928335 => {
                let v = s.load(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(10, 64, 0, v);
                pc = 928342;
            }
            928342 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(10, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 928345;
            }
            928345 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 928347;
            }
            928347 => {
                let a = s.read(2, 32, 0)?;
                let b = 2119899480u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928353;
            }
            928353 => {
                let v = s.load(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(1, 64, 0, v);
                pc = 928360;
            }
            928360 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928362;
            }
            928362 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928365;
            }
            928365 => {
                let a = s.read(2, 32, 0)?;
                let b = 2756649586u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928371;
            }
            928371 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928374;
            }
            928374 => {
                let a = s.read(3, 32, 0)?;
                let b = 2492868864u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928380;
            }
            928380 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928382;
            }
            928382 => {
                let a = s.read(2, 32, 0)?;
                let b = 1246434432u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928388;
            }
            928388 => {
                let a = s.read(2, 32, 0)?;
                let b = s.load(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928391;
            }
            928391 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928394;
            }
            928394 => {
                let a = s.read(3, 32, 0)?;
                let b = 2380173796u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928400;
            }
            928400 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 928402;
            }
            928402 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928405;
            }
            928405 => {
                let a = s.read(2, 32, 0)?;
                let b = 1190086898u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928411;
            }
            928411 => {
                let v = s.read(12, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 928414;
            }
            928414 => {
                let a = s.read(3, 32, 0)?;
                let b = 654966060u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928420;
            }
            928420 => {
                let v = s.load(
                    (18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(5, 64, 0, v);
                pc = 928427;
            }
            928427 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(5, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928429;
            }
            928429 => {
                let v = s.load(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 928436;
            }
            928436 => {
                let v = s.read(0, 64, 0)?;
                s.write(4, 64, 0, v);
                pc = 928439;
            }
            928439 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928446;
            }
            928446 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928448;
            }
            928448 => {
                let v = s.load(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 928455;
            }
            928455 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928457;
            }
            928457 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928460;
            }
            928460 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928463;
            }
            928463 => {
                let a = s.read(2, 32, 0)?;
                let b = 3308386233u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928469;
            }
            928469 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928472;
            }
            928472 => {
                let a = s.read(3, 32, 0)?;
                let b = 2321805170u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928478;
            }
            928478 => {
                let a = s.read(3, 32, 0)?;
                let b = 3621374152u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928484;
            }
            928484 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928486;
            }
            928486 => {
                let v = s.load(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 928493;
            }
            928493 => {
                let a = s.read(3, 32, 0)?;
                let b = 1599707202u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928499;
            }
            928499 => {
                let v = s.load(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 928503;
            }
            928503 => {
                let a = s.read(4, 32, 0)?;
                let b = 743507173u64;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 928509;
            }
            928509 => {
                let v = s.read(4, 64, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928513;
            }
            928513 => {
                let v = s.read(14, 32, 0)?;
                s.write(9, 32, 0, v);
                pc = 928516;
            }
            928516 => {
                let a = s.read(9, 32, 0)?;
                let b = 964977667u64;
                let v = s.logic(a ^ b, 32);
                s.write(9, 32, 0, v);
                pc = 928523;
            }
            928523 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928525;
            }
            928525 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(9, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928528;
            }
            928528 => {
                let v = s.load(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(9, 64, 0, v);
                pc = 928532;
            }
            928532 => {
                let a = s.read(9, 32, 0)?;
                let b = 1277770713u64;
                let v = s.logic(a ^ b, 32);
                s.write(9, 32, 0, v);
                pc = 928539;
            }
            928539 => {
                let v = s.read(9, 32, 0)?;
                s.write(4, 32, 0, v);
                pc = 928542;
            }
            928542 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928544;
            }
            928544 => {
                let v = s.load(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 928548;
            }
            928548 => {
                let a = s.read(3, 32, 0)?;
                let b = 217299593u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928554;
            }
            928554 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928556;
            }
            928556 => {
                let v = s.load(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 928563;
            }
            928563 => {
                let a = s.read(3, 32, 0)?;
                let b = 43305055u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 928569;
            }
            928569 => {
                let a = s.read(4, 32, 0)?;
                let b = s.load(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928575;
            }
            928575 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 928577;
            }
            928577 => {
                let a = s.read(2, 32, 0)?;
                let b = 1810687076u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928583;
            }
            928583 => {
                let v = s.load(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(15, 64, 0, v);
                pc = 928590;
            }
            928590 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(15, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928593;
            }
            928593 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928596;
            }
            928596 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928599;
            }
            928599 => {
                let a = s.read(2, 32, 0)?;
                let b = 753026695u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928605;
            }
            928605 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928608;
            }
            928608 => {
                let a = s.read(3, 32, 0)?;
                let b = 1506053390u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928614;
            }
            928614 => {
                let a = s.read(3, 32, 0)?;
                let b = 2630467344u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928620;
            }
            928620 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 928622;
            }
            928622 => {
                let a = s.read(2, 32, 0)?;
                let b = 1315233672u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928628;
            }
            928628 => {
                let v = s.load(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 928635;
            }
            928635 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928637;
            }
            928637 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928640;
            }
            928640 => {
                let a = s.read(3, 32, 0)?;
                let b = 3413202574u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928646;
            }
            928646 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 928648;
            }
            928648 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928651;
            }
            928651 => {
                let a = s.read(2, 32, 0)?;
                let b = 1706601287u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928657;
            }
            928657 => {
                let v = s.read(11, 64, 0)?;
                s.write(13, 64, 0, v);
                pc = 928660;
            }
            928660 => {
                let v = s.load(
                    (18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(11, 64, 0, v);
                pc = 928667;
            }
            928667 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(11, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928670;
            }
            928670 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928673;
            }
            928673 => {
                let a = s.read(3, 32, 0)?;
                let b = 2952310992u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928679;
            }
            928679 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 928681;
            }
            928681 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928684;
            }
            928684 => {
                let a = s.read(2, 32, 0)?;
                let b = 1476155496u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928690;
            }
            928690 => {
                let a = s.read(2, 32, 0)?;
                let b = s.load(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928693;
            }
            928693 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928696;
            }
            928696 => {
                let a = s.read(3, 32, 0)?;
                let b = 1526989930u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928702;
            }
            928702 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 928704;
            }
            928704 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928707;
            }
            928707 => {
                let a = s.read(2, 32, 0)?;
                let b = 763494965u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 928713;
            }
            928713 => {
                let a = s.read(2, 32, 0)?;
                let b = s.load(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928716;
            }
            928716 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 928719;
            }
            928719 => {
                let a = s.read(3, 32, 0)?;
                let b = 175960696u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928725;
            }
            928725 => {
                let a = s.read(3, 32, 0)?;
                let b = 525446724u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 928731;
            }
            928731 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 928733;
            }
            928733 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(12, 32, 0, v);
                pc = 928737;
            }
            928737 => {
                let a = s.read(12, 32, 0)?;
                let b = 2229751902u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 928744;
            }
            928744 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(1, 32, 0, v);
                pc = 928747;
            }
            928747 => {
                let v = s.read(1, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928749;
            }
            928749 => {
                let a = s.read(2, 32, 0)?;
                let b = 3394121861u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928755;
            }
            928755 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 928757;
            }
            928757 => {
                let a = s.read(1, 32, 0)?;
                let b = 2004614654u64;
                let v = s.logic(a & b, 32);
                s.write(1, 32, 0, v);
                pc = 928763;
            }
            928763 => {
                let a = s.read(1, 32, 0)?;
                let b = 1667472628u64;
                let v = s.logic(a ^ b, 32);
                s.write(1, 32, 0, v);
                pc = 928769;
            }
            928769 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 928771;
            }
            928771 => {
                let v = s.read(1, 64, 0)?;
                s.store(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928778;
            }
            928778 => {
                let v = s.read(12, 32, 0)?;
                s.write(1, 32, 0, v);
                pc = 928781;
            }
            928781 => {
                let a = s.read(1, 32, 0)?;
                let b = 262723362u64;
                let v = s.logic(a ^ b, 32);
                s.write(1, 32, 0, v);
                pc = 928787;
            }
            928787 => {
                let a = s.read(13, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(13, 32, 0, v);
                pc = 928790;
            }
            928790 => {
                let v = s.read(13, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928793;
            }
            928793 => {
                let a = s.read(2, 32, 0)?;
                let b = 2083500981u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928799;
            }
            928799 => {
                let a = s.read(13, 32, 0)?;
                let b = 4230984629u64;
                let v = s.logic(a & b, 32);
                s.write(13, 32, 0, v);
                pc = 928806;
            }
            928806 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(13, 64, 0)?).wrapping_mul(2));
                s.write(13, 32, 0, v);
                pc = 928810;
            }
            928810 => {
                let v = s.read(13, 64, 0)?;
                s.store(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928817;
            }
            928817 => {
                let v = s.load(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 928821;
            }
            928821 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 928823;
            }
            928823 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 928826;
            }
            928826 => {
                let a = s.read(2, 32, 0)?;
                let b = 2434748338u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 928832;
            }
            928832 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 928834;
            }
            928834 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928838;
            }
            928838 => {
                let a = s.read(8, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(8, 32, 0, v);
                pc = 928841;
            }
            928841 => {
                let a = s.read(8, 32, 0)?;
                let b = 4086660436u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(8, 32, 0, v);
                pc = 928848;
            }
            928848 => {
                let v = s.read(8, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928851;
            }
            928851 => {
                let a = s.read(2, 32, 0)?;
                let b = 2055191357u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928857;
            }
            928857 => {
                let a = s.read(8, 32, 0)?;
                let b = 4202675005u64;
                let v = s.logic(a & b, 32);
                s.write(8, 32, 0, v);
                pc = 928864;
            }
            928864 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(8, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 928868;
            }
            928868 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928875;
            }
            928875 => {
                let a = s.read(4, 32, 0)?;
                let b = 1315233672u64;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 928881;
            }
            928881 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 928883;
            }
            928883 => {
                let v = s.read(4, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928885;
            }
            928885 => {
                let a = s.read(2, 32, 0)?;
                let b = 2122186718u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928891;
            }
            928891 => {
                let a = s.read(4, 32, 0)?;
                let b = 4269670366u64;
                let v = s.logic(a & b, 32);
                s.write(4, 32, 0, v);
                pc = 928897;
            }
            928897 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(2));
                s.write(4, 32, 0, v);
                pc = 928900;
            }
            928900 => {
                let v = s.read(4, 64, 0)?;
                s.store(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928907;
            }
            928907 => {
                let a = s.read(0, 32, 0)?;
                let b = 1190086898u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 928912;
            }
            928912 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 928914;
            }
            928914 => {
                let v = s.read(0, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928916;
            }
            928916 => {
                let a = s.read(2, 32, 0)?;
                let b = 4089446397u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928922;
            }
            928922 => {
                let a = s.read(0, 32, 0)?;
                let b = 4089446397u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 928927;
            }
            928927 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 928930;
            }
            928930 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551320u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928937;
            }
            928937 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(5, 32, 0, v);
                pc = 928939;
            }
            928939 => {
                let a = s.read(5, 32, 0)?;
                let b = 3881313230u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 928945;
            }
            928945 => {
                let v = s.read(5, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928947;
            }
            928947 => {
                let a = s.read(2, 32, 0)?;
                let b = 3621764832u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928953;
            }
            928953 => {
                let a = s.read(5, 32, 0)?;
                let b = 3621764832u64;
                let v = s.logic(a & b, 32);
                s.write(5, 32, 0, v);
                pc = 928959;
            }
            928959 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 928962;
            }
            928962 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 928969;
            }
            928969 => {
                let v = s.load(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 928973;
            }
            928973 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 928976;
            }
            928976 => {
                let v = s.read(0, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 928978;
            }
            928978 => {
                let a = s.read(2, 32, 0)?;
                let b = 1595816009u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 928984;
            }
            928984 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 928986;
            }
            928986 => {
                let a = s.read(0, 32, 0)?;
                let b = 905705430u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 928991;
            }
            928991 => {
                let a = s.read(0, 32, 0)?;
                let b = 29591364u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 928996;
            }
            928996 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 928998;
            }
            928998 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929002;
            }
            929002 => {
                let v = s.load(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 929009;
            }
            929009 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929012;
            }
            929012 => {
                let a = s.read(2, 32, 0)?;
                let b = 2894732167u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929018;
            }
            929018 => {
                let v = s.read(2, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 929020;
            }
            929020 => {
                let a = s.read(3, 32, 0)?;
                let b = 4024430843u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929026;
            }
            929026 => {
                let a = s.read(2, 32, 0)?;
                let b = 4024430843u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 929032;
            }
            929032 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 929035;
            }
            929035 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551376u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929042;
            }
            929042 => {
                let v = s.load(
                    (18446744073709551304u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 929049;
            }
            929049 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 929052;
            }
            929052 => {
                let v = s.read(0, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929054;
            }
            929054 => {
                let a = s.read(2, 32, 0)?;
                let b = 3442323092u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929060;
            }
            929060 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929062;
            }
            929062 => {
                let a = s.read(0, 32, 0)?;
                let b = 3883884278u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 929067;
            }
            929067 => {
                let a = s.read(0, 32, 0)?;
                let b = 1696858838u64;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 929072;
            }
            929072 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929074;
            }
            929074 => {
                let a = s.read(14, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 929077;
            }
            929077 => {
                let v = s.read(14, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929080;
            }
            929080 => {
                let a = s.read(2, 32, 0)?;
                let b = 3910478995u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929086;
            }
            929086 => {
                let a = s.read(14, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(14, 32, 0, v);
                pc = 929089;
            }
            929089 => {
                let a = s.read(14, 32, 0)?;
                let b = 3195223908u64;
                let v = s.logic(a & b, 32);
                s.write(14, 32, 0, v);
                pc = 929096;
            }
            929096 => {
                let a = s.read(14, 32, 0)?;
                let b = 743515712u64;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 929103;
            }
            929103 => {
                let a = s.read(14, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(14, 32, 0, v);
                pc = 929106;
            }
            929106 => {
                let v = s.read(14, 64, 0)?;
                s.store(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929113;
            }
            929113 => {
                let v = s.load(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929117;
            }
            929117 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929119;
            }
            929119 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929122;
            }
            929122 => {
                let a = s.read(2, 32, 0)?;
                let b = 4191197194u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 929128;
            }
            929128 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929130;
            }
            929130 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929134;
            }
            929134 => {
                let a = s.read(10, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(10, 32, 0, v);
                pc = 929137;
            }
            929137 => {
                let a = s.read(10, 32, 0)?;
                let b = 4159105181u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(10, 32, 0, v);
                pc = 929144;
            }
            929144 => {
                let v = s.read(10, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929147;
            }
            929147 => {
                let a = s.read(2, 32, 0)?;
                let b = 2143800255u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929153;
            }
            929153 => {
                let a = s.read(10, 32, 0)?;
                let b = 4291283903u64;
                let v = s.logic(a & b, 32);
                s.write(10, 32, 0, v);
                pc = 929160;
            }
            929160 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(10, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 929164;
            }
            929164 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929171;
            }
            929171 => {
                let v = s.load(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929178;
            }
            929178 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929181;
            }
            929181 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929183;
            }
            929183 => {
                let a = s.read(2, 32, 0)?;
                let b = 2792142215u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929189;
            }
            929189 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929191;
            }
            929191 => {
                let a = s.read(3, 32, 0)?;
                let b = 3980129742u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 929197;
            }
            929197 => {
                let a = s.read(3, 32, 0)?;
                let b = 2703398080u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929203;
            }
            929203 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929205;
            }
            929205 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929212;
            }
            929212 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(15, 32, 0, v);
                pc = 929215;
            }
            929215 => {
                let v = s.read(15, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929218;
            }
            929218 => {
                let a = s.read(2, 32, 0)?;
                let b = 2113917609u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929224;
            }
            929224 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(15, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(15, 32, 0, v);
                pc = 929227;
            }
            929227 => {
                let a = s.read(15, 32, 0)?;
                let b = 863486942u64;
                let v = s.logic(a & b, 32);
                s.write(15, 32, 0, v);
                pc = 929234;
            }
            929234 => {
                let a = s.read(15, 32, 0)?;
                let b = 17036u64;
                let v = s.logic(a ^ b, 32);
                s.write(15, 32, 0, v);
                pc = 929241;
            }
            929241 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(15, 32, 0, v);
                pc = 929244;
            }
            929244 => {
                let v = s.read(15, 64, 0)?;
                s.store(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929251;
            }
            929251 => {
                let v = s.load(
                    (18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929258;
            }
            929258 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929260;
            }
            929260 => {
                let a = s.read(3, 32, 0)?;
                let b = 3246524030u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929266;
            }
            929266 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929268;
            }
            929268 => {
                let a = s.read(2, 32, 0)?;
                let b = 2109203438u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929274;
            }
            929274 => {
                let a = s.read(3, 32, 0)?;
                let b = 4256687086u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 929280;
            }
            929280 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 929283;
            }
            929283 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929290;
            }
            929290 => {
                let v = s.load(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929294;
            }
            929294 => {
                let a = s.read(3, 32, 0)?;
                let b = 1476155496u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929300;
            }
            929300 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929302;
            }
            929302 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929304;
            }
            929304 => {
                let a = s.read(2, 32, 0)?;
                let b = 1874831100u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929310;
            }
            929310 => {
                let a = s.read(3, 32, 0)?;
                let b = 4022314748u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 929316;
            }
            929316 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(2));
                s.write(3, 32, 0, v);
                pc = 929319;
            }
            929319 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929323;
            }
            929323 => {
                let a = s.read(9, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 929326;
            }
            929326 => {
                let v = ((0u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(9, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929330;
            }
            929330 => {
                let a = s.read(2, 32, 0)?;
                let b = 576004710u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 929336;
            }
            929336 => {
                let a = s.read(9, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(9, 32, 0, v);
                pc = 929339;
            }
            929339 => {
                let v = s.read(9, 64, 0)?;
                s.store(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929343;
            }
            929343 => {
                let v = s.load(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929347;
            }
            929347 => {
                let a = s.read(3, 32, 0)?;
                let b = 763494965u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929353;
            }
            929353 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929355;
            }
            929355 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929357;
            }
            929357 => {
                let a = s.read(2, 32, 0)?;
                let b = 4294877135u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929363;
            }
            929363 => {
                let a = s.read(3, 32, 0)?;
                let b = 4294877135u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 929369;
            }
            929369 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(2));
                s.write(3, 32, 0, v);
                pc = 929372;
            }
            929372 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929376;
            }
            929376 => {
                let v = s.load(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(10, 64, 0, v);
                pc = 929383;
            }
            929383 => {
                let a = s.read(10, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(10, 32, 0, v);
                pc = 929386;
            }
            929386 => {
                let v = s.load(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 929393;
            }
            929393 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(5, 32, 0, v);
                pc = 929396;
            }
            929396 => {
                let a = s.read(5, 32, 0)?;
                let b = 4053785588u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 929402;
            }
            929402 => {
                let v = s.load(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 929409;
            }
            929409 => {
                let v = ((18446744072307096021u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(9, 32, 0, v);
                pc = 929417;
            }
            929417 => {
                let v = s.load(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 929424;
            }
            929424 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929427;
            }
            929427 => {
                let a = s.read(2, 32, 0)?;
                let b = 3541940601u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929433;
            }
            929433 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929440;
            }
            929440 => {
                let a = s.read(11, 32, 0)?;
                let b = 1706601287u64;
                let v = s.logic(a ^ b, 32);
                s.write(11, 32, 0, v);
                pc = 929447;
            }
            929447 => {
                let a = s.read(11, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(11, 32, 0, v);
                pc = 929450;
            }
            929450 => {
                let v = s.read(11, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929453;
            }
            929453 => {
                let a = s.read(2, 32, 0)?;
                let b = 2009004246u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929459;
            }
            929459 => {
                let a = s.read(11, 32, 0)?;
                let b = 4156487894u64;
                let v = s.logic(a & b, 32);
                s.write(11, 32, 0, v);
                pc = 929466;
            }
            929466 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(11, 64, 0)?).wrapping_mul(2));
                s.write(2, 32, 0, v);
                pc = 929470;
            }
            929470 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929477;
            }
            929477 => {
                let v = s.load(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                s.write(4, 32, 0, v);
                pc = 929483;
            }
            929483 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 929486;
            }
            929486 => {
                let v = s.load(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(11, 64, 0, v);
                pc = 929493;
            }
            929493 => {
                let a = s.read(11, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(11, 32, 0, v);
                pc = 929496;
            }
            929496 => {
                let v = s.load(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 929500;
            }
            929500 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929503;
            }
            929503 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929507;
            }
            929507 => {
                let v = s.load(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(1, 64, 0, v);
                pc = 929514;
            }
            929514 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(1, 32, 0, v);
                pc = 929517;
            }
            929517 => {
                let v = s.load(
                    (18446744073709551280u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(15, 64, 0, v);
                pc = 929524;
            }
            929524 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(15, 32, 0, v);
                pc = 929527;
            }
            929527 => {
                let v = s.load(
                    (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(14, 64, 0, v);
                pc = 929534;
            }
            929534 => {
                let a = s.read(14, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 929537;
            }
            929537 => {
                let v = s.load(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(8, 64, 0, v);
                pc = 929541;
            }
            929541 => {
                let a = s.read(8, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(8, 32, 0, v);
                pc = 929544;
            }
            929544 => {
                let v = s.read(12, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929547;
            }
            929547 => {
                let v = (0u64).wrapping_add((s.read(12, 64, 0)?).wrapping_mul(8));
                s.write(3, 32, 0, v);
                pc = 929555;
            }
            929555 => {
                let a = s.read(2, 32, 0)?;
                let count = (29u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(2, 32, 0, v);
                pc = 929558;
            }
            929558 => {
                let a = s.read(3, 32, 0)?;
                let b = 2101786896u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929564;
            }
            929564 => {
                let v = s.read(4, 32, 0)?;
                s.store(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 929570;
            }
            929570 => {
                let v = s.read(4, 32, 0)?;
                s.write(13, 32, 0, v);
                pc = 929573;
            }
            929573 => {
                let a = s.read(13, 32, 0)?;
                let b = 145092476u64;
                let v = s.logic(a ^ b, 32);
                s.write(13, 32, 0, v);
                pc = 929580;
            }
            929580 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(13, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929583;
            }
            929583 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929585;
            }
            929585 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(3, 32, 0, v);
                pc = 929588;
            }
            929588 => {
                let a = s.read(3, 32, 0)?;
                let b = 2434748338u64;
                let v = s.logic(a & b, 32);
                s.write(3, 32, 0, v);
                pc = 929594;
            }
            929594 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 929596;
            }
            929596 => {
                let v = s.load(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(12, 64, 0, v);
                pc = 929600;
            }
            929600 => {
                let a = s.read(12, 32, 0)?;
                let b = 1217374169u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 929607;
            }
            929607 => {
                let a = s.read(2, 32, 0)?;
                let b = 1217374169u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929613;
            }
            929613 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(12, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929616;
            }
            929616 => {
                let v = s.read(1, 64, 0)?;
                s.write(3, 64, 0, v);
                pc = 929619;
            }
            929619 => {
                let a = s.read(3, 32, 0)?;
                let b = 937477930u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929625;
            }
            929625 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929632;
            }
            929632 => {
                let v = s.load(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 929639;
            }
            929639 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929641;
            }
            929641 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551304u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929648;
            }
            929648 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929650;
            }
            929650 => {
                let v = s.load(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(1, 64, 0, v);
                pc = 929657;
            }
            929657 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(3, 32, 0, v);
                pc = 929659;
            }
            929659 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929662;
            }
            929662 => {
                let a = s.read(2, 32, 0)?;
                let b = 4117735411u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929668;
            }
            929668 => {
                let v = s.read(10, 64, 0)?;
                s.write(0, 64, 0, v);
                pc = 929671;
            }
            929671 => {
                let a = s.read(10, 32, 0)?;
                let b = 4288657723u64;
                let v = s.logic(a ^ b, 32);
                s.write(10, 32, 0, v);
                pc = 929678;
            }
            929678 => {
                let a = s.read(0, 32, 0)?;
                let b = 4288657723u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 929683;
            }
            929683 => {
                let v = s.read(11, 64, 0)?;
                s.write(4, 64, 0, v);
                pc = 929686;
            }
            929686 => {
                let v = s.read(5, 32, 0)?;
                s.write(11, 32, 0, v);
                pc = 929689;
            }
            929689 => {
                let a = s.read(11, 32, 0)?;
                let b = 1538127319u64;
                let v = s.logic(a ^ b, 32);
                s.write(11, 32, 0, v);
                pc = 929696;
            }
            929696 => {
                let a = s.read(5, 32, 0)?;
                let b = 3685610967u64;
                let v = s.logic(a & b, 32);
                s.write(5, 32, 0, v);
                pc = 929702;
            }
            929702 => {
                let v = s.read(5, 64, 0)?;
                s.store(
                    (18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929709;
            }
            929709 => {
                let v = ((0u64).wrapping_add(s.read(11, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(2));
                s.write(3, 32, 0, v);
                pc = 929713;
            }
            929713 => {
                let a = s.read(3, 32, 0)?;
                let b = 2756839977u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(3, 32, 0, v);
                pc = 929719;
            }
            929719 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929726;
            }
            929726 => {
                let v = ((0u64).wrapping_add(s.read(10, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 929730;
            }
            929730 => {
                let a = s.read(0, 32, 0)?;
                let b = 6309573u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929735;
            }
            929735 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 929737;
            }
            929737 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 929739;
            }
            929739 => {
                let v = s.read(15, 64, 0)?;
                s.write(2, 64, 0, v);
                pc = 929742;
            }
            929742 => {
                let a = s.read(2, 32, 0)?;
                let b = 1752068298u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929748;
            }
            929748 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551280u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929755;
            }
            929755 => {
                let v = s.load(
                    (18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929762;
            }
            929762 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929764;
            }
            929764 => {
                let a = s.read(2, 32, 0)?;
                let b = s.load(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929770;
            }
            929770 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 929773;
            }
            929773 => {
                let a = s.read(0, 32, 0)?;
                let b = 3330940179u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929778;
            }
            929778 => {
                let v = s.read(9, 32, 0)?;
                s.write(15, 32, 0, v);
                pc = 929781;
            }
            929781 => {
                let a = s.read(15, 32, 0)?;
                let b = 1865199039u64;
                let v = s.logic(a ^ b, 32);
                s.write(15, 32, 0, v);
                pc = 929788;
            }
            929788 => {
                let a = s.read(9, 32, 0)?;
                let b = 4012682687u64;
                let v = s.logic(a & b, 32);
                s.write(9, 32, 0, v);
                pc = 929795;
            }
            929795 => {
                let v = s.read(9, 64, 0)?;
                s.store(
                    (18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929802;
            }
            929802 => {
                let v = ((0u64).wrapping_add(s.read(15, 64, 0)?))
                    .wrapping_add((s.read(9, 64, 0)?).wrapping_mul(2));
                s.write(9, 32, 0, v);
                pc = 929806;
            }
            929806 => {
                let a = s.read(9, 32, 0)?;
                let b = 2429768257u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 929813;
            }
            929813 => {
                let a = s.read(9, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(9, 32, 0, v);
                pc = 929816;
            }
            929816 => {
                let v = s.load(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(5, 64, 0, v);
                pc = 929820;
            }
            929820 => {
                let a = s.read(5, 32, 0)?;
                let b = 2095598597u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 929826;
            }
            929826 => {
                let v = s.load(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 929830;
            }
            929830 => {
                let a = s.read(2, 32, 0)?;
                let b = 288002355u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 929836;
            }
            929836 => {
                let a = s.read(14, 32, 0)?;
                let b = 681650702u64;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 929843;
            }
            929843 => {
                let a = s.read(8, 32, 0)?;
                let b = 7575514u64;
                let v = s.logic(a ^ b, 32);
                s.write(8, 32, 0, v);
                pc = 929850;
            }
            929850 => {
                let a = s.read(5, 32, 0)?;
                let b = 2095598597u64;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 929856;
            }
            929856 => {
                let a = s.read(2, 32, 0)?;
                let b = 288002355u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929862;
            }
            929862 => {
                let v = s.read(8, 64, 0)?;
                s.store(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929866;
            }
            929866 => {
                let v = s.read(14, 64, 0)?;
                s.store(
                    (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929873;
            }
            929873 => {
                let v = ((0u64).wrapping_add(s.read(14, 64, 0)?))
                    .wrapping_add((s.read(8, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 929877;
            }
            929877 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929883;
            }
            929883 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929889;
            }
            929889 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929892;
            }
            929892 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929898;
            }
            929898 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929904;
            }
            929904 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551320u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929910;
            }
            929910 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551376u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929916;
            }
            929916 => {
                let v = s.read(5, 64, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929920;
            }
            929920 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(5, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929922;
            }
            929922 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929926;
            }
            929926 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929928;
            }
            929928 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(9, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 929932;
            }
            929932 => {
                let a = s.read(0, 32, 0)?;
                let b = 1138216758u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929937;
            }
            929937 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 929940;
            }
            929940 => {
                let a = s.read(2, 32, 0)?;
                let b = 2905331552u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 929946;
            }
            929946 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(0, 32, 0, v);
                pc = 929948;
            }
            929948 => {
                let v = s.load(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(5, 64, 0, v);
                pc = 929955;
            }
            929955 => {
                let v = s.read(5, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 929957;
            }
            929957 => {
                let a = s.read(2, 32, 0)?;
                let b = 4147903420u64;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 929963;
            }
            929963 => {
                let a = s.read(5, 32, 0)?;
                let b = 4147903420u64;
                let v = s.logic(a & b, 32);
                s.write(5, 32, 0, v);
                pc = 929969;
            }
            929969 => {
                let v = s.load(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 929973;
            }
            929973 => {
                let a = s.read(3, 32, 0)?;
                let b = 1439598107u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 929979;
            }
            929979 => {
                let a = s.read(0, 32, 0)?;
                let b = 1452665776u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 929984;
            }
            929984 => {
                let v = s.read(5, 64, 0)?;
                s.store(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 929991;
            }
            929991 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(2));
                s.write(5, 32, 0, v);
                pc = 929994;
            }
            929994 => {
                let a = s.read(5, 32, 0)?;
                let b = 147063876u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 930000;
            }
            930000 => {
                let v = s.read(3, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930004;
            }
            930004 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 930006;
            }
            930006 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 930008;
            }
            930008 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930011;
            }
            930011 => {
                let a = s.read(0, 32, 0)?;
                let b = 3631407756u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930016;
            }
            930016 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930018;
            }
            930018 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930021;
            }
            930021 => {
                let a = s.read(0, 32, 0)?;
                let b = 1815703878u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930026;
            }
            930026 => {
                let a = s.read(4, 32, 0)?;
                let b = 1627745851u64;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 930032;
            }
            930032 => {
                let v = s.read(4, 64, 0)?;
                s.store(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930039;
            }
            930039 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(0, 32, 0, v);
                pc = 930041;
            }
            930041 => {
                let v = s.load(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 930045;
            }
            930045 => {
                let v = s.load(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 930049;
            }
            930049 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(5, 32, 0, v);
                pc = 930052;
            }
            930052 => {
                let v = s.load(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(8, 64, 0, v);
                pc = 930059;
            }
            930059 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(8, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(5, 32, 0, v);
                pc = 930062;
            }
            930062 => {
                let a = s.read(5, 32, 0)?;
                let b = s.load(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(5, 32, 0, v);
                pc = 930068;
            }
            930068 => {
                let a = s.read(5, 32, 0)?;
                let b = s.load(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(5, 32, 0, v);
                pc = 930074;
            }
            930074 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(9, 32, 0, v);
                pc = 930078;
            }
            930078 => {
                let a = s.read(9, 32, 0)?;
                let b = 1706578331u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 930085;
            }
            930085 => {
                let v = s.read(9, 32, 0)?;
                s.write(14, 32, 0, v);
                pc = 930088;
            }
            930088 => {
                let a = s.read(14, 32, 0)?;
                let b = 1748147041u64;
                let v = s.logic(a ^ b, 32);
                s.write(14, 32, 0, v);
                pc = 930095;
            }
            930095 => {
                let a = s.read(9, 32, 0)?;
                let b = s.read(9, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 930098;
            }
            930098 => {
                let a = s.read(9, 32, 0)?;
                let b = 3019632600u64;
                let v = s.logic(a & b, 32);
                s.write(9, 32, 0, v);
                pc = 930105;
            }
            930105 => {
                let a = s.read(9, 32, 0)?;
                let b = 597346584u64;
                let v = s.logic(a ^ b, 32);
                s.write(9, 32, 0, v);
                pc = 930112;
            }
            930112 => {
                let a = s.read(12, 32, 0)?;
                let b = 1217374169u64;
                let v = s.logic(a ^ b, 32);
                s.write(12, 32, 0, v);
                pc = 930119;
            }
            930119 => {
                let v = ((0u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(14, 64, 0)?).wrapping_mul(1));
                s.write(4, 32, 0, v);
                pc = 930123;
            }
            930123 => {
                let a = s.read(12, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(12, 32, 0, v);
                pc = 930126;
            }
            930126 => {
                let a = s.read(12, 32, 0)?;
                let b = 1509816300u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 930133;
            }
            930133 => {
                let v = ((0u64).wrapping_add(s.read(12, 64, 0)?))
                    .wrapping_add((s.read(12, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930137;
            }
            930137 => {
                let a = s.read(0, 32, 0)?;
                let b = 1486787178u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930142;
            }
            930142 => {
                let a = s.read(12, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(12, 32, 0, v);
                pc = 930145;
            }
            930145 => {
                let v = ((0u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(14, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930149;
            }
            930149 => {
                let a = s.read(0, 32, 0)?;
                let b = 2785150996u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930154;
            }
            930154 => {
                let v = s.read(0, 32, 0)?;
                s.store(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 930160;
            }
            930160 => {
                let a = s.read(13, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(13, 32, 0, v);
                pc = 930163;
            }
            930163 => {
                let v = ((0u64).wrapping_add(s.read(13, 64, 0)?))
                    .wrapping_add((s.read(13, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930168;
            }
            930168 => {
                let a = s.read(0, 32, 0)?;
                let b = 236613820u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930173;
            }
            930173 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930175;
            }
            930175 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(13, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930179;
            }
            930179 => {
                let a = s.read(0, 32, 0)?;
                let b = 118306910u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930184;
            }
            930184 => {
                let v = s.read(0, 32, 0)?;
                s.store(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 930190;
            }
            930190 => {
                let v = s.read(4, 64, 0)?;
                s.write(3, 64, 0, v);
                pc = 930193;
            }
            930193 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 930195;
            }
            930195 => {
                let v = ((0u64).wrapping_add(s.read(1, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930198;
            }
            930198 => {
                let a = s.read(0, 32, 0)?;
                let b = 1403300030u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930203;
            }
            930203 => {
                let a = s.read(0, 32, 0)?;
                let b = 3400022680u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930208;
            }
            930208 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(1, 32, 0, v);
                pc = 930210;
            }
            930210 => {
                let a = s.read(12, 32, 0)?;
                let b = 743393589u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 930217;
            }
            930217 => {
                let v = s.read(12, 64, 0)?;
                s.store(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930221;
            }
            930221 => {
                let a = s.read(1, 32, 0)?;
                let b = 2401661355u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 930227;
            }
            930227 => {
                let v = s.read(1, 64, 0)?;
                s.store(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930234;
            }
            930234 => {
                let v = s.load(
                    (18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930241;
            }
            930241 => {
                let a = s.read(0, 32, 0)?;
                let b = 3363015005u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930246;
            }
            930246 => {
                let a = s.read(0, 32, 0)?;
                let b = 991934901u64;
                let carry = false;
                let _ = s.arith(a, b, 32, true, carry);
                pc = 930251;
            }
            930251 => {
                let v = u64::from(s.cf?);
                s.write(1, 8, 0, v);
                pc = 930254;
            }
            930254 => {
                let v = s.load(
                    (18446744073709551296u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                s.write(4, 32, 0, v);
                pc = 930260;
            }
            930260 => {
                let a = s.read(1, 8, 0)?;
                let b = s.read(4, 8, 0)?;
                let v = s.logic(a ^ b, 8);
                s.write(1, 8, 0, v);
                pc = 930263;
            }
            930263 => {
                let v = s.logic(0, 32);
                s.write(5, 32, 0, v);
                pc = 930265;
            }
            930265 => {
                let a = s.read(0, 32, 0)?;
                let b = s.load(
                    (18446744073709551288u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let carry = false;
                let _ = s.arith(a, b, 32, true, carry);
                pc = 930271;
            }
            930271 => {
                let v = u64::from(s.cf?);
                s.write(5, 8, 0, v);
                pc = 930275;
            }
            930275 => {
                let a = s.read(1, 8, 0)?;
                let b = s.read(1, 8, 0)?;
                let _ = s.logic(a & b, 8);
                pc = 930277;
            }
            930277 => {
                let v = s.read(5, 32, 0)?;
                if s.zf? {
                    s.write(4, 32, 0, v);
                }
                pc = 930280;
            }
            930280 => {
                let v = s.read(4, 8, 0)?;
                s.write(0, 32, 0, v);
                pc = 930284;
            }
            930284 => {
                let v = s.read(0, 32, 0)?;
                s.write(1, 32, 0, v);
                pc = 930286;
            }
            930286 => {
                let a = s.read(1, 8, 0)?;
                let b = 1u64;
                let v = s.logic(a ^ b, 8);
                s.write(1, 8, 0, v);
                pc = 930289;
            }
            930289 => {
                let v = s.read(1, 8, 0)?;
                s.write(5, 32, 0, v);
                pc = 930292;
            }
            930292 => {
                let v = s.load(
                    (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 930299;
            }
            930299 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(8));
                s.write(5, 32, 0, v);
                pc = 930302;
            }
            930302 => {
                let a = s.read(0, 32, 0)?;
                let b = 87u64;
                let v = a.wrapping_mul(b);
                s.cf = None;
                s.zf = None;
                s.write(1, 32, 0, v);
                pc = 930305;
            }
            930305 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(1, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 930307;
            }
            930307 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930309;
            }
            930309 => {
                let v = s.read(0, 32, 0)? as u32 as i32 as i64 as u64;
                s.write(0, 64, 0, v);
                pc = 930311;
            }
            930311 => {
                let v = (18446744073708639922u64).wrapping_add(930318u64);
                s.write(1, 64, 0, v);
                pc = 930318;
            }
            930318 => {
                let v = ((s.load(
                    ((0u64).wrapping_add(s.read(1, 64, 0)?))
                        .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(4)),
                    4,
                    key,
                )?) as u32 as i32 as i64) as u64;
                s.write(0, 64, 0, v);
                pc = 930322;
            }
            930322 => {
                let v = (18446744073709549261u64).wrapping_add(930329u64);
                s.write(1, 64, 0, v);
                pc = 930329;
            }
            930329 => {
                let a = s.read(1, 64, 0)?;
                let b = s.read(0, 64, 0)?;
                let carry = false;
                let v = s.arith(a, b, 64, false, carry);
                s.write(1, 64, 0, v);
                pc = 930332;
            }
            930332 => {
                let v = ((s.read(5, 32, 0)?) as u32 as i32 as i64) as u64;
                s.write(12, 64, 0, v);
                pc = 930335;
            }
            930335 => {
                pc = s.read(1, 64, 0)?;
                continue;
            }
            930340 => {
                let v = s.load(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930347;
            }
            930347 => {
                let v = ((0u64).wrapping_add(s.read(10, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(10, 32, 0, v);
                pc = 930351;
            }
            930351 => {
                let v = s.load(
                    (18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930358;
            }
            930358 => {
                let v = ((0u64).wrapping_add(s.read(11, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 930362;
            }
            930362 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930369;
            }
            930369 => {
                let v = s.load(
                    (18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930376;
            }
            930376 => {
                let v = ((0u64).wrapping_add(s.read(15, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 930380;
            }
            930380 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930387;
            }
            930387 => {
                let v = s.load(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930394;
            }
            930394 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(2));
                s.write(0, 32, 0, v);
                pc = 930397;
            }
            930397 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930404;
            }
            930404 => {
                let v = ((18446744072226320284u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(14, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930412;
            }
            930412 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551296u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930419;
            }
            930419 => {
                let v = s.load(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930426;
            }
            930426 => {
                let v = s.read(3, 64, 0)?;
                s.write(14, 64, 0, v);
                pc = 930429;
            }
            930429 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930432;
            }
            930432 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930435;
            }
            930435 => {
                let a = s.read(0, 32, 0)?;
                let b = 1590172250u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930440;
            }
            930440 => {
                let a = s.read(0, 32, 0)?;
                let b = 3199414404u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930445;
            }
            930445 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930447;
            }
            930447 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 930450;
            }
            930450 => {
                let a = s.read(2, 32, 0)?;
                let b = 247309679u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930456;
            }
            930456 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930463;
            }
            930463 => {
                let a = s.read(8, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(8, 32, 0, v);
                pc = 930466;
            }
            930466 => {
                let v = ((0u64).wrapping_add(s.read(8, 64, 0)?))
                    .wrapping_add((s.read(8, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930470;
            }
            930470 => {
                let a = s.read(0, 32, 0)?;
                let b = 227594436u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930475;
            }
            930475 => {
                let a = s.read(0, 32, 0)?;
                let b = 1929955334u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930480;
            }
            930480 => {
                let a = s.read(8, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(8, 32, 0, v);
                pc = 930483;
            }
            930483 => {
                let v = s.read(8, 64, 0)?;
                s.store(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930490;
            }
            930490 => {
                let v = s.load(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930494;
            }
            930494 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930497;
            }
            930497 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930500;
            }
            930500 => {
                let a = s.read(0, 32, 0)?;
                let b = 1820639792u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930505;
            }
            930505 => {
                let a = s.read(0, 32, 0)?;
                let b = 2952310992u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930510;
            }
            930510 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 930512;
            }
            930512 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930516;
            }
            930516 => {
                let v = s.load(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(1, 64, 0, v);
                pc = 930520;
            }
            930520 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 930523;
            }
            930523 => {
                let v = ((0u64).wrapping_add(s.read(3, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930526;
            }
            930526 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(1, 32, 0, v);
                pc = 930528;
            }
            930528 => {
                let a = s.read(1, 32, 0)?;
                let b = 1509906461u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 930534;
            }
            930534 => {
                let v = ((0u64).wrapping_add(s.read(1, 64, 0)?))
                    .wrapping_add((s.read(1, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930537;
            }
            930537 => {
                let a = s.read(0, 32, 0)?;
                let b = 1526989930u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930542;
            }
            930542 => {
                let a = s.read(1, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(1, 32, 0, v);
                pc = 930544;
            }
            930544 => {
                let v = s.load(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930548;
            }
            930548 => {
                let v = s.load(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                s.write(0, 32, 0, v);
                pc = 930554;
            }
            930554 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 930556;
            }
            930556 => {
                let v = s.read(0, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 930558;
            }
            930558 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930561;
            }
            930561 => {
                let a = s.read(0, 32, 0)?;
                let b = 1487014346u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930566;
            }
            930566 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930568;
            }
            930568 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 930571;
            }
            930571 => {
                let a = s.read(2, 32, 0)?;
                let b = 743507173u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930577;
            }
            930577 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930581;
            }
            930581 => {
                let v = s.load(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930588;
            }
            930588 => {
                let a = s.read(2, 32, 0)?;
                let b = 2285963050u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930594;
            }
            930594 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 930596;
            }
            930596 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930599;
            }
            930599 => {
                let a = s.read(0, 32, 0)?;
                let b = 3413202574u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930604;
            }
            930604 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930606;
            }
            930606 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930609;
            }
            930609 => {
                let a = s.read(0, 32, 0)?;
                let b = 1706601287u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930614;
            }
            930614 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930621;
            }
            930621 => {
                let v = s.load(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930625;
            }
            930625 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(3, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 930627;
            }
            930627 => {
                let v = s.read(3, 32, 0)?;
                s.write(5, 32, 0, v);
                pc = 930629;
            }
            930629 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930632;
            }
            930632 => {
                let a = s.read(0, 32, 0)?;
                let b = 2555541426u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930637;
            }
            930637 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930639;
            }
            930639 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 930642;
            }
            930642 => {
                let a = s.read(2, 32, 0)?;
                let b = 1277770713u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930648;
            }
            930648 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930652;
            }
            930652 => {
                let v = s.read(14, 32, 0)?;
                s.write(3, 32, 0, v);
                pc = 930655;
            }
            930655 => {
                let a = s.read(3, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(3, 32, 0, v);
                pc = 930657;
            }
            930657 => {
                let v = s.read(3, 32, 0)?;
                s.write(0, 32, 0, v);
                pc = 930659;
            }
            930659 => {
                let v = s.load(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930663;
            }
            930663 => {
                let a = s.read(0, 32, 0)?;
                let b = s.read(2, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930665;
            }
            930665 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 930668;
            }
            930668 => {
                let a = s.read(2, 32, 0)?;
                let b = 1056963585u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930674;
            }
            930674 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930677;
            }
            930677 => {
                let a = s.read(0, 32, 0)?;
                let b = 2113927170u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930682;
            }
            930682 => {
                let a = s.read(0, 32, 0)?;
                let b = 2492868864u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930687;
            }
            930687 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(2, 32, 0, v);
                pc = 930689;
            }
            930689 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930693;
            }
            930693 => {
                let v = s.load(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(13, 64, 0, v);
                pc = 930700;
            }
            930700 => {
                let a = s.read(13, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(13, 32, 0, v);
                pc = 930703;
            }
            930703 => {
                let v = ((1325928556u64).wrapping_add(s.read(13, 64, 0)?))
                    .wrapping_add((s.read(13, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930711;
            }
            930711 => {
                let a = s.read(0, 32, 0)?;
                let b = 2630467344u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930716;
            }
            930716 => {
                let a = s.read(13, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(13, 32, 0, v);
                pc = 930719;
            }
            930719 => {
                let v = s.load(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(15, 64, 0, v);
                pc = 930726;
            }
            930726 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(15, 32, 0, v);
                pc = 930729;
            }
            930729 => {
                let v = ((0u64).wrapping_add(s.read(15, 64, 0)?))
                    .wrapping_add((s.read(15, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930733;
            }
            930733 => {
                let a = s.read(0, 32, 0)?;
                let b = 411847754u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930738;
            }
            930738 => {
                let a = s.read(0, 32, 0)?;
                let b = 3621374152u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930743;
            }
            930743 => {
                let a = s.read(15, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(15, 32, 0, v);
                pc = 930746;
            }
            930746 => {
                let v = s.load(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 930750;
            }
            930750 => {
                let a = s.read(4, 32, 0)?;
                let b = 1452665776u64;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 930756;
            }
            930756 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(5, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 930758;
            }
            930758 => {
                let v = s.read(5, 32, 0)?;
                s.write(8, 32, 0, v);
                pc = 930761;
            }
            930761 => {
                let v = ((0u64).wrapping_add(s.read(4, 64, 0)?))
                    .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930764;
            }
            930764 => {
                let a = s.read(0, 32, 0)?;
                let b = 434599186u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930769;
            }
            930769 => {
                let a = s.read(4, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(4, 32, 0, v);
                pc = 930771;
            }
            930771 => {
                let v = s.load(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(5, 64, 0, v);
                pc = 930778;
            }
            930778 => {
                let a = s.read(5, 32, 0)?;
                let b = 1815703878u64;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 930784;
            }
            930784 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(5, 32, 0, v);
                pc = 930787;
            }
            930787 => {
                let a = s.read(5, 32, 0)?;
                let b = 1509816300u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 930793;
            }
            930793 => {
                let v = ((0u64).wrapping_add(s.read(5, 64, 0)?))
                    .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930796;
            }
            930796 => {
                let a = s.read(0, 32, 0)?;
                let b = 86610110u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930801;
            }
            930801 => {
                let a = s.read(5, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(5, 32, 0, v);
                pc = 930803;
            }
            930803 => {
                let v = s.load(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(11, 64, 0, v);
                pc = 930810;
            }
            930810 => {
                let a = s.read(11, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(11, 32, 0, v);
                pc = 930813;
            }
            930813 => {
                let v = ((0u64).wrapping_add(s.read(11, 64, 0)?))
                    .wrapping_add((s.read(11, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930817;
            }
            930817 => {
                let a = s.read(0, 32, 0)?;
                let b = 3565687338u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930822;
            }
            930822 => {
                let a = s.read(0, 32, 0)?;
                let b = 4239798960u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930827;
            }
            930827 => {
                let a = s.read(11, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(11, 32, 0, v);
                pc = 930830;
            }
            930830 => {
                let v = s.load(
                    (18446744073709551280u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(9, 64, 0, v);
                pc = 930837;
            }
            930837 => {
                let v = ((0u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(9, 32, 0, v);
                pc = 930841;
            }
            930841 => {
                let a = s.read(9, 32, 0)?;
                let b = 1509816300u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 930848;
            }
            930848 => {
                let v = ((0u64).wrapping_add(s.read(9, 64, 0)?))
                    .wrapping_add((s.read(9, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930852;
            }
            930852 => {
                let a = s.read(0, 32, 0)?;
                let b = 3482144720u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930857;
            }
            930857 => {
                let a = s.read(9, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(9, 32, 0, v);
                pc = 930860;
            }
            930860 => {
                let v = s.load(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930864;
            }
            930864 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(8, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 930867;
            }
            930867 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930870;
            }
            930870 => {
                let a = s.read(0, 32, 0)?;
                let b = 532054512u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930875;
            }
            930875 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930877;
            }
            930877 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 930880;
            }
            930880 => {
                let a = s.read(2, 32, 0)?;
                let b = 266027256u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 930886;
            }
            930886 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930890;
            }
            930890 => {
                let v = s.read(12, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 930894;
            }
            930894 => {
                let v = s.load(
                    (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(12, 64, 0, v);
                pc = 930901;
            }
            930901 => {
                let v = ((0u64).wrapping_add(s.read(12, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(12, 32, 0, v);
                pc = 930905;
            }
            930905 => {
                let a = s.read(12, 32, 0)?;
                let b = 1509816300u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 930912;
            }
            930912 => {
                let v = ((0u64).wrapping_add(s.read(12, 64, 0)?))
                    .wrapping_add((s.read(12, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930916;
            }
            930916 => {
                let a = s.read(0, 32, 0)?;
                let b = 1309932120u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930921;
            }
            930921 => {
                let a = s.read(12, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(12, 32, 0, v);
                pc = 930924;
            }
            930924 => {
                let v = s.load(
                    (18446744073709551320u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 930931;
            }
            930931 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(8, 32, 0, v);
                pc = 930935;
            }
            930935 => {
                let a = s.read(8, 32, 0)?;
                let b = 1715337199u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(8, 32, 0, v);
                pc = 930942;
            }
            930942 => {
                let v = ((0u64).wrapping_add(s.read(8, 64, 0)?))
                    .wrapping_add((s.read(8, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930946;
            }
            930946 => {
                let a = s.read(0, 32, 0)?;
                let b = 2380173796u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930951;
            }
            930951 => {
                let a = s.read(8, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(8, 32, 0, v);
                pc = 930954;
            }
            930954 => {
                let a = s.read(10, 32, 0)?;
                let b = s.read(14, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(10, 32, 0, v);
                pc = 930957;
            }
            930957 => {
                let v = ((0u64).wrapping_add(s.read(10, 64, 0)?))
                    .wrapping_add((s.read(10, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930961;
            }
            930961 => {
                let a = s.read(0, 32, 0)?;
                let b = 214212018u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 930966;
            }
            930966 => {
                let a = s.read(0, 32, 0)?;
                let b = 215800674u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930971;
            }
            930971 => {
                let a = s.read(10, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(10, 32, 0, v);
                pc = 930974;
            }
            930974 => {
                let v = s.load(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(2, 64, 0, v);
                pc = 930981;
            }
            930981 => {
                let a = s.read(2, 32, 0)?;
                let b = s.load(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let v = s.logic(a ^ b, 32);
                s.write(2, 32, 0, v);
                pc = 930987;
            }
            930987 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 930990;
            }
            930990 => {
                let a = s.read(0, 32, 0)?;
                let b = 1888493584u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 930995;
            }
            930995 => {
                let a = s.read(0, 32, 0)?;
                let v = s.arith(0, a, 32, true, false);
                s.write(0, 32, 0, v);
                pc = 930997;
            }
            930997 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
                s.write(2, 32, 0, v);
                pc = 931000;
            }
            931000 => {
                let a = s.read(2, 32, 0)?;
                let b = 944246792u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(2, 32, 0, v);
                pc = 931006;
            }
            931006 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931013;
            }
            931013 => {
                let v = s.load(
                    (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931020;
            }
            931020 => {
                let v = ((18446744071824491191u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931027;
            }
            931027 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931034;
            }
            931034 => {
                let v = s.load(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931041;
            }
            931041 => {
                let v = ((18446744072011257150u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931048;
            }
            931048 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931055;
            }
            931055 => {
                let v = s.load(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931062;
            }
            931062 => {
                let v = ((18446744073372483419u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931069;
            }
            931069 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931076;
            }
            931076 => {
                let v = s.load(
                    (18446744073709551304u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(14, 64, 0, v);
                pc = 931083;
            }
            931083 => {
                let v = ((0u64).wrapping_add(s.read(14, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(14, 32, 0, v);
                pc = 931087;
            }
            931087 => {
                let a = s.read(14, 32, 0)?;
                let b = 1715357809u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(14, 32, 0, v);
                pc = 931094;
            }
            931094 => {
                let v = ((0u64).wrapping_add(s.read(14, 64, 0)?))
                    .wrapping_add((s.read(14, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931098;
            }
            931098 => {
                let a = s.read(0, 32, 0)?;
                let b = 1651879322u64;
                let v = s.logic(a & b, 32);
                s.write(0, 32, 0, v);
                pc = 931103;
            }
            931103 => {
                let a = s.read(14, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let carry = false;
                let v = s.arith(a, b, 32, true, carry);
                s.write(14, 32, 0, v);
                pc = 931106;
            }
            931106 => {
                let v = (18446744073708639127u64).wrapping_add(931113u64);
                s.write(0, 64, 0, v);
                pc = 931113;
            }
            931113 => {
                let v = s.load(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 931117;
            }
            931117 => {
                let v = ((s.load(
                    ((0u64).wrapping_add(s.read(0, 64, 0)?))
                        .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(4)),
                    4,
                    key,
                )?) as u32 as i32 as i64) as u64;
                s.write(0, 64, 0, v);
                pc = 931121;
            }
            931121 => {
                let v = (18446744073709550828u64).wrapping_add(931128u64);
                s.write(2, 64, 0, v);
                pc = 931128;
            }
            931128 => {
                let a = s.read(2, 64, 0)?;
                let b = s.read(0, 64, 0)?;
                let carry = false;
                let v = s.arith(a, b, 64, false, carry);
                s.write(2, 64, 0, v);
                pc = 931131;
            }
            931131 => {
                let v = (18446744073709551529u64).wrapping_add(s.read(3, 64, 0)?);
                s.write(0, 32, 0, v);
                pc = 931134;
            }
            931134 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931141;
            }
            931141 => {
                let v = s.load(
                    (18446744073709551296u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(3, 64, 0, v);
                pc = 931148;
            }
            931148 => {
                let v = s.load(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931155;
            }
            931155 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931158;
            }
            931158 => {
                let a = s.read(0, 32, 0)?;
                let b = 3805638884u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931163;
            }
            931163 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931170;
            }
            931170 => {
                let v = s.load(
                    (18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931177;
            }
            931177 => {
                let a = s.read(0, 32, 0)?;
                let b = 1u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931180;
            }
            931180 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931187;
            }
            931187 => {
                let v = s.load(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931194;
            }
            931194 => {
                let a = s.read(0, 32, 0)?;
                let b = 5033061u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931199;
            }
            931199 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931206;
            }
            931206 => {
                let v = s.load(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931210;
            }
            931210 => {
                let a = s.read(0, 32, 0)?;
                let b = 2386475392u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931215;
            }
            931215 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931219;
            }
            931219 => {
                let a = s.read(1, 32, 0)?;
                let b = 763494965u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(1, 32, 0, v);
                pc = 931225;
            }
            931225 => {
                let v = s.read(1, 64, 0)?;
                s.store(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931229;
            }
            931229 => {
                let v = s.load(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931233;
            }
            931233 => {
                let a = s.read(0, 32, 0)?;
                let b = 1246434432u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931238;
            }
            931238 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931242;
            }
            931242 => {
                let a = s.read(13, 32, 0)?;
                let b = 1978197950u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(13, 32, 0, v);
                pc = 931249;
            }
            931249 => {
                let v = s.read(13, 64, 0)?;
                s.store(
                    (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931256;
            }
            931256 => {
                let a = s.read(15, 32, 0)?;
                let b = 4164094601u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(15, 32, 0, v);
                pc = 931263;
            }
            931263 => {
                let v = s.read(15, 64, 0)?;
                s.store(
                    (18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931270;
            }
            931270 => {
                let a = s.read(4, 32, 0)?;
                let b = 217299593u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(4, 32, 0, v);
                pc = 931276;
            }
            931276 => {
                let v = s.read(4, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931280;
            }
            931280 => {
                let v = s.read(3, 64, 0)?;
                s.write(4, 64, 0, v);
                pc = 931283;
            }
            931283 => {
                let a = s.read(5, 32, 0)?;
                let b = 43305055u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(5, 32, 0, v);
                pc = 931289;
            }
            931289 => {
                let v = s.read(5, 64, 0)?;
                s.store(
                    (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931296;
            }
            931296 => {
                let v = s.load(
                    (18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931303;
            }
            931303 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(13, 32, 0, v);
                pc = 931307;
            }
            931307 => {
                let a = s.read(13, 32, 0)?;
                let b = 3207622156u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(13, 32, 0, v);
                pc = 931314;
            }
            931314 => {
                let a = s.read(11, 32, 0)?;
                let b = 1755259501u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(11, 32, 0, v);
                pc = 931321;
            }
            931321 => {
                let v = s.read(11, 64, 0)?;
                s.store(
                    (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931328;
            }
            931328 => {
                let v = s.load(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931335;
            }
            931335 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931338;
            }
            931338 => {
                let a = s.read(0, 32, 0)?;
                let b = 2260444188u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931343;
            }
            931343 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931350;
            }
            931350 => {
                let a = s.read(9, 32, 0)?;
                let b = 1741072360u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(9, 32, 0, v);
                pc = 931357;
            }
            931357 => {
                let a = s.read(12, 32, 0)?;
                let b = 654966060u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(12, 32, 0, v);
                pc = 931364;
            }
            931364 => {
                let v = s.load(
                    (18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931371;
            }
            931371 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931374;
            }
            931374 => {
                let a = s.read(0, 32, 0)?;
                let b = 2971436717u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931379;
            }
            931379 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931386;
            }
            931386 => {
                let a = s.read(8, 32, 0)?;
                let b = 1190086898u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(8, 32, 0, v);
                pc = 931393;
            }
            931393 => {
                let v = s.read(8, 64, 0)?;
                s.store(
                    (18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931400;
            }
            931400 => {
                let v = s.load(
                    (18446744073709551376u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(0, 64, 0, v);
                pc = 931407;
            }
            931407 => {
                let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
                    .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931410;
            }
            931410 => {
                let a = s.read(0, 32, 0)?;
                let b = 1644186614u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931415;
            }
            931415 => {
                let v = s.read(0, 64, 0)?;
                s.store(
                    (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931422;
            }
            931422 => {
                let v = s.read(14, 64, 0)?;
                s.write(0, 64, 0, v);
                pc = 931425;
            }
            931425 => {
                let a = s.read(10, 32, 0)?;
                let b = 2899360906u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(10, 32, 0, v);
                pc = 931432;
            }
            931432 => {
                let a = s.read(0, 32, 0)?;
                let b = 825939661u64;
                let carry = false;
                let v = s.arith(a, b, 32, false, carry);
                s.write(0, 32, 0, v);
                pc = 931437;
            }
            931437 => {
                let v = s.load(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(1, 64, 0, v);
                pc = 931441;
            }
            931441 => {
                let v = s.load(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(11, 64, 0, v);
                pc = 931448;
            }
            931448 => {
                let v = s.load(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                s.write(15, 32, 0, v);
                pc = 931455;
            }
            931455 => {
                let v = s.load(
                    (18446744073709551112u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(8, 64, 0, v);
                pc = 931462;
            }
            931462 => {
                let v = s.load(
                    (18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(14, 64, 0, v);
                pc = 931469;
            }
            931469 => {
                pc = s.read(2, 64, 0)?;
                continue;
            }
            931474 => {
                let v = s.load(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                s.write(3, 32, 0, v);
                pc = 931480;
            }
            931480 => {
                let a = s.read(3, 32, 0)?;
                let b = 845642057u64;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 931486;
            }
            931486 => {
                let v = (2u64).wrapping_add(s.read(12, 64, 0)?);
                s.write(8, 32, 0, v);
                pc = 931491;
            }
            931491 => {
                let v = s.load(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(4, 64, 0, v);
                pc = 931495;
            }
            931495 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(4, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 931497;
            }
            931497 => {
                let v = s.load(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    key,
                )?;
                s.write(5, 64, 0, v);
                pc = 931504;
            }
            931504 => {
                let a = s.read(3, 32, 0)?;
                let b = s.read(5, 32, 0)?;
                let v = s.logic(a ^ b, 32);
                s.write(3, 32, 0, v);
                pc = 931506;
            }
            931506 => {
                let v = s.read(3, 32, 0)?;
                s.write(0, 32, 0, v);
                pc = 931508;
            }
            931508 => {
                let a = s.read(0, 32, 0)?;
                let count = (16u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(0, 32, 0, v);
                pc = 931511;
            }
            931511 => {
                let v = s.read(3, 32, 0)?;
                s.write(1, 32, 0, v);
                pc = 931513;
            }
            931513 => {
                let a = s.read(1, 32, 0)?;
                let count = (8u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(1, 32, 0, v);
                pc = 931516;
            }
            931516 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 931518;
            }
            931518 => {
                let a = s.read(2, 32, 0)?;
                let count = (24u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(2, 32, 0, v);
                pc = 931521;
            }
            931521 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931525;
            }
            931525 => {
                let a = s.read(2, 8, 0)?;
                let b = 115u64;
                let v = s.logic(a ^ b, 8);
                s.write(2, 8, 0, v);
                pc = 931528;
            }
            931528 => {
                let v = s.read(2, 8, 0)?;
                s.store(
                    (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
                    1,
                    v,
                )?;
                pc = 931531;
            }
            931531 => {
                let v = s.read(0, 32, 0)?;
                s.store(
                    (18446744073709551040u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 931537;
            }
            931537 => {
                let a = s.read(0, 8, 0)?;
                let b = 217u64;
                let v = s.logic(a ^ b, 8);
                s.write(0, 8, 0, v);
                pc = 931539;
            }
            931539 => {
                let v = s.read(0, 8, 0)?;
                s.store(
                    (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
                    1,
                    v,
                )?;
                pc = 931542;
            }
            931542 => {
                let a = s.load(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    key,
                )?;
                let b = 2114319343u64;
                let v = s.logic(a ^ b, 32);
                s.store(
                    (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 931552;
            }
            931552 => {
                let v = s.read(1, 32, 0)?;
                s.write(0, 32, 0, v);
                pc = 931554;
            }
            931554 => {
                let a = s.read(0, 32, 0)?;
                let count = (7u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (32 - count)) & 1 != 0)
                    } else {
                        None
                    };
                    v = (a.wrapping_shl(count)) & mask(32);
                    s.zf = Some(v == 0);
                }
                s.write(0, 32, 0, v);
                pc = 931557;
            }
            931557 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 931559;
            }
            931559 => {
                let a = s.read(2, 32, 0)?;
                let count = (9u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(2, 32, 0, v);
                pc = 931562;
            }
            931562 => {
                let a = s.read(2, 32, 0)?;
                let b = 127u64;
                let v = s.logic(a & b, 32);
                s.write(2, 32, 0, v);
                pc = 931565;
            }
            931565 => {
                let a = s.read(2, 32, 0)?;
                let b = s.read(0, 32, 0)?;
                let v = s.logic(a | b, 32);
                s.write(2, 32, 0, v);
                pc = 931567;
            }
            931567 => {
                let v = s.read(2, 32, 0)?;
                s.store(
                    (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 931570;
            }
            931570 => {
                let a = s.read(4, 32, 0)?;
                let b = 1645778068u64;
                let v = s.logic(a ^ b, 32);
                s.write(4, 32, 0, v);
                pc = 931576;
            }
            931576 => {
                let v = s.read(4, 64, 0)?;
                s.store(
                    (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931580;
            }
            931580 => {
                let a = s.read(5, 32, 0)?;
                let b = 377033200u64;
                let v = s.logic(a ^ b, 32);
                s.write(5, 32, 0, v);
                pc = 931586;
            }
            931586 => {
                let v = s.read(5, 64, 0)?;
                s.store(
                    (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931593;
            }
            931593 => {
                let v = s.read(3, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 931595;
            }
            931595 => {
                let a = s.read(2, 8, 0)?;
                let b = 76u64;
                let v = s.logic(a ^ b, 8);
                s.write(2, 8, 0, v);
                pc = 931598;
            }
            931598 => {
                let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
                    .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
                s.write(0, 32, 0, v);
                pc = 931601;
            }
            931601 => {
                let a = s.read(0, 8, 0)?;
                let b = 118u64;
                let v = s.logic(a & b, 8);
                s.write(0, 8, 0, v);
                pc = 931603;
            }
            931603 => {
                let a = s.read(2, 8, 0)?;
                let b = s.read(0, 8, 0)?;
                let carry = false;
                let v = s.arith(a, b, 8, true, carry);
                s.write(2, 8, 0, v);
                pc = 931605;
            }
            931605 => {
                let a = s.read(2, 8, 0)?;
                let b = 59u64;
                let carry = false;
                let v = s.arith(a, b, 8, false, carry);
                s.write(2, 8, 0, v);
                pc = 931608;
            }
            931608 => {
                let v = s.read(2, 64, 0)?;
                s.store(
                    (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
                    8,
                    v,
                )?;
                pc = 931612;
            }
            931612 => {
                let v = s.read(1, 32, 0)?;
                s.store(
                    (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 931615;
            }
            931615 => {
                let v = s.read(1, 32, 0)?;
                s.write(2, 32, 0, v);
                pc = 931617;
            }
            931617 => {
                let a = s.read(2, 8, 0)?;
                let b = 194u64;
                let v = s.logic(a ^ b, 8);
                s.write(2, 8, 0, v);
                pc = 931620;
            }
            931620 => {
                let v = s.read(3, 32, 0)?;
                s.store(
                    (18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?),
                    4,
                    v,
                )?;
                pc = 931626;
            }
            931626 => {
                let v = s.read(3, 32, 0)?;
                s.write(0, 32, 0, v);
                pc = 931628;
            }
            931628 => {
                let a = s.read(0, 32, 0)?;
                let count = (7u64 & 31) as u32;
                let mut v = a;
                if count != 0 {
                    s.cf = if count <= 32 {
                        Some((a >> (count - 1)) & 1 != 0)
                    } else {
                        None
                    };
                    v = a.wrapping_shr(count);
                    s.zf = Some(v == 0);
                }
                s.write(0, 32, 0, v);
                pc = 931631;
            }
            931631 => {
                let a = s.read(0, 8, 0)?;
                let b = 174u64;
                let v = s.logic(a & b, 8);
                s.write(0, 8, 0, v);
                pc = 931633;
            }
            931633 => {
                let a = s.read(0, 8, 0)?;
                let b = 132u64;
                let v = s.logic(a ^ b, 8);
                s.write(0, 8, 0, v);
                pc = 931635;
            }
            931635 => {
                let a = s.read(2, 8, 0)?;
                let b = s.read(0, 8, 0)?;
                let carry = false;
                let v = s.arith(a, b, 8, true, carry);
                s.write(2, 8, 0, v);
                pc = 931637;
            }
            931637 => {
                let a = s.read(2, 8, 0)?;
                let b = 87u64;
                let carry = false;
                let v = s.arith(a, b, 8, false, carry);
                s.write(2, 8, 0, v);
                pc = 931640;
            }
            931640 => {
                let v = s.read(2, 8, 0)?;
                s.store(
                    (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
                    1,
                    v,
                )?;
                pc = 931643;
            }
            931643 => {
                let words =
                    [0x108, 0x90, 0x48, 0x98].map(|o| s.load(FRAME - o, 4, key).map(|v| v as u32));
                let indices = [0x40, 0x38, 0x50, 0x78, 0x70]
                    .map(|o| s.load(FRAME - o, 1, key).map(|v| v as u8));
                return Some((
                    [words[0]?, words[1]?, words[2]?, words[3]?],
                    [
                        indices[0]?,
                        indices[1]?,
                        indices[2]?,
                        indices[3]?,
                        indices[4]?,
                    ],
                ));
            }
            _ => return None,
        }
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_scratch_and_register_reads_are_rejected() {
        let mut state = State {
            r: [0; 16],
            known: [0; 16],
            mem: [0; 0x700],
            valid: [false; 0x700],
            cf: None,
            zf: None,
        };
        assert_eq!(state.load(FRAME - 8, 8, &[0; 16]), None);
        state.store(FRAME - 8, 1, 7).unwrap();
        assert_eq!(state.load(FRAME - 8, 1, &[0; 16]), Some(7));
        assert_eq!(state.load(FRAME - 8, 8, &[0; 16]), None);
        state.write(0, 8, 0, 5);
        assert_eq!(state.read(0, 8, 0), Some(5));
        assert_eq!(state.read(0, 32, 0), None);
        assert_eq!(state.load(0, 1, &[0; 16]), None);
    }
}

#[cfg(test)]
mod input_contract_tests {
    #[test]
    fn unsupported_input_lengths_reject() {
        assert_eq!(super::derive(&[]), None);
        assert_eq!(super::derive(&[0; 17]), None);
        assert_eq!(super::derive(&[0; 143]), None);
        assert_eq!(super::derive(&[0; 145]), None);
    }
}
