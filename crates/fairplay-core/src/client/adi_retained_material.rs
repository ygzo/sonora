//! Explicit-input byte encoding recovered from the retained CoreADI path.
//!
//! The 60-byte transfer is validated against the CoreADI image identified in
//! `docs/adi-input-reduction-analysis.md`. The caller supplies the original
//! source address, runtime masking salt and lookup; no process memory is read.

fn message_round(input: &[u32; 8], word: u32, constant: u32, kind: usize) -> [u32; 8] {
    let mut ports = [0; 10];
    ports[..8].copy_from_slice(input);
    ports[8] = constant;
    ports[9] = word;
    match kind {
        0 => super::adi_message_rounds::first(&ports),
        1 => super::adi_message_rounds::second(&ports),
        _ => super::adi_message_rounds::third(&ports),
    }
}

/// Compute message bytes 0..31 from the first producer's encoded seed and reads.
///
/// `seed` uses the order documented by [`finish_adi_retained_first_message_chunk`].
/// `read_words` are the 64 expanded DWORD values consumed at CoreADI 0x10297b,
/// in execution order. They are encoded numerical inputs, not source bytes.
/// Their upstream construction remains the caller's responsibility.
#[must_use]
pub fn compute_adi_retained_first_message_chunk(
    seed: &[u32; 8],
    read_words: &[u32; 64],
) -> [u8; 32] {
    let mut state = *seed;
    for (i, word) in read_words.iter().enumerate() {
        state = message_round(&state, *word, super::adi_message_rounds::STREAM[i], 0);
    }
    finish_adi_retained_first_message_chunk(&state, seed)
}

/// Compute message bytes 32..63 through both 64-iteration producer runs.
///
/// `seed` follows [`advance_adi_retained_second_message_seed`]. Each read stream
/// contains the encoded DWORD values consumed at 0x104e35, in execution order.
/// No intermediate machine state or captured constants are imported.
#[must_use]
pub fn compute_adi_retained_second_message_chunk(
    seed: &[u32; 8],
    read_words: &[[u32; 64]; 2],
) -> [u8; 32] {
    let mut current_seed = *seed;
    for stream in read_words {
        let mut state = current_seed;
        for (i, word) in stream.iter().enumerate() {
            state = message_round(&state, *word, super::adi_message_rounds::STREAM[i], 1);
        }
        current_seed = advance_adi_retained_second_message_seed(&state, &current_seed);
    }
    encode_adi_retained_second_message_chunk(&current_seed)
}

/// Pack a retained producer's 64 encoded source bytes into 16 prefix words.
///
/// Universally verified for the first, both second, and third producer packing
/// loops in the validated CoreADI build. These are the bytes read from each
/// producer's source block; their upstream construction remains separate.
/// This removes the fixed byte encoding and applies the numeric word encoding.
#[must_use]
pub fn prepare_adi_retained_message_prefix(source: &[u8; 64]) -> [u32; 16] {
    let mut words = [0; 16];
    for (i, word) in words.iter_mut().enumerate() {
        *word = u32::from_be_bytes([
            source[i * 4] ^ 0x41,
            source[i * 4 + 1] ^ 0x41,
            source[i * 4 + 2] ^ 0x41,
            source[i * 4 + 3] ^ 0x41,
        ]) ^ 0x615c_b484;
    }
    words
}

/// Expand the first message producer's 16 encoded words into its 64-word stream.
///
/// Covers the numeric schedule at CoreADI 0x101f20..0x1022c1. Inputs already
/// use the producer's word encoding; constructing them from retained material
/// remains separate. Pass the result to
/// [`compute_adi_retained_first_message_chunk`] together with its encoded seed.
#[must_use]
pub fn expand_adi_retained_first_message_words(prefix: &[u32; 16]) -> [u32; 64] {
    let mut words = [0; 64];
    words[..16].copy_from_slice(prefix);
    for i in 16..64 {
        words[i] = super::adi_message_rounds::expand_first(&[
            words[i - 16],
            words[i - 15],
            words[i - 2],
            words[i - 7],
        ]);
    }
    words
}

/// Expand one second-producer prefix into its 64 encoded read words.
///
/// Covers the numeric schedule at CoreADI 0x104700..0x10494b, used in both
/// producer runs. Prefix construction and its relation to the retained context
/// remain separate; these are encoded words rather than logical source bytes.
#[must_use]
pub fn expand_adi_retained_second_message_words(prefix: &[u32; 16]) -> [u32; 64] {
    let mut words = [0; 64];
    words[..16].copy_from_slice(prefix);
    for i in 16..64 {
        words[i] = super::adi_message_rounds::expand_second(&[
            words[i - 16],
            words[i - 15],
            words[i - 2],
            words[i - 7],
        ]);
    }
    words
}

/// Expand the third message producer's 16 encoded words into its 64-word stream.
///
/// Covers CoreADI 0x1073ad..0x107587. Words 16..63 are generated from words
/// at lags 16, 15, 2 and 7. `prefix` is already in the producer's numerical
/// encoding; it is not a logical byte string. Upstream prefix construction
/// remains separate. The result can be passed to
/// [`compute_adi_retained_third_message_chunk`].
#[must_use]
pub fn expand_adi_retained_third_message_words(prefix: &[u32; 16]) -> [u32; 64] {
    let mut words = [0; 64];
    words[..16].copy_from_slice(prefix);
    for i in 16..64 {
        words[i] = super::adi_message_rounds::expand_third(&[
            words[i - 16],
            words[i - 15],
            words[i - 2],
            words[i - 7],
        ]);
    }
    words
}

/// Compute message bytes 64..95 using code-defined initialization and constants.
///
/// `read_words` supplies the 64 encoded DWORD reads at 0x107aed, in execution
/// order. This does not construct their upstream expanded schedule.
#[must_use]
pub fn compute_adi_retained_third_message_chunk(read_words: &[u32; 64]) -> [u8; 32] {
    let mut state = super::adi_message_rounds::THIRD_INITIAL;
    for (i, word) in read_words.iter().enumerate() {
        state = message_round(&state, *word, super::adi_message_rounds::STREAM[i], 2);
    }
    finish_adi_retained_third_message_chunk(&state)
}

/// Assemble the prepared 96-byte retained message from explicit numeric inputs.
///
/// The inputs are cutpoints from three producers, not independently chosen
/// account parameters. Their natural construction and dependencies remain
/// unresolved. This helper alone does not perform account authentication.
#[must_use]
pub fn assemble_adi_retained_message(
    first_seed: &[u32; 8],
    first_reads: &[u32; 64],
    second_seed: &[u32; 8],
    second_reads: &[[u32; 64]; 2],
    third_reads: &[u32; 64],
) -> [u8; 96] {
    let mut output = [0; 96];
    output[..32].copy_from_slice(&compute_adi_retained_first_message_chunk(
        first_seed,
        first_reads,
    ));
    output[32..64].copy_from_slice(&compute_adi_retained_second_message_chunk(
        second_seed,
        second_reads,
    ));
    output[64..].copy_from_slice(&compute_adi_retained_third_message_chunk(third_reads));
    output
}

/// Assemble the 96-byte message with all four read streams expanded natively.
///
/// The first and second producers take their encoded eight-word seeds. The
/// second producer uses two separately supplied 16-word prefixes and carries
/// its updated seed between runs. All prefixes must already use their producer's
/// word encoding. Their upstream construction and natural dependencies remain
/// unresolved; this explicit-input helper alone does not authenticate an account.
#[must_use]
pub fn assemble_adi_retained_message_from_prefixes(
    first_seed: &[u32; 8],
    first_prefix: &[u32; 16],
    second_seed: &[u32; 8],
    second_prefixes: &[[u32; 16]; 2],
    third_prefix: &[u32; 16],
) -> [u8; 96] {
    let first = expand_adi_retained_first_message_words(first_prefix);
    let second = [
        expand_adi_retained_second_message_words(&second_prefixes[0]),
        expand_adi_retained_second_message_words(&second_prefixes[1]),
    ];
    let third = expand_adi_retained_third_message_words(third_prefix);
    assemble_adi_retained_message(first_seed, &first, second_seed, &second, &third)
}

/// Assemble the retained message from its four encoded 64-byte source blocks.
///
/// Blocks are supplied in first, second-run-0, second-run-1, third order.
/// Each uses [`prepare_adi_retained_message_prefix`]'s encoding. Both initial
/// seeds are proved code constants and initialized internally. Source-block
/// construction and natural dependencies between producers remain separate.
/// No process memory or account files are read.
#[must_use]
pub fn assemble_adi_retained_message_from_blocks(blocks: &[[u8; 64]; 4]) -> [u8; 96] {
    let first = prepare_adi_retained_message_prefix(&blocks[0]);
    let second = [
        prepare_adi_retained_message_prefix(&blocks[1]),
        prepare_adi_retained_message_prefix(&blocks[2]),
    ];
    let third = prepare_adi_retained_message_prefix(&blocks[3]);
    assemble_adi_retained_message_from_prefixes(
        &super::adi_message_rounds::FIRST_SEED,
        &first,
        &super::adi_message_rounds::SECOND_SEED,
        &second,
        &third,
    )
}

/// Derive the second producer's first encoded block from the first message chunk.
///
/// Covers the arithmetic following CoreADI 0x103371. The first producer's
/// encoding is inverted internally using proved code-defined initial seeds;
/// no additional retained data is required for these 64 encoded source bytes.
#[must_use]
pub fn derive_adi_retained_second_source_block(first_message: &[u8; 32]) -> [u8; 64] {
    super::adi_message_rounds::second_block(first_message)
}

/// Assemble the validated route with the first-to-second dependency connected.
///
/// Only the first encoded 64-byte source block and the third producer's 55-byte
/// part are supplied. The second source block is derived from the first result;
/// initial seeds and the remaining fixed bytes come from the validated code.
/// Construction and natural relationship of the two supplied parts remain
/// unresolved. This performs no account provisioning or endpoint request.
#[must_use]
pub fn assemble_adi_retained_linked_message(first: &[u8; 64], third: &[u8; 55]) -> [u8; 96] {
    let prefix = prepare_adi_retained_message_prefix(first);
    let expanded = expand_adi_retained_first_message_words(&prefix);
    let first_message =
        compute_adi_retained_first_message_chunk(&super::adi_message_rounds::FIRST_SEED, &expanded);
    let second = derive_adi_retained_second_source_block(&first_message);
    let second_streams = [
        expand_adi_retained_second_message_words(&prepare_adi_retained_message_prefix(&second)),
        expand_adi_retained_second_message_words(&prepare_adi_retained_message_prefix(
            &super::adi_message_rounds::SECOND_PADDING_BLOCK,
        )),
    ];
    let mut third_block = [0; 64];
    third_block[..55].copy_from_slice(third);
    third_block[55..].copy_from_slice(&super::adi_message_rounds::THIRD_SUFFIX);
    let third_stream =
        expand_adi_retained_third_message_words(&prepare_adi_retained_message_prefix(&third_block));
    let mut message = [0; 96];
    message[..32].copy_from_slice(&first_message);
    message[32..64].copy_from_slice(&compute_adi_retained_second_message_chunk(
        &super::adi_message_rounds::SECOND_SEED,
        &second_streams,
    ));
    message[64..].copy_from_slice(&compute_adi_retained_third_message_chunk(&third_stream));
    message
}

/// Advance one third-part byte update and its carried 32-bit state.
///
/// `decoded_source` is the logical unmasked byte, without the first-source
/// destination's XOR-0x41 encoding. `previous` is the encoded destination byte
/// before this update. The result is (new encoded byte, next state). The native
/// final iteration omits feedback; discard the returned state for that step.
#[must_use]
pub fn advance_adi_retained_third_part(state: u32, decoded_source: u8, previous: u8) -> (u8, u32) {
    let result = super::adi_message_rounds::third_part_step(state, decoded_source, previous);
    (result[0] as u8, result[1])
}

/// Construct the third producer's encoded 55-byte part through 96 byte updates.
///
/// `initial` is the buffer before CoreADI 0x106ebe. Its construction remains
/// separate. `first_source_prefix` is the encoded 32-byte output of
/// [`decode_adi_retained_message_source`]. The transform reuses its odd-position
/// source bytes, since the captured route uses the same retained source/salt.
/// This helper reconstructs the two repeated index sequences and state carry;
/// no previously transformed bytes or captured per-iteration state are imported.
#[must_use]
pub fn construct_adi_retained_third_part(
    initial: &[u8; 55],
    first_source_prefix: &[u8; 32],
) -> [u8; 55] {
    let mut output = *initial;
    let mut state = 0x39e9_e33e;
    for ordinal in 0..96 {
        let destination = (ordinal + 7) % 55;
        let decoded = first_source_prefix[(2 * ordinal + 1) % 32] ^ 0x41;
        let (byte, next_state) =
            advance_adi_retained_third_part(state, decoded, output[destination]);
        output[destination] = byte;
        if ordinal < 95 {
            state = next_state;
        }
    }
    output
}

/// Assemble the validated message starting at the address-bound retained source.
///
/// The first source is unmasked with its original address, runtime salt and
/// folded message-source lookup. Its 32-byte suffix is derived from the code
/// and the validated 32-byte length. The first result constructs the second
/// producer's input. `third` remains the independently supplied encoded 55-byte
/// part. Other source lengths and its natural retained-state origin remain
/// outside this helper. No process memory is accessed or pointers rebased.
#[must_use]
pub fn assemble_adi_retained_message_from_retained_parts(
    first: &[u8; 32],
    original_source_address: u64,
    masking_salt: u32,
    folded_lookup: &[u8; 256],
    third: &[u8; 55],
) -> [u8; 96] {
    let prefix = decode_adi_retained_message_source(
        first,
        original_source_address,
        masking_salt,
        folded_lookup,
    );
    let mut block = [0; 64];
    block[..32].copy_from_slice(&prefix);
    block[32..].copy_from_slice(&super::adi_message_rounds::FIRST_SUFFIX);
    assemble_adi_retained_linked_message(&block, third)
}

