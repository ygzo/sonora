//! Logical storage body for the observed initial provisioning format.

/// Build the observed 432-byte initial provisioning storage body.
///
/// The format's tags and lengths are fixed algorithm data. Account material is
/// supplied explicitly: selector, logical60, retained272 and derived32. The final
/// eight-byte slot is zero as established by the fresh native object's initializer.
/// No encoded native pointer, account snapshot, or runtime address is required.
/// This constructs the initial logical body, not the outer 503-byte account file.
/// Subsequent mutable slot values and other storage formats are outside this API.
pub fn assemble_adi_initial_provisioning_storage_body(
    selector: u64,
    material: &[u8; 60],
    retained: &[u8; 272],
    derived: &[u8; 32],
) -> [u8; 432] {
    let mut copied_fields = [0u8; 68];
    let words: [u32; 9] = [
        1,
        0x3039_2033,
        420,
        0x3420_3837,
        8,
        0x2035_6520,
        60,
        0x6333_2035,
        272,
    ];
    // The selector separates the first five and remaining four words.
    for (index, word) in words[..5].iter().enumerate() {
        copied_fields[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    copied_fields[20..28].copy_from_slice(&selector.to_be_bytes());
    for (index, word) in words[5..].iter().enumerate() {
        copied_fields[28 + index * 4..32 + index * 4].copy_from_slice(&word.to_be_bytes());
    }
    for (index, word) in [0x320a_3030u32, 32, 0x8f72_b01c, 8].iter().enumerate() {
        copied_fields[44 + index * 4..48 + index * 4].copy_from_slice(&word.to_be_bytes());
    }
    super::assemble_adi_provisioning_storage_body(&copied_fields, material, retained, derived)
}

/// Decode the byte representation produced by the observed storage reload stage.
///
/// `encoded` is the 432-byte buffer after the loader's block processing. The
/// three basis spans below come entirely from immutable algorithm data; no
/// account state, native address or original binary is required at runtime.
/// This removes the consumer's repeating XOR basis. File payload processing,
/// framing/trailer checks and parsing remain separate operations.
#[must_use]
pub fn decode_adi_provisioning_storage_body_basis(encoded: &[u8; 432]) -> [u8; 432] {
    core::array::from_fn(|index| {
        let i = index % 16;
        encoded[index] ^ BASIS_A[i] ^ BASIS_B[i] ^ BASIS_C[i] ^ (i as u8).wrapping_mul(157)
    })
}

// CoreADI immutable bytes at 0x3150.
const BASIS_A: [u8; 16] = [
    62, 212, 202, 132, 68, 48, 134, 12, 142, 83, 65, 72, 142, 127, 113, 167,
];

// CoreADI immutable bytes at 0x1f8c1.
const BASIS_B: [u8; 16] = [
    131, 30, 223, 124, 167, 112, 73, 109, 195, 128, 165, 205, 212, 130, 174, 121,
];

// CoreADI immutable bytes at 0x2f740.
const BASIS_C: [u8; 16] = [
    15, 108, 3, 12, 110, 97, 4, 46, 66, 250, 208, 234, 215, 200, 144, 13,
];

/// Owned logical fields in the observed version-one provisioning storage body.
///
/// Construction checks the recovered fixed tags and lengths. Account values are
/// retained as bytes; their presence does not establish a usable authenticated
/// session. No native object layout, registry handle or original address is kept.
pub struct AdiProvisioningStoredMaterial {
    body: [u8; 432],
}

impl core::fmt::Debug for AdiProvisioningStoredMaterial {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AdiProvisioningStoredMaterial { .. }")
    }
}

impl AdiProvisioningStoredMaterial {
    /// Check fixed version-one tags/lengths and own all logical bytes.
    /// The final eight-byte slot is preserved without assigning it a clock role.
    pub fn from_logical_body(body: &[u8; 432]) -> Option<Self> {
        let words = [
            (0, 1u32),
            (4, 0x30392033),
            (8, 420),
            (12, 0x34203837),
            (16, 8),
            (28, 0x20356520),
            (32, 60),
            (96, 0x63332035),
            (100, 272),
            (376, 0x320a3030),
            (380, 32),
            (416, 0x8f72b01c),
            (420, 8),
        ];
        if !words
            .iter()
            .all(|&(offset, value)| body[offset..offset + 4] == value.to_be_bytes())
        {
            return None;
        }
        Some(Self { body: *body })
    }

    /// Check the complete file and its trailer, decode, then check body framing.
    /// Filesystem I/O and restoration of generator/session state are separate.
    pub fn from_storage_file(identity: &[u8; 16], file: &[u8]) -> Option<Self> {
        Self::from_logical_body(&super::decode_adi_initial_provisioning_storage(
            identity, file,
        )?)
    }

    pub fn logical_body(&self) -> &[u8; 432] {
        &self.body
    }
    pub fn account_selector(&self) -> u64 {
        u64::from_be_bytes(self.body[20..28].try_into().expect("fixed selector span"))
    }
    pub fn material(&self) -> &[u8; 60] {
        self.body[36..96].try_into().expect("fixed material span")
    }
    pub fn retained(&self) -> &[u8; 272] {
        self.body[104..376].try_into().expect("fixed retained span")
    }
    pub fn derived(&self) -> &[u8; 32] {
        self.body[384..416].try_into().expect("fixed derived span")
    }
    /// Opaque trailing slot; values and native semantic constraints are unassigned.
    pub fn trailing_slot(&self) -> &[u8; 8] {
        self.body[424..432].try_into().expect("fixed trailing span")
    }

    /// Decrypt this record's seventeen retained blocks using recovered algorithm inputs.
    /// Requires both `client` and `protocol`; complete anisette generation is separate.
    #[cfg(feature = "protocol")]
    pub fn decrypt_retained(&self) -> [u8; 272] {
        super::decrypt_adi_stored_retained(self.retained())
    }

    /// Prepare the later consumer's 44 numeric retained prefix words.
    #[cfg(feature = "protocol")]
    pub fn retained_consumer_prefix(&self) -> [u32; 44] {
        super::prepare_adi_stored_retained_consumer_prefix(self.retained())
    }

    /// Recover the logical source consumed by retained-message construction.
    pub fn retained_message_source(&self) -> Option<[u8; 32]> {
        super::derive_adi_stored_message_source(self.derived())
    }

    /// Build the prepared 96-byte message using this record and explicit seconds.
    /// Endpoint authentication and live acceptance are separate.
    pub fn prepare_retained_message(&self, clock_seconds: i64) -> Option<[u8; 96]> {
        Some(super::assemble_adi_retained_message_from_logical_source(
            &self.retained_message_source()?,
            clock_seconds,
        ))
    }

    /// Compute the retained-consumer suffix from this checked record and seconds.
    /// The result's enclosing format and service acceptance remain separate.
    #[cfg(feature = "protocol")]
    pub fn prepare_retained_suffix(&self, clock_seconds: i64) -> Option<[u8; 16]> {
        super::compute_adi_stored_retained_suffix(
            self.retained(),
            &self.prepare_retained_message(clock_seconds)?,
        )
    }

    /// Compute the complete 24-byte retained result from this record and seconds.
    /// The selector supplies its natural discriminator; no native object is needed.
    /// This local result does not establish live endpoint acceptance.
    #[cfg(feature = "protocol")]
    pub fn prepare_retained_result(&self, clock_seconds: i64) -> Option<[u8; 24]> {
        Some(super::assemble_adi_retained_result(
            encoded_retained_discriminator(self.account_selector()),
            &self.prepare_retained_suffix(clock_seconds)?,
        ))
    }

    /// Compute and encode both ADI request headers for the caller-selected family.
    /// Request-style selection, additional -S fields and Mescal signing are separate.
    #[cfg(feature = "protocol")]
    pub fn prepare_anisette_headers(
        &self,
        version: super::AnisetteVersion,
        clock_seconds: i64,
    ) -> Option<super::SessionHeaders> {
        Some(super::format_adi_anisette_headers(
            version,
            self.material(),
            &self.prepare_retained_result(clock_seconds)?,
        ))
    }

    /// Encode these exact logical fields with the caller's fresh prefix.
    pub fn encode(&self, identity: &[u8; 16], prefix: &[u8]) -> Option<Vec<u8>> {
        super::encode_adi_initial_provisioning_storage(identity, &self.body, prefix)
    }
}

// CoreADI's parsed selector producer at 0x76391..0x763FD. The addition
// deliberately wraps: the fifteen selectors preceding u64::MAX select the
// other result kind. The sentinel u64::MAX retains its distinct discriminator.
#[cfg(any(feature = "protocol", test))]
fn encoded_retained_discriminator(selector: u64) -> u32 {
    let decoded: u32 = if selector.wrapping_add(16) > 15 {
        1
    } else if selector == u64::MAX {
        2
    } else {
        3
    };
    decoded.wrapping_sub(0xc607_8204)
}

#[cfg(test)]
mod stored_material_tests {
    use super::*;
    fn body() -> [u8; 432] {
        assemble_adi_initial_provisioning_storage_body(u64::MAX, &[17; 60], &[34; 272], &[51; 32])
    }
    #[test]
    fn checked_body_fields_match_assembled_schema_and_reject_tag_corruption() {
        let body = body();
        let stored = AdiProvisioningStoredMaterial::from_logical_body(&body).unwrap();
        assert_eq!(stored.account_selector(), u64::MAX);
        assert_eq!(stored.material(), &[17; 60]);
        assert_eq!(stored.retained(), &[34; 272]);
        assert_eq!(stored.derived(), &[51; 32]);
        assert_eq!(stored.trailing_slot(), &[0; 8]);
        assert_eq!(stored.logical_body(), &body);
        for offset in [0, 4, 8, 12, 16, 28, 32, 96, 100, 376, 380, 416, 420] {
            let mut changed = body;
            changed[offset + 3] ^= 1;
            assert!(
                AdiProvisioningStoredMaterial::from_logical_body(&changed).is_none(),
                "offset {}",
                offset
            );
        }
    }
    #[test]
    fn parsed_selector_controls_result_framing_at_wrapping_boundaries() {
        for (selector, discriminator, kind) in [
            (0, 1, 4),
            (15, 1, 4),
            (16, 1, 4),
            (1u64 << 63, 1, 4),
            (u64::MAX - 16, 1, 4),
            (u64::MAX - 15, 3, 5),
            (u64::MAX - 1, 3, 5),
            (u64::MAX, 2, 4),
        ] {
            let encoded = encoded_retained_discriminator(selector);
            assert_eq!(encoded.wrapping_add(0xc607_8204), discriminator);
            let result = super::super::assemble_adi_retained_result(encoded, &[0xa5; 16]);
            assert_eq!(&result[..4], &u32::to_be_bytes(kind));
            assert_eq!(&result[4..8], &16u32.to_be_bytes());
            assert_eq!(&result[8..], &[0xa5; 16]);
        }
    }

    #[test]
    fn opaque_slot_is_preserved_and_debug_redacts_account_values() {
        let mut body = body();
        body[424..].copy_from_slice(&0x1122334455667788u64.to_be_bytes());
        let stored = AdiProvisioningStoredMaterial::from_logical_body(&body).unwrap();
        assert_eq!(stored.logical_body(), &body);
        assert_eq!(stored.trailing_slot(), &0x1122334455667788u64.to_be_bytes());
        assert_eq!(
            format!("{stored:?}"),
            "AdiProvisioningStoredMaterial { .. }"
        );
    }
    #[test]
    fn valid_file_trailer_does_not_substitute_for_logical_body_framing() {
        let mut prefix = Vec::new();
        prefix.extend_from_slice(&1u32.to_be_bytes());
        prefix.extend_from_slice(&16u32.to_be_bytes());
        prefix.extend(1u8..=32);
        let file = super::super::encode_adi_initial_provisioning_storage(
            b"0000000000000000",
            &[0; 432],
            &prefix,
        )
        .unwrap();
        assert_eq!(
            super::super::decode_adi_initial_provisioning_storage(b"0000000000000000", &file),
            Some([0; 432])
        );
        assert!(
            AdiProvisioningStoredMaterial::from_storage_file(b"0000000000000000", &file).is_none()
        );
    }
}
