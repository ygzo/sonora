//! Shared immutable program tables; no executable image is loaded.
#[allow(non_upper_case_globals)]
pub(super) static ro_data: [u8;900552] = *include_bytes!("data/core-ro_data.bin");

/// Immutable relocation result for the fixed internal coordinate profile.
#[allow(non_upper_case_globals)]
pub(super) static relocated_rw: [u8;170020] = *include_bytes!("data/core-relocated-rw.bin");