/// Assemble the message before the third part's 96-update construction.
///
/// `third_initial` is the encoded destination buffer at CoreADI 0x106ebe,
/// whose initializer is not performed here. The third transform reuses the
/// same unmasked source as the first producer; no independent source stream,
/// transformed third part, or per-iteration state is supplied.
#[must_use]
pub fn assemble_adi_retained_message_from_initial_parts(
    first: &[u8; 32],
    original_source_address: u64,
    masking_salt: u32,
    folded_lookup: &[u8; 256],
    third_initial: &[u8; 55],
) -> [u8; 96] {
    let prefix = decode_adi_retained_message_source(
        first,
        original_source_address,
        masking_salt,
        folded_lookup,
    );
    let third = construct_adi_retained_third_part(third_initial, &prefix);
    let mut block = [0; 64];
    block[..32].copy_from_slice(&prefix);
    block[32..].copy_from_slice(&super::adi_message_rounds::FIRST_SUFFIX);
    assemble_adi_retained_linked_message(&block, &third)
}

/// Prepare the third constructor's initial encoded 55-byte destination.
///
/// `encoded_word` is the low DWORD of CoreADI frame[-0x118] at 0x106c44.
/// Its interpretation and upstream creation remain separate. All eight
/// variable output bytes depend only on this word; the remaining 47 bytes
/// are fixed encoding bytes. High qword bits and other register context are
/// universally proved irrelevant to this constructor.
#[must_use]
pub fn prepare_adi_retained_third_part_initial(encoded_word: u32) -> [u8; 55] {
    super::adi_message_rounds::third_part_initial(encoded_word)
}

/// Assemble the message from retained bytes and the encoded context word.
///
/// This connects third-buffer initialization, the shared-source recurrence,
/// all three producers and their encoding. The retained source address, salt
/// and lookup inputs follow [`decode_adi_retained_message_source`]. No captured
/// prepared-message bytes, initial destination or numeric producer state is
/// supplied. This does not perform endpoint authentication or provisioning.
#[must_use]
pub fn assemble_adi_retained_message_from_context(
    first: &[u8; 32],
    original_source_address: u64,
    masking_salt: u32,
    folded_lookup: &[u8; 256],
    encoded_word: u32,
) -> [u8; 96] {
    let initial = prepare_adi_retained_third_part_initial(encoded_word);
    assemble_adi_retained_message_from_initial_parts(
        first,
        original_source_address,
        masking_salt,
        folded_lookup,
        &initial,
    )
}

/// Derive the encoded context DWORD from its retained 64-bit predecessor.
///
/// Covers CoreADI 0xd4663..0xd46cd. The original word is read from frame[-0x1288].
/// A wrapping code bias decodes it into a signed 64-bit value, which is divided
/// by 30 with truncation toward zero. The low quotient DWORD receives the
/// output encoding bias. The input's units and any clock role remain unassigned.
#[must_use]
pub fn derive_adi_retained_context_word(retained_word: u64) -> u32 {
    let decoded = retained_word.wrapping_add(0xec33_e51f_091d_591d) as i64;
    ((decoded / 30) as u32).wrapping_add(0x4e3c_dc7d)
}

/// Assemble the prepared message from the original retained word and source.
///
/// The word corresponds to frame[-0x1288], before its context-DWORD encoding.
/// Source address, salt and lookup follow [`decode_adi_retained_message_source`].
/// This computes all prepared-message intermediates without supplied producer
/// buffers, seeds, expanded streams, context DWORDs or per-iteration state.
/// Retained-input creation and the later consumer's initial state are separate.
#[must_use]
pub fn assemble_adi_retained_message_from_retained_context(
    first: &[u8; 32],
    original_source_address: u64,
    masking_salt: u32,
    folded_lookup: &[u8; 256],
    retained_word: u64,
) -> [u8; 96] {
    assemble_adi_retained_message_from_context(
        first,
        original_source_address,
        masking_salt,
        folded_lookup,
        derive_adi_retained_context_word(retained_word),
    )
}

/// Construct the observed 96-byte retained message from logical source and time.
///
/// `source` is the logical 32-byte source after the stored-derived32 inverse,
/// before native address masking. `clock_seconds` is the signed seconds value
/// supplied by the accepted request's clock call. The native context arithmetic
/// divides this value by thirty with truncation toward zero, then applies its
/// encoded word bias. No native address, runtime salt or lookup profile is needed.
/// This constructs the prepared message only; completing the retained consumer,
/// obtaining source from storage and live endpoint acceptance are separate.
#[must_use]
pub fn assemble_adi_retained_message_from_logical_source(
    source: &[u8; 32],
    clock_seconds: i64,
) -> [u8; 96] {
    let prefix = core::array::from_fn(|i| source[i] ^ 0x41);
    let context = ((clock_seconds / 30) as u32).wrapping_add(0x4e3cdc7d);
    let initial = prepare_adi_retained_third_part_initial(context);
    let third = construct_adi_retained_third_part(&initial, &prefix);
    let mut block = [0u8; 64];
    block[..32].copy_from_slice(&prefix);
    block[32..].copy_from_slice(&super::adi_message_rounds::FIRST_SUFFIX);
    assemble_adi_retained_linked_message(&block, &third)
}

/// Assemble the complete 24-byte retained-route result around its native suffix.
///
/// `encoded_discriminator` is the original encoded DWORD loaded from the
/// retained record at 0x13a57d. The native route decodes it by adding
/// 0xc6078204 modulo 32 bits, selecting header word 4 for values below 3 and
/// word 5 otherwise. The second big-endian header word is the suffix length,
/// 16. `suffix` is the already-computed sixteen-byte consumer output.
/// This formats the observed result; it does not generate retained state or
/// perform an authenticated endpoint operation.
#[must_use]
pub fn assemble_adi_retained_result(encoded_discriminator: u32, suffix: &[u8; 16]) -> [u8; 24] {
    let kind: u32 = if encoded_discriminator.wrapping_add(0xc607_8204) < 3 {
        4
    } else {
        5
    };
    let mut result = [0; 24];
    result[..4].copy_from_slice(&kind.to_be_bytes());
    result[4..8].copy_from_slice(&16u32.to_be_bytes());
    result[8..].copy_from_slice(suffix);
    result
}

/// Assemble the recovered 432-byte logical provisioning storage body.
///
/// `copied_fields` concatenates the native byte-copy regions in offset order:
/// body[0..36], body[96..104], body[376..384], body[416..432]. Their field
/// semantics remain unresolved. `material` is the logical output of the
/// separate 60-byte unmasking operation, placed at body[36..96].
/// `retained_block` is copied unchanged to body[104..376]; `derived` occupies
/// body[384..416]. All input production remains the caller's responsibility.
///
/// This assembly needs no original addresses, binary image, captured frame,
/// runtime salt or allocation state. Those dependencies belong to upstream
/// decoding/production if the caller starts with native encoded storage.
/// The result is input to the unresolved outer storage transformation, not
/// an adi.pb file, provisioned account or authenticated request.
#[must_use]
pub fn assemble_adi_provisioning_storage_body(
    copied_fields: &[u8; 68],
    material: &[u8; 60],
    retained_block: &[u8; 272],
    derived: &[u8; 32],
) -> [u8; 432] {
    let mut body = [0; 432];
    body[..36].copy_from_slice(&copied_fields[..36]);
    body[36..96].copy_from_slice(material);
    body[96..104].copy_from_slice(&copied_fields[36..44]);
    body[104..376].copy_from_slice(retained_block);
    body[376..384].copy_from_slice(&copied_fields[44..52]);
    body[384..416].copy_from_slice(derived);
    body[416..].copy_from_slice(&copied_fields[52..]);
    body
}

/// Frame-word order used by the recovered numeric six-pass consumer state.
pub const ADI_RETAINED_CONSUMER_FRAME_OFFSETS: [i32; 70] =
    super::adi_message_rounds::CONSUMER_FRAME_OFFSETS;

/// Extract the consumer's 44 encoded retained words from the post-CBC buffer.
///
/// `encoded` is the original 272-byte encoded post-CBC memory representation.
/// The first 176 bytes are XORed with the following 32-byte mask, repeated,
/// and the encoding's zero word. The final 64 bytes are not consumed here.
/// This matches the native prefix XOR; it does not perform CBC decryption.
#[must_use]
pub fn prepare_adi_retained_consumer_prefix(encoded: &[u8; 272]) -> [u32; 44] {
    std::array::from_fn(|i| {
        let p = i * 4;
        let m = 176 + (i % 8) * 4;
        let word = u32::from_le_bytes(encoded[p..p + 4].try_into().unwrap());
        let mask = u32::from_le_bytes(encoded[m..m + 4].try_into().unwrap());
        word ^ mask ^ 0x615c_b484
    })
}

/// Construct all 70 numeric consumer state words without a frame checkpoint.
///
/// `retained` is the encoded 44-word prefix, as returned by
/// [`prepare_adi_retained_consumer_prefix`]. `parameters` supplies the native
/// message-parameter words at frame offsets -0x38, -0x158, -0xd0, -0x128,
/// -0x68 and -0x40, in that order. They come from message processing, not a
/// captured coefficient profile. Output order is given by
/// [`ADI_RETAINED_CONSUMER_FRAME_OFFSETS`]. This covers 0x114d10..0x115187.
#[must_use]
pub fn prepare_adi_retained_consumer_state(
    retained: &[u32; 44],
    parameters: &[u32; 6],
) -> [u32; 70] {
    super::adi_message_rounds::consumer_initial(retained, parameters)
}

/// Assemble the validated retained message route from its three variable parts.
///
/// `first` and `second` are the encoded 64-byte blocks consumed by the first
/// producer and the second producer's first run. `third` supplies the third
/// producer's first 55 encoded bytes. Code-derived constants construct the
/// second producer's second block and the third block's nine-byte suffix.
/// This covers the captured fixed-length route; it does not generalize padding
/// to other lengths. The three parts' natural retained-state construction and
/// dependencies remain caller responsibilities.
#[must_use]
pub fn assemble_adi_retained_message_from_parts(
    first: &[u8; 64],
    second: &[u8; 64],
    third: &[u8; 55],
) -> [u8; 96] {
    let mut third_block = [0; 64];
    third_block[..55].copy_from_slice(third);
    third_block[55..].copy_from_slice(&super::adi_message_rounds::THIRD_SUFFIX);
    assemble_adi_retained_message_from_blocks(&[
        *first,
        *second,
        super::adi_message_rounds::SECOND_PADDING_BLOCK,
        third_block,
    ])
}

/// Advance the encoded inter-pass control word at CoreADI frame[-0x38].
///
/// This is the arithmetic at 0x117501..0x11757c in the validated build.
/// `state` and `selector` are the low bytes of frame[-0x38] and frame[-0xf0].
/// `lookup_byte` is supplied by the caller from the separately addressed
/// lookup. Only those three bytes affect the result; the native qword store
/// zeroes its upper 32 bits. This helper performs no memory or table access.
#[must_use]
pub const fn advance_adi_retained_control(state: u8, selector: u8, lookup_byte: u8) -> u32 {
    let a = selector.wrapping_mul(selector).wrapping_add(lookup_byte);
    let intermediate = (state ^ 0xa8)
        .wrapping_add(a)
        .wrapping_add((state.wrapping_mul(2) & 0x74) ^ 0x24)
        .wrapping_add(0xc6);
    let encoded = (intermediate.wrapping_mul(2) & 0xb2)
        .wrapping_add(intermediate ^ 0x59)
        .wrapping_sub(1);
    let mixed = (encoded as u32)
        .wrapping_sub(((a as u32) ^ 0x5fff_efb6).wrapping_add(2 * ((a as u32) & 0xb6)))
        .wrapping_add(if encoded < 0x58 { 256 } else { 0 })
        .wrapping_add(0x5fff_ef5e);
    mixed
        .wrapping_sub(mixed.wrapping_mul(2) & 0xda75_9324)
        .wrapping_add(0x6d3a_c992)
}

/// Encode the third producer's final eight state words into message bytes 64..95.
///
/// `state` follows ECX, R8D, R15D, R13D, EAX, R14D, R10D, frame[-0x68]
/// at CoreADI 0x107c0f. The separately stored low byte is reconstructed from
/// its proved state-word alias; no captured temporary or address is needed.
/// This is only terminal assembly, not initialization or the preceding loop.
#[must_use]
pub fn finish_adi_retained_third_message_chunk(state: &[u32; 8]) -> [u8; 32] {
    let mask = 0x44f3_c446;
    let mut words = *state;
    words[0] = words[0].wrapping_add(0x9e66_8615u32.wrapping_sub(0xbee2_99d0));
    words[4] = ((words[4] ^ mask).wrapping_add(0x4356_cf63)) ^ mask;
    words[5] = (((words[5] ^ mask).wrapping_add(0x5f9b_a1ab)) ^ mask).wrapping_add(0x8000_0000);
    encode_adi_retained_message_chunk(
        &words,
        &[0x38a6ed70, 0xf73dbd69, 0x4fa2aa70, 0x88561097],
        &[0x44f3c446, 0x44f3c446, 0x16a0cd53, 0x2a86d057],
    )
}

/// Update the second message producer's encoded seed after a 64-iteration run.
///
/// This is the numeric combination at CoreADI 0x104f92..0x10507f.
/// `state` follows EAX, R13D, frame[-0x38], EDI, R14D, frame[-0x48],
/// R15D, R10D. `seed` follows frame[-0xd8], [-0xc8], [-0xd0], [-0x110],
/// [-0xb0], [-0x90], [-0x98], [-0x108], using only each low DWORD.
/// The next run initializes its eight state words by copying this result.
/// Constants belong to the validated code; no captured account data is read.
#[must_use]
pub const fn advance_adi_retained_second_message_seed(
    state: &[u32; 8],
    seed: &[u32; 8],
) -> [u32; 8] {
    let bias = 0x1240_827f;
    let mask = 0x1513_4e95;
    [
        state[0].wrapping_sub(seed[0]).wrapping_add(bias),
        state[1].wrapping_sub(seed[1]).wrapping_add(bias),
        state[2].wrapping_sub(seed[2]).wrapping_add(bias),
        state[3].wrapping_add(seed[3]).wrapping_sub(bias),
        (state[4] ^ mask).wrapping_sub(seed[4] ^ mask) ^ mask,
        (state[5] ^ mask).wrapping_add(seed[5] ^ mask) ^ mask,
        state[6] ^ seed[6] ^ mask,
        state[7] ^ seed[7] ^ mask,
    ]
}

