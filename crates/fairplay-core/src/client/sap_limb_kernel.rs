//! Logical arithmetic recovered from the SAP certificate path's limb loop.
//! This is one inner step, not a complete SAP exchange or signature algorithm.
use std::fmt;

/// Output word and the two independent carries for the next inner step.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SapLimbStep {
    word: u32,
    carry1: u32,
    carry2: u32,
}
impl SapLimbStep {
    /// Return `[word, next_carry1, next_carry2]` explicitly.
    pub fn expose(&self) -> [u32; 3] {
        [self.word, self.carry1, self.carry2]
    }
}
impl fmt::Debug for SapLimbStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SapLimbStep([redacted])")
    }
}

/// Compute the decoded CoreFP 0x2DEE30 arithmetic step. All operands are logical
/// values: address/word encodings must already be removed. Each sum wraps modulo
/// 2^64, including multiplication by the 64-bit factors. The first sum's low
/// word feeds the second sum; their high words become separate next carries.
///
/// The observed caller stores the output one word before its first source.
/// This function does not access memory, choose indices, derive either factor,
/// or claim that the surrounding operation implements a particular cipher.
#[inline]
pub fn compute_sap_limb_step(
    a: u32,
    b: u32,
    c: u32,
    factor1: u64,
    factor2: u64,
    carry1: u32,
    carry2: u32,
) -> SapLimbStep {
    let first = (a as u64)
        .wrapping_add(carry1 as u64)
        .wrapping_add((b as u64).wrapping_mul(factor1));
    let second = (first as u32 as u64)
        .wrapping_add(carry2 as u64)
        .wrapping_add((c as u64).wrapping_mul(factor2));
    SapLimbStep {
        word: second as u32,
        carry1: (first >> 32) as u32,
        carry2: (second >> 32) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_width_factors_preserve_observed_wrapping_semantics() {
        // Independent machine-slice cases distinguish 32-bit limb factors
        // from the full 64-bit multiplier actually used by the instructions.
        assert_eq!(
            compute_sap_limb_step(
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u32::MAX as u64,
                u32::MAX as u64,
                u32::MAX,
                u32::MAX
            )
            .expose(),
            [u32::MAX, u32::MAX, u32::MAX]
        );
        assert_eq!(
            compute_sap_limb_step(
                u32::MAX,
                u32::MAX,
                u32::MAX,
                u64::MAX,
                u64::MAX,
                u32::MAX,
                u32::MAX
            )
            .expose(),
            [u32::MAX, 0, 0]
        );
    }
    #[test]
    fn first_carry_is_separate_from_the_second_sum() {
        assert_eq!(
            compute_sap_limb_step(7, 0, 3, 0, u64::MAX, 0xfffffff9, 4).expose(),
            [1, 1, 0]
        );
    }
}
