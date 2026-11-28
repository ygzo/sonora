//! Tagged-record layout of the observed subscription-sync payloads.
use super::{Error, MAX_RESPONSE_BYTES};

const LENGTHS: [usize; 14] = [4, 8, 4, 4, 4, 8, 60, 4, 48, 16, 104, 8, 16, 12];
// CoreFP cc75fb416f3f... movabs literals, decoded by the universally proved
// tag serializer. See native-subscription-serializer-verification.json.
const TAGS: [u64; 14] = [
    0x0fce6514f2ff4860,
    0x8e338ed8f25c1ca1,
    0x5fcac2ce0b03ac4a,
    0x31aec49c4e24b122,
    0x991cf04adddb793e,
    0x191244a82046603d,
    0x7cec558d741cf3f5,
    0x2c23cac3ac541d05,
    0x9c89d589224c9b38,
    0x5581caa1d0a845b3,
    0x8ae076c3bcdfd5d8,
    0x38ed5984ca76529d,
    0xc48273000e5f4895,
    0xbdc367843cf56853,
];

/// Initialize the logical retained buffer for a newly created account node.
///
/// Native code clears four bytes and writes each remaining byte's index as its
/// value. The masking lookup and unrelated registers cancel. Imported or
/// server-updated state must replace this instruction-derived default.
pub fn native_default_subscription_retained_buffer() -> [u8; 17] {
    std::array::from_fn(|i| if i < 4 { 0 } else { i as u8 })
}

/// One logical value and its exact trailing bytes in construction order.
/// Padding is explicit: its generator remains separate, and it is not PKCS#7.
pub struct NativeSubscriptionRecord<'a> {
    pub value: &'a [u8],
    pub padding: &'a [u8],
}

impl core::fmt::Debug for NativeSubscriptionRecord<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("NativeSubscriptionRecord([redacted])")
    }
}

