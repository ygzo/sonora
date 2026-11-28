//! Portable Montgomery squaring recovered from the SAP certificate consumer.
//! Inputs are logical little-endian limbs, independent of native memory encoding.
use super::compute_sap_limb_step;
use std::fmt;

/// Compute `-low_word^-1 mod 2^32`. Odd low words are invertible.
/// Five Newton steps double the correct inverse bits from one to 32.
pub fn derive_sap_montgomery_coefficient(low_word: u32) -> Option<u32> {
    if low_word & 1 == 0 {
        return None;
    }
    let mut inverse = 1u32;
    for _ in 0..5 {
        inverse = inverse.wrapping_mul(2u32.wrapping_sub(low_word.wrapping_mul(inverse)));
    }
    Some(inverse.wrapping_neg())
}

/// A fixed modulus-width result. Debug redacts the logical words.
pub struct SapMontgomerySquare(Vec<u32>);
impl SapMontgomerySquare {
    pub fn expose(&self) -> &[u32] {
        &self.0
    }
}
impl fmt::Debug for SapMontgomerySquare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapMontgomerySquare([redacted])")
    }
}

fn compare(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    let count = a.len().max(b.len());
    (0..count)
        .rev()
        .map(|i| {
            a.get(i)
                .copied()
                .unwrap_or(0)
                .cmp(&b.get(i).copied().unwrap_or(0))
        })
        .find(|v| !v.is_eq())
        .unwrap_or(std::cmp::Ordering::Equal)
}

/// Return `input^2 * R^-1 mod modulus`, with `R = 2^(32 * modulus.len())`.
/// All slices use little-endian logical u32 limbs. The modulus must be canonical,
/// odd and greater than one; input must be reduced below it and no wider than it.
/// Empty input denotes zero. Output retains the modulus width, including zeros.
/// These are this API's explicit mathematical preconditions, not a claim about
/// every accepted or rejected native bigint representation.
///
/// This recovers the arithmetic operation observed at CoreFP 0x2DE880. It does
/// not parse a certificate, construct a SAP session, or generate a signature.
/// Its loops and final reduction are not intended to provide constant timing.
pub fn compute_sap_montgomery_square(
    input: &[u32],
    modulus: &[u32],
) -> Option<SapMontgomerySquare> {
    montgomery_words(input, input, modulus).map(SapMontgomerySquare)
}

/// Fixed modulus-width product; Debug redacts its logical words.
pub struct SapMontgomeryProduct(Vec<u32>);
impl SapMontgomeryProduct {
    pub fn expose(&self) -> &[u32] {
        &self.0
    }
}
impl fmt::Debug for SapMontgomeryProduct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapMontgomeryProduct([redacted])")
    }
}

/// Return `a * b * R^-1 mod modulus`, using the same logical limb encoding and
/// mathematical preconditions as `compute_sap_montgomery_square`. Both operands
/// must be reduced below the modulus and no wider than it. Empty denotes zero.
/// This is the arithmetic recovered from CoreFP 0x4A7AE0, without its native
/// pointer/control encoding. It does not construct or authenticate a SAP session.
pub fn compute_sap_montgomery_product(
    a: &[u32],
    b: &[u32],
    modulus: &[u32],
) -> Option<SapMontgomeryProduct> {
    montgomery_words(a, b, modulus).map(SapMontgomeryProduct)
}