/// Serialize the second producer's updated seed into its 32 message bytes.
///
/// Pass the seed after its final call to [`advance_adi_retained_second_message_seed`].
/// This covers the separately proved output encoding at 0x106950..0x106d30;
/// it does not generate the state, seed or read-word streams.
#[must_use]
pub fn encode_adi_retained_second_message_chunk(seed: &[u32; 8]) -> [u8; 32] {
    let mut words = *seed;
    words[3] = words[3].wrapping_add(0x1240_827f);
    encode_adi_retained_message_chunk(
        &words,
        &[0xedbf7d81, 0xedbf7d81, 0xedbf7d81, 0xdb7efb02],
        &[0x15134e95, 0x15134e95, 0x15134e95, 0x15134e95],
    )
}

/// Combine the first producer's terminal state and seed into 32 message bytes.
///
/// Validated against CoreADI 0x102a47..0x103371. `state` follows ECX,
/// frame[-0x78], R9D, R11D, R8D, EBX, frame[-0x70], R15D at that boundary.
/// `seed` follows the low DWORDs at frame offsets -0xe8, -0x180, -0x138,
/// -0xd0, -0x108, -0x130, -0x110, -0xd8. The high qword halves are irrelevant.
///
/// This combines and serializes supplied numeric state; it does not construct
/// the seed, run the preceding 64 iterations, or identify a digest algorithm.
/// Constants are derived from the validated code, not captured account data.
#[must_use]
pub fn finish_adi_retained_first_message_chunk(state: &[u32; 8], seed: &[u32; 8]) -> [u8; 32] {
    let mask = 0x24e5_daea;
    let words = [
        state[0].wrapping_sub(seed[0]),
        state[1].wrapping_sub(seed[1]),
        state[2].wrapping_sub(seed[2]),
        state[3].wrapping_add(seed[3]),
        (state[4] ^ mask).wrapping_sub(seed[4] ^ mask),
        (state[5] ^ mask).wrapping_add(seed[5] ^ mask),
        state[6] ^ seed[6],
        state[7] ^ seed[7],
    ];
    encode_adi_retained_message_chunk(&words, &[0x0, 0x0, 0x0, 0xe24b0008], &[0x0, 0x0, 0x0, 0x0])
}

/// Encode eight working-state words as one recovered 32-byte message chunk.
///
/// The first four words use wrapping addition with `addends`; the last four
/// use `xor_masks`. Each resulting word is stored in big-endian order, with
/// every byte XORed by 0x11. Concatenating three chunks gives the prepared
/// 96-byte message used by the recovered retained-account path.
///
/// Words must be supplied in producer output order. The third producer's
/// separately stored low byte obeys the terminal-state alias established in
/// `docs/adi-retained-message-assembly-analysis.md`; it is not a ninth word.
/// Source-word production and build-specific addends/masks remain caller
/// responsibilities. No account values, keys or lookup tables are embedded.
#[must_use]
pub fn encode_adi_retained_message_chunk(
    words: &[u32; 8],
    addends: &[u32; 4],
    xor_masks: &[u32; 4],
) -> [u8; 32] {
    let mut output = [0u8; 32];
    for index in 0..8 {
        let word = if index < 4 {
            words[index].wrapping_add(addends[index])
        } else {
            words[index] ^ xor_masks[index - 4]
        };
        for (lane, byte) in word.to_be_bytes().into_iter().enumerate() {
            output[index * 4 + lane] = byte ^ 0x11;
        }
    }
    output
}

/// Scalar parameters consumed by the recovered retained word-table constructor.
///
/// The arrays follow constructor order. These encoded working values are not
/// identified as cipher keys or IVs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdiRetainedTableParameters {
    pub index_masks: [u8; 4],
    pub word_constants: [u32; 4],
    pub shift_counts: [u32; 2],
}

/// Derive the ten scalar fields stored at CoreADI offsets 0x11401c..0x1140b6.
///
/// Inputs are encoded working-state words at that boundary: `accumulator` is
/// EBX, and the remaining words are frame fields -0xd0, -0x120, -0x98 and -0x48,
/// respectively. `shift_counts` follows the reads at -0x78 then -0x58; each
/// count is either zero or eight. Index masks follow -0x40, -0x68, -0x70 and
/// -0x50; word constants follow -0x120, -0x150, -0x98 and -0x48.
///
/// This performs only the final scalar stores. Callers must supply the state
/// produced by preceding message processing; it does not generate that state,
/// build the tables, or perform account authentication. The embedded constants
/// are code immediates of the validated build, not captured account values.
#[must_use]
pub const fn derive_adi_retained_table_parameters(
    accumulator: u32,
    mixing_word: u32,
    shift_selector: u32,
    left_word: u32,
    right_word: u32,
) -> AdiRetainedTableParameters {
    let mixed = (mixing_word ^ right_word ^ accumulator ^ 0x22f9_3cac).to_be_bytes();
    let shift = shift_selector & 8;
    AdiRetainedTableParameters {
        index_masks: [
            mixed[0] ^ 0x7a,
            mixed[1] ^ 0xff,
            mixed[2] ^ 0xd6,
            mixed[3] ^ 0x29,
        ],
        word_constants: [
            shift_selector ^ 0x0641_3ed0,
            accumulator ^ 0x4aa8_e2e0,
            left_word ^ 0x2883_a234,
            right_word ^ 0x1ec7_6ab3,
        ],
        shift_counts: [shift ^ 8, shift],
    }
}

/// Combine the three byte lookups used by the recovered retained-material path.
///
/// For the validated CoreADI build, the first, second and third lookup spans
/// begin at image offsets 0x14150, 0x24A94 and 0x44C20. The second offset already
/// includes the four-byte adjustment made by the native consumer.
///
/// The returned lookup is used by [`decode_adi_retained_material`]. No binary
/// image, account state or lookup bytes are embedded in the library.
#[must_use]
pub fn fold_adi_retained_material_lookup(
    first: &[u8; 256],
    second: &[u8; 256],
    third: &[u8; 256],
) -> [u8; 256] {
    std::array::from_fn(|index| {
        first[index] ^ second[index] ^ third[index] ^ (index as u8).wrapping_mul(0x73)
    })
}

/// Fold the three immutable lookup spans for the first message-source transfer.
///
/// The validated CoreADI spans start at image offsets 0xb920, 0x30361 and
/// 0x31187. These offsets already include the native +1 and +7 adjustments.
/// The result is used by [`decode_adi_retained_message_source`]. Lookup contents
/// are explicit build inputs; no binary or account bytes are embedded here.
#[must_use]
pub fn fold_adi_retained_message_source_lookup(
    first: &[u8; 256],
    second: &[u8; 256],
    third: &[u8; 256],
) -> [u8; 256] {
    std::array::from_fn(|i| first[i] ^ second[i] ^ third[i] ^ (i as u8).wrapping_mul(251))
}

/// Unmask the 32 retained bytes feeding the first producer's source block.
///
/// `original_source_address` is the captured address at which `encoded` was
/// retained, not the address of its current Rust allocation. `masking_salt` is
/// the runtime DWORD read by this transfer. `lookup` must come from
/// [`fold_adi_retained_message_source_lookup`], whose fold differs from the
/// separate 60-byte retained-material transfer.
/// The output includes the destination's fixed XOR-0x41 encoding and is the
/// first 32 bytes of the first producer's encoded 64-byte source block.
/// This helper does not construct that block's suffix or recover the salt.
#[must_use]
pub fn decode_adi_retained_message_source(
    encoded: &[u8; 32],
    original_source_address: u64,
    masking_salt: u32,
    lookup: &[u8; 256],
) -> [u8; 32] {
    std::array::from_fn(|i| {
        let address = original_source_address.wrapping_add(i as u64);
        let mut hash = ((address as u32) ^ masking_salt) & 0x7fff_ffff;
        hash = hash.wrapping_mul(0x0ae7_8ddb);
        hash = (hash ^ (hash >> 16)).wrapping_mul(0x0ae7_8ddb);
        encoded[i] ^ (hash as u8) ^ lookup[(hash >> 24) as usize] ^ 0x41
    })
}

/// Decode the identified 60-byte retained-material transfer with explicit inputs.
///
/// `original_source_address` is the address at which these encoded bytes were
/// retained, before they were copied. Replacing it with a new allocation's
/// address changes the result. `masking_salt` is the runtime word used by this
/// encoding; `lookup` is the folded table for the validated build.
///
/// This performs the address-dependent byte unmasking only. It does not create
/// the retained material, generate Anisette headers, or provision an account.
/// No meaning as a cipher key, IV or digest is assigned to the decoded bytes.
#[must_use]
pub fn decode_adi_retained_material(
    encoded: &[u8; 60],
    original_source_address: u64,
    masking_salt: u32,
    lookup: &[u8; 256],
) -> [u8; 60] {
    std::array::from_fn(|index| {
        let address = original_source_address.wrapping_add(index as u64);
        let mut hash = ((address as u32) ^ masking_salt) & 0x7fff_ffff;
        hash = hash.wrapping_mul(0x0ae7_8ddb);
        hash = (hash ^ (hash >> 16)).wrapping_mul(0x0ae7_8ddb);
        encoded[index] ^ (hash as u8) ^ lookup[(hash >> 24) as usize]
    })
}

/// Reencode 272 retained bytes into the consumer's 68 intermediate words.
///
/// The validated straight-line prefix at CoreADI offsets 0x108005..0x1087ce
/// reduces to four independent byte bases followed by a per-position word XOR.
/// `byte_bases[lane][bit]` supplies the output byte for that input basis bit.
/// Each four-byte input word is assembled in big-endian order. The four word
/// masks repeat for each of the seventeen 16-byte groups.
///
/// Bases and masks are explicit build-specific inputs. Returned words are the
/// encoded intermediate register values; they are not identified as plaintext,
/// round keys, a cipher key or an IV. This does not perform the later mixing.
#[must_use]
pub fn reencode_adi_retained_words(
    encoded: &[u8; 272],
    byte_bases: &[[u8; 8]; 4],
    word_masks: &[u32; 4],
) -> [u32; 68] {
    std::array::from_fn(|word_index| {
        let mut word = 0u32;
        for lane in 0..4 {
            let source = encoded[word_index * 4 + lane];
            let mut byte = 0u8;
            for bit in 0..8 {
                if source & (1 << bit) != 0 {
                    byte ^= byte_bases[lane][bit];
                }
            }
            word = (word << 8) | u32::from(byte);
        }
        word ^ word_masks[word_index % 4]
    })
}

const fn retained_gf_mul(mut left: u8, mut right: u8) -> u8 {
    let mut result = 0;
    let mut bit = 0;
    while bit < 8 {
        if right & 1 != 0 {
            result ^= left;
        }
        left = (left << 1) ^ if left & 0x80 != 0 { 0x1b } else { 0 };
        right >>= 1;
        bit += 1;
    }
    result
}

