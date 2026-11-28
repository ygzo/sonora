//! Preparation candidates from an authenticated subscription record.
//!
//! The supported record layout is selected structurally. Opaque metadata IDs
//! are not interpreted as SINF selectors. Consumers must validate the resulting
//! content context before selecting any candidate for sample decryption.
use super::{
    native_aac_account::{
        decode_record_parameter_in_place, decode_retained_record_in_place, ObservedAccountMaterial,
    },
    native_subscription_response::{
        open_subscription_record_fields, read_subscription_record_field, DecodedSubscriptionRecord,
    },
    Error,
};
use std::ops::Range;
const MAX_FIELDS: usize = 1024;
const MAX_CANDIDATES: usize = 32;
const MAX_DEPTH: usize = 8;
fn invalid() -> Error {
    Error::InvalidMaterialProfile("native AAC subscription materials")
}

/// Authenticate the device-bound common record and recover bounded preparation
/// candidates from its fully framed fields. This does not identify a key by its
/// metadata ID, authenticate a SINF, or establish a usable content key.
pub fn account_material_candidates(
    device_f1: &[u8; 18],
    record: &[u8],
) -> Result<Vec<ObservedAccountMaterial>, Error> {
    let end = record.len().checked_sub(20).ok_or_else(invalid)?;
    let tag = record[end..].try_into().map_err(|_| invalid())?;
    let opened = open_subscription_record_fields(device_f1, &record[..end], tag, 518)?;
    let mut candidates = Vec::new();
    let mut budget = MAX_FIELDS;
    for field in opened.fields() {
        visit(
            &opened,
            field.payload.clone(),
            0,
            &mut budget,
            &mut candidates,
        )?;
    }
    if candidates.is_empty() {
        return Err(invalid());
    }
    Ok(candidates)
}
fn visit(
    record: &DecodedSubscriptionRecord,
    range: Range<usize>,
    depth: usize,
    budget: &mut usize,
    output: &mut Vec<ObservedAccountMaterial>,
) -> Result<(), Error> {
    if depth >= MAX_DEPTH || range.is_empty() {
        return Ok(());
    }
    let mut fields = Vec::new();
    let mut cursor = range.start;
    while cursor < range.end {
        *budget = budget.checked_sub(1).ok_or_else(invalid)?;
        let position = cursor
            .checked_add(record.prefix_length())
            .ok_or_else(invalid)?;
        let Ok(field) = read_subscription_record_field(
            record.primary_table(),
            518,
            u32::try_from(position).map_err(|_| invalid())?,
            &record.plaintext()[cursor..range.end],
        ) else {
            // A leaf payload is allowed to be opaque. Partial child sequences
            // must never supply candidate preparation fields.
            return Ok(());
        };
        let end = cursor
            .checked_add(field.bytes_consumed)
            .ok_or_else(invalid)?;
        if end > range.end || end <= cursor {
            return Err(invalid());
        }
        fields.push(end - field.bytes.len()..end);
        cursor = end;
    }
    if fields.iter().map(|r| r.len()).eq([16, 388, 4, 4, 8]) {
        let mut parameter: [u8; 16] = record.plaintext()[fields[0].clone()]
            .try_into()
            .map_err(|_| invalid())?;
        let data = &record.plaintext()[fields[1].clone()];
        // The first four bytes remain opaque. Position decoding restarts at
        // zero for each of these two native preparation spans.
        let mut retained: [u8; 384] = data[4..].try_into().map_err(|_| invalid())?;
        decode_record_parameter_in_place(&mut parameter);
        decode_retained_record_in_place(&mut retained);
        let material = ObservedAccountMaterial {
            retained_record: retained,
            preparation_parameter: parameter,
        };
        if !output.contains(&material) {
            if output.len() == MAX_CANDIDATES {
                return Err(invalid());
            }
            output.push(material);
        }
        return Ok(());
    }
    for field in fields {
        visit(record, field, depth + 1, budget, output)?;
    }
    Ok(())
}
