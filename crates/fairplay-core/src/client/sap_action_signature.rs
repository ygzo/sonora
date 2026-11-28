//! Recovered action-signature primitives; the complete signer is still separate.

/// Prepare the two digest blocks consumed by action-signature processing.
/// Hash the complete inner signature payload followed by the canonical message
/// with SHA-1, then append twelve zero bytes. The inner payload is the data
/// following the envelope's 37-byte header, not the setup-server payload.
/// This does not apply the two subsequent keyed transforms or create a signature.
pub fn prepare_sap_action_signature_digest(payload: &[u8], message: &[u8]) -> [u8; 32] {
    use sha1::{Digest, Sha1};
    let mut hash = Sha1::new();
    hash.update(payload);
    hash.update(message);
    let mut output = [0u8; 32];
    output[..20].copy_from_slice(&hash.finalize());
    output
}

/// Apply the recovered logical signing block transform.
///
/// The original block matches ordinary AES-128 decryption in two independently
/// valid pool contexts. The key must be derived for the matching session; its
/// producer is not supplied by this function. No storage-address encodings
/// belong in these logical inputs.
pub fn transform_sap_action_block(input: &[u8; 16], key: &[u8; 16]) -> [u8; 16] {
    use aes::cipher::{BlockCipherDecrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(key).expect("AES-128 key");
    let mut output = *input;
    cipher.decrypt_block((&mut output).try_into().expect("complete AES block"));
    output
}

/// Compute the recovered message-dependent sixteen-byte signature tag.
///
/// Prepare SHA-1(payload || message) followed by twelve zeros. Starting from
/// the explicit initial block, XOR each sixteen-byte digest block into the
/// current state and apply the recovered block transform. The initial block,
/// payload and key must come from the same signing operation.
/// This does not produce those inputs, serialize the signature or authenticate
/// a new session by itself.
pub fn compute_sap_action_signature_tag(
    payload: &[u8],
    message: &[u8],
    initial: &[u8; 16],
    key: &[u8; 16],
) -> [u8; 16] {
    let digest = prepare_sap_action_signature_digest(payload, message);
    let mut current = *initial;
    for block in digest.chunks_exact(16) {
        for (value, input) in current.iter_mut().zip(block) {
            *value ^= input;
        }
        current = transform_sap_action_block(&current, key);
    }
    current
}

/// Recover an effective AES-128 key from complete initial substitution curves.
///
/// Each curve maps one logical input byte to one isolated substituted byte,
/// after undoing the temporary 17-byte state representation. `input_positions`
/// identifies the original input byte for each curve and must be a permutation
/// of 0..16. Each curve must uniquely fit an injective affine output map of
/// AES inverse S-box(x XOR k). The sixteen k bytes form the last AES round key;
/// reversing the standard key schedule yields the effective key.
///
/// Curve extraction and its connection to the session's retained pool are
/// caller responsibilities. This offline recovery helper neither reads a binary
/// nor supplies captured defaults, and does not complete native pool-to-key
/// derivation or establish fresh endpoint acceptance.
pub fn recover_sap_action_key_from_initial_curves(
    curves: &[[u8; 256]; 16],
    input_positions: &[u8; 16],
) -> Option<[u8; 16]> {
    let mut seen = [false; 16];
    let mut ordered = [[0u32; 256]; 16];
    for (curve, &position) in curves.iter().zip(input_positions) {
        let index = usize::from(position);
        if index >= 16 || seen[index] {
            return None;
        }
        seen[index] = true;
        for (output, &value) in ordered[index].iter_mut().zip(curve) {
            *output = u32::from(value);
        }
    }
    // Share the standard inverse-curve fit and reverse key schedule with the
    // retained-material profile; no ADI account state enters that algorithm.
    super::adi_retained_material::recover_adi_retained_cbc_key_from_inverse_curves(&ordered)
}

/// Recover the effective action-signature AES key from logical retained state.
///
/// Builds the finalized base table, source-word tables and initial word operands
/// natively. The per-input substitution curves follow the recovered consumer
/// map and three-byte XOR/subtraction input encoding. Standard inverse-AES curve
/// fitting then recovers the last round key and reverses its key schedule.
/// No original binary, addresses, supplied curves or captured key are inputs.
/// Returns None if the table length is zero or curves do not identify a unique
/// AES key. Key derivation alone does not establish endpoint acceptance.
pub fn recover_sap_action_signing_key(pool: &[u8; 576]) -> Option<[u8; 16]> {
    const MAPPINGS: &[u8; 4096] = include_bytes!("fixtures/sap_consumer_byte_maps.bin");
    let length = derive_sap_action_base_table_length(pool);
    let base = derive_sap_action_substitution_base_table(pool, length)?;
    let word_xors = derive_sap_action_initial_word_operands(pool)?;
    let tables = super::build_sap_word_tables_from_pool(pool);
    let words = tables.expose().1;
    let parameters = super::derive_sap_source_parameters_from_pool(pool);
    let word_mask = !parameters.expose().0;
    let curves: [[u8; 256]; 16] = std::array::from_fn(|position| {
        let common = pool[224 + position];
        let input_xor =
            (common ^ pool[192 + position]).wrapping_sub(common ^ pool[240 + position]) ^ 0x4a;
        let map_index = position.wrapping_sub(4 * (position & 3)) & 15;
        std::array::from_fn(|input| {
            let index = ((words[input] ^ word_xors[position]) & word_mask) % u32::from(length);
            MAPPINGS[256 * map_index + usize::from(base.expose()[index as usize] ^ input_xor)]
                ^ 0x3b
        })
    });
    recover_sap_action_key_from_initial_curves(&curves, &std::array::from_fn(|i| i as u8))
}

/// A logical signing base table derived from the retained pool.
#[derive(Clone)]
pub struct SapActionBaseTable(Vec<u8>);

impl std::fmt::Debug for SapActionBaseTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapActionBaseTable { <redacted> }")
    }
}

