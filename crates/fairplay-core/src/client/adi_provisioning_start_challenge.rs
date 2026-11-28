//! Checked start challenge for the supported initial provisioning route.

/// Borrowed logical start inputs, after validating framing and the full trailer.
/// This describes the observed 240-byte payload and 52-byte opaque-tail route.
pub struct AdiProvisioningStartChallenge<'a> {
    payload: &'a [u8; 240],
    incoming_material: &'a [u8; 16],
    opaque_tail: &'a [u8; 52],
}
impl core::fmt::Debug for AdiProvisioningStartChallenge<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningStartChallenge { .. }")
    }
}
impl<'a> AdiProvisioningStartChallenge<'a> {
    pub fn payload(&self) -> &'a [u8; 240] {
        self.payload
    }
    pub fn incoming_material(&self) -> &'a [u8; 16] {
        self.incoming_material
    }
    pub fn opaque_tail(&self) -> &'a [u8; 52] {
        self.opaque_tail
    }
}

/// Validate the supported format-four challenge from an SP action's decoded data.
///
/// The start route's twenty-byte trailer begins 23 bytes before the supplied
/// end, with three final bytes left uninterpreted. The SHA-1 input starts at
/// offset four and ends at the trailer. The finish response has a different
/// boundary and must use its separate parser. Unsupported field lengths and
/// overlapping payload/trailer spans reject before processing.
pub fn parse_adi_provisioning_start_challenge(
    action_data: &[u8],
) -> Option<AdiProvisioningStartChallenge<'_>> {
    u32::try_from(action_data.len()).ok()?;
    let trailer_start = action_data.len().checked_sub(23)?;
    if trailer_start < 320
        || action_data.get(..4)? != 4u32.to_be_bytes()
        || action_data.get(4..8)? != 240u32.to_be_bytes()
        || action_data.get(264..268)? != 52u32.to_be_bytes()
    {
        return None;
    }
    let trailer: &[u8; 20] = action_data
        .get(trailer_start..trailer_start + 20)?
        .try_into()
        .ok()?;
    if !super::check_adi_provisioning_service_trailer(&action_data[4..trailer_start], trailer) {
        return None;
    }
    Some(AdiProvisioningStartChallenge {
        payload: action_data[8..248].try_into().ok()?,
        incoming_material: action_data[248..264].try_into().ok()?,
        opaque_tail: action_data[268..320].try_into().ok()?,
    })
}

/// Validate a complete challenge, then prepare fresh client bytes and session.
/// Generator changes commit only if validation and every producer succeed.
/// No HTTP, keybag import or account persistence is performed here.
pub fn prepare_adi_provisioning_start_from_challenge(
    random: &mut super::AdiProvisioningRandomGenerator,
    source16: &[u8; 16],
    selector: u64,
    clock_seconds: u64,
    action_data: &[u8],
    reseed: Option<(&[u32; 5], u32)>,
) -> Option<super::AdiProvisioningStartPrepared> {
    let challenge = parse_adi_provisioning_start_challenge(action_data)?;
    super::prepare_adi_provisioning_start_with_session(
        random,
        source16,
        selector,
        clock_seconds,
        challenge.payload(),
        challenge.incoming_material(),
        challenge.opaque_tail(),
        reseed,
    )
}
