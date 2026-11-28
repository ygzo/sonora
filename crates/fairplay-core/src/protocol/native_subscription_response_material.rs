//! Logical response material derived from device identity and request nonce.
//! Algorithm data belong to CoreFP cc75fb416f3f; no account defaults or runtime
//! addresses are embedded. These bytes do not authenticate response records.
use super::native_aac_account::{finish_disk_prefix_in_place, mix_disk_material_in_place};
use super::native_subscription_response_prefix::prefix_before_folds;
const TEMPLATE: [u8; 255] = [
    175, 231, 105, 145, 175, 48, 205, 137, 60, 228, 106, 221, 2, 10, 180, 157, 40, 185, 35, 55,
    212, 100, 134, 78, 55, 163, 51, 113, 200, 14, 65, 132, 215, 29, 14, 116, 177, 49, 55, 185, 194,
    131, 11, 131, 5, 149, 57, 192, 97, 92, 195, 28, 248, 50, 175, 151, 130, 32, 74, 134, 18, 112,
    251, 65, 145, 237, 160, 198, 112, 151, 95, 251, 40, 34, 119, 49, 181, 228, 188, 27, 201, 54,
    151, 54, 119, 235, 211, 8, 224, 151, 198, 127, 165, 245, 15, 86, 140, 103, 2, 7, 194, 88, 87,
    185, 193, 42, 180, 24, 64, 230, 251, 11, 149, 210, 192, 80, 119, 112, 218, 129, 94, 236, 57, 2,
    104, 217, 139, 217, 169, 175, 34, 172, 27, 238, 35, 39, 138, 184, 122, 64, 125, 49, 138, 101,
    174, 30, 179, 188, 230, 41, 158, 17, 107, 183, 117, 59, 217, 208, 125, 100, 155, 51, 161, 135,
    251, 81, 255, 144, 250, 142, 38, 175, 152, 207, 77, 229, 176, 214, 142, 116, 147, 33, 107, 122,
    199, 232, 175, 82, 29, 105, 27, 88, 15, 109, 236, 36, 241, 238, 14, 98, 8, 145, 7, 114, 188,
    42, 112, 111, 94, 96, 238, 218, 250, 76, 21, 97, 38, 62, 94, 42, 152, 29, 249, 224, 167, 43,
    123, 254, 98, 19, 177, 154, 126, 102, 235, 247, 57, 60, 32, 196, 52, 211, 154, 163, 110, 130,
    7, 74, 156, 173, 190, 12, 170, 92, 198,
];
const INITIAL_TABLES: [u8; 128] = [
    116, 169, 179, 37, 41, 202, 45, 255, 193, 230, 98, 76, 206, 185, 217, 254, 202, 27, 149, 165,
    232, 153, 250, 104, 0, 72, 3, 212, 96, 100, 249, 61, 184, 56, 195, 20, 193, 104, 71, 27, 247,
    56, 239, 140, 126, 235, 8, 95, 245, 134, 227, 18, 177, 126, 83, 137, 60, 72, 51, 90, 155, 67,
    37, 109, 29, 119, 165, 108, 66, 121, 106, 145, 121, 120, 110, 99, 158, 99, 215, 214, 234, 47,
    111, 80, 132, 122, 50, 24, 11, 109, 214, 205, 184, 225, 99, 15, 150, 86, 211, 243, 127, 8, 242,
    91, 153, 63, 151, 150, 181, 152, 188, 26, 235, 139, 72, 211, 95, 202, 159, 92, 43, 204, 68,
    184, 23, 121, 88, 213,
];
// Logical additions reduced from the 26 immutable native position expressions.
const POSITION_ADDITIONS: [u8; 26] = [
    244, 244, 248, 248, 252, 252, 240, 240, 244, 244, 248, 248, 252, 252, 240, 240, 244, 244, 248,
    248, 252, 252, 48, 48, 52, 52,
];
const PATCH_OFFSETS: [usize; 39] = [
    2, 57, 94, 108, 115, 117, 186, 190, 211, 217, 234, 253, 322, 333, 338, 340, 344, 350, 352, 357,
    362, 370, 375, 379, 380, 382, 384, 385, 391, 398, 399, 404, 407, 415, 438, 440, 442, 443, 444,
];
#[inline]
fn decode(value: u8) -> u8 {
    value.wrapping_mul(167).wrapping_add(18)
}
#[inline]
fn encode(value: u8) -> u8 {
    value.wrapping_mul(23).wrapping_add(98)
}
pub(super) fn build_material(device_f1: &[u8; 18], auxiliary: &[u8; 48]) -> [u8; 255] {
    let mut result = TEMPLATE;
    for (i, &b) in device_f1.iter().enumerate() {
        result[i] ^= b;
    }
    for (i, &b) in POSITION_ADDITIONS.iter().enumerate() {
        result[i] = result[i].wrapping_add(b);
    }
    for (i, &b) in auxiliary.iter().enumerate() {
        result[i] ^= b;
    }
    let mut mixed = std::array::from_fn(|i| result[i % 26]);
    mix_disk_material_in_place(&mut mixed);
    let mut working = [0u8; 448];
    for (i, &b) in mixed.iter().enumerate() {
        working[i] = encode(b);
    }
    // Byte 319 is padding proven outside every data dependency of this profile.
    working[320..].copy_from_slice(&INITIAL_TABLES);
    let output = prefix_before_folds(&working);
    for (&offset, &value) in PATCH_OFFSETS.iter().zip(&output[16..]) {
        working[offset] = value;
    }
    let mut prefix = std::array::from_fn(|i| decode(output[i]));
    for (i, &b) in working[320..384].iter().enumerate() {
        prefix[i % 16] ^= b ^ 0x66;
    }
    for (i, &b) in working[384..448].iter().enumerate() {
        prefix[i % 16] ^= decode(b);
    }
    for (i, &b) in working[..319].iter().enumerate() {
        prefix[i % 16] ^= decode(b);
    }
    finish_disk_prefix_in_place(&mut prefix);
    result[..16].copy_from_slice(&prefix);
    result
}