const fn retained_inverse_sbox() -> [u8; 256] {
    let mut table = [0; 256];
    let mut index = 0;
    while index < 256 {
        let byte = index as u8;
        let mut base = byte.rotate_left(1) ^ byte.rotate_left(3) ^ byte.rotate_left(6) ^ 5;
        let mut power = 254u8;
        let mut value = 1;
        while power != 0 {
            if power & 1 != 0 {
                value = retained_gf_mul(value, base);
            }
            base = retained_gf_mul(base, base);
            power >>= 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

const RETAINED_INVERSE_SBOX: [u8; 256] = retained_inverse_sbox();

/// Compute the recovered first inverse-substitution stage for one retained group.
///
/// `encoded` is the original 16-byte retained group, before
/// [`reencode_adi_retained_words`]. This operation folds that reencoding into
/// the first nonlinear word stage; callers should not apply both in sequence.
/// The input byte positions follow inverse ShiftRows. Each substituted byte is
/// mapped through eight explicit 32-bit basis columns into an output word.
///
/// Masks and bases describe the recovered slice context. They are not embedded
/// here and are not assigned key/IV meanings. This returns the four intermediate
/// encoded words at CoreADI 0x1090ac, not the final block or Anisette output.
#[must_use]
pub fn mix_adi_retained_group(
    encoded: &[u8; 16],
    input_masks: &[u8; 16],
    output_bases: &[[[u32; 8]; 4]; 4],
    word_masks: &[u32; 4],
) -> [u32; 4] {
    const POSITIONS: [[usize; 4]; 4] =
        [[0, 13, 10, 7], [4, 1, 14, 11], [8, 5, 2, 15], [12, 9, 6, 3]];
    std::array::from_fn(|word_index| {
        let mut word = word_masks[word_index];
        for lane in 0..4 {
            let source = POSITIONS[word_index][lane];
            let byte = RETAINED_INVERSE_SBOX[(encoded[source] ^ input_masks[source]) as usize];
            for bit in 0..8 {
                if byte & (1 << bit) != 0 {
                    word ^= output_bases[word_index][lane][bit];
                }
            }
        }
        word
    })
}

/// Recover the retained CBC key from sixteen complete inverse-substitution curves.
///
/// Each curve maps an original source byte (0..255) to its isolated 32-bit
/// contribution in the first inverse-cipher stage, in original source-byte
/// order. The validated route has the form `A(InvSbox(x XOR k)) XOR c`, with
/// an injective linear word map A. The sixteen unique k bytes form AES-128's
/// final round key. This helper rejects missing, ambiguous or noninjective
/// matches, then reverses the standard ten-round AES-128 key schedule.
///
/// Curve extraction and its correspondence to the native AES stage remain
/// caller responsibilities. This offline profile-recovery helper does not
/// derive curves from account files, load a binary, or verify account validity.
#[must_use]
pub fn recover_adi_retained_cbc_key_from_inverse_curves(
    curves: &[[u32; 256]; 16],
) -> Option<[u8; 16]> {
    let mut last = [0; 16];
    for (lane, curve) in curves.iter().enumerate() {
        let mut found = None;
        for mask in 0..256 {
            let mut reordered = [0; 256];
            for x in 0..256 {
                reordered[RETAINED_INVERSE_SBOX[x ^ mask] as usize] = curve[x];
            }
            let constant = reordered[0];
            let columns: [u32; 8] = std::array::from_fn(|b| reordered[1 << b] ^ constant);
            if !(0..256).all(|value| {
                let mut expected = constant;
                for bit in 0..8 {
                    if value & (1 << bit) != 0 {
                        expected ^= columns[bit];
                    }
                }
                expected == reordered[value]
            }) {
                continue;
            }
            let mut pivots = [0u32; 32];
            let mut rank = 0;
            for mut column in columns {
                while column != 0 {
                    let bit = 31 - column.leading_zeros() as usize;
                    if pivots[bit] == 0 {
                        pivots[bit] = column;
                        rank += 1;
                        break;
                    }
                    column ^= pivots[bit];
                }
            }
            if rank != 8 {
                continue;
            }
            if found.replace(mask as u8).is_some() {
                return None;
            }
        }
        last[lane] = found?;
    }
    let mut forward = [0; 256];
    for (index, &byte) in RETAINED_INVERSE_SBOX.iter().enumerate() {
        forward[byte as usize] = index as u8;
    }
    let rcon = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];
    for round in (0..10).rev() {
        let current = last;
        for i in 4..16 {
            last[i] = current[i] ^ current[i - 4];
        }
        let rotated = [last[13], last[14], last[15], last[12]];
        for i in 0..4 {
            last[i] =
                current[i] ^ forward[rotated[i] as usize] ^ if i == 0 { rcon[round] } else { 0 };
        }
    }
    Some(last)
}

/// Decrypt the observed 272-byte retained span with explicit AES-128 CBC inputs.
///
/// Requires both the `client` and `protocol` features. Returns all seventeen
/// plaintext blocks; no padding is removed. Key and IV production are outside
/// this boundary. The recovered operation is validated against original-address
/// replay and new offline inputs, not a fresh standalone account workflow.
#[cfg(feature = "protocol")]
#[must_use]
pub fn decrypt_adi_retained_blocks(
    ciphertext: &[u8; 272],
    key: &[u8; 16],
    iv: &[u8; 16],
) -> [u8; 272] {
    use aes::cipher::{Array, BlockCipherDecrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(key).expect("AES-128 key");
    let mut chain = *iv;
    let mut output = [0; 272];
    for (index, source) in ciphertext.chunks_exact(16).enumerate() {
        let mut block = Array::try_from(source).expect("complete AES block");
        cipher.decrypt_block(&mut block);
        for lane in 0..16 {
            output[index * 16 + lane] = block[lane] ^ chain[lane];
        }
        chain.copy_from_slice(source);
    }
    output
}

/// Reproduce the observed retained scratch buffer's byte encoding and word order.
///
/// Takes logical plaintext, sixteen explicit affine byte bases, and sixteen XOR
/// masks. The encoding repeats for each 16-byte group, then each four-byte word
/// is reversed to its observed native store order. Parameters describe the
/// captured context; the library embeds none of them or their producers.
#[must_use]
pub fn encode_adi_retained_scratch(
    plaintext: &[u8; 272],
    byte_bases: &[[u8; 8]; 16],
    byte_masks: &[u8; 16],
) -> [u8; 272] {
    let mut output = [0; 272];
    for index in 0..272 {
        let lane = index % 16;
        let mut byte = byte_masks[lane];
        for bit in 0..8 {
            if plaintext[index] & (1 << bit) != 0 {
                byte ^= byte_bases[lane][bit];
            }
        }
        output[(index / 4) * 4 + (3 - index % 4)] = byte;
    }
    output
}

/// Encode CBC plaintext using the native input decoder's four byte bases.
///
/// The verified retained route reuses those bases in every DWORD. Its encoded
/// zero word is 0x615cb484; each DWORD is stored in reversed byte order. This
/// removes the separately supplied sixteen output bases and masks. The four
/// input bases, key and IV still need their verified upstream producers.
#[must_use]
pub fn encode_adi_retained_scratch_from_word_bases(
    plaintext: &[u8; 272],
    word_byte_bases: &[[u8; 8]; 4],
) -> [u8; 272] {
    let bases = std::array::from_fn(|i| word_byte_bases[i % 4]);
    let masks = std::array::from_fn(|i| 0x615c_b484u32.to_be_bytes()[i % 4]);
    encode_adi_retained_scratch(plaintext, &bases, &masks)
}

/// Recover all 272 logical plaintext bytes from the native scratch encoding.
///
/// Uses the same four input-word byte bases as
/// [`encode_adi_retained_scratch_from_word_bases`]. Returns `None` if any basis
/// is not invertible. No partial inverse or default byte is used in that case.
#[must_use]
pub fn decode_adi_retained_scratch(
    scratch: &[u8; 272],
    word_byte_bases: &[[u8; 8]; 4],
) -> Option<[u8; 272]> {
    let inverse = retained_byte_inverse(word_byte_bases, &0x615c_b484u32.to_be_bytes())?;
    Some(std::array::from_fn(|i| {
        inverse[i % 4][scratch[(i / 4) * 4 + 3 - i % 4] as usize]
    }))
}

fn retained_byte_inverse(
    word_byte_bases: &[[u8; 8]; 4],
    masks: &[u8; 4],
) -> Option<[[u8; 256]; 4]> {
    let mut inverse = [[0; 256]; 4];
    for lane in 0..4 {
        let mut seen = [false; 256];
        for value in 0..256 {
            let mut encoded = masks[lane];
            for bit in 0..8 {
                if value & (1 << bit) != 0 {
                    encoded ^= word_byte_bases[lane][bit];
                }
            }
            if seen[encoded as usize] {
                return None;
            }
            seen[encoded as usize] = true;
            inverse[lane][encoded as usize] = value as u8;
        }
    }
    Some(inverse)
}

/// Derive the retained CBC IV from the input-word decoder's encoding parameters.
///
/// `word_byte_bases` and `word_masks` are the same parameters accepted by
/// [`reencode_adi_retained_words`]. The validated CoreADI build initializes
/// its four chaining fields with code immediates. Later chaining fields equal
/// encoded input words XOR four code-defined transitions; removing those
/// encodings recovers the logical IV without a captured IV or previous block.
/// Returns `None` if any byte basis is singular. This does not derive the CBC
/// key, the input encoding parameters or fresh retained ciphertext.
#[must_use]
pub fn derive_adi_retained_cbc_iv(
    word_byte_bases: &[[u8; 8]; 4],
    word_masks: &[u32; 4],
) -> Option<[u8; 16]> {
    let inverse = retained_byte_inverse(word_byte_bases, &[0; 4])?;
    let initial = [0xcbe1_4a7a, 0x77e0_f074, 0x4a24_6efc, 0xfe50_7f67];
    let transition = [0x50de_7898, 0x0c2a_7eb2, 0x4e6a_0d72, 0x5bd7_437d];
    Some(std::array::from_fn(|i| {
        let word = (initial[i / 4] ^ transition[i / 4] ^ word_masks[i / 4]).to_be_bytes();
        inverse[i % 4][word[i % 4] as usize]
    }))
}

/// Unmask the first 176 logical retained bytes using the following 32-byte span.
///
/// Apply this after `decrypt_adi_retained_blocks` when `protocol` is enabled,
/// or to independently recovered logical plaintext. The mask repeats across
/// the 44 words consumed at CoreADI 0x112cdb..0x112cef. This returns logical
/// bytes, before the later consumer's word constants and encoding. Their use
/// as a standard cipher key schedule has not been established.
#[must_use]
pub fn unmask_adi_retained_prefix(plaintext: &[u8; 272]) -> [u8; 176] {
    std::array::from_fn(|index| plaintext[index] ^ plaintext[176 + index % 32])
}

/// Build one recovered 256-entry word table from its explicit affine profile.
///
/// Each entry applies an affine byte map, inversion in GF(256) with AES's
/// polynomial (zero maps to zero), then an affine map into a 32-bit word.
/// All eight generated tables in the observed late retained consumer match
/// this form over all 256 inputs. Input/output bases and XOR masks are explicit
/// profile parameters; their production from fresh retained state is separate.
/// This substitution alone does not determine a cipher direction or mode.
#[must_use]
pub fn build_adi_retained_substitution_table(
    input_basis: &[u8; 8],
    input_xor: u8,
    output_basis: &[u32; 8],
    output_xor: u32,
) -> [u32; 256] {
    std::array::from_fn(|index| {
        let mut byte = input_xor;
        for (bit, column) in input_basis.iter().enumerate() {
            if index & (1 << bit) != 0 {
                byte ^= column;
            }
        }
        let mut inverse = 1u8;
        let mut power = 254u8;
        while power != 0 {
            if power & 1 != 0 {
                inverse = retained_gf_mul(inverse, byte);
            }
            byte = retained_gf_mul(byte, byte);
            power >>= 1;
        }
        let mut word = output_xor;
        for (bit, column) in output_basis.iter().enumerate() {
            if inverse & (1 << bit) != 0 {
                word ^= column;
            }
        }
        word
    })
}

/// Prepare one observed retained-message block for the late table consumer.
///
/// Decode four big-endian words using the explicit repeating byte bases, then
/// XOR the profile masks, corresponding carried words, and retained operands.
/// Output order matches native R9D, R8D, R12D and R15D at CoreADI 0x115a39.
///
/// `retained_words` are the four already prepared native DWORD operands from
/// frame offsets -0x118, -0x140, -0x148 and -0x190. They are not the first
/// sixteen logical retained plaintext bytes. This reproduces input preparation;
/// it does not perform the later table rounds or finish authentication.
#[must_use]
pub fn prepare_adi_retained_message_block(
    encoded: &[u8; 16],
    byte_bases: &[[u8; 8]; 4],
    word_masks: &[u32; 4],
    carried_words: &[u32; 4],
    retained_words: &[u32; 4],
) -> [u32; 4] {
    std::array::from_fn(|word_index| {
        let mut word = 0u32;
        for lane in 0..4 {
            let source = encoded[word_index * 4 + lane];
            let mut byte = 0u8;
            for bit in 0..8 {
                if source & (1 << bit) != 0 {
                    byte ^= byte_bases[lane][bit];
                }
            }
            word = (word << 8) | u32::from(byte);
        }
        word ^ word_masks[word_index] ^ carried_words[word_index] ^ retained_words[word_index]
    })
}

/// Serialize the final retained-message pass's four encoded result words.
///
/// Input order matches native EDI, R10D, ESI and R11D at CoreADI 0x117470.
/// Each word is read in big-endian byte order, mapped with the four repeating
/// byte bases, and XORed with sixteen explicit per-position masks. This matches
/// the sixteen bytes written at offset eight of the returned 24-byte value.
/// The eight-byte prefix and the preceding round transform are separate.
#[must_use]
pub fn encode_adi_retained_result(
    words: &[u32; 4],
    byte_bases: &[[u8; 8]; 4],
    byte_masks: &[u8; 16],
) -> [u8; 16] {
    std::array::from_fn(|index| {
        let lane = index % 4;
        let source = (words[index / 4] >> (24 - lane * 8)) as u8;
        let mut byte = byte_masks[index];
        for bit in 0..8 {
            if source & (1 << bit) != 0 {
                byte ^= byte_bases[lane][bit];
            }
        }
        byte
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_inputs() -> ([u8; 60], [u8; 256]) {
        let first = std::array::from_fn(|i| (i as u8).wrapping_mul(5) ^ 0xa3);
        let second = std::array::from_fn(|i| (i as u8).rotate_left(3) ^ 0x7c);
        let third = std::array::from_fn(|i| 255 - i as u8);
        let lookup = fold_adi_retained_material_lookup(&first, &second, &third);
        (std::array::from_fn(|i| i as u8), lookup)
    }

    // Synthetic vectors calculated independently from the reconstructed native
    // arithmetic. They contain no captured account or retained-material bytes.
    #[test]
    fn retained_material_crosses_low_word_boundary() {
        let (encoded, lookup) = synthetic_inputs();
        assert_eq!(
            decode_adi_retained_material(&encoded, 0x73b2_ffff_fff0, 0xa19d_62e3, &lookup),
            [
                29, 15, 6, 17, 219, 178, 22, 177, 59, 49, 170, 231, 172, 68, 172, 250, 158, 130,
                214, 106, 171, 48, 16, 245, 120, 100, 18, 20, 248, 60, 76, 171, 20, 66, 183, 109,
                224, 80, 217, 160, 28, 146, 96, 65, 26, 20, 243, 116, 163, 62, 164, 218, 15, 88, 0,
                36, 179, 124, 155, 110,
            ]
        );
    }

    #[test]
    fn retained_material_address_wraps_as_unsigned_64_bit() {
        let (encoded, lookup) = synthetic_inputs();
        assert_eq!(
            decode_adi_retained_material(&encoded, u64::MAX - 4, 0x0022_0315, &lookup),
            [
                163, 114, 206, 103, 75, 136, 44, 186, 224, 20, 254, 131, 171, 245, 226, 186, 177,
                133, 139, 59, 70, 183, 84, 144, 201, 95, 237, 46, 248, 243, 109, 243, 230, 37, 102,
                108, 55, 40, 97, 155, 12, 160, 119, 104, 39, 61, 22, 196, 50, 160, 146, 246, 124,
                24, 110, 244, 90, 161, 18, 207,
            ]
        );
    }

    #[test]
    fn retained_material_uses_low_31_address_xor_salt_bits() {
        let (encoded, lookup) = synthetic_inputs();
        let expected = decode_adi_retained_material(&encoded, 0x1000, 0x1234_5678, &lookup);
        assert_eq!(
            expected,
            decode_adi_retained_material(&encoded, 0xa1b2_c3d4_8000_1000, 0x1234_5678, &lookup)
        );
        assert_eq!(
            expected,
            decode_adi_retained_material(&encoded, 0x1000, 0x9234_5678, &lookup)
        );
    }
    #[test]
    fn retained_words_match_independent_rotation_vectors() {
        let encoded = std::array::from_fn(|i| i as u8);
        let bases = std::array::from_fn(|lane| {
            std::array::from_fn(|bit| (1u8 << bit).rotate_left((lane + 1) as u32))
        });
        let result = reencode_adi_retained_words(
            &encoded,
            &bases,
            &[0x12345678, 0x9abcdef0, 0x0fedcba9, 0x87654321],
        );
        assert_eq!(
            &result[..4],
            &[0x12304648, 0x92a8ee80, 0x1fc99b19, 0x9f5133d1]
        );
        assert_eq!(
            &result[64..],
            &[0x12304648, 0x92a8ee80, 0x1fc99b19, 0x9f5133d1]
        );
    }

    #[test]
    fn retained_words_preserve_big_endian_order_and_group_masks() {
        let encoded = std::array::from_fn(|i| i as u8);
        let identity = [[1, 2, 4, 8, 16, 32, 64, 128]; 4];
        let masks = [0, 0x01020304, 0x05060708, 0x090a0b0c];
        let result = reencode_adi_retained_words(&encoded, &identity, &masks);
        assert_eq!(result[0], 0x00010203);
        assert_eq!(result[1], 0x04050607 ^ masks[1]);
        assert_eq!(result[64], 0x00010203);
        assert_eq!(result[67], 0x0c0d0e0f ^ masks[3]);
    }
    #[test]
    fn retained_inverse_substitution_has_standard_anchor_values() {
        assert_eq!(RETAINED_INVERSE_SBOX[0x00], 0x52);
        assert_eq!(RETAINED_INVERSE_SBOX[0x63], 0x00);
        assert_eq!(RETAINED_INVERSE_SBOX[0x7c], 0x01);
        assert_eq!(RETAINED_INVERSE_SBOX[0x16], 0xff);
        assert_eq!(RETAINED_INVERSE_SBOX[0xed], 0x53);
    }

    #[test]
    fn retained_inverse_stage_matches_independent_shift_rows_vector() {
        let encoded = std::array::from_fn(|i| i as u8);
        let bases = std::array::from_fn(|_| {
            std::array::from_fn(|lane| std::array::from_fn(|bit| (1u32 << bit) << (24 - lane * 8)))
        });
        assert_eq!(
            mix_adi_retained_group(&encoded, &[0; 16], &bases, &[0; 4]),
            [0x52f3a338, 0x3009d79e, 0xbf366afb, 0x8140a5d5]
        );
    }
    #[cfg(feature = "protocol")]
    #[test]
    fn retained_cbc_matches_independent_seventeen_block_vector() {
        let ciphertext = [
            118, 73, 171, 172, 129, 25, 178, 70, 206, 233, 142, 155, 18, 233, 25, 125, 80, 134,
            203, 155, 80, 114, 25, 238, 149, 219, 17, 58, 145, 118, 120, 178, 115, 190, 214, 184,
            227, 193, 116, 59, 113, 22, 230, 158, 34, 34, 149, 22, 63, 241, 202, 161, 104, 31, 172,
            9, 18, 14, 202, 48, 117, 134, 225, 167, 60, 26, 8, 72, 218, 166, 185, 165, 159, 238,
            14, 18, 35, 31, 103, 212, 111, 105, 148, 236, 163, 64, 162, 79, 38, 157, 19, 68, 39,
            194, 148, 75, 22, 215, 154, 112, 57, 245, 81, 102, 13, 252, 86, 36, 53, 229, 246, 82,
            95, 35, 214, 250, 31, 173, 218, 169, 163, 109, 22, 44, 50, 106, 8, 106, 102, 1, 75,
            239, 167, 244, 242, 32, 190, 224, 62, 161, 25, 255, 231, 158, 37, 133, 135, 67, 74,
            213, 99, 126, 111, 204, 176, 129, 114, 115, 214, 108, 79, 10, 70, 50, 187, 12, 110,
            128, 2, 79, 200, 63, 169, 184, 133, 185, 223, 168, 174, 248, 236, 4, 228, 194, 67, 29,
            101, 164, 4, 142, 35, 240, 247, 43, 166, 62, 186, 71, 152, 8, 158, 117, 11, 234, 10,
            59, 61, 92, 219, 4, 150, 255, 149, 18, 139, 207, 94, 38, 53, 74, 197, 226, 31, 89, 145,
            47, 244, 35, 231, 118, 224, 177, 43, 211, 68, 224, 100, 102, 124, 184, 168, 103, 230,
            146, 140, 5, 1, 111, 218, 239, 70, 212, 69, 4, 63, 109, 120, 2, 26, 216, 107, 60, 131,
            113, 15, 32, 210, 222, 176, 110, 203, 194,
        ];
        let plaintext = [
            107, 193, 190, 226, 46, 64, 159, 150, 233, 61, 126, 17, 115, 147, 23, 42, 174, 45, 138,
            87, 30, 3, 172, 156, 158, 183, 111, 172, 69, 175, 142, 81, 48, 200, 28, 70, 163, 92,
            228, 17, 229, 251, 193, 25, 26, 10, 82, 239, 246, 159, 36, 69, 223, 79, 155, 23, 173,
            43, 65, 123, 230, 108, 55, 16, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
            16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37,
            38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59,
            60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81,
            82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102,
            103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119,
            120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136,
            137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153,
            154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170,
            171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187,
            188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204,
            205, 206, 207,
        ];
        assert_eq!(
            decrypt_adi_retained_blocks(
                &ciphertext,
                &[43, 126, 21, 22, 40, 174, 210, 166, 171, 247, 21, 136, 9, 207, 79, 60],
                &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
            ),
            plaintext
        );
    }

    #[test]
    fn retained_scratch_encoding_preserves_all_groups_and_reverses_each_word() {
        let plaintext = std::array::from_fn(|i| i as u8);
        let identity = [[1, 2, 4, 8, 16, 32, 64, 128]; 16];
        let output = encode_adi_retained_scratch(&plaintext, &identity, &[0; 16]);
        assert_eq!(&output[..8], &[3, 2, 1, 0, 7, 6, 5, 4]);
        assert_eq!(&output[256..264], &[3, 2, 1, 0, 7, 6, 5, 4]);
        let masks = std::array::from_fn(|i| i as u8);
        let masked = encode_adi_retained_scratch(&[0; 272], &identity, &masks);
        assert_eq!(&masked[..8], &[3, 2, 1, 0, 7, 6, 5, 4]);
    }
    #[test]
    fn retained_prefix_repeats_mask_through_partial_final_cycle() {
        // Independent fixture: constant data and a 0..31 mask, with the final
        // sixteen bytes exercising the partial sixth mask cycle.
        let mut plaintext = [0xa5; 272];
        for (index, byte) in plaintext[176..208].iter_mut().enumerate() {
            *byte = index as u8;
        }
        let result = unmask_adi_retained_prefix(&plaintext);
        let cycle: [u8; 32] = [
            165, 164, 167, 166, 161, 160, 163, 162, 173, 172, 175, 174, 169, 168, 171, 170, 181,
            180, 183, 182, 177, 176, 179, 178, 189, 188, 191, 190, 185, 184, 187, 186,
        ];
        assert_eq!(&result[..160], cycle.repeat(5));
        assert_eq!(&result[160..], &cycle[..16]);
        assert_eq!(&plaintext[208..], &[0xa5; 64]);
    }
    #[test]
    fn retained_substitution_matches_standard_aes_forward_fixture() {
        // Published AES substitution values exercise this general kernel in
        // standard coordinates; the recovered profiles use other coordinates.
        let result = build_adi_retained_substitution_table(
            &[1, 2, 4, 8, 16, 32, 64, 128],
            0,
            &[0x1f, 0x3e, 0x7c, 0xf8, 0xf1, 0xe3, 0xc7, 0x8f],
            0x63,
        );
        assert_eq!(
            &result[..16],
            &[
                0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7,
                0xab, 0x76
            ],
        );
        assert_eq!(result[0x53], 0xed);
    }
    #[test]
    fn retained_message_preparation_preserves_word_and_operand_order() {
        let result = prepare_adi_retained_message_block(
            &std::array::from_fn(|i| i as u8),
            &[[1, 2, 4, 8, 16, 32, 64, 128]; 4],
            &[0x01020304, 0x11223344, 0x89abcdef, 0xfedcba98],
            &[0x10203040, 0x20304050, 0x30405060, 0x40506070],
            &[0x55667788, 0x66778899, 0x778899aa, 0x8899aabb],
        );
        assert_eq!(result, [0x444546cf, 0x5360fd8a, 0xc66a0e2e, 0x3a187e5c]);
    }
    #[test]
    fn retained_second_seed_and_chunk_match_native_terminal_fixtures() {
        // Synthetic inputs compared with the original seed stores and all
        // final byte stores, independently of the compact implementation.
        for (state, seed, expected_seed, expected_bytes) in [
            (
                [0, 0, 0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0, 0, 0],
                [
                    306217599, 306217599, 306217599, 3988749697, 353586837, 1060492223, 353586837,
                    353586837,
                ],
                [
                    17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 202, 111, 234, 19, 17, 17, 17,
                    17, 59, 55, 140, 59, 17, 17, 17, 17, 17, 17, 17, 17,
                ],
            ),
            (
                [
                    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
                    4294967295, 4294967295,
                ],
                [
                    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
                    4294967295, 4294967295,
                ],
                [
                    306217599, 306217599, 306217599, 3988749695, 353586837, 3234475073, 353586837,
                    353586837,
                ],
                [
                    17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 202, 111, 234, 17, 17, 17, 17,
                    17, 196, 200, 115, 197, 17, 17, 17, 17, 17, 17, 17, 17,
                ],
            ),
            (
                [
                    0, 16843009, 33686018, 50529027, 67372036, 84215045, 101058054, 117901063,
                ],
                [
                    134744072, 151587081, 168430090, 185273099, 202116108, 218959117, 235802126,
                    252645135,
                ],
                [
                    171473527, 171473527, 171473527, 4224551823, 3807070573, 1026015677, 488326813,
                    488326813,
                ],
                [
                    230, 230, 230, 233, 230, 230, 230, 233, 230, 230, 230, 233, 248, 156, 24, 1,
                    230, 233, 22, 233, 57, 37, 158, 57, 25, 25, 25, 25, 25, 25, 25, 25,
                ],
            ),
        ] {
            let updated = advance_adi_retained_second_message_seed(&state, &seed);
            assert_eq!(updated, expected_seed);
            assert_eq!(
                encode_adi_retained_second_message_chunk(&updated),
                expected_bytes
            );
        }
    }
    #[test]
    fn retained_first_chunk_finish_matches_native_terminal_fixtures() {
        // These synthetic vectors come from the original 318-instruction
        // terminal slice, including arithmetic wrap and reordered seed fields.
        for (state, seed, expected) in [
            (
                [0, 0, 0, 0, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0, 0, 0],
                [
                    17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 243, 90, 17, 25, 17, 17, 17,
                    17, 88, 218, 164, 197, 17, 17, 17, 17, 17, 17, 17, 17,
                ],
            ),
            (
                [
                    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
                    4294967295, 4294967295,
                ],
                [
                    4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295,
                    4294967295, 4294967295,
                ],
                [
                    17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 243, 90, 17, 23, 17, 17, 17,
                    17, 167, 37, 91, 59, 17, 17, 17, 17, 17, 17, 17, 17,
                ],
            ),
            (
                [
                    0, 16843009, 33686018, 50529027, 67372036, 84215045, 101058054, 117901063,
                ],
                [
                    218959117, 202116108, 185273099, 168430090, 252645135, 235802126, 151587081,
                    134744072,
                ],
                [
                    227, 227, 227, 226, 229, 229, 229, 228, 231, 231, 231, 230, 254, 73, 28, 4,
                    229, 230, 24, 24, 93, 221, 165, 194, 30, 30, 30, 30, 30, 30, 30, 30,
                ],
            ),
        ] {
            assert_eq!(
                finish_adi_retained_first_message_chunk(&state, &seed),
                expected
            );
        }
    }
    #[test]
    fn retained_control_matches_independent_machine_lift_fixtures() {
        // Synthetic inputs evaluated against the unreduced 38-instruction
        // slice, including wrapping arithmetic and both threshold paths.
        for (state, selector, lookup_byte, expected) in [
            (0, 0, 0, 0x6d3ac900),
            (255, 255, 255, 0x6d3ac9ff),
            (0, 255, 0, 0x6d3ac900),
            (255, 0, 255, 0x92c536ff),
            (109, 0, 0, 0x6d3ac96d),
            (146, 0, 0, 0x6d3ac992),
            (147, 0, 0, 0x6d3ac993),
        ] {
            assert_eq!(
                advance_adi_retained_control(state, selector, lookup_byte),
                expected
            );
        }
    }
    #[test]
    fn retained_result_serialization_preserves_word_and_mask_positions() {
        assert_eq!(
            encode_adi_retained_result(
                &[0x01234567, 0x89abcdef, 0xfedcba98, 0x76543210],
                &[[1, 2, 4, 8, 16, 32, 64, 128]; 4],
                &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            ),
            [
                0x01, 0x22, 0x47, 0x64, 0x8d, 0xae, 0xcb, 0xe8, 0xf6, 0xd5, 0xb0, 0x93, 0x7a, 0x59,
                0x3c, 0x1f
            ],
        );
    }
}

#[cfg(test)]
mod message_producer_tests {
    use super::*;
    // Independent original-address machine replay on synthetic zero inputs.
    #[test]
    fn first_producer_machine_fixture() {
        assert_eq!(
            compute_adi_retained_first_message_chunk(&[0; 8], &[0; 64]),
            [
                0x45, 0xda, 0xd4, 0xa6, 0x94, 0xa0, 0x96, 0x60, 0xb9, 0xcc, 0x39, 0xdb, 0x7d, 0xb3,
                0xb8, 0x79, 0x0e, 0x43, 0xef, 0x74, 0x08, 0x4b, 0x7b, 0x96, 0x07, 0xf2, 0x07, 0x31,
                0x51, 0xd8, 0x47, 0xca
            ]
        );
    }
    #[test]
    fn second_producer_machine_fixture() {
        assert_eq!(
            compute_adi_retained_second_message_chunk(&[0; 8], &[[0; 64]; 2]),
            [
                0xf3, 0xcf, 0xe9, 0x15, 0x91, 0x0b, 0x43, 0x7e, 0x19, 0xb5, 0x11, 0x6f, 0x41, 0x58,
                0xe9, 0xea, 0x1d, 0xd2, 0xfe, 0x7f, 0x3b, 0xb3, 0xe1, 0x83, 0x38, 0x65, 0xe6, 0x11,
                0xe8, 0x8b, 0x28, 0x55
            ]
        );
    }
    #[test]
    fn third_producer_machine_fixture() {
        assert_eq!(
            compute_adi_retained_third_message_chunk(&[0; 64]),
            [
                0x6e, 0x82, 0xfe, 0x89, 0x62, 0x75, 0xb4, 0x86, 0x54, 0x18, 0x12, 0xc9, 0x5d, 0x02,
                0x53, 0x50, 0x51, 0xd3, 0xa7, 0x8f, 0x0a, 0x27, 0xf2, 0x3b, 0x64, 0xb3, 0x9c, 0x8b,
                0xbf, 0xf0, 0xbb, 0x3d
            ]
        );
    }
    #[test]
    fn third_terminal_machine_fixture() {
        assert_eq!(
            finish_adi_retained_third_message_chunk(&[0; 8]),
            [
                0x09, 0x3b, 0xc8, 0xa4, 0xe6, 0x2c, 0xac, 0x78, 0x5e, 0xb3, 0xbb, 0x61, 0x99, 0x47,
                0x01, 0x86, 0x99, 0x5b, 0x82, 0xb8, 0x35, 0x9e, 0x74, 0xe0, 0x07, 0xb1, 0xdc, 0x42,
                0x3b, 0x97, 0xc1, 0x46
            ]
        );
    }
    #[test]
    fn assembled_message_machine_fixtures() {
        assert_eq!(
            assemble_adi_retained_message(&[0; 8], &[0; 64], &[0; 8], &[[0; 64]; 2], &[0; 64]),
            [
                0x45, 0xda, 0xd4, 0xa6, 0x94, 0xa0, 0x96, 0x60, 0xb9, 0xcc, 0x39, 0xdb, 0x7d, 0xb3,
                0xb8, 0x79, 0x0e, 0x43, 0xef, 0x74, 0x08, 0x4b, 0x7b, 0x96, 0x07, 0xf2, 0x07, 0x31,
                0x51, 0xd8, 0x47, 0xca, 0xf3, 0xcf, 0xe9, 0x15, 0x91, 0x0b, 0x43, 0x7e, 0x19, 0xb5,
                0x11, 0x6f, 0x41, 0x58, 0xe9, 0xea, 0x1d, 0xd2, 0xfe, 0x7f, 0x3b, 0xb3, 0xe1, 0x83,
                0x38, 0x65, 0xe6, 0x11, 0xe8, 0x8b, 0x28, 0x55, 0x6e, 0x82, 0xfe, 0x89, 0x62, 0x75,
                0xb4, 0x86, 0x54, 0x18, 0x12, 0xc9, 0x5d, 0x02, 0x53, 0x50, 0x51, 0xd3, 0xa7, 0x8f,
                0x0a, 0x27, 0xf2, 0x3b, 0x64, 0xb3, 0x9c, 0x8b, 0xbf, 0xf0, 0xbb, 0x3d
            ]
        );
    }
}

#[cfg(test)]
mod message_expansion_tests {
    use super::*;
    // Expected values come from original-address machine replay of a zero prefix.
    #[test]
    fn third_schedule_machine_fixture() {
        assert_eq!(
            expand_adi_retained_third_message_words(&[0; 16]),
            [
                0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
                0x8b7dc2e2, 0x8b7dc2e2, 0xc4c880db, 0xc4c880db, 0xdb9ef6bf, 0xdb9ef6bf, 0x90433acd,
                0x18b8e4af, 0xe430bf1f, 0x99dddbe9, 0x90e4f896, 0x98c40118, 0xee0491dd, 0x9b7b92a5,
                0x5db194ab, 0xa56be541, 0x91d71ac4, 0x703cd2ab, 0x4bed89cc, 0xa1f9e104, 0xa49d99c0,
                0x498701e3, 0x9f7ebcc1, 0xa003192b, 0x707f4ea, 0x4d2c347c, 0x5e492b7e, 0x658c723,
                0xee013eda, 0x58fb5790, 0xb8634c1d, 0x3d36503e, 0xa5395f59, 0x9ce808d9, 0x23bd42e3,
                0x29a32031, 0x1ff074b7, 0x8b00c999, 0x32254ea5, 0x70ee327f, 0x2f4443a4, 0xdd2986f2,
                0x6d650377, 0x767ca5c8, 0x78a6de20, 0x4bc4fa16, 0x9f431d4e, 0x9311dc7d
            ]
        );
    }
    #[test]
    fn third_producer_from_prefix_machine_fixture() {
        let words = expand_adi_retained_third_message_words(&[0; 16]);
        assert_eq!(
            compute_adi_retained_third_message_chunk(&words),
            [
                0x8b, 0x17, 0xe8, 0x36, 0x23, 0x7d, 0xc9, 0xf0, 0x60, 0x61, 0xdd, 0x4b, 0x29, 0x95,
                0xc5, 0x5a, 0x6d, 0x84, 0xc0, 0x5b, 0x0b, 0x85, 0x0e, 0xe0, 0xd0, 0xfa, 0xf7, 0x05,
                0x60, 0xe8, 0xbf, 0x95
            ]
        );
    }
}

#[cfg(test)]
mod complete_message_expansion_tests {
    use super::*;
    // Independent machine replay on encoded zero prefixes and zero initial seeds.
    #[test]
    fn first_expansion_machine_fixture() {
        assert_eq!(
            expand_adi_retained_first_message_words(&[0; 16]),
            [
                0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
                0x8b7dc2e2, 0x8b7dc2e2, 0xc4c880db, 0xc4c880db, 0xdb9ef6bf, 0xdb9ef6bf, 0x90433acd,
                0x18b8e4af, 0xe430bf1f, 0x99dddbe9, 0x90e4f896, 0x98c40118, 0xee0491dd, 0x9b7b92a5,
                0x5db194ab, 0xa56be541, 0x91d71ac4, 0x703cd2ab, 0x4bed89cc, 0xa1f9e104, 0xa49d99c0,
                0x498701e3, 0x9f7ebcc1, 0xa003192b, 0x707f4ea, 0x4d2c347c, 0x5e492b7e, 0x658c723,
                0xee013eda, 0x58fb5790, 0xb8634c1d, 0x3d36503e, 0xa5395f59, 0x9ce808d9, 0x23bd42e3,
                0x29a32031, 0x1ff074b7, 0x8b00c999, 0x32254ea5, 0x70ee327f, 0x2f4443a4, 0xdd2986f2,
                0x6d650377, 0x767ca5c8, 0x78a6de20, 0x4bc4fa16, 0x9f431d4e, 0x9311dc7d
            ]
        );
    }
    #[test]
    fn first_producer_from_prefix_machine_fixture() {
        let words = expand_adi_retained_first_message_words(&[0; 16]);
        assert_eq!(
            compute_adi_retained_first_message_chunk(&[0; 8], &words),
            [
                0x30, 0xbb, 0x7a, 0x91, 0x95, 0x72, 0xb9, 0x65, 0xf2, 0x60, 0x84, 0x6b, 0x92, 0x89,
                0xea, 0x83, 0x51, 0xf3, 0x53, 0xb9, 0x19, 0xf0, 0xb2, 0xa3, 0xd8, 0x82, 0x5e, 0xc5,
                0xc9, 0x5e, 0x52, 0x6b
            ]
        );
    }
    #[test]
    fn second_expansion_machine_fixture() {
        assert_eq!(
            expand_adi_retained_second_message_words(&[0; 16]),
            [
                0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0,
                0x8b7dc2e2, 0x8b7dc2e2, 0xc4c880db, 0xc4c880db, 0xdb9ef6bf, 0xdb9ef6bf, 0x90433acd,
                0x18b8e4af, 0xe430bf1f, 0x99dddbe9, 0x90e4f896, 0x98c40118, 0xee0491dd, 0x9b7b92a5,
                0x5db194ab, 0xa56be541, 0x91d71ac4, 0x703cd2ab, 0x4bed89cc, 0xa1f9e104, 0xa49d99c0,
                0x498701e3, 0x9f7ebcc1, 0xa003192b, 0x707f4ea, 0x4d2c347c, 0x5e492b7e, 0x658c723,
                0xee013eda, 0x58fb5790, 0xb8634c1d, 0x3d36503e, 0xa5395f59, 0x9ce808d9, 0x23bd42e3,
                0x29a32031, 0x1ff074b7, 0x8b00c999, 0x32254ea5, 0x70ee327f, 0x2f4443a4, 0xdd2986f2,
                0x6d650377, 0x767ca5c8, 0x78a6de20, 0x4bc4fa16, 0x9f431d4e, 0x9311dc7d
            ]
        );
    }
    #[test]
    fn second_producer_from_prefix_machine_fixture() {
        let words = expand_adi_retained_second_message_words(&[0; 16]);
        assert_eq!(
            compute_adi_retained_second_message_chunk(&[0; 8], &[words, words]),
            [
                0x5d, 0x5d, 0x8f, 0xd9, 0x67, 0xfb, 0xf4, 0x6d, 0xc4, 0xfb, 0xa8, 0x58, 0xc3, 0xef,
                0xc5, 0x48, 0xec, 0x4b, 0x67, 0xe7, 0x98, 0xbb, 0x33, 0xe8, 0x9f, 0x5d, 0xe7, 0x70,
                0xc5, 0xb0, 0xd2, 0x59
            ]
        );
    }
    #[test]
    fn assembled_from_prefixes_machine_fixtures() {
        assert_eq!(
            assemble_adi_retained_message_from_prefixes(
                &[0; 8],
                &[0; 16],
                &[0; 8],
                &[[0; 16]; 2],
                &[0; 16]
            ),
            [
                0x30, 0xbb, 0x7a, 0x91, 0x95, 0x72, 0xb9, 0x65, 0xf2, 0x60, 0x84, 0x6b, 0x92, 0x89,
                0xea, 0x83, 0x51, 0xf3, 0x53, 0xb9, 0x19, 0xf0, 0xb2, 0xa3, 0xd8, 0x82, 0x5e, 0xc5,
                0xc9, 0x5e, 0x52, 0x6b, 0x5d, 0x5d, 0x8f, 0xd9, 0x67, 0xfb, 0xf4, 0x6d, 0xc4, 0xfb,
                0xa8, 0x58, 0xc3, 0xef, 0xc5, 0x48, 0xec, 0x4b, 0x67, 0xe7, 0x98, 0xbb, 0x33, 0xe8,
                0x9f, 0x5d, 0xe7, 0x70, 0xc5, 0xb0, 0xd2, 0x59, 0x8b, 0x17, 0xe8, 0x36, 0x23, 0x7d,
                0xc9, 0xf0, 0x60, 0x61, 0xdd, 0x4b, 0x29, 0x95, 0xc5, 0x5a, 0x6d, 0x84, 0xc0, 0x5b,
                0x0b, 0x85, 0x0e, 0xe0, 0xd0, 0xfa, 0xf7, 0x05, 0x60, 0xe8, 0xbf, 0x95
            ]
        );
    }
}

#[cfg(test)]
mod source_block_tests {
    use super::*;
    // Expected values were independently replayed with synthetic source blocks.
    #[test]
    fn ordered_source_prefix_machine_fixture() {
        let source = std::array::from_fn(|i| i as u8);
        assert_eq!(
            prepare_adi_retained_message_prefix(&source),
            [
                0x201cf7c6, 0x2418f3c2, 0x2814ffce, 0x2c10fbca, 0x300ce7d6, 0x3408e3d2, 0x3804efde,
                0x3c00ebda, 0x3cd7e6, 0x438d3e2, 0x834dfee, 0xc30dbea, 0x102cc7f6, 0x1428c3f2,
                0x1824cffe, 0x1c20cbfa
            ]
        );
    }
    #[test]
    fn first_source_block_machine_fixture() {
        let prefix = prepare_adi_retained_message_prefix(&[0; 64]);
        let expanded = expand_adi_retained_first_message_words(&prefix);
        assert_eq!(
            compute_adi_retained_first_message_chunk(
                &super::super::adi_message_rounds::FIRST_SEED,
                &expanded
            ),
            [
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a
            ]
        );
    }
    #[test]
    fn second_source_block_machine_fixture() {
        let prefix = prepare_adi_retained_message_prefix(&[0; 64]);
        let expanded = expand_adi_retained_second_message_words(&prefix);
        assert_eq!(
            compute_adi_retained_second_message_chunk(
                &super::super::adi_message_rounds::SECOND_SEED,
                &[expanded, expanded]
            ),
            [
                0x5d, 0xe0, 0xef, 0xbd, 0x9c, 0x3b, 0xe5, 0xe7, 0xcf, 0x28, 0x71, 0x6f, 0xe4, 0x3f,
                0x6d, 0x21, 0xdb, 0x11, 0x61, 0x20, 0xce, 0xd4, 0xe4, 0x5a, 0x68, 0x8a, 0x61, 0x6f,
                0x71, 0x69, 0xbf, 0x25
            ]
        );
    }
    #[test]
    fn third_source_block_machine_fixture() {
        let prefix = prepare_adi_retained_message_prefix(&[0; 64]);
        let expanded = expand_adi_retained_third_message_words(&prefix);
        assert_eq!(
            compute_adi_retained_third_message_chunk(&expanded),
            [
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a
            ]
        );
    }
    #[test]
    fn assembled_source_blocks_machine_fixture() {
        assert_eq!(
            assemble_adi_retained_message_from_blocks(&[[0; 64]; 4]),
            [
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a, 0x5d, 0xe0, 0xef, 0xbd, 0x9c, 0x3b, 0xe5, 0xe7, 0xcf, 0x28,
                0x71, 0x6f, 0xe4, 0x3f, 0x6d, 0x21, 0xdb, 0x11, 0x61, 0x20, 0xce, 0xd4, 0xe4, 0x5a,
                0x68, 0x8a, 0x61, 0x6f, 0x71, 0x69, 0xbf, 0x25, 0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21,
                0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15, 0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40,
                0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03, 0x2c, 0xca, 0x5a, 0x0a
            ]
        );
    }
}

#[cfg(test)]
mod message_parts_tests {
    use super::*;
    // Independent original-address machine fixture; the machine builds the fixed block.
    #[test]
    fn zero_parts_machine_fixture() {
        assert_eq!(
            assemble_adi_retained_message_from_parts(&[0; 64], &[0; 64], &[0; 55]),
            [
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a, 0x1a, 0x4d, 0x36, 0x1d, 0xd8, 0xd9, 0xb6, 0x79, 0x7f, 0x64,
                0x78, 0x17, 0x6e, 0x05, 0xa0, 0x49, 0xf2, 0xe6, 0xce, 0x89, 0xc7, 0x6f, 0xaa, 0xb5,
                0xfc, 0x8d, 0x98, 0x5f, 0x2c, 0xa5, 0xb4, 0x32, 0x61, 0x24, 0x8c, 0xea, 0x6c, 0x1d,
                0x8d, 0xc3, 0x4d, 0xca, 0xf3, 0x67, 0x70, 0xfb, 0x94, 0xf3, 0xd0, 0x81, 0x8d, 0x9a,
                0x9a, 0x15, 0x81, 0x13, 0x24, 0x05, 0xba, 0x61, 0xdd, 0x07, 0x35, 0x5e
            ]
        );
    }
}

#[cfg(test)]
mod linked_message_tests {
    use super::*;
    // Independent original-address machine fixtures, with natural first-to-second flow.
    #[test]
    fn second_source_dependency_machine_fixture() {
        assert_eq!(
            derive_adi_retained_second_source_block(&[
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a
            ]),
            [
                0xc3, 0x06, 0x68, 0x1f, 0xc9, 0x52, 0x74, 0x20, 0x98, 0x4e, 0x34, 0xe0, 0xac, 0xdd,
                0x40, 0x0c, 0x08, 0x37, 0xc0, 0xc4, 0x97, 0x3f, 0x8d, 0x80, 0xbd, 0x82, 0xf9, 0x8a,
                0x8a, 0xd9, 0x9f, 0x52, 0xc3, 0x06, 0x68, 0x1f, 0xc9, 0x52, 0x74, 0x20, 0x98, 0x4e,
                0x34, 0xe0, 0xac, 0xdd, 0x40, 0x0c, 0x08, 0x37, 0xc0, 0xc4, 0x97, 0x3f, 0x8d, 0x80,
                0xbd, 0x82, 0xf9, 0x8a, 0x8a, 0xd9, 0x9f, 0x52
            ]
        );
    }
    #[test]
    fn linked_message_machine_fixture() {
        assert_eq!(
            assemble_adi_retained_linked_message(&[0; 64], &[0; 55]),
            [
                0xe8, 0x95, 0x49, 0x66, 0xa7, 0x21, 0xd1, 0x74, 0xc8, 0xac, 0x05, 0x5d, 0x1d, 0x15,
                0x30, 0x2f, 0x85, 0x3d, 0x17, 0x40, 0x6b, 0xd8, 0x0a, 0xbf, 0xcc, 0x61, 0xa5, 0x03,
                0x2c, 0xca, 0x5a, 0x0a, 0x52, 0x54, 0x1f, 0x81, 0x4d, 0xe9, 0x98, 0x7d, 0xf6, 0x4d,
                0x53, 0xa5, 0x83, 0xb0, 0x6b, 0x7c, 0xae, 0xca, 0xf0, 0x1d, 0xac, 0x6b, 0x14, 0x97,
                0xd8, 0x7a, 0xe1, 0x9f, 0xc3, 0x31, 0xdb, 0xc8, 0x61, 0x24, 0x8c, 0xea, 0x6c, 0x1d,
                0x8d, 0xc3, 0x4d, 0xca, 0xf3, 0x67, 0x70, 0xfb, 0x94, 0xf3, 0xd0, 0x81, 0x8d, 0x9a,
                0x9a, 0x15, 0x81, 0x13, 0x24, 0x05, 0xba, 0x61, 0xdd, 0x07, 0x35, 0x5e
            ]
        );
    }
}

#[cfg(test)]
mod first_source_unmask_tests {
    use super::*;
    fn tables() -> [[u8; 256]; 3] {
        [
            std::array::from_fn(|i| (i as u8).rotate_left(3)),
            std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11)),
            std::array::from_fn(|i| (i as u8).reverse_bits()),
        ]
    }
    // Golden values were calculated independently with integer arithmetic in Python.
    #[test]
    fn folded_lookup_independent_fixture() {
        let t = tables();
        assert_eq!(
            fold_adi_retained_message_source_lookup(&t[0], &t[1], &t[2]),
            [
                0xb, 0x43, 0xf3, 0x53, 0x73, 0xab, 0x5b, 0xb, 0xbb, 0x53, 0xb3, 0xe3, 0x53, 0x8b,
                0xab, 0xb, 0x63, 0x2b, 0xdb, 0x3b, 0xfb, 0x83, 0x73, 0x83, 0xd3, 0x7b, 0x3b, 0x8b,
                0xbb, 0x3, 0x83, 0xe3, 0xce, 0x6, 0xf6, 0x96, 0x76, 0xae, 0x9e, 0x4e, 0xbe, 0x16,
                0x36, 0xe6, 0x16, 0x4e, 0xae, 0x4e, 0x66, 0x2e, 0x9e, 0x3e, 0xfe, 0x46, 0xf6, 0x46,
                0x16, 0xfe, 0x3e, 0x4e, 0xbe, 0x46, 0x46, 0xe6, 0x8b, 0x43, 0x73, 0xd3, 0x73, 0x2b,
                0xdb, 0xb, 0xbb, 0xd3, 0x33, 0xe3, 0xd3, 0x8b, 0x2b, 0x8b, 0x63, 0xab, 0x5b, 0x3b,
                0xfb, 0x3, 0xf3, 0x83, 0x53, 0xfb, 0xbb, 0xb, 0xbb, 0x3, 0x3, 0xe3, 0xce, 0x86,
                0x76, 0x96, 0x76, 0x2e, 0x9e, 0xce, 0xbe, 0x16, 0xb6, 0xe6, 0x16, 0xce, 0x2e, 0x4e,
                0x66, 0xae, 0x9e, 0x3e, 0xfe, 0x46, 0x76, 0xc6, 0x16, 0x7e, 0xbe, 0x4e, 0xbe, 0xc6,
                0x46, 0xe6, 0xe, 0x46, 0xf6, 0x56, 0x76, 0xae, 0x5e, 0xe, 0xbe, 0x56, 0xb6, 0xe6,
                0x56, 0x8e, 0xae, 0xe, 0x66, 0x2e, 0xde, 0x3e, 0xfe, 0x86, 0x76, 0x86, 0xd6, 0x7e,
                0x3e, 0x8e, 0xbe, 0x6, 0x86, 0xe6, 0xcb, 0x3, 0xf3, 0x93, 0x73, 0xab, 0x9b, 0x4b,
                0xbb, 0x13, 0x33, 0xe3, 0x13, 0x4b, 0xab, 0x4b, 0x63, 0x2b, 0x9b, 0x3b, 0xfb, 0x43,
                0xf3, 0x43, 0x13, 0xfb, 0x3b, 0x4b, 0xbb, 0x43, 0x43, 0xe3, 0x8e, 0x46, 0x76, 0xd6,
                0x76, 0x2e, 0xde, 0xe, 0xbe, 0xd6, 0x36, 0xe6, 0xd6, 0x8e, 0x2e, 0x8e, 0x66, 0xae,
                0x5e, 0x3e, 0xfe, 0x6, 0xf6, 0x86, 0x56, 0xfe, 0xbe, 0xe, 0xbe, 0x6, 0x6, 0xe6,
                0xcb, 0x83, 0x73, 0x93, 0x73, 0x2b, 0x9b, 0xcb, 0xbb, 0x13, 0xb3, 0xe3, 0x13, 0xcb,
                0x2b, 0x4b, 0x63, 0xab, 0x9b, 0x3b, 0xfb, 0x43, 0x73, 0xc3, 0x13, 0x7b, 0xbb, 0x4b,
                0xbb, 0xc3, 0x43, 0xe3
            ]
        );
    }
    #[test]
    fn source_decode_wraps_address_independent_fixture() {
        let t = tables();
        let lookup = fold_adi_retained_message_source_lookup(&t[0], &t[1], &t[2]);
        let input = std::array::from_fn(|i| i as u8);
        let result = decode_adi_retained_message_source(&input, 0xfffffff8, 0x12345678, &lookup);
        assert_eq!(
            result,
            [
                0xb5, 0x74, 0x23, 0xe3, 0xb, 0x8e, 0x89, 0x45, 0xd5, 0x4, 0x89, 0xf6, 0xfb, 0x8e,
                0xba, 0x9d, 0xd4, 0xa0, 0x77, 0x77, 0xf2, 0x4a, 0xe0, 0x5c, 0xb0, 0x3, 0xb6, 0x3f,
                0xfe, 0xdd, 0x19, 0xf5
            ]
        );
        assert_eq!(
            decode_adi_retained_message_source(&input, 0x12340000fffffff8, 0x92345678, &lookup),
            result
        );
    }
}

#[cfg(test)]
mod retained_source_message_tests {
    use super::*;
    // Original-address machine result reached through a synthetic decoded destination;
    // public inputs use synthetic source bytes, address, salt and lookup tables.
    #[test]
    fn retained_source_message_machine_fixture() {
        let a = std::array::from_fn(|i| (i as u8).rotate_left(3));
        let b = std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11));
        let c = std::array::from_fn(|i| (i as u8).reverse_bits());
        let lookup = fold_adi_retained_message_source_lookup(&a, &b, &c);
        assert_eq!(
            assemble_adi_retained_message_from_retained_parts(
                &[
                    0xb5, 0x74, 0x23, 0xe3, 0x0b, 0x8e, 0x89, 0x45, 0xd5, 0x04, 0x89, 0xf6, 0xfb,
                    0x8e, 0xba, 0x9d, 0xd4, 0xa0, 0x77, 0x77, 0xf2, 0x4a, 0xe0, 0x5c, 0xb0, 0x03,
                    0xb6, 0x3f, 0xfe, 0xdd, 0x19, 0xf5
                ],
                0xfffffff8,
                0x12345678,
                &lookup,
                &[0; 55]
            ),
            [
                0xfd, 0x9d, 0x6a, 0x2f, 0x4a, 0x7a, 0x49, 0x20, 0x23, 0x3f, 0x70, 0x6f, 0xdc, 0x0e,
                0xaf, 0x77, 0x80, 0x2f, 0xb6, 0x81, 0xa4, 0x5b, 0x24, 0x6e, 0xa5, 0x4f, 0xf8, 0x4b,
                0x7f, 0xde, 0x63, 0x71, 0x29, 0x20, 0x12, 0x60, 0x8c, 0xc6, 0x87, 0x3a, 0x2e, 0x7c,
                0xa4, 0x59, 0xfc, 0x63, 0xb8, 0x79, 0xfa, 0xbb, 0x26, 0x0b, 0xd2, 0x40, 0x62, 0x4b,
                0xd0, 0x09, 0xd7, 0x26, 0xdd, 0x0f, 0x35, 0xa7, 0x61, 0x24, 0x8c, 0xea, 0x6c, 0x1d,
                0x8d, 0xc3, 0x4d, 0xca, 0xf3, 0x67, 0x70, 0xfb, 0x94, 0xf3, 0xd0, 0x81, 0x8d, 0x9a,
                0x9a, 0x15, 0x81, 0x13, 0x24, 0x05, 0xba, 0x61, 0xdd, 0x07, 0x35, 0x5e
            ]
        );
    }
}

#[cfg(test)]
mod third_part_tests {
    use super::*;
    // Independent original-address machine fixtures, not native self-comparisons.
    #[test]
    fn third_part_step_machine_fixture() {
        assert_eq!(
            advance_adi_retained_third_part(0x12345678, 0x9a, 0xbc),
            (0xd3, 0x416610b0)
        );
    }
    #[test]
    fn third_part_complete_machine_fixture() {
        assert_eq!(
            construct_adi_retained_third_part(&[0; 55], &[0; 32]),
            [
                0xd4, 0x48, 0xa4, 0xf8, 0xd4, 0x48, 0xa4, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc,
                0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c,
                0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0xcc, 0xdc,
                0x3c, 0x2c, 0xcc, 0xdc, 0x3c, 0x2c, 0x48, 0xa4, 0xf8, 0xd4, 0x48, 0xa4, 0xf8
            ]
        );
    }
}

#[cfg(test)]
mod retained_context_message_tests {
    use super::*;
    // Expected values are checked against uninterrupted original-address machine replay.
    #[test]
    fn third_initializer_machine_fixture() {
        assert_eq!(
            prepare_adi_retained_third_part_initial(0),
            [
                0xc5, 0xe0, 0x26, 0xab, 0x29, 0x7c, 0x2b, 0xcf, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41,
                0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41,
                0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41,
                0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41, 0x41
            ]
        );
    }
    #[test]
    fn retained_context_message_machine_fixture() {
        let a = std::array::from_fn(|i| (i as u8).rotate_left(3));
        let b = std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11));
        let c = std::array::from_fn(|i| (i as u8).reverse_bits());
        let lookup = fold_adi_retained_message_source_lookup(&a, &b, &c);
        assert_eq!(
            assemble_adi_retained_message_from_context(
                &[
                    0xb5, 0x74, 0x23, 0xe3, 0x0b, 0x8e, 0x89, 0x45, 0xd5, 0x04, 0x89, 0xf6, 0xfb,
                    0x8e, 0xba, 0x9d, 0xd4, 0xa0, 0x77, 0x77, 0xf2, 0x4a, 0xe0, 0x5c, 0xb0, 0x03,
                    0xb6, 0x3f, 0xfe, 0xdd, 0x19, 0xf5
                ],
                0xfffffff8,
                0x12345678,
                &lookup,
                0
            ),
            [
                0xfd, 0x9d, 0x6a, 0x2f, 0x4a, 0x7a, 0x49, 0x20, 0x23, 0x3f, 0x70, 0x6f, 0xdc, 0x0e,
                0xaf, 0x77, 0x80, 0x2f, 0xb6, 0x81, 0xa4, 0x5b, 0x24, 0x6e, 0xa5, 0x4f, 0xf8, 0x4b,
                0x7f, 0xde, 0x63, 0x71, 0x29, 0x20, 0x12, 0x60, 0x8c, 0xc6, 0x87, 0x3a, 0x2e, 0x7c,
                0xa4, 0x59, 0xfc, 0x63, 0xb8, 0x79, 0xfa, 0xbb, 0x26, 0x0b, 0xd2, 0x40, 0x62, 0x4b,
                0xd0, 0x09, 0xd7, 0x26, 0xdd, 0x0f, 0x35, 0xa7, 0xb9, 0x20, 0x21, 0xbc, 0x09, 0x38,
                0x36, 0x75, 0x1c, 0x2e, 0x9d, 0x48, 0x77, 0x9c, 0x35, 0x46, 0x61, 0x7a, 0x9c, 0xbb,
                0x67, 0xf8, 0x67, 0xe8, 0xdd, 0xce, 0xe9, 0x96, 0x72, 0x13, 0xe7, 0xc8
            ]
        );
    }
}

