//! Header encoding for the recovered ADI request outputs.
use super::{AnisetteVersion, SessionHeaders};
use base64::{engine::general_purpose::STANDARD, Engine};

/// Encode the two recovered ADI outputs in the selected native header family.
/// StoreServices maps the first output (material60) to the -M header and the
/// second complete framed result24 to the unsuffixed header. Both use base64.
/// Selection of request style/origin, additional -S fields and Mescal signing belong
/// to the request context; this helper does not perform those operations.
pub fn format_adi_anisette_headers(
    version: AnisetteVersion,
    material: &[u8; 60],
    result: &[u8; 24],
) -> SessionHeaders {
    let (material_name, result_name) = match version {
        AnisetteVersion::Anonymous => ("X-Apple-AMD-M", "X-Apple-AMD"),
        AnisetteVersion::Account => ("X-Apple-MD-M", "X-Apple-MD"),
    };
    SessionHeaders::new(vec![
        (material_name.into(), STANDARD.encode(material)),
        (result_name.into(), STANDARD.encode(result)),
    ])
    .expect("static header names and base64 values are valid session headers")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_header_families_preserve_material_and_complete_result_order() {
        let mut result = [0u8; 24];
        result[..4].copy_from_slice(&4u32.to_be_bytes());
        result[4..8].copy_from_slice(&16u32.to_be_bytes());
        for (i, b) in result[8..].iter_mut().enumerate() {
            *b = i as u8;
        }
        for (version, m, r) in [
            (AnisetteVersion::Anonymous, "X-Apple-AMD-M", "X-Apple-AMD"),
            (AnisetteVersion::Account, "X-Apple-MD-M", "X-Apple-MD"),
        ] {
            let headers = format_adi_anisette_headers(version, &[0; 60], &result);
            assert_eq!(
                headers.as_slice(),
                &[
                    (m.into(), "A".repeat(80)),
                    (r.into(), "AAAABAAAABAAAQIDBAUGBwgJCgsMDQ4P".into())
                ]
            );
            assert!(!format!("{headers:?}").contains("AAAABAAAABAAAQIDBAUGBwgJCgsMDQ4P"));
        }
    }
}