/// Serialize the observed fourteen-record, 672-byte logical payload.
///
/// Caller supplies fresh values and matching padding in the reference order.
/// Record 1 carries BE64 DSID; record 6 carries the 60 API input bytes matching
/// X-Apple-AMD-M; record 9 carries the retained first working-record field.
/// Other value sources and padding generation are still being recovered.
/// No native storage encoding, captured account state or process address is used.
pub fn assemble_native_subscription_body(
    records: &[NativeSubscriptionRecord<'_>; 14],
) -> Result<[u8; 672], Error> {
    for (record, &length) in records.iter().zip(&LENGTHS) {
        if record.value.len() != length || record.padding.len() != 16 - length % 16 {
            return Err(Error::InvalidInput("native subscription record length"));
        }
    }
    let mut body = [0; 672];
    write_records(records, &mut body);
    Ok(body)
}

/// Serialize the fourteen-record profile with its account-dependent lengths.
///
/// Record 10 is the selected account node's retained buffer; it is not always
/// 104 bytes. Record 13 has observed four- and twelve-byte forms. All other
/// lengths retain their observed constraints. This framing helper does not
/// create or validate the account state carried by those fields.
pub fn assemble_native_subscription_records(
    records: &[NativeSubscriptionRecord<'_>; 14],
) -> Result<Vec<u8>, Error> {
    let mut total = 0usize;
    for (i, record) in records.iter().enumerate() {
        let length = record.value.len();
        let valid_length = match i {
            10 => length <= MAX_RESPONSE_BYTES,
            13 => matches!(length, 4 | 12),
            _ => length == LENGTHS[i],
        };
        if !valid_length || record.padding.len() != 16 - length % 16 {
            return Err(Error::InvalidInput("native subscription record length"));
        }
        total = total
            .checked_add(16 + record.padding.len())
            .and_then(|n| n.checked_add(length))
            .filter(|&n| n <= MAX_RESPONSE_BYTES)
            .ok_or(Error::ResponseTooLarge)?;
    }
    let mut body = Vec::new();
    body.try_reserve_exact(total)
        .map_err(|_| Error::ResponseTooLarge)?;
    body.resize(total, 0);
    write_records(records, &mut body);
    Ok(body)
}

fn write_records(records: &[NativeSubscriptionRecord<'_>; 14], body: &mut [u8]) {
    let mut cursor = 0;
    for (index, record) in records.iter().enumerate() {
        let declared = record.value.len();
        let padded = declared + record.padding.len();
        body[cursor..cursor + 8].copy_from_slice(&TAGS[index].to_be_bytes());
        body[cursor + 8..cursor + 12].copy_from_slice(&(padded as u32).to_be_bytes());
        body[cursor + 12..cursor + 16].copy_from_slice(&(declared as u32).to_be_bytes());
        body[cursor + 16..cursor + 16 + declared].copy_from_slice(record.value);
        body[cursor + 16 + declared..cursor + 16 + padded].copy_from_slice(record.padding);
        cursor += 16 + padded;
    }
    debug_assert_eq!(cursor, body.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    #[test]
    fn synthetic_records_match_original_x86_headers_and_byte_copies() {
        let fixture: serde_json::Value =
            serde_json::from_str(include_str!("testdata/native_subscription_body.json")).unwrap();
        let values: [Vec<u8>; 14] = std::array::from_fn(|i| {
            (0..LENGTHS[i])
                .map(|j| (i * 17 + j * 29 + 3) as u8)
                .collect()
        });
        let padding: [Vec<u8>; 14] = std::array::from_fn(|i| {
            (0..16 - LENGTHS[i] % 16)
                .map(|j| (i * 11 + j * 7 + 5) as u8)
                .collect()
        });
        let records = std::array::from_fn(|i| NativeSubscriptionRecord {
            value: &values[i],
            padding: &padding[i],
        });
        let result = assemble_native_subscription_body(&records).unwrap();
        assert_eq!(
            assemble_native_subscription_records(&records).unwrap(),
            result
        );
        let hex: String = Sha256::digest(result)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hex, fixture["body_sha256"].as_str().unwrap());
        assert_eq!(
            format!("{:?}", records[0]),
            "NativeSubscriptionRecord([redacted])"
        );
    }

    #[test]
    fn variable_account_records_match_original_x86_fixtures() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!(
            "testdata/native_subscription_variable_bodies.json"
        ))
        .unwrap();
        for fixture in fixtures.as_array().unwrap() {
            let mut lengths = LENGTHS;
            lengths[10] = fixture["retained_length"].as_u64().unwrap() as usize;
            lengths[13] = 4;
            let values: [Vec<u8>; 14] = std::array::from_fn(|i| {
                if i == 10 && lengths[i] == 17 {
                    return native_default_subscription_retained_buffer().to_vec();
                }
                (0..lengths[i])
                    .map(|j| (i * 17 + j * 29 + 3) as u8)
                    .collect()
            });
            let padding: [Vec<u8>; 14] = std::array::from_fn(|i| {
                (0..16 - lengths[i] % 16)
                    .map(|j| (i * 11 + j * 7 + 5) as u8)
                    .collect()
            });
            let mut records = std::array::from_fn(|i| NativeSubscriptionRecord {
                value: &values[i],
                padding: &padding[i],
            });
            let body = assemble_native_subscription_records(&records).unwrap();
            assert_eq!(body.len(), fixture["body_bytes"].as_u64().unwrap() as usize);
            let hex: String = Sha256::digest(body)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(hex, fixture["body_sha256"].as_str().unwrap());
            records[13].value = &[0; 8];
            assert!(assemble_native_subscription_records(&records).is_err());
        }
    }

    #[test]
    fn rejects_bad_value_and_padding_lengths_at_every_position() {
        let bytes = [0; 112];
        for index in 0..14 {
            for bad_value in [false, true] {
                let records = std::array::from_fn(|i| NativeSubscriptionRecord {
                    value: &bytes[..LENGTHS[i] + usize::from(i == index && bad_value)],
                    padding: &bytes[..16 - LENGTHS[i] % 16 - usize::from(i == index && !bad_value)],
                });
                assert!(assemble_native_subscription_body(&records).is_err());
            }
        }
    }
}
