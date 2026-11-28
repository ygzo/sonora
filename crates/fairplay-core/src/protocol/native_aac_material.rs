//! Build logical MD5 material from device and supported account parameters.
//!
//! This does not acquire hardware identity, parse or authenticate the account
//! disk, derive an AES key, import licenses, or enable a download route.

#[path = "native_aac_material_network.rs"]
mod network;

const TEMPLATE: [u8; 255] = [
    28, 191, 43, 21, 3, 11, 117, 134, 95, 191, 73, 236, 62, 135, 181, 99, 191, 63, 159, 180, 130,
    197, 119, 243, 176, 130, 212, 178, 74, 13, 248, 158, 123, 176, 113, 217, 128, 1, 205, 177, 205,
    95, 221, 75, 43, 56, 107, 92, 197, 19, 12, 53, 248, 42, 36, 250, 143, 96, 91, 77, 48, 204, 105,
    31, 189, 85, 2, 12, 92, 5, 182, 33, 79, 68, 79, 147, 51, 145, 184, 32, 171, 198, 81, 99, 190,
    192, 138, 124, 248, 39, 45, 211, 21, 62, 34, 0, 193, 137, 14, 252, 92, 131, 223, 49, 158, 235,
    171, 249, 253, 1, 254, 77, 33, 54, 92, 33, 198, 122, 63, 126, 58, 139, 60, 165, 61, 87, 205,
    138, 134, 153, 48, 8, 115, 66, 101, 21, 192, 193, 86, 184, 191, 160, 118, 255, 107, 108, 238,
    196, 252, 127, 71, 82, 166, 37, 204, 193, 51, 153, 75, 143, 238, 188, 7, 42, 250, 86, 233, 150,
    134, 150, 162, 14, 6, 200, 175, 83, 213, 169, 38, 50, 56, 47, 218, 173, 174, 132, 56, 212, 119,
    138, 180, 51, 193, 88, 127, 136, 156, 11, 67, 106, 114, 5, 230, 148, 190, 255, 193, 91, 73,
    111, 140, 138, 151, 99, 26, 222, 49, 21, 64, 215, 140, 242, 191, 231, 93, 81, 79, 148, 78, 81,
    133, 108, 231, 117, 193, 119, 40, 241, 180, 213, 143, 104, 25, 42, 46, 89, 35, 93, 56, 222,
    120, 46, 169, 92, 84,
];
const INITIAL_TABLES: [u8; 128] = [
    167, 40, 171, 11, 140, 217, 37, 175, 188, 81, 158, 194, 44, 27, 14, 204, 150, 98, 220, 92, 122,
    162, 171, 218, 113, 62, 11, 23, 3, 143, 74, 251, 246, 108, 188, 235, 5, 207, 109, 109, 66, 86,
    235, 71, 4, 192, 244, 235, 6, 182, 250, 148, 141, 53, 33, 33, 155, 31, 203, 244, 15, 197, 26,
    22, 189, 7, 43, 106, 125, 186, 176, 30, 90, 4, 221, 42, 208, 209, 70, 145, 104, 36, 239, 164,
    192, 94, 26, 109, 86, 92, 251, 38, 94, 197, 82, 157, 169, 61, 64, 82, 20, 118, 176, 129, 125,
    239, 210, 92, 2, 252, 237, 210, 113, 207, 58, 137, 13, 231, 164, 109, 94, 124, 44, 36, 103,
    194, 76, 9,
];
const POSITION_MASK: [u8; 26] = [
    43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 235, 235, 235, 235, 235, 235, 235, 235,
    235, 235, 235, 235,
];
const PATCH_OFFSETS: [usize; 43] = [
    23, 80, 92, 124, 164, 165, 169, 193, 200, 323, 328, 332, 335, 343, 346, 347, 349, 356, 357,
    359, 366, 373, 378, 379, 381, 383, 384, 389, 390, 393, 397, 417, 421, 423, 429, 430, 431, 433,
    438, 441, 445, 446, 447,
];

