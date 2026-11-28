//! Checked outer response for the observed 320-byte provisioning route.

/// Borrowed header and cipher span after checking the recovered outer trailer.
/// Contents are omitted from Debug. Other payload formats are unsupported.
pub struct AdiInitialProvisioningServiceResponse<'a> {
    header: &'a [u8; 16],
    cipher_payload: &'a [u8; 320],
}

impl core::fmt::Debug for AdiInitialProvisioningServiceResponse<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiInitialProvisioningServiceResponse { .. }")
    }
}

impl<'a> AdiInitialProvisioningServiceResponse<'a> {
    pub fn header(&self) -> &'a [u8; 16] {
        self.header
    }
    pub fn cipher_payload(&self) -> &'a [u8; 320] {
        self.cipher_payload
    }
}

/// Check the recovered outer response and borrow its supported payload fields.
///
/// Native format word 4 and the complete twenty-byte trailer are checked. The
/// native trailer starts 27 bytes before the supplied end, hashing bytes from
/// offset 4 to that point. The final seven bytes have no assigned semantics.
/// This adapter supports payload length 320 only and rejects payload/trailer
/// overlap before processing. Other native lengths/formats remain unsupported.
/// The header and cipher payload alone do not establish session binding, clock
/// validity, successful provisioning or live endpoint acceptance.
pub fn parse_adi_initial_provisioning_service_response(
    setting_info: &[u8],
) -> Option<AdiInitialProvisioningServiceResponse<'_>> {
    u32::try_from(setting_info.len()).ok()?;
    let trailer_start = setting_info.len().checked_sub(27)?;
    // This supported payload must be completely before the trailer, irrespective
    // of any extra bytes covered by the hash between the two spans.
    if trailer_start < 344
        || setting_info.get(..4)? != 4u32.to_be_bytes()
        || setting_info.get(20..24)? != 320u32.to_be_bytes()
    {
        return None;
    }
    let trailer: &[u8; 20] = setting_info
        .get(trailer_start..trailer_start + 20)?
        .try_into()
        .ok()?;
    if !super::check_adi_provisioning_service_trailer(&setting_info[4..trailer_start], trailer) {
        return None;
    }
    Some(AdiInitialProvisioningServiceResponse {
        header: setting_info[4..20].try_into().ok()?,
        cipher_payload: setting_info[24..344].try_into().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_or_unsupported_payload_framing_rejects_before_processing() {
        for length in [0usize, 3, 4, 23, 24, 30, 31, 343, 344, 367, 368, 370] {
            assert!(parse_adi_initial_provisioning_service_response(&vec![0; length]).is_none());
        }
        let mut input = [0u8; 375];
        input[..4].copy_from_slice(&4u32.to_be_bytes());
        for size in [0u32, 16, 272, 319, 321, u32::MAX] {
            input[20..24].copy_from_slice(&size.to_be_bytes());
            assert!(parse_adi_initial_provisioning_service_response(&input).is_none());
        }
    }
}
