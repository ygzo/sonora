// Compatibility adapter to the continuous payload implementation.
pub(super) fn transform_first_block(
    feedback: &[u32; 4],
    source: &[u8; 16],
    seed: &[u8; 16],
    prepared: &[u8; 16],
) -> Option<[u8; 16]> {
    super::sap_setup_blocks::first_block(feedback, source, seed, prepared)
}