impl SapActionBaseTable {
    /// Borrow the logical bytes before the later per-consumer encoding layers.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

/// Recover the decoded signing base-table length from the logical pool.
///
/// Sixteen independent fresh original producer cases verify these byte pairs;
/// the following encoded-word packing is also universally proved. A zero result
/// is returned unchanged: the original zero-length control path is unresolved.
/// This does not derive the remaining per-consumer scalar parameters.
pub fn derive_sap_action_base_table_length(pool: &[u8; 576]) -> u16 {
    u16::from_be_bytes([pool[0xca] ^ pool[0xfa], pool[0xc3] ^ pool[0xf3]])
}

/// Derive the initial filler base table from the logical retained pool.
///
/// The requested nonzero length must match the context producer.
/// `derive_sap_action_base_table_length` recovers it from the logical pool. The observed 2841-byte profile is verified
/// against complete original loops with four independent fresh pools. The
/// following byte map is verified for every possible input. The affine columns
/// are immutable code constants, not retained account material or address masks.
/// This omits the later 256 sparse substitutions. Use
/// `derive_sap_action_substitution_base_table` for the finalized base table.
/// Neither function creates the per-consumer encoded tables or a signature.
pub fn derive_sap_action_base_table(pool: &[u8; 576], length: u16) -> Option<SapActionBaseTable> {
    if length == 0 {
        return None;
    }
    let mut output = Vec::with_capacity(usize::from(length));
    for index in 0..usize::from(length) {
        let selected = pool[(index + 3 * usize::from(pool[index % 576]) + 2) % 576];
        // The source stage's XOR 0x5d is undone at the next map's input.
        output.push(map_sap_action_base_byte(selected));
    }
    Some(SapActionBaseTable(output))
}

fn map_sap_action_base_byte(value: u8) -> u8 {
    const COLUMNS: [u8; 8] = [0xe3, 0x34, 0xda, 0x73, 0xb4, 0xa0, 0x4f, 0x2b];
    let mut output = 0x4a;
    for (bit, column) in COLUMNS.iter().enumerate() {
        if value & (1 << bit) != 0 {
            output ^= column;
        }
    }
    output
}

/// Finalize the signing base table with the recovered 256 sparse substitutions.
///
/// Start with the filler table. For each byte 0 through 255 in order, assemble
/// its source-basis word and mask off the filler bits. The word modulo the
/// nonzero table length selects the position replaced by the mapped byte.
/// No captured source-word array, addresses or substitution curves are used.
/// This finalization is verified against both valid factory contexts; it does
/// not build the subsequent per-consumer table encodings or recover an AES key.
pub fn derive_sap_action_substitution_base_table(
    pool: &[u8; 576],
    length: u16,
) -> Option<SapActionBaseTable> {
    let mut output = derive_sap_action_base_table(pool, length)?;
    let parameters = super::derive_sap_source_parameters_from_pool(pool);
    let (mask, basis, _) = parameters.expose();
    let (columns, origin) = basis.expose();
    for byte in 0..=255u8 {
        let mut word = origin;
        for (bit, column) in columns.iter().enumerate() {
            if byte & (1 << bit) != 0 {
                word ^= column;
            }
        }
        let index = ((word & !mask) % u32::from(length)) as usize;
        output.0[index] = map_sap_action_base_byte(byte);
    }
    Some(output)
}

/// Initialize the sixteen-by-eleven raw signing classification matrix.
///
/// Forty-four logical byte pairs feed four two-bit values each. The three
/// divisor families are recovered from exhaustive original byte decoders.
/// This is the raw initializer: later normalization, consumer selection and
/// specialized operand construction are separate. It does not return AES keys.
pub fn derive_sap_action_raw_descriptors(pool: &[u8; 576]) -> [[u8; 11]; 16] {
    let mut output = [[0u8; 11]; 16];
    for column in 0..11 {
        let divisors: [u8; 4] = if column < 4 {
            [7, 27, 47, 77]
        } else if column < 8 {
            [9, 29, 49, 79]
        } else {
            [5, 25, 45, 75]
        };
        let source = if column < 8 {
            0xe0 + 4 * column
        } else {
            0xc0 + 4 * (column - 8)
        };
        let reference = 0x30 + 4 * (column % 4);
        for group in 0..4 {
            let byte = pool[source + group] ^ pool[reference + group];
            for lane in 0..4 {
                output[4 * group + lane][column] = (byte % divisors[lane]) & 3;
            }
        }
    }
    output
}

/// Derive the normalized signing classification matrix directly from the pool.
///
/// Codes 0/1 become specialized code 10 with budget cost 3; code 2 becomes
/// specialized code 3 with cost 5; code 3 becomes generic code 32 with cost 1.
/// Each column is reduced to a budget of at most 32 by promoting entries to 32,
/// scanning rows with stride five from the pool-derived start index. The scan
/// visits all sixteen rows, so normalization always terminates.
///
/// This recovers constructor classification, not specialized operand values,
/// consumer field permutation, or the complete signing key.
pub fn derive_sap_action_descriptors(pool: &[u8; 576]) -> [[u8; 11]; 16] {
    let mut output = derive_sap_action_raw_descriptors(pool);
    let start = usize::from((pool[0xc1] ^ pool[0x31]) & 15);
    for column in 0..11 {
        let mut budget = 0u16;
        for row in &mut output {
            let (code, cost) = match row[column] {
                0 | 1 => (10, 3),
                2 => (3, 5),
                _ => (32, 1),
            };
            row[column] = code;
            budget += cost;
        }
        let mut index = start;
        while budget > 32 {
            budget -= match output[index][column] {
                3 => 4,
                10 => 2,
                _ => 0,
            };
            output[index][column] = 32;
            index = (index + 5) & 15;
        }
    }
    output
}

fn specialized_selectors_from_classes(
    source_window: &[u8; 32],
    classifications: &[u8; 16],
) -> Option<[Option<u8>; 16]> {
    const CODE_MASK: &[u8; 512] = include_bytes!("fixtures/sap_specialized_source_code_mask.bin");
    let mut output = [None; 16];
    let mut cursor = 0usize;
    for (row, &kind) in classifications.iter().enumerate() {
        let count = match kind {
            3 => 5,
            10 => 3,
            32 => 1,
            _ => return None,
        };
        let end = cursor.checked_add(count)?;
        let window = source_window.get(cursor..end)?;
        if kind != 32 {
            let mut selector = 0x66;
            for (index, &byte) in window.iter().enumerate() {
                selector ^= byte ^ CODE_MASK[32 * row + ((cursor + index) & 15)];
            }
            output[row] = Some(selector);
        }
        cursor = end;
    }
    Some(output)
}

/// Derive specialized first-stage source-word selectors from the retained pool.
///
/// The final classification column selects three-byte (code 10), five-byte
/// (code 3) or generic (code 32) processing. A cursor starts at logical pool
/// offset 416 and advances by 3, 5 or 1 respectively. Each specialized window
/// XORs immutable per-row code-mask bytes and 0x66. Generic entries return None;
/// their word operands come from `derive_sap_action_generic_word_operands`.
/// This does not recover later lookup parameters or the complete signing key.
pub fn derive_sap_action_specialized_source_selectors(
    pool: &[u8; 576],
) -> Option<[Option<u8>; 16]> {
    let classifications = derive_sap_action_descriptors(pool).map(|row| row[10]);
    specialized_selectors_from_classes(pool[416..448].try_into().ok()?, &classifications)
}

/// Derive sixteen logical first-stage word-XOR operands in descriptor-row order.
///
/// This composes normalized classifications, specialized selectors and native
/// source-word construction with the generic operand list. These words are
/// lookup parameters, not AES round-key bytes. Consumer field permutation and
/// the remaining byte-table/mask parameters are outside this function.
pub fn derive_sap_action_initial_word_operands(pool: &[u8; 576]) -> Option<[u32; 16]> {
    let selectors = derive_sap_action_specialized_source_selectors(pool)?;
    let generic = derive_sap_action_generic_word_operands(pool);
    let parameters = super::derive_sap_source_parameters_from_pool(pool);
    let (mask, basis, first_filler) = parameters.expose();
    let (columns, origin) = basis.expose();
    let fillers = super::derive_sap_source_fillers(pool, first_filler);
    let words = super::build_sap_source_words(fillers.expose(), mask, origin, columns);
    Some(std::array::from_fn(|row| match selectors[row] {
        Some(index) => words.expose()[usize::from(index)] ^ origin ^ 0x4fb4_d6a4,
        None => generic[20 + row],
    }))
}

/// Derive all 36 logical word-XOR operands in the generic signing profile.
///
/// The normalized intermediate has a sixteen-byte reference block from pool
/// offset 208, followed by nine source blocks. Each word XORs the matching
/// four-byte reference lane into a source lane and applies the consumer's
/// fixed encoding constant. All words use little-endian byte order.
///
/// This replaces the address-remasked copy and generic assembly stages. It
/// does not select an operand for a consumer, derive its other parameters,
/// implement the specialized writer cases or recover the complete AES key.
pub fn derive_sap_action_generic_word_operands(pool: &[u8; 576]) -> [u32; 36] {
    const SOURCE_BLOCKS: [usize; 9] = [544, 272, 256, 128, 288, 32, 144, 400, 560];
    std::array::from_fn(|index| {
        let lane = 4 * (index % 4);
        let source = SOURCE_BLOCKS[index / 4] + lane;
        let reference = 208 + lane;
        u32::from_le_bytes(pool[source..source + 4].try_into().unwrap())
            ^ u32::from_le_bytes(pool[reference..reference + 4].try_into().unwrap())
            ^ 0x4fb4_d6a4
    })
}

/// Derive a signing source-word selector from a five-byte logical pool window.
///
/// The window's starting index must come from the signing-time control producer;
/// this function does not select it. The cyclic table is an immutable code
/// constant. Out-of-bounds windows are rejected before reading pool bytes.
pub fn derive_sap_action_source_selector(pool: &[u8; 576], window_start: usize) -> Option<u8> {
    const WINDOW_BASIS: [u8; 16] = [
        0x62, 0xdd, 0x5b, 0x7b, 0x83, 0x52, 0x94, 0x61, 0x7f, 0x10, 0x93, 0x66, 0x01, 0x76, 0xa9,
        0x32,
    ];
    let end = window_start.checked_add(5)?;
    let window = pool.get(window_start..end)?;
    let mut selector = 0x66;
    for (offset, value) in window.iter().enumerate() {
        selector ^= value ^ WINDOW_BASIS[(window_start + offset) & 15];
    }
    Some(selector)
}

/// Derive the first observed consumer profile's second-table XOR and mask.
///
/// `source_words`, `origin` and `filler_mask` must belong to the same source
/// constructor. `source_index` is the logical selector produced for the signing
/// operation; recovering that selector is separate. The mask removes filler
/// bits before the subsequent modular table lookup. This does not derive a key
/// or create a complete block transform.
pub fn derive_sap_action_second_word_operands(
    source_words: &[u32; 256],
    origin: u32,
    filler_mask: u32,
    source_index: u8,
) -> (u32, u32) {
    (
        source_words[usize::from(source_index)] ^ origin ^ 0x4fb4d6a4,
        !filler_mask,
    )
}

/// Derive the two scalar byte-encoding operands from a logical retained pool.
///
/// Counters and offsets must come from the matching table producer. Their
/// upstream selection is separate; this function supplies no captured defaults.
/// Numerators wrap in the original 32-bit domain before reduction modulo 576.
/// These operands belong to a storage-encoding layer, not an identified key.
pub fn derive_sap_action_byte_encoding_operands(
    pool: &[u8; 576],
    xor_counter: u32,
    xor_offset: u32,
    add_counter: u32,
    add_offset: u32,
) -> (u8, u8) {
    let xor_index = xor_counter.wrapping_mul(19).wrapping_add(xor_offset) % 576;
    let add_index = add_counter.wrapping_mul(9).wrapping_add(add_offset) % 576;
    (pool[xor_index as usize] ^ 0xad, pool[add_index as usize])
}

/// Derive the initial sixteen byte-XOR and byte-add operands in storage order.
///
/// This closes the constructor's counter/offset selection for the initial
/// byte-encoding parameter arrays. It executes no captured counter state and
/// reads only logical retained pool bytes. Consumer mapping and per-consumer
/// lookup-table production remain separate.
pub fn derive_sap_action_initial_byte_encoding_operands(pool: &[u8; 576]) -> ([u8; 16], [u8; 16]) {
    let mut xor = [0; 16];
    let mut add = [0; 16];
    for index in 0..16 {
        let lane = index / 4;
        let group = index % 4;
        let xor_index = 19 * (7 - lane) + 88 + 6 * (group ^ 1);
        let add_index = (9 * ((lane + 2) & 3) + 637 - 11 * group) % 576;
        xor[index] = pool[xor_index] ^ 0xad;
        add[index] = pool[add_index];
    }
    (xor, add)
}

/// Encode one consumer byte table from explicit matching logical parameters.
///
/// The source is the finalized base table. `input_xor` and `mapping` belong to
/// the selected consumer profile; producing them is separate. The scalar XOR
/// and addition operands are the same logical values used by `SapActionByteLookup`.
/// This routine needs no original addresses or runtime state.
pub fn encode_sap_action_consumer_table(
    source: &[u8],
    input_xor: u8,
    byte_xor: u8,
    byte_add: u8,
    mapping: &[u8; 256],
) -> Vec<u8> {
    source
        .iter()
        .enumerate()
        .map(|(index, &value)| {
            let positional =
                ((index as u8 ^ 0x2d).wrapping_add(0x80) ^ byte_xor).wrapping_add(byte_add);
            positional ^ mapping[usize::from(value ^ input_xor)] ^ 0x0f
        })
        .collect()
}

/// Parameters of one recovered action-signature byte lookup.
///
/// All parameters and the logical table must come from the matching producer.
/// This primitive does not recover those producers or identify the full cipher.
/// Its output retains the representation consumed by the surrounding transform.
#[derive(Clone)]
pub struct SapActionByteLookup {
    word_xor: u32,
    word_mask: u32,
    divisor: u16,
    byte_xor: u8,
    byte_add: u8,
    table: Vec<u8>,
}

impl std::fmt::Debug for SapActionByteLookup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SapActionByteLookup { <redacted> }")
    }
}