#[cfg(test)]
mod context_word_tests {
    use super::*;
    // Constant boundary results are independently derived with signed integer arithmetic
    // and checked by the original-address machine verifier.
    #[test]
    fn context_word_signed_boundaries() {
        let cases: [(u64, u32); 19] = [
            (0x93cc1ae0f6e2a6e3, 0x9f89839),
            (0x93cc1ae0f6e2a6e4, 0x9f89839),
            (0x13cc1ae0f6e2a6a6, 0x4e3cdc7b),
            (0x13cc1ae0f6e2a6a7, 0x4e3cdc7b),
            (0x13cc1ae0f6e2a6a8, 0x4e3cdc7c),
            (0x13cc1ae0f6e2a6c4, 0x4e3cdc7c),
            (0x13cc1ae0f6e2a6c5, 0x4e3cdc7c),
            (0x13cc1ae0f6e2a6c6, 0x4e3cdc7d),
            (0x13cc1ae0f6e2a6e2, 0x4e3cdc7d),
            (0x13cc1ae0f6e2a6e3, 0x4e3cdc7d),
            (0x13cc1ae0f6e2a6e4, 0x4e3cdc7d),
            (0x13cc1ae0f6e2a700, 0x4e3cdc7d),
            (0x13cc1ae0f6e2a701, 0x4e3cdc7e),
            (0x13cc1ae0f6e2a702, 0x4e3cdc7e),
            (0x13cc1ae0f6e2a71e, 0x4e3cdc7e),
            (0x13cc1ae0f6e2a71f, 0x4e3cdc7f),
            (0x13cc1ae0f6e2a720, 0x4e3cdc7f),
            (0x93cc1ae0f6e2a6e1, 0x928120c1),
            (0x93cc1ae0f6e2a6e2, 0x928120c1),
        ];
        for (raw, expected) in cases {
            assert_eq!(derive_adi_retained_context_word(raw), expected);
        }
    }
    #[test]
    fn retained_word_to_complete_message_machine_fixture() {
        let raw = 0x13cc1ad7cbc0d03d;
        assert_eq!(derive_adi_retained_context_word(raw), 0);
        let a = std::array::from_fn(|i| (i as u8).rotate_left(3));
        let b = std::array::from_fn(|i| (i as u8).wrapping_mul(37).wrapping_add(11));
        let c = std::array::from_fn(|i| (i as u8).reverse_bits());
        let lookup = fold_adi_retained_message_source_lookup(&a, &b, &c);
        assert_eq!(
            assemble_adi_retained_message_from_retained_context(
                &[
                    0xb5, 0x74, 0x23, 0xe3, 0x0b, 0x8e, 0x89, 0x45, 0xd5, 0x04, 0x89, 0xf6, 0xfb,
                    0x8e, 0xba, 0x9d, 0xd4, 0xa0, 0x77, 0x77, 0xf2, 0x4a, 0xe0, 0x5c, 0xb0, 0x03,
                    0xb6, 0x3f, 0xfe, 0xdd, 0x19, 0xf5
                ],
                0xfffffff8,
                0x12345678,
                &lookup,
                raw
            ),
            [
                0xfd, 0x9d, 0x6a, 0x2f, 0x4a, 0x7a, 0x49, 0x20, 0x23, 0x3f, 0x70, 0x6f, 0xdc, 0x0e,
                0xaf, 0x77, 0x80, 0x2f, 0xb6, 0x81, 0xa4, 0x5b, 0x24, 0x6e, 0xa5, 0x4f, 0xf8, 0x4b,
                0x7f, 0xde, 0x63, 0x71, 0x29, 0x20, 0x12, 0x60, 0x8c, 0xc6, 0x87, 0x3a, 0x2e, 0x7c,
                0xa4, 0x59, 0xfc, 0x63, 0xb8, 0x79, 0xfa, 0xbb, 0x26, 0x0b, 0xd2, 0x40, 0x62, 0x4b,
                0xd0, 0x09, 0xd7, 0x26, 0xdd, 0x0f, 0x35, 0xa7, 0xb9, 0x20, 0x21, 0xbc, 0x09, 0x38,
                0x36, 0x75, 0x1c, 0x2e, 0x9d, 0x48, 0x77, 0x9c, 0x35, 0x46, 0x61, 0x7a, 0x9c, 0xbb,
                0x67, 0xf8, 0x67, 0xe8, 0xdd, 0xce, 0xe9, 0x96, 0x72, 0x13, 0xe7, 0xc8
            ]
        );
    }
    #[test]
    fn encoded_consumer_prefix_repeats_its_mask_and_preserves_word_order() {
        let raw: [u8; 272] = std::array::from_fn(|i| i as u8);
        let prefix = prepare_adi_retained_consumer_prefix(&raw);
        assert_eq!(
            prefix,
            [
                0xd1ec0434, 0xd1ec0434, 0xd1ec0434, 0xd1ec0434, 0xb18c6454, 0xb18c6454, 0xb18c6454,
                0xb18c6454, 0xf1cc2414, 0xf1cc2414, 0xf1cc2414, 0xf1cc2414, 0x91ac4474, 0x91ac4474,
                0x91ac4474, 0x91ac4474, 0x91ac4474, 0x91ac4474, 0x91ac4474, 0x91ac4474, 0xf1cc2414,
                0xf1cc2414, 0xf1cc2414, 0xf1cc2414, 0xb18c6454, 0xb18c6454, 0xb18c6454, 0xb18c6454,
                0xd1ec0434, 0xd1ec0434, 0xd1ec0434, 0xd1ec0434, 0x516c84b4, 0x516c84b4, 0x516c84b4,
                0x516c84b4, 0x310ce4d4, 0x310ce4d4, 0x310ce4d4, 0x310ce4d4, 0x714ca494, 0x714ca494,
                0x714ca494, 0x714ca494
            ]
        );
        let mut changed = raw;
        changed[176] ^= 1;
        let updated = prepare_adi_retained_consumer_prefix(&changed);
        for i in 0..44 {
            assert_eq!(updated[i], prefix[i] ^ u32::from(i % 8 == 0));
        }
        changed = raw;
        changed[208..].fill(0);
        assert_eq!(prepare_adi_retained_consumer_prefix(&changed), prefix);
    }