/// Construct the 255-byte message hashed by the observed native account loader.
///
/// `hardware` is the logical 18-byte hardware-info span for this account.
/// `header_salt` is bytes 4..19 of its account disk. The caller must bind these
/// inputs to the same account; producing a message does not authenticate them.
pub fn build_disk_material_message(hardware: &[u8; 18], header_salt: &[u8; 15]) -> [u8; 255] {
    build_material_message(hardware, header_salt)
}

/// Construct the material hashed in the supported native response-record stage.
/// `parameter` is the logical thirteen-byte record field supplied by its parser.
/// This shares the disk material operation with its own repetition period; it
/// does not authenticate the field, derive account records, or import keys.
pub fn build_response_record_material_message(
    hardware: &[u8; 18],
    parameter: &[u8; 13],
) -> [u8; 255] {
    build_material_message(hardware, parameter)
}

// Both callers have statically bounded parameter lengths (13 or 15).
fn build_material_message(hardware: &[u8; 18], parameter: &[u8]) -> [u8; 255] {
    let mut message = TEMPLATE;
    for (byte, &value) in message[..18].iter_mut().zip(hardware) {
        *byte ^= value;
    }
    for (byte, &value) in message[18..18 + parameter.len()].iter_mut().zip(parameter) {
        *byte ^= value;
    }
    for (byte, value) in message.iter_mut().zip(POSITION_MASK) {
        *byte ^= value;
    }
    let period = 18 + parameter.len() + 8;
    let mut material = std::array::from_fn(|i| message[i % period]);
    super::native_aac_account::mix_disk_material_in_place(&mut material);
    let mut working = [0; 448];
    for (byte, value) in working[..319].iter_mut().zip(material) {
        *byte = value.wrapping_mul(23).wrapping_add(0x62);
    }
    working[320..].copy_from_slice(&INITIAL_TABLES);
    let transformed = network::prefix_before_folds(&working);
    for (&offset, &byte) in PATCH_OFFSETS.iter().zip(&transformed[16..]) {
        working[offset] = byte;
    }
    let mut prefix = std::array::from_fn(|i| decode(transformed[i]));
    for encoded in [&working[320..384], &working[384..448]] {
        for (i, &byte) in encoded.iter().enumerate() {
            prefix[i % 16] ^= byte ^ 8;
        }
    }
    for (i, &byte) in working[..319].iter().enumerate() {
        prefix[i % 16] ^= decode(byte);
    }
    super::native_aac_account::finish_disk_prefix_in_place(&mut prefix);
    message[..16].copy_from_slice(&prefix);
    message
}

/// Construct the common account-record material for a bounded parameter span.
/// The span length belongs to the caller's validated record framing. This
/// performs no record selection, authentication, or persistence.
pub fn build_account_record_material_message(
    hardware: &[u8; 18],
    parameter: &[u8],
) -> Result<[u8; 255], super::Error> {
    if !(1..=16).contains(&parameter.len()) {
        return Err(super::Error::InvalidLength(
            "native account record parameter",
        ));
    }
    Ok(build_material_message(hardware, parameter))
}

fn decode(byte: u8) -> u8 {
    byte.wrapping_sub(0x62).wrapping_mul(167)
}

#[cfg(test)]
mod tests {
    use super::build_disk_material_message;
    use sha2::{Digest, Sha256};

    #[test]
    fn complete_messages_match_independently_checked_synthetic_vectors() {
        let cases = [
            (
                [0; 18],
                [0; 15],
                "1794ea57672cd38b9c7350dbf6897577e7266a830885b09f722fcd1e50776a26",
            ),
            (
                std::array::from_fn(|i| i as u8),
                std::array::from_fn(|i| i as u8),
                "58dc654f88db0e7b0a308dd39e9c9c3f0882fb4725c3e80605ec611d611bfbf4",
            ),
            (
                [255; 18],
                [255; 15],
                "b88cddbac85a274c442968fe44b00a3952a47e16dab468c2dda759bd037e6fdb",
            ),
        ];
        for (hardware, header, expected) in cases {
            let message = build_disk_material_message(&hardware, &header);
            assert_eq!(format!("{:x}", Sha256::digest(message)), expected);
        }
    }
}