impl SapActionByteLookup {
    /// Reject a zero divisor or an incomplete logical table. Only the first
    /// `divisor` bytes can be selected and are retained.
    pub fn new(
        word_xor: u32,
        word_mask: u32,
        divisor: u16,
        byte_xor: u8,
        byte_add: u8,
        table: &[u8],
    ) -> Option<Self> {
        if divisor == 0 || table.len() < usize::from(divisor) {
            return None;
        }
        Some(Self {
            word_xor,
            word_mask,
            divisor,
            byte_xor,
            byte_add,
            table: table[..usize::from(divisor)].to_vec(),
        })
    }

    /// Transform a word already selected from the matching signing word table.
    pub fn apply(&self, table_word: u32) -> u8 {
        let index = ((table_word ^ self.word_xor) & self.word_mask) % u32::from(self.divisor);
        let positional =
            (((index as u8 ^ 0x2d).wrapping_add(0x80)) ^ self.byte_xor).wrapping_add(self.byte_add);
        positional ^ self.table[index as usize] ^ 0x34
    }
}

/// Build the 256-byte component emitted by the observed empty-cache branch.
///
/// The original creator cycles three code literals, AB CD EF, rather than
/// performing an RSA operation. This does not replace an existing cached
/// component or assign a cryptographic meaning to this fallback.
pub fn build_sap_action_fallback_component256() -> [u8; 256] {
    std::array::from_fn(|index| [0xab, 0xcd, 0xef][index % 3])
}