fn montgomery_words(input_a: &[u32], input_b: &[u32], modulus: &[u32]) -> Option<Vec<u32>> {
    let count = modulus.len();
    if count == 0
        || modulus[count - 1] == 0
        || (count == 1 && modulus[0] <= 1)
        || input_a.len() > count
        || input_b.len() > count
        || !compare(input_a, modulus).is_lt()
        || !compare(input_b, modulus).is_lt()
    {
        return None;
    }
    let coefficient = derive_sap_montgomery_coefficient(modulus[0])?;
    let mut work = Vec::new();
    work.try_reserve_exact(count.checked_add(1)?).ok()?;
    work.resize(count + 1, 0u32);
    for i in 0..count {
        let outer = input_b.get(i).copied().unwrap_or(0);
        let first =
            (work[0] as u64) + (input_a.first().copied().unwrap_or(0) as u64) * outer as u64;
        let reduction = (first as u32).wrapping_mul(coefficient);
        let second = (first as u32 as u64) + (modulus[0] as u64) * reduction as u64;
        debug_assert_eq!(second as u32, 0);
        let mut carry1 = (first >> 32) as u32;
        let mut carry2 = (second >> 32) as u32;
        for j in 1..count {
            let step = compute_sap_limb_step(
                work[j],
                input_a.get(j).copied().unwrap_or(0),
                modulus[j],
                outer as u64,
                reduction as u64,
                carry1,
                carry2,
            )
            .expose();
            work[j - 1] = step[0];
            carry1 = step[1];
            carry2 = step[2];
        }
        let carry = carry1 as u64 + carry2 as u64 + work[count] as u64;
        work[count - 1] = carry as u32;
        work[count] = (carry >> 32) as u32;
    }
    if work[count] != 0 || !compare(&work[..count], modulus).is_lt() {
        let mut borrow = 0u64;
        for j in 0..count {
            let old = work[j] as u64;
            let sub = modulus[j] as u64 + borrow;
            work[j] = old.wrapping_sub(sub) as u32;
            borrow = u64::from(old < sub);
        }
        work[count] = (work[count] as u64).checked_sub(borrow)? as u32;
    }
    if work[count] != 0 {
        return None;
    }
    work.truncate(count);
    Some(work)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn product_uses_both_operands_and_the_montgomery_factor() {
        let result = compute_sap_montgomery_product(&[3], &[5], &[19]).unwrap();
        assert_eq!(result.expose(), &[12]);
        assert_ne!(
            result.expose(),
            compute_sap_montgomery_square(&[3], &[19]).unwrap().expose()
        );
        assert_eq!(format!("{result:?}"), "SapMontgomeryProduct([redacted])");
    }
    #[test]
    fn product_preserves_multiword_carries_and_zero() {
        for count in [1, 2, 4, 64] {
            let n = vec![u32::MAX; count];
            let mut a = n.clone();
            a[0] -= 1;
            let mut b = n.clone();
            b[0] -= 2;
            let result = compute_sap_montgomery_product(&a, &b, &n).unwrap();
            assert_eq!(result.expose()[0], 2);
            assert!(result.expose()[1..].iter().all(|v| *v == 0));
            assert_eq!(
                compute_sap_montgomery_product(&a, &[], &n)
                    .unwrap()
                    .expose(),
                vec![0; count]
            );
        }
    }
    #[test]
    fn product_checks_both_operand_domains() {
        assert!(compute_sap_montgomery_product(&[3], &[1], &[3]).is_none());
        assert!(compute_sap_montgomery_product(&[1], &[3], &[3]).is_none());
        assert!(compute_sap_montgomery_product(&[1], &[1, 0], &[3]).is_none());
    }
    #[test]
    fn inverse_coefficient_satisfies_the_modular_identity() {
        let mut word = 0x2de880u32;
        for _ in 0..4096 {
            word = word.wrapping_mul(1664525).wrapping_add(1013904223) | 1;
            let coefficient = derive_sap_montgomery_coefficient(word).unwrap();
            assert_eq!(word.wrapping_mul(coefficient), u32::MAX);
        }
        assert_eq!(derive_sap_montgomery_coefficient(0), None);
        assert_eq!(derive_sap_montgomery_coefficient(2), None);
    }
    #[test]
    fn square_handles_zero_and_carries_across_multiple_limbs() {
        for count in [1, 2, 4, 64] {
            let modulus = vec![u32::MAX; count];
            let mut input = modulus.clone();
            input[0] -= 1;
            let result = compute_sap_montgomery_square(&input, &modulus).unwrap();
            assert_eq!(result.expose()[0], 1);
            assert!(result.expose()[1..].iter().all(|v| *v == 0));
            assert_eq!(
                compute_sap_montgomery_square(&[], &modulus)
                    .unwrap()
                    .expose(),
                vec![0; count]
            );
        }
    }
    #[test]
    fn mathematical_domain_is_checked_and_debug_is_redacted() {
        for (input, modulus) in [
            (&[][..], &[][..]),
            (&[][..], &[1][..]),
            (&[][..], &[2][..]),
            (&[][..], &[3, 0][..]),
            (&[3][..], &[3][..]),
            (&[1, 0][..], &[3][..]),
        ] {
            assert!(compute_sap_montgomery_square(input, modulus).is_none());
        }
        let result = compute_sap_montgomery_square(&[2], &[3]).unwrap();
        assert_eq!(result.expose(), &[1]);
        assert_eq!(format!("{result:?}"), "SapMontgomerySquare([redacted])");
    }
}
