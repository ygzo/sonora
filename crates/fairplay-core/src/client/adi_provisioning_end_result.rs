//! Recovered checks on the fixed-length provisioning service intermediate.

/// Check the recovered fields of a transformed provisioning response.
///
/// This checks the retained length, fixed metadata, the start session's copied32
/// binding, and the response timestamp against the low 32 bits of local seconds.
/// The timestamp permits a wrapping distance of at most 90 seconds in either
/// direction. Success returns the 272 retained bytes.
///
/// This is an intermediate-field check: it does not validate the outer service
/// envelope, authenticate an endpoint, persist an account, or finish provisioning.
/// The observed native continuation does not read the final four bytes; this
/// helper likewise leaves their meaning unresolved.
pub fn check_adi_provisioning_service_result_fields(
    result: &[u8; 320],
    copied_source: &[u8; 32],
    clock_seconds: u32,
) -> Option<[u8; 272]> {
    let word = |offset: usize| u32::from_be_bytes(result[offset..offset + 4].try_into().unwrap());
    if word(0) != 272 || word(276) != 32 {
        return None;
    }
    let mut differences = 0u8;
    for index in 0..32 {
        differences |= result[280 + index] ^ copied_source[index];
    }
    let timestamp = word(312);
    if differences != 0
        || (clock_seconds.wrapping_sub(timestamp) > 90
            && timestamp.wrapping_sub(clock_seconds) > 90)
    {
        return None;
    }
    Some(result[4..276].try_into().unwrap())
}

#[cfg(test)]
mod tests {
    use super::check_adi_provisioning_service_result_fields as check;

    fn response() -> ([u8; 320], [u8; 32]) {
        let binding = std::array::from_fn(|index| (index as u8).wrapping_mul(19));
        let mut result = [0; 320];
        result[..4].copy_from_slice(&272u32.to_be_bytes());
        for (index, byte) in result[4..276].iter_mut().enumerate() {
            *byte = index as u8;
        }
        result[276..280].copy_from_slice(&32u32.to_be_bytes());
        result[280..312].copy_from_slice(&binding);
        result[312..316].copy_from_slice(&1000u32.to_be_bytes());
        (result, binding)
    }

    #[test]
    fn rejects_changed_binding_and_metadata() {
        let (result, binding) = response();
        let expected: [u8; 272] = result[4..276].try_into().unwrap();
        assert_eq!(check(&result, &binding, 1000), Some(expected));
        for offset in (0..4).chain(276..312) {
            let mut changed = result;
            changed[offset] ^= 1;
            assert_eq!(check(&changed, &binding, 1000), None);
        }
        let mut changed_binding = binding;
        changed_binding[31] ^= 128;
        assert_eq!(check(&result, &changed_binding, 1000), None);
    }

    #[test]
    fn timestamp_edges_and_wraparound_match_native_rule() {
        let (mut result, binding) = response();
        for now in [0u32, 1, 90, 91, 0x7fffffff, 0x80000000, u32::MAX] {
            for delta in [-91i32, -90, -89, -1, 0, 1, 89, 90, 91] {
                let timestamp = now.wrapping_add(delta as u32);
                result[312..316].copy_from_slice(&timestamp.to_be_bytes());
                assert_eq!(check(&result, &binding, now).is_some(), delta.abs() <= 90);
            }
        }
    }
}