/// Produce logical signature metadata from the initial retained record.
///
/// Undo the retained `23*x + 0x62` storage encoding for all 29 bytes. Encrypt
/// its first sixteen logical bytes using AES-128; preserve the final thirteen
/// decoded bytes. The metadata key is the third logical setup-response field
/// in the verified route. It is separate from the action-tag signing key.
pub fn derive_sap_action_metadata_record(
    retained_record: &[u8; 29],
    metadata_key: &[u8; 16],
) -> [u8; 29] {
    use aes::cipher::{BlockCipherEncrypt, KeyInit};
    let mut output = retained_record.map(|byte| byte.wrapping_mul(167).wrapping_add(18));
    let cipher = aes::Aes128::new_from_slice(metadata_key).expect("AES-128 key");
    cipher.encrypt_block((&mut output[..16]).try_into().expect("complete AES block"));
    output
}

/// Serialize the observed 29-byte metadata component with its BE32 length.
/// Metadata production and its first-sixteen-byte storage decoding are separate.
pub fn encode_sap_action_metadata_component(record: &[u8; 29]) -> [u8; 33] {
    let mut output = [0; 33];
    output[..4].copy_from_slice(&29u32.to_be_bytes());
    output[4..].copy_from_slice(record);
    output
}

/// Serialize the observed kind-3 signature payload and align it with zero bytes.
///
/// The fixed scalar 66 is preserved without assigning it a guessed role. The
/// two explicit components and retained ticket must belong to the same signing
/// session. Already aligned input receives no additional block. The kind-4
/// branch is outside this recovered profile.
pub fn encode_sap_action_payload_v3(
    component256: &[u8; 256],
    component33: &[u8; 33],
    ticket: &super::SapSetupTicket,
) -> Option<Vec<u8>> {
    let ticket = ticket.as_bytes();
    let ticket_length = u32::try_from(ticket.len()).ok()?;
    let unpadded = 302usize.checked_add(ticket.len())?;
    let length = unpadded.checked_add((16 - unpadded % 16) % 16)?;
    let mut output = Vec::with_capacity(length);
    output.push(3);
    output.extend_from_slice(&66u32.to_be_bytes());
    output.extend_from_slice(&256u32.to_be_bytes());
    output.extend_from_slice(component256);
    output.extend_from_slice(component33);
    output.extend_from_slice(&ticket_length.to_be_bytes());
    output.extend_from_slice(ticket);
    output.resize(length, 0);
    Some(output)
}

