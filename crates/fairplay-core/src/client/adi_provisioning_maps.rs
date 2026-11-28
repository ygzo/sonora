// Generated bounded map builder. No captured account data or native calls.
#![allow(dead_code, unused_parens)]
const FRAME: u64 = 1u64 << 40;
const OBJECT: u64 = 3u64 << 40;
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
    out: [u8; 0x2a80],
    out_valid: [bool; 0x2a80],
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
    fn load(&self, a: u64, n: usize) -> Option<u64> {
        let mut v = 0;
        for j in 0..n {
            let p = a.checked_add(j as u64)?;
            let b = if (FRAME - 0x700..FRAME).contains(&p) {
                let k = (p - (FRAME - 0x700)) as usize;
                if !self.valid[k] {
                    return None;
                }
                self.mem[k]
            } else if (OBJECT..OBJECT + 0x2a80).contains(&p) {
                let k = (p - OBJECT) as usize;
                if !self.out_valid[k] {
                    return None;
                }
                self.out[k]
            } else {
                immutable(p)?
            };
            v |= u64::from(b) << (8 * j);
        }
        Some(v)
    }
    fn store(&mut self, a: u64, n: usize, v: u64) -> Option<()> {
        if a >= FRAME - 0x700 && a.checked_add(n as u64)? <= FRAME {
            for j in 0..n {
                let k = (a - (FRAME - 0x700)) as usize + j;
                self.mem[k] = (v >> (8 * j)) as u8;
                self.valid[k] = true;
            }
            Some(())
        } else if a >= OBJECT && a.checked_add(n as u64)? <= OBJECT + 0x2a80 {
            for j in 0..n {
                let k = (a - OBJECT) as usize + j;
                self.out[k] = (v >> (8 * j)) as u8;
                self.out_valid[k] = true;
            }
            Some(())
        } else {
            None
        }
    }
}

