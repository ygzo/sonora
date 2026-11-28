//! Digest operations shared by native requests and legacy account records.

/// HMAC-SHA1 with a short key, as used by the 16- and 20-byte native profiles.
pub(crate) fn hmac_sha1<const N: usize>(body: &[u8], key: &[u8; N]) -> [u8; 20] {
    use sha1::{Digest, Sha1};
    assert!(N <= 64, "native HMAC key exceeds one block");
    let mut inner_pad = [0x36u8; 64];
    let mut outer_pad = [0x5cu8; 64];
    for i in 0..N {
        inner_pad[i] ^= key[i];
        outer_pad[i] ^= key[i];
    }
    let mut inner = Sha1::new();
    inner.update(inner_pad);
    inner.update(body);
    let mut outer = Sha1::new();
    outer.update(outer_pad);
    outer.update(inner.finalize());
    outer.finalize().into()
}

pub(crate) fn md5_255(message: &[u8]) -> Option<[u8; 16]> {
    if message.len() > 255 {
        return None;
    }
    md5(message)
}

/// Hash at most five blocks, including the nine-byte MD5 padding overhead.
pub(crate) fn md5(message: &[u8]) -> Option<[u8; 16]> {
    if message.len() > 311 {
        return None;
    }
    let size = (message.len() + 9 + 63) / 64 * 64;
    let mut padded = [0u8; 320];
    padded[..message.len()].copy_from_slice(message);
    padded[message.len()] = 0x80;
    padded[size - 8..size].copy_from_slice(&(message.len() as u64 * 8).to_le_bytes());
    let mut state = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476];
    const SHIFTS: [u32; 16] = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];
    for block in padded[..size].chunks_exact(64) {
        let words: [u32; 16] = core::array::from_fn(|i| {
            u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap())
        });
        let [mut a, mut b, mut c, mut d] = state;
        for i in 0..64 {
            let (f, g) = if i < 16 {
                ((b & c) | (!b & d), i)
            } else if i < 32 {
                ((d & b) | (!d & c), (5 * i + 1) & 15)
            } else if i < 48 {
                (b ^ c ^ d, (3 * i + 5) & 15)
            } else {
                (c ^ (b | !d), (7 * i) & 15)
            };
            let next = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(MD5_K[i])
                    .wrapping_add(words[g])
                    .rotate_left(SHIFTS[(i / 16) * 4 + i % 4]),
            );
            a = d;
            d = c;
            c = b;
            b = next;
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut output = [0; 16];
    for (i, word) in state.iter().enumerate() {
        output[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    Some(output)
}

const MD5_K: [u32; 64] = [
    3614090360, 3905402710, 606105819, 3250441966, 4118548399, 1200080426, 2821735955, 4249261313,
    1770035416, 2336552879, 4294925233, 2304563134, 1804603682, 4254626195, 2792965006, 1236535329,
    4129170786, 3225465664, 643717713, 3921069994, 3593408605, 38016083, 3634488961, 3889429448,
    568446438, 3275163606, 4107603335, 1163531501, 2850285829, 4243563512, 1735328473, 2368359562,
    4294588738, 2272392833, 1839030562, 4259657740, 2763975236, 1272893353, 4139469664, 3200236656,
    681279174, 3936430074, 3572445317, 76029189, 3654602809, 3873151461, 530742520, 3299628645,
    4096336452, 1126891415, 2878612391, 4237533241, 1700485571, 2399980690, 4293915773, 2240044497,
    1873313359, 4264355552, 2734768916, 1309151649, 4149444226, 3174756917, 718787259, 3951481745,
];

#[cfg(test)]
mod tests {
    use super::md5_255;
    use sha2::{Digest, Sha256};

    #[test]
    fn all_supported_ramp_lengths_match_independent_hashlib_digest_fold() {
        let mut fold = Sha256::new();
        for length in 0..=255 {
            let input: Vec<u8> = (0..length).map(|i| i as u8).collect();
            fold.update(md5_255(&input).unwrap());
        }
        assert_eq!(
            format!("{:x}", fold.finalize()),
            "59ecab5d622419ce40a066f57b976e7fe2da981571611119da55a3c2398c0500"
        );
        assert_eq!(md5_255(&[0; 256]), None);
    }
    #[test]
    fn five_block_bound_matches_independent_digest_fold() {
        let mut fold = Sha256::new();
        for length in 0..=311 {
            let input: Vec<u8> = (0..length).map(|i| i as u8).collect();
            fold.update(super::md5(&input).unwrap());
        }
        assert_eq!(
            format!("{:x}", fold.finalize()),
            "0dc7a768ccbbd9933f93caec6694b81f7b6fa42643a541e863e20d308bc45b31"
        );
        assert_eq!(super::md5(&[0; 312]), None);
    }
}