/// Assemble the complete observed kind-3 signature using the empty-cache route.
///
/// This composes the code-literal fallback component, metadata framing, payload
/// zero alignment, SHA-1/two-AES-block tag, and type-2 outer envelope. The key,
/// initial nonce, logical metadata and ticket are explicit matching-session
/// inputs. This does not derive them from a fresh account or establish service
/// acceptance for a newly provisioned session.
pub fn build_sap_action_fallback_signature_v3(
    message: &[u8],
    initial: &[u8; 16],
    key: &[u8; 16],
    metadata_record: &[u8; 29],
    ticket: &super::SapSetupTicket,
) -> Option<Vec<u8>> {
    let component256 = build_sap_action_fallback_component256();
    let component33 = encode_sap_action_metadata_component(metadata_record);
    let payload = encode_sap_action_payload_v3(&component256, &component33, ticket)?;
    let tag = compute_sap_action_signature_tag(&payload, message, initial, key);
    let mut prefix = [0; 32];
    prefix[..16].copy_from_slice(initial);
    prefix[16..].copy_from_slice(&tag);
    encode_sap_action_signature_envelope(&prefix, &payload)
}

/// Serialize the observed type-2 action-signature envelope.
///
/// The prefix is an opaque thirty-two-byte value and the payload must already
/// be produced for the matching signing operation. Their cryptographic roles
/// are not assigned by this framing helper. This does not sign a message or
/// establish server acceptance. Lengths above the BE32 domain are rejected.
pub fn encode_sap_action_signature_envelope(prefix: &[u8; 32], payload: &[u8]) -> Option<Vec<u8>> {
    let length = u32::try_from(payload.len()).ok()?;
    let capacity = payload.len().checked_add(37)?;
    let mut output = Vec::with_capacity(capacity);
    output.push(2);
    output.extend_from_slice(prefix);
    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(payload);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn consumer_table_encoder_matches_complete_original_loops_and_lookup_cancellation() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_consumer_table_loop_fresh_vectors.json"
        ))
        .unwrap();
        let mapping = include_bytes!("fixtures/sap_consumer_byte_map_profile0.bin");
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let source = bytes("source");
            let input_xor = case["input_xor"].as_u64().unwrap() as u8 ^ 0x12;
            let byte_xor = case["byte_xor"].as_u64().unwrap() as u8 ^ 0xe3;
            let byte_add = case["byte_add"].as_u64().unwrap() as u8;
            let table =
                encode_sap_action_consumer_table(&source, input_xor, byte_xor, byte_add, mapping);
            assert_eq!(table, bytes("table"));
            let lookup = SapActionByteLookup::new(
                0,
                u32::MAX,
                u16::try_from(source.len()).unwrap(),
                byte_xor,
                byte_add,
                &table,
            )
            .unwrap();
            for (index, &value) in source.iter().enumerate() {
                assert_eq!(
                    lookup.apply(index as u32),
                    mapping[usize::from(value ^ input_xor)] ^ 0x3b
                );
            }
        }
    }

    #[test]
    fn initial_byte_operands_match_complete_original_sixteen_iteration_loops() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_initial_byte_parameters_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let actual = derive_sap_action_initial_byte_encoding_operands(
                &bytes("pool").try_into().unwrap(),
            );
            assert_eq!(actual.0.as_slice(), bytes("byte_xor"));
            assert_eq!(actual.1.as_slice(), bytes("byte_add"));
        }
    }

    #[test]
    fn specialized_selectors_match_all_row_forms_and_captured_profile_fresh_windows() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_specialized_all_row_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let row = case["row"].as_u64().unwrap() as usize;
            let kind = case["kind"].as_u64().unwrap() as u8;
            let mut kinds = [32; 16];
            kinds[row] = kind;
            let window: Vec<u8> = case["source_window"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let actual =
                specialized_selectors_from_classes(&window.try_into().unwrap(), &kinds).unwrap();
            assert_eq!(actual[row], Some(case["selector"].as_u64().unwrap() as u8));
            assert_eq!(actual.iter().flatten().count(), 1);
        }
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_specialized_source_window_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let array = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let actual = specialized_selectors_from_classes(
                &array("source_window").try_into().unwrap(),
                &array("classifications").try_into().unwrap(),
            )
            .unwrap();
            assert_eq!(
                actual.iter().flatten().count(),
                case["selectors"].as_array().unwrap().len()
            );
            for value in case["selectors"].as_array().unwrap() {
                assert_eq!(
                    actual[value["row"].as_u64().unwrap() as usize],
                    Some(value["selector"].as_u64().unwrap() as u8)
                );
            }
        }
        assert!(specialized_selectors_from_classes(&[0; 32], &[3; 16]).is_none());
        assert!(specialized_selectors_from_classes(&[0; 32], &[255; 16]).is_none());
    }

    #[test]
    fn normalized_descriptors_match_complete_fresh_original_constructor_passes() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_normalized_descriptors_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let expected: Vec<Vec<u8>> = case["normalized_descriptors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    row.as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_u64().unwrap() as u8)
                        .collect()
                })
                .collect();
            let actual = derive_sap_action_descriptors(&pool.try_into().unwrap());
            for row in 0..16 {
                assert_eq!(actual[row].as_slice(), expected[row]);
            }
            for column in 0..11 {
                let cost: u16 = actual
                    .iter()
                    .map(|row| match row[column] {
                        3 => 5,
                        10 => 3,
                        32 => 1,
                        _ => panic!("invalid classification code"),
                    })
                    .sum();
                assert!(cost <= 32);
            }
        }
    }

    #[test]
    fn raw_descriptor_matrix_matches_original_initializers_and_all_byte_decoders() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_raw_descriptors_fresh_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let expected: Vec<Vec<u8>> = case["raw_descriptors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|row| {
                    row.as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_u64().unwrap() as u8)
                        .collect()
                })
                .collect();
            let actual = derive_sap_action_raw_descriptors(&pool.try_into().unwrap());
            for row in 0..16 {
                assert_eq!(actual[row].as_slice(), expected[row]);
            }
        }
        let oracles = include_bytes!("fixtures/sap_descriptor_byte_decoder_oracles.bin");
        for value in 0..=255u8 {
            let mut pool = [0u8; 576];
            pool[0xe0..0x100].fill(value);
            pool[0xc0..0xcc].fill(value);
            let actual = derive_sap_action_raw_descriptors(&pool);
            for column in 0..11 {
                let class = if column < 4 {
                    0
                } else if column < 8 {
                    1
                } else {
                    2
                };
                for row in 0..16 {
                    assert_eq!(
                        actual[row][column],
                        oracles[class * 1024 + usize::from(value) * 4 + row % 4]
                    );
                }
            }
        }
    }

    #[test]
    fn generic_pool_words_match_original_copy_and_word_assembly_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_generic_word_pool_original_vectors.json"
        ))
        .unwrap();
        for case in cases.as_array().unwrap() {
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let expected: Vec<u32> = case["logical_operands"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(
                derive_sap_action_generic_word_operands(&pool.try_into().unwrap()).as_slice(),
                expected
            );
        }
    }

    #[test]
    fn complete_metadata_matches_fresh_original_aes_and_tail_processing() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/sap_metadata_aes_fresh_vectors.json"))
                .unwrap();
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect()
            };
            let result = derive_sap_action_metadata_record(
                &bytes("retained_record").try_into().unwrap(),
                &bytes("metadata_key").try_into().unwrap(),
            );
            assert_eq!(result.as_slice(), bytes("logical_metadata"));
        }
    }

    #[test]
    fn payload_v3_matches_32_fresh_original_serializations_and_alignment_boundaries() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_payload_v3_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let ticket = super::super::SapSetupTicket::from_bytes(&bytes("ticket")).unwrap();
            assert_eq!(
                encode_sap_action_payload_v3(
                    bytes("blob256").as_slice().try_into().unwrap(),
                    bytes("blob33").as_slice().try_into().unwrap(),
                    &ticket
                ),
                Some(bytes("payload"))
            );
        }
    }

    #[test]
    fn inverse_curves_recover_four_independent_synthetic_keys_and_reject_invalid_profiles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_inverse_curve_key_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 4);
        for case in cases.as_array().unwrap() {
            let bytes = |value: &serde_json::Value| -> Vec<u8> {
                value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let curves: [[u8; 256]; 16] = case["curves"]
                .as_array()
                .unwrap()
                .iter()
                .map(|curve| bytes(curve).try_into().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let positions: [u8; 16] = bytes(&case["input_positions"]).try_into().unwrap();
            let expected: [u8; 16] = bytes(&case["key"]).try_into().unwrap();
            assert_eq!(
                recover_sap_action_key_from_initial_curves(&curves, &positions),
                Some(expected)
            );
            let mut invalid_positions = positions;
            invalid_positions[0] = invalid_positions[1];
            assert_eq!(
                recover_sap_action_key_from_initial_curves(&curves, &invalid_positions),
                None
            );
            invalid_positions[0] = 16;
            assert_eq!(
                recover_sap_action_key_from_initial_curves(&curves, &invalid_positions),
                None
            );
            let mut broken = curves;
            broken[0][7] ^= 1;
            assert_eq!(
                recover_sap_action_key_from_initial_curves(&broken, &positions),
                None
            );
        }
        assert_eq!(
            recover_sap_action_key_from_initial_curves(
                &[[0; 256]; 16],
                &std::array::from_fn(|i| i as u8)
            ),
            None
        );
    }

    #[test]
    fn full_block_matches_32_independent_synthetic_crypto_reference_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_standard_block_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let block = |name: &str| -> [u8; 16] {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            };
            assert_eq!(
                transform_sap_action_block(&block("input"), &block("key")),
                block("output")
            );
        }
    }

    #[test]
    fn two_block_tag_matches_32_independent_synthetic_crypto_reference_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_two_block_tag_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            assert_eq!(
                compute_sap_action_signature_tag(
                    &bytes("payload"),
                    &bytes("message"),
                    bytes("initial").as_slice().try_into().unwrap(),
                    bytes("key").as_slice().try_into().unwrap()
                )
                .as_slice(),
                bytes("tag")
            );
        }
    }

    #[test]
    fn source_selector_matches_64_fresh_complete_original_producer_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_source_selector_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 64);
        for case in cases.as_array().unwrap() {
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(
                derive_sap_action_source_selector(
                    pool.as_slice().try_into().unwrap(),
                    usize::try_from(case["window_start"].as_u64().unwrap()).unwrap()
                ),
                Some(u8::try_from(case["source_index"].as_u64().unwrap()).unwrap())
            );
        }
        for invalid in [572, 576, usize::MAX] {
            assert_eq!(derive_sap_action_source_selector(&[0; 576], invalid), None);
        }
    }

    #[test]
    fn byte_encoding_operands_match_32_fresh_original_producer_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_byte_encoding_operands_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 32);
        for case in cases.as_array().unwrap() {
            let word = |name: &str| u32::try_from(case[name].as_u64().unwrap()).unwrap();
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(
                derive_sap_action_byte_encoding_operands(
                    pool.as_slice().try_into().unwrap(),
                    word("xor_counter"),
                    word("xor_offset"),
                    word("add_counter"),
                    word("add_offset")
                ),
                (
                    u8::try_from(word("byte_xor")).unwrap(),
                    u8::try_from(word("byte_add")).unwrap()
                )
            );
        }
    }

    #[test]
    fn second_word_operands_match_64_fresh_original_producer_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_second_word_operands_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 64);
        for case in cases.as_array().unwrap() {
            let word = |name: &str| u32::try_from(case[name].as_u64().unwrap()).unwrap();
            let source: Vec<u32> = case["source_words"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u32::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(
                derive_sap_action_second_word_operands(
                    source.as_slice().try_into().unwrap(),
                    word("origin"),
                    word("source_mask"),
                    u8::try_from(word("index")).unwrap()
                ),
                (word("word_xor"), word("word_mask"))
            );
        }
    }

    #[test]
    fn table_length_matches_16_fresh_original_producer_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_table_length_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 16);
        for case in cases.as_array().unwrap() {
            let pool: Vec<u8> = case["pool"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            assert_eq!(
                u64::from(derive_sap_action_base_table_length(
                    pool.as_slice().try_into().unwrap()
                )),
                case["length"].as_u64().unwrap()
            );
        }
    }

    #[test]
    fn base_table_matches_composed_original_source_and_complete_byte_map_oracles() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_base_table_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 4);
        for case in cases.as_array().unwrap() {
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let pool: [u8; 576] = bytes("pool").try_into().unwrap();
            let expected = bytes("base_table");
            let table = derive_sap_action_base_table(&pool, 2841).unwrap();
            assert_eq!(table.expose(), expected);
            assert_eq!(format!("{table:?}"), "SapActionBaseTable { <redacted> }");
            for length in [1, 17, 255, 576] {
                assert_eq!(
                    derive_sap_action_base_table(&pool, length)
                        .unwrap()
                        .expose(),
                    &expected[..usize::from(length)]
                );
            }
        }
        assert!(derive_sap_action_base_table(&[0; 576], 0).is_none());
    }

    #[test]
    fn byte_lookup_matches_64_fresh_original_instruction_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_byte_lookup_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 64);
        for case in cases.as_array().unwrap() {
            let number = |key: &str| case[key].as_u64().unwrap();
            let table: Vec<u8> = case["table"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect();
            let lookup = SapActionByteLookup::new(
                u32::try_from(number("word_xor")).unwrap(),
                u32::try_from(number("word_mask")).unwrap(),
                u16::try_from(number("divisor")).unwrap(),
                u8::try_from(number("byte_xor")).unwrap(),
                u8::try_from(number("byte_add")).unwrap(),
                &table,
            )
            .unwrap();
            assert_eq!(
                lookup.apply(u32::try_from(number("word")).unwrap()),
                u8::try_from(number("output")).unwrap()
            );
            assert_eq!(format!("{lookup:?}"), "SapActionByteLookup { <redacted> }");
        }
        assert!(SapActionByteLookup::new(0, 0, 0, 0, 0, &[]).is_none());
        assert!(SapActionByteLookup::new(0, 0, 2, 0, 0, &[0]).is_none());
    }

    #[test]
    fn digest_preparation_matches_fresh_original_sha1_compression_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_digest_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        fn bytes(v: &serde_json::Value) -> Vec<u8> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect()
        }
        for case in cases.as_array().unwrap() {
            assert_eq!(
                prepare_sap_action_signature_digest(
                    &bytes(&case["payload"]),
                    &bytes(&case["message"])
                )
                .as_slice(),
                bytes(&case["prepared_digest"])
            );
        }
    }

    #[test]
    fn matches_fresh_original_serializer_cases_including_binary_boundaries() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_action_envelope_fresh_vectors.json"
        ))
        .unwrap();
        assert_eq!(cases.as_array().unwrap().len(), 8);
        fn bytes(v: &serde_json::Value) -> Vec<u8> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                .collect()
        }
        for case in cases.as_array().unwrap() {
            assert_eq!(
                encode_sap_action_signature_envelope(
                    bytes(&case["prefix"]).as_slice().try_into().unwrap(),
                    &bytes(&case["payload"])
                ),
                Some(bytes(&case["envelope"]))
            );
        }
    }
}