    #[test]
    fn consumer_initial_state_matches_independent_synthetic_machine_fixture() {
        let raw: [u8; 200] = std::array::from_fn(|i| i as u8);
        let retained =
            std::array::from_fn(|i| u32::from_le_bytes(raw[4 * i..4 * i + 4].try_into().unwrap()));
        let parameters = std::array::from_fn(|i| {
            u32::from_le_bytes(raw[176 + 4 * i..180 + 4 * i].try_into().unwrap())
        });
        assert!(ADI_RETAINED_CONSUMER_FRAME_OFFSETS
            .windows(2)
            .all(|w| w[0] < w[1]));
        assert_eq!(
            prepare_adi_retained_consumer_state(&retained, &parameters),
            [
                0x83828180, 0xbfcda6e9, 0xe0ff50ad, 0x8475ae90, 0xc98f261c, 0xf59a15d8, 0x8591f4f8,
                0x7b548508, 0xe4032c97, 0xd95d065f, 0xbbbab915, 0xc8da1d1c, 0xa0c4f97f, 0x804457fd,
                0xd6037dc5, 0xaf7d2800, 0xb7b6b549, 0xd08585f6, 0x93947a60, 0x99e64842, 0xaa3cc510,
                0x8540bf06, 0x79e439c7, 0x124b1147, 0x59428ec4, 0xb7b6b517, 0x4ca2bd1f, 0x57063c0f,
                0xb7b6b57d, 0xb6e1f457, 0x26c3290e, 0x697cd143, 0xbbbab99a, 0xe257ba68, 0x61dfd108,
                0x17cf6857, 0x5a858966, 0x51acd1ab, 0x1fc8c14c, 0x27284a9f, 0x6ffe4e56, 0x65014bc6,
                0x77901c2f, 0x14c28ebc, 0x3ec860fe, 0x28d3a522, 0x4ffd94bd, 0x1f130831, 0x02195bd7,
                0x0cd0e67b, 0x69e775fd, 0x5666be4b, 0x201bc630, 0x56cc3cfd, 0x1e86116a, 0xb7b6b555,
                0x09784241, 0x14715a5c, 0xbfbebdbc, 0x1b0154ed, 0x4cd2a9a7, 0x2376fa42, 0xbbbab9b8,
                0x65b68139, 0x00000000, 0x02cc030e, 0xc3c2c1c0, 0xc7c6c5c4, 0xdef287b5, 0x00000000,
            ]
        );
    }
    #[test]
    fn complete_retained_result_matches_synthetic_header_fixture() {
        let suffix = std::array::from_fn(|i| i as u8);
        assert_eq!(
            assemble_adi_retained_result(0, &suffix),
            [0, 0, 0, 5, 0, 0, 0, 16, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
        );
    }

    #[test]
    fn retained_result_discriminator_handles_decode_wrap_and_threshold() {
        for (encoded, expected) in [
            (0x39f87dfb, 5), // decoded u32::MAX
            (0x39f87dfc, 4), // decoded zero
            (0x39f87dfd, 4),
            (0x39f87dfe, 4),
            (0x39f87dff, 5), // decoded three
            (u32::MAX, 5),
        ] {
            let result = assemble_adi_retained_result(encoded, &[0xa5; 16]);
            assert_eq!(&result[..4], &u32::to_be_bytes(expected));
            assert_eq!(&result[8..], &[0xa5; 16]);
        }
    }
    #[test]
    fn scratch_word_bases_match_independent_identity_fixture() {
        let bases = [[1, 2, 4, 8, 16, 32, 64, 128]; 4];
        let mut logical = [0; 272];
        logical[..4].copy_from_slice(&[0, 1, 2, 3]);
        let encoded = encode_adi_retained_scratch_from_word_bases(&logical, &bases);
        assert_eq!(
            &encoded[..8],
            &[0x87, 0xb6, 0x5d, 0x61, 0x84, 0xb4, 0x5c, 0x61]
        );
        assert_eq!(decode_adi_retained_scratch(&encoded, &bases), Some(logical));
    }

    #[test]
    fn scratch_decoder_covers_all_values_and_distinct_lane_bases() {
        let bases = std::array::from_fn(|lane| {
            std::array::from_fn(|bit| (1u8 << bit).rotate_left(lane as u32))
        });
        for shift in 0..4 {
            let logical = std::array::from_fn(|i| ((i / 4 + i % 4 + shift) % 256) as u8);
            // Every logical byte value appears in every lane across iterations.
            for start in [0, 64, 128, 192] {
                let all = std::array::from_fn(|i| ((i / 4 + start + shift) % 256) as u8);
                assert_eq!(
                    decode_adi_retained_scratch(
                        &encode_adi_retained_scratch_from_word_bases(&all, &bases),
                        &bases
                    ),
                    Some(all)
                );
            }
            assert_eq!(
                decode_adi_retained_scratch(
                    &encode_adi_retained_scratch_from_word_bases(&logical, &bases),
                    &bases
                ),
                Some(logical)
            );
        }
    }

    #[test]
    fn scratch_decoder_rejects_singular_basis_in_any_lane() {
        for lane in 0..4 {
            let mut bases = [[1, 2, 4, 8, 16, 32, 64, 128]; 4];
            bases[lane][7] = bases[lane][6];
            assert_eq!(decode_adi_retained_scratch(&[0; 272], &bases), None);
        }
    }
    #[test]
    fn retained_iv_matches_independent_synthetic_decoder_fixture() {
        let bases = [[1, 2, 4, 8, 16, 32, 64, 128]; 4];
        assert_eq!(
            derive_adi_retained_cbc_iv(&bases, &[0x01020304, 0x11121314, 0x21222324, 0x31323334]),
            Some([
                0x9a, 0x3d, 0x31, 0xe6, 0x6a, 0xd8, 0x9d, 0xd2, 0x25, 0x6c, 0x40, 0xaa, 0x94, 0xb5,
                0x0f, 0x2e
            ])
        );
    }

    #[test]
    fn retained_iv_rejects_singular_encoding_in_each_lane() {
        for lane in 0..4 {
            let mut bases = [[1, 2, 4, 8, 16, 32, 64, 128]; 4];
            bases[lane][0] = 0;
            assert_eq!(derive_adi_retained_cbc_iv(&bases, &[0; 4]), None);
        }
    }
    #[test]
    fn inverse_curves_recover_published_aes128_schedule_fixture() {
        // FIPS-197 key 000102...0f, final round key 13111d7f...4d2b30c5.
        let last = [
            0x13, 0x11, 0x1d, 0x7f, 0xe3, 0x94, 0x4a, 0x17, 0xf3, 0x07, 0xa7, 0x8b, 0x4d, 0x2b,
            0x30, 0xc5,
        ];
        let curves = std::array::from_fn(|lane| {
            std::array::from_fn(|x| {
                (u32::from(RETAINED_INVERSE_SBOX[x ^ last[lane] as usize]).rotate_left(lane as u32))
                    ^ 0x12345678
            })
        });
        assert_eq!(
            recover_adi_retained_cbc_key_from_inverse_curves(&curves),
            Some(std::array::from_fn(|i| i as u8))
        );
    }

    #[test]
    fn inverse_curve_key_recovery_rejects_degenerate_and_corrupted_curves() {
        assert_eq!(
            recover_adi_retained_cbc_key_from_inverse_curves(&[[0; 256]; 16]),
            None
        );
        let mut curves = std::array::from_fn(|lane| {
            std::array::from_fn(|x| u32::from(RETAINED_INVERSE_SBOX[x ^ lane]))
        });
        curves[0][123] ^= 0x10000;
        assert_eq!(
            recover_adi_retained_cbc_key_from_inverse_curves(&curves),
            None
        );
        let curves = std::array::from_fn(|_| {
            std::array::from_fn(|x| u32::from(RETAINED_INVERSE_SBOX[x] & 0x7f))
        });
        assert_eq!(
            recover_adi_retained_cbc_key_from_inverse_curves(&curves),
            None
        );
    }
}
