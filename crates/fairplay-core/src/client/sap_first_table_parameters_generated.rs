// Compatibility adapter to the shared eight-family parameter producer.

pub(super) fn derive_first_parameter_words(
    feedback: &[u32; 4],
    session_words: &[u32; 4],
    seed: &[u8; 16],
    prepared_prefix: &[u8],
) -> Option<(u8, u32)> {
    super::sap_table_parameters_generated::derive_all_parameter_words(
        feedback,
        session_words,
        seed,
        prepared_prefix,
    )
    .map(|(indices, words)| (indices[0], words[0]))
}