fn immutable(a: u64) -> Option<u8> {
    Some(match a {
        117040..=117295 => [
            240, 33, 61, 88, 108, 253, 153, 84, 224, 65, 93, 72, 92, 29, 185, 68, 171, 102, 130,
            19, 39, 66, 222, 15, 203, 86, 114, 51, 71, 50, 206, 47, 243, 222, 122, 219, 15, 154,
            182, 119, 227, 254, 154, 203, 255, 186, 214, 103, 8, 201, 101, 240, 36, 133, 161, 140,
            40, 185, 85, 16, 68, 117, 145, 172, 184, 25, 181, 160, 116, 53, 81, 220, 216, 9, 165,
            192, 148, 37, 65, 252, 163, 46, 202, 139, 95, 74, 102, 199, 147, 78, 234, 123, 79, 106,
            134, 183, 251, 22, 50, 99, 215, 146, 46, 191, 27, 6, 34, 131, 247, 130, 30, 223, 64,
            209, 237, 168, 28, 77, 233, 4, 48, 241, 13, 152, 12, 109, 9, 244, 83, 62, 218, 59, 175,
            58, 86, 23, 67, 94, 250, 43, 159, 90, 118, 7, 104, 41, 197, 80, 196, 37, 65, 44, 136,
            25, 181, 112, 228, 21, 49, 76, 144, 193, 221, 248, 204, 93, 249, 180, 128, 225, 253,
            232, 188, 125, 25, 164, 75, 6, 34, 179, 135, 162, 62, 111, 107, 246, 18, 211, 167, 146,
            46, 143, 155, 182, 210, 3, 55, 242, 142, 31, 187, 166, 194, 35, 87, 226, 126, 63, 224,
            113, 141, 72, 124, 173, 73, 100, 208, 145, 173, 56, 108, 205, 105, 84, 24, 121, 21, 0,
            20, 213, 241, 124, 56, 105, 5, 32, 52, 197, 225, 156, 3, 142, 42, 235, 255, 234, 6,
            103, 243, 174, 74, 219, 239, 10, 38, 87,
        ][(a - 117040) as usize],
        158432..=158687 => [
            51, 48, 33, 6, 204, 225, 110, 123, 169, 142, 187, 184, 246, 3, 84, 105, 184, 205, 154,
            167, 103, 100, 21, 250, 34, 47, 64, 85, 157, 130, 239, 236, 165, 194, 143, 148, 90, 79,
            0, 237, 23, 28, 45, 74, 136, 117, 226, 215, 70, 59, 44, 25, 217, 246, 131, 136, 180,
            161, 206, 195, 11, 16, 97, 126, 172, 185, 6, 27, 99, 72, 121, 118, 142, 163, 52, 65, 1,
            254, 235, 208, 79, 52, 165, 162, 224, 237, 250, 15, 45, 42, 215, 188, 130, 151, 104,
            117, 58, 39, 152, 141, 213, 218, 231, 4, 32, 21, 194, 175, 111, 140, 93, 98, 193, 198,
            19, 48, 110, 91, 140, 129, 155, 184, 73, 78, 20, 9, 246, 227, 178, 175, 160, 133, 77,
            98, 239, 252, 40, 13, 58, 55, 119, 132, 213, 234, 57, 78, 27, 40, 230, 227, 148, 121,
            163, 176, 193, 214, 28, 1, 110, 107, 36, 65, 14, 19, 219, 208, 129, 110, 150, 155, 172,
            201, 9, 246, 99, 88, 199, 188, 173, 154, 88, 117, 2, 7, 53, 34, 79, 68, 138, 143, 224,
            253, 45, 58, 135, 156, 226, 199, 248, 245, 15, 36, 181, 194, 128, 125, 106, 79, 206,
            179, 36, 33, 97, 110, 123, 144, 172, 169, 86, 59, 3, 24, 233, 246, 187, 168, 25, 14,
            84, 89, 102, 131, 161, 150, 67, 48, 238, 11, 220, 225, 64, 69, 146, 175, 239, 220, 13,
            2, 26, 55, 200, 205, 149, 138, 119, 100,
        ][(a - 158432) as usize],
        245152..=245407 => [
            183, 120, 207, 20, 198, 255, 142, 75, 17, 78, 209, 130, 160, 85, 144, 185, 219, 244,
            123, 8, 42, 187, 250, 255, 253, 130, 181, 190, 76, 73, 180, 53, 123, 116, 155, 8, 10,
            123, 218, 191, 93, 194, 21, 254, 108, 73, 84, 181, 23, 120, 175, 148, 230, 191, 174,
            11, 177, 142, 113, 194, 128, 213, 240, 185, 107, 36, 11, 56, 250, 43, 74, 239, 77, 114,
            133, 46, 92, 249, 196, 229, 7, 40, 31, 196, 214, 111, 30, 59, 161, 62, 225, 242, 112,
            133, 96, 233, 167, 168, 63, 196, 182, 47, 254, 251, 1, 126, 65, 50, 144, 133, 0, 105,
            203, 36, 235, 184, 26, 235, 106, 175, 237, 178, 37, 110, 60, 121, 36, 229, 142, 63,
            230, 27, 223, 8, 103, 20, 40, 85, 168, 73, 121, 30, 169, 194, 226, 11, 66, 223, 243,
            148, 3, 24, 196, 89, 188, 213, 85, 98, 125, 14, 66, 75, 162, 31, 19, 148, 163, 152,
            100, 217, 220, 213, 53, 34, 93, 206, 46, 127, 134, 91, 191, 136, 199, 20, 136, 85, 136,
            201, 153, 222, 201, 130, 82, 27, 50, 111, 35, 100, 51, 232, 116, 169, 108, 37, 69, 242,
            237, 30, 62, 79, 22, 171, 207, 88, 87, 100, 152, 37, 24, 25, 169, 174, 89, 210, 158,
            143, 118, 235, 239, 88, 247, 228, 56, 165, 56, 25, 137, 110, 57, 146, 242, 91, 210,
            175, 3, 228, 147, 232, 212, 169, 76, 165, 101, 178, 13, 222,
        ][(a - 245152) as usize],
        255648..=255903 => [
            43, 243, 250, 16, 86, 24, 31, 43, 0, 6, 1, 177, 117, 113, 92, 6, 67, 251, 226, 200,
            110, 32, 39, 3, 168, 126, 89, 249, 29, 233, 180, 78, 84, 10, 181, 149, 1, 173, 88, 50,
            183, 143, 38, 204, 170, 124, 3, 159, 188, 66, 205, 157, 105, 229, 208, 154, 143, 87,
            206, 68, 130, 68, 171, 23, 71, 207, 86, 172, 250, 124, 3, 79, 228, 42, 165, 21, 209,
            13, 120, 226, 223, 87, 190, 228, 146, 4, 139, 167, 12, 34, 125, 221, 249, 5, 80, 170,
            240, 102, 145, 177, 37, 145, 188, 214, 27, 51, 74, 176, 134, 152, 159, 251, 88, 158,
            169, 185, 141, 201, 180, 190, 243, 251, 242, 40, 94, 96, 71, 115, 130, 156, 163, 103,
            175, 191, 198, 132, 169, 93, 88, 90, 28, 202, 181, 173, 170, 148, 123, 47, 215, 183,
            190, 108, 65, 229, 192, 146, 180, 82, 29, 229, 189, 161, 76, 254, 104, 70, 241, 153,
            78, 248, 143, 99, 67, 227, 106, 56, 21, 233, 116, 246, 192, 142, 121, 241, 54, 176, 39,
            235, 43, 155, 2, 192, 222, 56, 191, 67, 147, 227, 106, 232, 77, 193, 60, 126, 56, 166,
            17, 73, 134, 176, 23, 139, 59, 91, 226, 80, 101, 201, 36, 54, 80, 174, 249, 1, 153,
            189, 232, 90, 204, 234, 21, 125, 114, 220, 243, 7, 223, 63, 70, 84, 241, 5, 16, 82, 36,
            50, 29, 85, 90, 148, 139, 143, 199, 247, 222, 220,
        ][(a - 255648) as usize],
        _ => return None,
    })
}
pub(super) fn raw(source: &[u8; 64]) -> Option<[[u8; 256]; 4]> {
    let mut s = State {
        r: [0; 16],
        known: [0; 16],
        mem: [0; 0x700],
        valid: [false; 0x700],
        out: [0; 0x2a80],
        out_valid: [false; 0x2a80],
    };
    let byte = source[43];
    let mut v = 141u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1512, 4, u64::from(v))?;
    let byte = source[8];
    let mut v = 123u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1408, 4, u64::from(v))?;
    let byte = source[19];
    let mut v = 122u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1344, 4, u64::from(v))?;
    let byte = source[61];
    let mut v = 231u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1328, 4, u64::from(v))?;
    let byte = source[33];
    let mut v = 11u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1296, 4, u64::from(v))?;
    let byte = source[0];
    let mut v = 44u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1288, 4, u64::from(v))?;
    let byte = source[20];
    let mut v = 19u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1280, 4, u64::from(v))?;
    let byte = source[47];
    let mut v = 131u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1264, 4, u64::from(v))?;
    let byte = source[45];
    let mut v = 92u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1256, 4, u64::from(v))?;
    let byte = source[32];
    let mut v = 171u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1248, 4, u64::from(v))?;
    let byte = source[26];
    let mut v = 50u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1216, 4, u64::from(v))?;
    let byte = source[52];
    let mut v = 146u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1208, 4, u64::from(v))?;
    let byte = source[38];
    let mut v = 48u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1200, 4, u64::from(v))?;
    let byte = source[42];
    let mut v = 110u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1192, 4, u64::from(v))?;
    let byte = source[31];
    let mut v = 197u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1184, 4, u64::from(v))?;
    let byte = source[37];
    let mut v = 227u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1176, 4, u64::from(v))?;
    let byte = source[51];
    let mut v = 91u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1168, 4, u64::from(v))?;
    let byte = source[25];
    let mut v = 161u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1160, 4, u64::from(v))?;
    let byte = source[40];
    let mut v = 212u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 1032, 4, u64::from(v))?;
    let byte = source[30];
    let mut v = 162u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 856, 4, u64::from(v))?;
    let byte = source[2];
    let mut v = 194u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 848, 4, u64::from(v))?;
    let byte = source[10];
    let mut v = 31u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 840, 4, u64::from(v))?;
    let byte = source[50];
    let mut v = 30u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 832, 4, u64::from(v))?;
    let byte = source[62];
    let mut v = 234u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 824, 4, u64::from(v))?;
    let byte = source[18];
    let mut v = 108u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 816, 4, u64::from(v))?;
    let byte = source[14];
    let mut v = 152u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 808, 4, u64::from(v))?;
    let byte = source[58];
    let mut v = 128u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 800, 4, u64::from(v))?;
    let byte = source[34];
    let mut v = 87u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 792, 4, u64::from(v))?;
    let byte = source[13];
    let mut v = 209u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 784, 4, u64::from(v))?;
    let byte = source[53];
    let mut v = 17u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 776, 4, u64::from(v))?;
    let byte = source[46];
    let mut v = 199u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 760, 4, u64::from(v))?;
    let byte = source[54];
    let mut v = 189u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 752, 4, u64::from(v))?;
    let byte = source[7];
    let mut v = 85u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 736, 4, u64::from(v))?;
    let byte = source[55];
    let mut v = 255u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 704, 4, u64::from(v))?;
    let byte = source[17];
    let mut v = 47u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 696, 4, u64::from(v))?;
    let byte = source[60];
    let mut v = 196u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 688, 4, u64::from(v))?;
    let byte = source[48];
    let mut v = 126u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 680, 4, u64::from(v))?;
    let byte = source[1];
    let mut v = 245u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 656, 4, u64::from(v))?;
    let byte = source[59];
    let mut v = 18u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 648, 4, u64::from(v))?;
    let byte = source[3];
    let mut v = 210u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 640, 4, u64::from(v))?;
    let byte = source[11];
    let mut v = 99u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 592, 4, u64::from(v))?;
    let byte = source[15];
    let mut v = 17u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 584, 4, u64::from(v))?;
    let byte = source[24];
    let mut v = 154u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 576, 4, u64::from(v))?;
    let byte = source[22];
    let mut v = 28u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 536, 4, u64::from(v))?;
    let byte = source[21];
    let mut v = 39u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 512, 4, u64::from(v))?;
    let byte = source[57];
    let mut v = 128u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 504, 4, u64::from(v))?;
    let byte = source[12];
    let mut v = 195u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 496, 4, u64::from(v))?;
    let byte = source[27];
    let mut v = 99u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 448, 4, u64::from(v))?;
    let byte = source[9];
    let mut v = 88u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 440, 4, u64::from(v))?;
    let byte = source[6];
    let mut v = 92u8;
    for (bit, column) in [51, 61, 97, 70, 62, 119, 86, 130].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 432, 4, u64::from(v))?;
    let byte = source[4];
    let mut v = 141u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 400, 4, u64::from(v))?;
    let byte = source[16];
    let mut v = 114u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 344, 4, u64::from(v))?;
    let byte = source[41];
    let mut v = 239u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 336, 4, u64::from(v))?;
    let byte = source[56];
    let mut v = 2u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 328, 4, u64::from(v))?;
    let byte = source[44];
    let mut v = 12u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 320, 4, u64::from(v))?;
    let byte = source[29];
    let mut v = 122u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 312, 4, u64::from(v))?;
    let byte = source[36];
    let mut v = 48u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 304, 4, u64::from(v))?;
    let byte = source[23];
    let mut v = 45u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 296, 4, u64::from(v))?;
    let byte = source[39];
    let mut v = 51u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 288, 4, u64::from(v))?;
    let byte = source[28];
    let mut v = 225u8;
    for (bit, column) in [46, 40, 201, 185, 131, 39, 196, 179].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 280, 4, u64::from(v))?;
    let byte = source[35];
    let mut v = 91u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 256, 4, u64::from(v))?;
    let byte = source[5];
    let mut v = 131u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 248, 4, u64::from(v))?;
    let byte = source[49];
    let mut v = 37u8;
    for (bit, column) in [108, 20, 55, 10, 128, 70, 176, 221].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 240, 4, u64::from(v))?;
    let byte = source[63];
    let mut v = 189u8;
    for (bit, column) in [24, 235, 36, 130, 222, 42, 232, 138].iter().enumerate() {
        if byte & (1 << bit) != 0 {
            v ^= column;
        }
    }
    s.store(FRAME - 232, 4, u64::from(v))?;
    s.store(FRAME - 192, 8, 245152)?;
    s.store(FRAME - 160, 8, 158432)?;
    s.store(FRAME - 136, 8, 255648)?;
    s.store(FRAME - 224, 8, 117040)?;
    s.store(FRAME - 48, 8, OBJECT + 0)?;
    s.store(FRAME - 384, 8, OBJECT + 10624)?;
    for index in 0u64..256 {
        s.r = [0; 16];
        s.known = [0; 16];
        s.write(1, 64, 0, 1239);
        s.write(6, 64, 0, FRAME);
        s.write(5, 32, 0, index ^ 0x52bd3067);
        let v = s.read(1, 64, 0)?;
        s.store(
            (18446744073709551400u64).wrapping_add(s.read(6, 64, 0)?),
            8,
            v,
        )?;
        let v = s.read(5, 32, 0)?;
        s.write(14, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let v = !a;
        s.write(14, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 1u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
            .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
        s.write(15, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(4, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = 2u64;
        let v = a ^ b;
        s.write(15, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = 2u64;
        let v = a & b;
        s.write(4, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(8, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709551080u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(9, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(11, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(10, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.load((18446744073709551320u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(1, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(3, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
            .wrapping_add((s.read(15, 64, 0)?).wrapping_mul(1));
        s.write(12, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = 18446744073709551615u64;
        let v = a.wrapping_add(b);
        s.write(12, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = 4u64;
        let v = a & b;
        s.write(3, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550792u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(2, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709551216u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(1, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(4, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709551296u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(4, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550768u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(4, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709551288u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550816u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(2, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(8, 32, 0)?;
        let b = s.load((18446744073709550928u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(8, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709551104u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(8, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709551272u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(4, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550856u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(5, 32, 0)?;
        s.write(8, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.store(
            (18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(5, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = 8u64;
        let v = a & b;
        s.write(2, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = 16u64;
        let v = a & b;
        s.write(8, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550832u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550968u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709551176u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.load((18446744073709550776u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.load((18446744073709551336u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(10, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(5, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.load((18446744073709551112u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.read(10, 32, 0)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709551032u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550976u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550800u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550824u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(2, 32, 0)?;
        s.write(10, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(4, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709551120u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(15, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = s.load((18446744073709550880u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(15, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = s.read(2, 32, 0)?;
        let v = a ^ b;
        s.write(15, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709551376u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(9, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709551168u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(9, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709551024u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(4, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550784u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(4, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550960u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(8, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550912u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(10, 32, 0)?;
        let b = s.load((18446744073709551040u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(10, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = s.load((18446744073709550920u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(8, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = s.read(10, 32, 0)?;
        let v = a ^ b;
        s.write(8, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(9, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = 32u64;
        let v = a & b;
        s.write(9, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = 64u64;
        let v = a & b;
        s.write(14, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709550808u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550408u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(2, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(9, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550352u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709550440u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(4, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550584u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.load((18446744073709550360u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(10, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709550936u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(3, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709550456u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(3, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709550760u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550320u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.store(
            (18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(9, 32, 0)?;
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709550864u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let v = s.read(14, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709550840u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(11, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709550448u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(9, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(5, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.load((18446744073709550328u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(5, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.read(9, 32, 0)?;
        let v = a ^ b;
        s.write(5, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.store(
            (18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709550432u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709550368u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.store(
            (18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.load((18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        s.write(9, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = 128u64;
        let v = a & b;
        s.write(9, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709550288u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.read(1, 32, 0)?;
        let v = a ^ b;
        s.write(11, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(11, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.load((18446744073709550104u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(8, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(13, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(5, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.load((18446744073709550416u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(5, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.read(15, 32, 0)?;
        let v = a ^ b;
        s.write(5, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.load((18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(5, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.write(15, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.write(8, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.write(0, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.write(13, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.store(
            (18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let v = s.read(12, 32, 0)?;
        s.write(14, 32, 0, v);
        let v = s.read(12, 32, 0)?;
        s.store(
            (18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?),
            4,
            v,
        )?;
        let a = s.read(12, 32, 0)?;
        let b = s.load((18446744073709551368u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(12, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(12, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.read(4, 32, 0)?;
        let v = a ^ b;
        s.write(5, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.load((18446744073709551304u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(5, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a ^ b;
        s.write(5, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709550208u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709551432u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.load((18446744073709551528u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.load((18446744073709551184u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(13, 32, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = s.read(13, 32, 0)?;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.load((18446744073709550336u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.load((18446744073709551416u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.load((18446744073709551344u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(11, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.load((18446744073709551504u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.read(10, 32, 0)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = s.load((18446744073709551280u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(15, 32, 0, v);
        let a = s.read(11, 32, 0)?;
        let b = s.read(15, 32, 0)?;
        let v = a ^ b;
        s.write(11, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709550272u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709551464u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(4, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = s.load((18446744073709551312u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(8, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.read(8, 32, 0)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709551536u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.load((18446744073709551352u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(4, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = s.load((18446744073709551360u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(14, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = s.read(14, 32, 0)?;
        let v = a ^ b;
        s.write(4, 32, 0, v);
        let v = s.read(1, 32, 0)?;
        s.write(8, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(8, 32, 0, v);
        let v = s.read(1, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 230u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(8, 32, 0, v);
        let v = s.read(11, 32, 0)?;
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(10, 32, 0, v);
        let v = s.read(11, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 218u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(10, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.write(15, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(15, 32, 0, v);
        let v = s.read(5, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 72u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(15, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(12, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = s.load((18446744073709550424u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(12, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = s.load((18446744073709551496u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(12, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = 115u64;
        let v = a.wrapping_add(b);
        s.write(8, 32, 0, v);
        let a = s.read(8, 32, 0)?;
        let b = s.read(1, 32, 0)?;
        let v = a ^ b;
        s.write(8, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = s.load((18446744073709551488u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(12, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = s.load((18446744073709551408u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(12, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = 109u64;
        let v = a.wrapping_add(b);
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.read(11, 32, 0)?;
        let v = a ^ b;
        s.write(10, 32, 0, v);
        let v = s.load((18446744073709551192u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        s.write(14, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = s.load((18446744073709551384u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(14, 32, 0, v);
        let a = s.read(12, 32, 0)?;
        let b = s.read(14, 32, 0)?;
        let v = a ^ b;
        s.write(12, 32, 0, v);
        let v = s.read(13, 32, 0)?;
        s.write(14, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(14, 32, 0, v);
        let v = s.read(13, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 192u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(14, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = 36u64;
        let v = a.wrapping_add(b);
        s.write(15, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = s.read(5, 32, 0)?;
        let v = a ^ b;
        s.write(15, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709550400u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(9, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709551544u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(9, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = 96u64;
        let v = a.wrapping_add(b);
        s.write(14, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = s.read(13, 32, 0)?;
        let v = a ^ b;
        s.write(14, 32, 0, v);
        let v = s.load((18446744073709551440u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = s.load((18446744073709551328u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a.wrapping_mul(b);
        s.write(3, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(9, 32, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(10, 8, 0)?;
        let b = 109u64;
        let v = a ^ b;
        s.write(10, 8, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.load((18446744073709551472u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        let v = a ^ b;
        s.write(9, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(10, 64, 0)?))
            .wrapping_add((s.read(10, 64, 0)?).wrapping_mul(1));
        s.write(5, 32, 0, v);
        let a = s.read(9, 32, 0)?;
        let b = s.read(3, 32, 0)?;
        let v = a ^ b;
        s.write(9, 32, 0, v);
        let a = s.read(5, 8, 0)?;
        let b = 118u64;
        let v = a & b;
        s.write(5, 8, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = s.read(2, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 8, 0)?;
        s.write(1, 32, 0, v);
        let v = s.read(1, 64, 0)?;
        s.write(2, 64, 0, v);
        let a = s.read(2, 64, 0)?;
        let b = 135u64;
        let v = a ^ b;
        s.write(2, 64, 0, v);
        let a = s.read(10, 8, 0)?;
        let b = s.read(5, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(10, 8, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(2, 8, 0)?;
        s.write(0, 16, 0, a.wrapping_mul(b));
        let v = s.load((18446744073709551424u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(13, 64, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.load(
            ((0u64).wrapping_add(s.read(13, 64, 0)?))
                .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a ^ b;
        s.write(1, 8, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 126u64;
        let v = a ^ b;
        s.write(1, 8, 0, v);
        let v = s.load((18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        s.write(3, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(11, 32, 0, v);
        let v = s.read(11, 64, 0)?;
        s.write(5, 64, 0, v);
        let a = s.read(5, 64, 0)?;
        let b = 1388130407u64;
        let v = a ^ b;
        s.write(5, 64, 0, v);
        let v = s.read(5, 64, 0)?;
        s.store(
            (18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?),
            8,
            v,
        )?;
        let v = s.read(11, 64, 0)?;
        s.write(2, 64, 0, v);
        let v = s.load((18446744073709551232u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(0, 64, 0, v);
        let v = s.read(1, 8, 0)?;
        s.store(
            ((0u64).wrapping_add(s.read(0, 64, 0)?))
                .wrapping_add((s.read(5, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let a = s.read(2, 64, 0)?;
        let b = 1388130312u64;
        let v = a ^ b;
        s.write(2, 64, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(2, 8, 0)?;
        s.write(0, 16, 0, a.wrapping_mul(b));
        let a = s.read(0, 8, 0)?;
        let b = s.load(
            ((0u64).wrapping_add(s.read(13, 64, 0)?))
                .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(10, 8, 0)?;
        let b = 59u64;
        let v = a.wrapping_add(b);
        s.write(10, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        let v = a ^ b;
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 237u64;
        let v = a ^ b;
        s.write(0, 8, 0, v);
        let v = s.read(0, 8, 0)?;
        s.write(0, 32, 0, v);
        let v = s.load((18446744073709551568u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(5, 64, 0, v);
        let v = s.read(10, 8, 0)?;
        s.store(
            ((3424u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let v = s.read(9, 32, 0)?;
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(10, 32, 0, v);
        let v = s.read(9, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 54u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(10, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = 155u64;
        let v = a.wrapping_add(b);
        s.write(10, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(13, 32, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = s.read(9, 32, 0)?;
        let v = a ^ b;
        s.write(10, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 7u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 196u64;
        let v = a & b;
        s.write(0, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a.wrapping_sub(b);
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = 226u64;
        let v = a.wrapping_add(b);
        s.write(13, 32, 0, v);
        let a = s.read(13, 32, 0)?;
        let b = s.read(4, 32, 0)?;
        let v = a ^ b;
        s.write(13, 32, 0, v);
        let a = s.read(15, 32, 0)?;
        let b = 36u64;
        let v = a ^ b;
        s.write(15, 32, 0, v);
        let v = s.read(15, 8, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 64, 0)?;
        let b = 166u64;
        let v = a ^ b;
        s.write(0, 64, 0, v);
        let v = s.load((18446744073709551456u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(9, 64, 0, v);
        let v = s.load(
            ((0u64).wrapping_add(s.read(9, 64, 0)?))
                .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        s.write(2, 32, 0, v);
        let a = s.read(14, 8, 0)?;
        let b = 96u64;
        let v = a ^ b;
        s.write(14, 8, 0, v);
        let v = ((0u64).wrapping_add(s.read(14, 64, 0)?))
            .wrapping_add((s.read(14, 64, 0)?).wrapping_mul(1));
        s.write(4, 32, 0, v);
        let a = s.read(4, 8, 0)?;
        let b = 14u64;
        let v = a & b;
        s.write(4, 8, 0, v);
        let a = s.read(14, 8, 0)?;
        let b = s.read(4, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(14, 8, 0, v);
        let v = s.read(0, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 2u64;
        let v = a | b;
        s.write(1, 8, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(3, 8, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = 4u64;
        let v = a.wrapping_shl((b & 31) as u32);
        s.write(3, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 34u64;
        let v = a | b;
        s.write(0, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 4u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        let v = a | b;
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 234u64;
        let v = a ^ b;
        s.write(2, 8, 0, v);
        let v = s.load((18446744073709551552u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(15, 64, 0, v);
        let v = s.read(2, 8, 0)?;
        s.store(
            ((7984u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(15, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let v = s.read(11, 64, 0)?;
        s.write(0, 64, 0, v);
        let a = s.read(0, 64, 0)?;
        let b = 1388130520u64;
        let v = a ^ b;
        s.write(0, 64, 0, v);
        let v = s.load(
            ((0u64).wrapping_add(s.read(9, 64, 0)?))
                .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        s.write(2, 32, 0, v);
        let v = s.read(0, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = 2u64;
        let v = a | b;
        s.write(3, 8, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(1, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 34u64;
        let v = a | b;
        s.write(0, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(2, 8, 0, v);
        let v = s.read(12, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 8u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(0, 32, 0, v);
        let a = s.read(14, 8, 0)?;
        let b = 7u64;
        let v = a.wrapping_add(b);
        s.write(14, 8, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 4u64;
        let v = a.wrapping_shl((b & 31) as u32);
        s.write(1, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 4u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a | b;
        s.write(2, 8, 0, v);
        let v = s.read(2, 8, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 64, 0)?;
        let b = 227u64;
        let v = a ^ b;
        s.write(2, 64, 0, v);
        let v = s.read(14, 8, 0)?;
        s.store(
            ((6656u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let a = s.read(0, 32, 0)?;
        let b = s.read(12, 32, 0)?;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = s.read(0, 8, 0)?;
        s.write(2, 32, 0, v);
        let v = s.read(2, 64, 0)?;
        s.write(3, 64, 0, v);
        let a = s.read(2, 32, 0)?;
        let b = 123u64;
        let v = a ^ b;
        s.write(2, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
            .wrapping_add((s.read(2, 64, 0)?).wrapping_mul(1));
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = 100u64;
        let v = a.wrapping_add(b);
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let b = 104u64;
        let v = a & b;
        s.write(4, 32, 0, v);
        let a = s.read(4, 32, 0)?;
        let v = 0u64.wrapping_sub(a);
        s.write(4, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(2, 64, 0)?))
            .wrapping_add((s.read(4, 64, 0)?).wrapping_mul(1));
        s.write(14, 32, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = 38u64;
        let v = a.wrapping_add(b);
        s.write(14, 32, 0, v);
        let a = s.read(3, 64, 0)?;
        let b = 131u64;
        let v = a ^ b;
        s.write(3, 64, 0, v);
        let a = s.read(14, 32, 0)?;
        let b = s.read(0, 32, 0)?;
        let v = a ^ b;
        s.write(14, 32, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        s.write(0, 16, 0, a.wrapping_mul(b));
        let v = s.read(0, 32, 0)?;
        s.write(2, 32, 0, v);
        let v = s.load((18446744073709551560u64).wrapping_add(s.read(6, 64, 0)?), 4)?;
        s.write(4, 32, 0, v);
        let v = s.read(4, 32, 0)?;
        s.write(0, 32, 0, v);
        let v = s.load((18446744073709551480u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(9, 64, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.load(
            ((0u64).wrapping_add(s.read(9, 64, 0)?))
                .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 1388130374u64;
        let v = a ^ b;
        s.write(0, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
            .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1));
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = 4u64;
        let v = a.wrapping_add(b);
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let b = 16u64;
        let v = a & b;
        s.write(3, 32, 0, v);
        let a = s.read(3, 32, 0)?;
        let v = 0u64.wrapping_sub(a);
        s.write(3, 32, 0, v);
        let v = ((0u64).wrapping_add(s.read(0, 64, 0)?))
            .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1));
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = 250u64;
        let v = a.wrapping_add(b);
        s.write(1, 32, 0, v);
        let a = s.read(1, 32, 0)?;
        let b = s.read(4, 32, 0)?;
        let v = a ^ b;
        s.write(1, 32, 0, v);
        let v = s.read(11, 64, 0)?;
        s.write(3, 64, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 206u64;
        let v = a ^ b;
        s.write(1, 8, 0, v);
        let a = s.read(3, 64, 0)?;
        let b = 1388130494u64;
        let v = a ^ b;
        s.write(3, 64, 0, v);
        let v = s.read(3, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        s.write(0, 16, 0, a.wrapping_mul(b));
        let a = s.read(0, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(8, 8, 0)?;
        let b = 115u64;
        let v = a ^ b;
        s.write(8, 8, 0, v);
        let v = ((0u64).wrapping_add(s.read(8, 64, 0)?))
            .wrapping_add((s.read(8, 64, 0)?).wrapping_mul(1));
        s.write(1, 32, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 114u64;
        let v = a & b;
        s.write(1, 8, 0, v);
        let a = s.read(8, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(8, 8, 0, v);
        let a = s.read(14, 8, 0)?;
        let b = 207u64;
        let v = a ^ b;
        s.write(14, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(14, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 118u64;
        let v = a ^ b;
        s.write(1, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(2, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 224u64;
        let v = a & b;
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 176u64;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let v = s.read(15, 64, 0)?;
        s.write(4, 64, 0, v);
        let v = s.read(2, 8, 0)?;
        s.store(
            ((3152u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(15, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let a = s.read(0, 8, 0)?;
        let b = s.load(
            ((0u64).wrapping_add(s.read(9, 64, 0)?))
                .wrapping_add((s.read(3, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(10, 32, 0)?;
        let b = 155u64;
        let v = a ^ b;
        s.write(10, 32, 0, v);
        let v = s.read(0, 8, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(8, 8, 0)?;
        let b = 57u64;
        let v = a.wrapping_add(b);
        s.write(8, 8, 0, v);
        let a = s.read(0, 64, 0)?;
        let b = 108u64;
        let v = a ^ b;
        s.write(0, 64, 0, v);
        let v = s.read(8, 8, 0)?;
        s.store(
            ((9312u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
        let v = s.read(5, 64, 0)?;
        s.write(8, 64, 0, v);
        let v = s.read(10, 8, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 64, 0)?;
        let b = 227u64;
        let v = a ^ b;
        s.write(0, 64, 0, v);
        let v = s.load((18446744073709551392u64).wrapping_add(s.read(6, 64, 0)?), 8)?;
        s.write(5, 64, 0, v);
        let v = s.load(
            ((0u64).wrapping_add(s.read(5, 64, 0)?))
                .wrapping_add((s.read(0, 64, 0)?).wrapping_mul(1)),
            1,
        )?;
        s.write(2, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 117u64;
        let v = a | b;
        s.write(0, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(2, 8, 0, v);
        let v = s.read(2, 8, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 18446744073709551525u64;
        let v = a.wrapping_mul(b);
        s.write(2, 32, 0, v);
        let a = s.read(0, 32, 0)?;
        let b = 74u64;
        let v = a.wrapping_mul(b);
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 152u64;
        let v = a & b;
        s.write(0, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(2, 8, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 76u64;
        let v = a.wrapping_add(b);
        s.write(2, 8, 0, v);
        let v = s.read(2, 32, 0)?;
        s.write(1, 32, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 2u64;
        let v = a.wrapping_shr((b & 31) as u32);
        s.write(1, 8, 0, v);
        let a = s.read(1, 8, 0)?;
        let b = 5u64;
        let v = a & b;
        s.write(1, 8, 0, v);
        let v = s.read(1, 32, 0)?;
        s.write(0, 32, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 1u64;
        let v = a ^ b;
        s.write(0, 8, 0, v);
        let v = s.read(0, 32, 0)?;
        s.write(3, 32, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = 76u64;
        let v = a | b;
        s.write(3, 8, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = s.read(1, 8, 0)?;
        let v = a ^ b;
        s.write(3, 8, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = 77u64;
        let v = a ^ b;
        s.write(3, 8, 0, v);
        let a = s.read(3, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(3, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(3, 8, 0)?;
        let v = a.wrapping_sub(b);
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 76u64;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(2, 8, 0)?;
        let v = a ^ b;
        s.write(0, 8, 0, v);
        let v = s.read(0, 32, 0)?;
        s.write(2, 32, 0, v);
        let a = s.read(2, 8, 0)?;
        let b = 27u64;
        let v = a ^ b;
        s.write(2, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(0, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 174u64;
        let v = a & b;
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 136u64;
        let v = a ^ b;
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = s.read(2, 8, 0)?;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let a = s.read(0, 8, 0)?;
        let b = 62u64;
        let v = a.wrapping_add(b);
        s.write(0, 8, 0, v);
        let v = s.read(15, 64, 0)?;
        s.write(3, 64, 0, v);
        let v = s.read(0, 8, 0)?;
        s.store(
            ((4736u64).wrapping_add(s.read(8, 64, 0)?))
                .wrapping_add((s.read(15, 64, 0)?).wrapping_mul(1)),
            1,
            v,
        )?;
    }
    let mut output = [[0u8; 256]; 4];
    for (j, offset) in [10624, 7984, 3152, 4736].iter().enumerate() {
        for i in 0..256 {
            if !s.out_valid[offset + i] {
                return None;
            }
            output[j][i] = s.out[offset + i];
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scratch_and_output_holes_are_rejected() {
        let mut s = State {
            r: [0; 16],
            known: [0; 16],
            mem: [0; 0x700],
            valid: [false; 0x700],
            out: [0; 0x2a80],
            out_valid: [false; 0x2a80],
        };
        assert_eq!(s.load(FRAME - 4, 4), None);
        assert_eq!(s.load(OBJECT, 1), None);
        assert_eq!(s.read(0, 8, 0), None);
        s.store(OBJECT, 1, 7).unwrap();
        assert_eq!(s.load(OBJECT, 1), Some(7));
        assert_eq!(s.load(OBJECT, 2), None);
    }
}
