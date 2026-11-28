//! Explicit-input operations for the observed native AAC account disk record.
//!
//! Key derivation uses explicit logical hardware and header inputs. Disk
//! envelope parsing/authentication, subscription-key import and track licensing
//! remain separate. Payload decryption requires explicit IV and byte bounds.

use super::Error;

const PREPARATION_BYTE_MAPS: &[u8; 512] = include_bytes!("data/native_aac_seed_init_maps.bin");
const WORD_FEEDBACK_MAPS: &[u8; 512] = include_bytes!("data/native_aac_word_feedback_maps.bin");
const REMAINING_FEEDBACK_MAPS: &[u8; 768] =
    include_bytes!("data/native_aac_remaining_feedback_maps.bin");
const PIVOT_MAPS: &[u8; 2560] = include_bytes!("data/native_aac_pivot_maps.bin");

/// The byte spans observed in the saved account file used by this SDK build.
/// This only checks framing and does not authenticate the envelope or choose
/// among multiple account records.
pub struct ObservedAccountDisk<'a> {
    pub header_salt: &'a [u8; 15],
    pub encrypted_payload: &'a [u8],
    pub trailing_data: &'a [u8],
}

pub fn parse_observed_account_disk(bytes: &[u8]) -> Result<ObservedAccountDisk<'_>, Error> {
    if bytes.len() != 1464 {
        return Err(Error::InvalidLength("native AAC account disk"));
    }
    let header_salt = bytes[4..19]
        .try_into()
        .expect("fixed account disk salt bounds");
    let encrypted_payload = &bytes[19..1443];
    debug_assert_eq!(encrypted_payload.len() % 16, 0);
    Ok(ObservedAccountDisk {
        header_salt,
        encrypted_payload,
        trailing_data: &bytes[1443..],
    })
}

/// Decoded fields from the observed saved-account profile. The fields are
/// preparation inputs; neither is asserted to be a content key.
#[derive(Clone, PartialEq, Eq)]
pub struct ObservedAccountMaterial {
    pub retained_record: [u8; 384],
    pub preparation_parameter: [u8; 16],
}

/// Recover the two observed preparation inputs from a saved account file.
///
/// The common record MAC is verified before decryption. Record selection is
/// established only for the exact observed profile, so other layouts are rejected.
/// Requires the client feature for device-identity derivation. Protocol-only
/// callers can supply logical hardware bytes to `derive_disk_key` directly.
#[cfg(feature = "client")]
pub fn load_observed_account_material(
    device_identity: &[u8; 16],
    disk: &[u8],
    sdk_iv: &[u8; 16],
) -> Result<ObservedAccountMaterial, Error> {
    parse_observed_account_disk(disk)?;
    if sdk_iv != &super::native_subscription_response::ACCOUNT_RECORD_IV {
        return Err(Error::InvalidMaterialProfile("native account record IV"));
    }
    let hardware = crate::client::derive_device_guid_field1(device_identity);
    let payload = super::native_subscription_response::open_account_record(&hardware, disk)?;

    let mut retained_record: [u8; 384] = payload[184..568]
        .try_into()
        .expect("observed payload retained bounds");
    decode_retained_record_in_place(&mut retained_record);
    let mut preparation_parameter: [u8; 16] = payload[143..159]
        .try_into()
        .expect("observed payload parameter bounds");
    decode_record_parameter_in_place(&mut preparation_parameter);
    Ok(ObservedAccountMaterial {
        retained_record,
        preparation_parameter,
    })
}

/// Mix the logical 319-byte working span used to construct disk-key material.
///
/// The four passes operate in place. Subtractions wrap in 32 bits before the
/// remainder; ordinary subtraction modulo 319 changes early source indices.
/// This operation alone does not derive a disk key or acquire account state.
pub fn mix_disk_material_in_place(material: &mut [u8; 319]) {
    for iteration in 0..1276u32 {
        let destination = (iteration % 319) as usize;
        let a = material[(iteration.wrapping_sub(13) % 319) as usize].rotate_left(3);
        let b = material[(iteration.wrapping_sub(57) % 319) as usize].rotate_right(3);
        let c = material[(iteration.wrapping_sub(155) % 319) as usize].rotate_right(1);
        material[destination] = (material[destination] ^ a).wrapping_add(b).wrapping_sub(c);
    }
}

/// Finish the logical 16-byte prefix after the account-material XOR folds.
///
/// This is a linear byte mixer, not the AES operation or a complete derivation.
/// Supply logical bytes after the preceding construction and folding stages.
pub fn finish_disk_prefix_in_place(prefix: &mut [u8; 16]) {
    for iteration in 0..256 {
        let i = iteration % 16;
        prefix[i] ^= prefix[(i + 9) % 16].rotate_left(1)
            ^ prefix[(i + 11) % 16].rotate_right(2)
            ^ prefix[(i + 15) % 16].rotate_right(3);
    }
}

/// Derive the account disk AES key from the logical MD5 message digest.
///
/// Uses the mode-8 constants of CoreFP build cc75fb416f3f. The constants were
/// recovered from the SDK algorithm and checked against original producer and
/// consumer executions with public inputs in fresh synthetic address layouts.
/// No account key, runtime address, encoded buffer or snapshot is an input.
/// This does not authenticate the disk record or derive a track content key.
pub fn derive_disk_key_from_digest(digest: &[u8; 16]) -> [u8; 16] {
    const SDK_DERIVATION_KEY: [u8; 16] = [
        73, 188, 213, 176, 57, 38, 99, 77, 107, 150, 59, 14, 91, 97, 188, 60,
    ];
    const SDK_DIGEST_XOR: [u8; 16] = [
        56, 174, 211, 30, 17, 248, 101, 239, 115, 62, 74, 237, 68, 45, 238, 28,
    ];
    let material = std::array::from_fn(|i| digest[i] ^ SDK_DIGEST_XOR[i]);
    derive_disk_key_from_material(&SDK_DERIVATION_KEY, &material)
}

/// Derive the account disk AES key from logical hardware and header inputs.
///
/// `header_salt` is bytes 4..19 of the corresponding account disk. The caller
/// binds the hardware field to that account's retained device identity. This
/// computes the message, MD5 and mode-8 AES operation; envelope validation,
/// payload selection, license import and content-key construction are separate.
pub fn derive_disk_key(hardware: &[u8; 18], header_salt: &[u8; 15]) -> [u8; 16] {
    let message = super::native_aac_material::build_disk_material_message(hardware, header_salt);
    let digest = crate::digest::md5_255(&message).expect("fixed 255-byte message");
    derive_disk_key_from_digest(&digest)
}

/// Apply the recovered account disk-key operation to logical material.
///
/// This is one AES-128 encryption block. Both arguments must already be logical
/// bytes: this does not unwrap an encoded native key buffer or acquire account
/// state. Recovering the derivation key and material belongs to the caller.
pub fn derive_disk_key_from_material(derivation_key: &[u8; 16], material: &[u8; 16]) -> [u8; 16] {
    use aes::cipher::{BlockCipherEncrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(derivation_key).expect("AES-128 key");
    let mut block = (*material).into();
    cipher.encrypt_block(&mut block);
    block.into()
}

/// Decrypt a complete block-aligned account payload using AES-128-CBC.
///
/// Unlike sample decryption, partial tails are rejected. No padding is removed:
/// the observed account payload is a binary record, not PKCS#7-padded text.
/// Successful decryption does not imply that the disk envelope is authentic.
pub fn decrypt_disk_payload_in_place(
    key: &[u8; 16],
    iv: &[u8; 16],
    payload: &mut [u8],
) -> Result<(), Error> {
    if payload.is_empty() || payload.len() % 16 != 0 {
        return Err(Error::InvalidLength("native AAC account payload"));
    }
    use aes::cipher::KeyInit;
    let cipher = aes::Aes128::new_from_slice(key).expect("AES-128 key");
    super::crypto::decrypt_sample_in_place(&cipher, iv, payload);
    Ok(())
}

/// Convert a selected 384-byte decrypted disk span into logical retained bytes.
///
/// The byte at position `i` decodes as `(byte - i) / (2*i + 1)` in integers
/// modulo 256. The odd divisor is always invertible. Positions wrap after 256;
/// no virtual address or process mask is part of this logical operation.
///
/// This does not identify the retained material as an unencoded key or validate
/// its contents. It must not be applied to encrypted or address-masked bytes.
pub fn decode_retained_record_in_place(record: &mut [u8; 384]) {
    decode_position_span(record);
}

/// Decode the selected account record's 16-byte preparation parameter.
///
/// This is the logical parameter before the SDK's uniform byte representation.
/// Supply the selected decrypted field, with its own position counter starting
/// at zero. Locating the correct record and authenticating disk framing remain
/// the caller's responsibility. No cryptographic key role is inferred here.
pub fn decode_record_parameter_in_place(parameter: &mut [u8; 16]) {
    decode_position_span(parameter);
}

/// Construct the observed logical preparation buffer from explicit inputs.
///
/// `words` contain the source descriptor's two decoded 64-bit words. `source`
/// contains its selected byte span. Descriptor selection/validation and the
/// subsequent seed-mixing schedule remain the caller's responsibility.
pub fn build_preparation_working_buffer(
    words: &[u64; 2],
    source: &[u8],
) -> Result<[u8; 128], Error> {
    let mut working = std::array::from_fn(|i| {
        ((i as u8).wrapping_mul(107) ^ 0xeb).wrapping_add((i as u8) & 0x85)
    });
    mix_preparation_working_buffer_in_place(&mut working, words, source)?;
    Ok(working)
}

/// Apply the observed word mixing and cyclic source XOR to a logical buffer.
///
/// `words` are the two logical 64-bit words from the source descriptor after
/// its SDK XOR encoding is removed. The caller supplies the initial buffer
/// and source bytes. This does not generate them or derive a content key.
pub fn mix_preparation_working_buffer_in_place(
    working: &mut [u8; 128],
    words: &[u64; 2],
    source: &[u8],
) -> Result<(), Error> {
    if source.is_empty() {
        return Err(Error::InvalidLength("native AAC preparation source"));
    }
    for (i, byte) in working.iter_mut().enumerate() {
        let shift = i / 4;
        if i % 4 == 1 {
            *byte ^= (words[1] >> shift) as u8;
        }
        match i % 3 {
            1 => *byte ^= (words[0] >> shift) as u8,
            2 => *byte = byte.wrapping_add(47),
            _ => {}
        }
        *byte ^= source[i % source.len()];
    }
    Ok(())
}

/// Initialize a logical preparation seed from two explicit logical byte spans.
///
/// The substitutions are fixed SDK read-only data, recovered independently of
/// account memory and runtime addresses. `working_prefix` is the first sixteen
/// logical bytes of the preceding 128-byte working buffer. Constructing that
/// buffer, updating this seed and completing key expansion remain separate.
pub fn initialize_preparation_seed(parameter: &[u8; 16], working_prefix: &[u8; 16]) -> [u8; 16] {
    std::array::from_fn(|i| {
        PREPARATION_BYTE_MAPS[parameter[i] as usize]
            ^ PREPARATION_BYTE_MAPS[256 + working_prefix[i] as usize]
            ^ 0x20
    })
}

/// Generate the logical 20-by-19 table used by the preparation mixer.
///
/// This is the initial table, before the later word and seed updates. Supply
/// the logical account parameter and the constructed 128-byte working buffer.
/// Table cells are returned in row-major order without SDK word encoding.
pub fn initialize_preparation_table(parameter: &[u8; 16], working: &[u8; 128]) -> [[u32; 19]; 20] {
    initialize_preparation_state(parameter, working).table
}

/// Logical outputs after the initial table and first complete word pass.
/// This is intermediate preparation material, not a content-key context.
pub struct PreparationWordPass {
    pub table: [[u32; 19]; 20],
    pub seed: [u8; 16],
    /// Parameter, working, auxiliary and feedback states, respectively.
    pub index_states: [u16; 4],
}

fn initialize_preparation_state(parameter: &[u8; 16], working: &[u8; 128]) -> PreparationWordPass {
    let mut table = [[0u32; 19]; 20];
    let mut parameter_state = 0xf1a6u16;
    let mut secondary_parameter_state = 0xceb0u16;
    let mut working_state = 0xd61fu16;
    let mut secondary_working_state = 0xabe3u16;
    for column in 0..19 {
        for row in 0..20 {
            let mut word = u32::from_le_bytes([
                parameter[(parameter_state & 15) as usize],
                working[(working_state.wrapping_add(5) & 127) as usize],
                parameter[(secondary_parameter_state.wrapping_add(4) & 15) as usize],
                working[((secondary_working_state & 127) ^ 20) as usize],
            ]);
            if row >= 2 && column >= 2 {
                word = word
                    .wrapping_add(table[row - 1][column - 1].rotate_right(15))
                    .wrapping_add(0x0e2fe5d9);
            }
            table[row][column] = word;
            parameter_state = parameter_state
                .wrapping_add(0x5c96u16.wrapping_mul(word as u16))
                .wrapping_add(0x5d84u16.wrapping_mul(
                    working[(secondary_parameter_state.wrapping_add(0x73) & 127) as usize] as u16,
                ))
                .wrapping_add(0xe8d4);
            working_state =
                working_state
                    .wrapping_add(0x0c00u16.wrapping_mul(word as u16))
                    .wrapping_add(0x95d9u16.wrapping_mul(
                        parameter[((secondary_working_state ^ 14) & 15) as usize] as u16,
                    ))
                    .wrapping_add(0xf194);
            secondary_parameter_state = secondary_parameter_state.wrapping_add(0x235f);
            secondary_working_state ^= 0xf1fa;
        }
    }
    PreparationWordPass {
        table,
        seed: initialize_preparation_seed(parameter, working[..16].try_into().unwrap()),
        index_states: [
            parameter_state,
            working_state,
            secondary_parameter_state,
            secondary_working_state,
        ],
    }
}

/// Generate the initial table and execute its first 380-word mixing pass.
///
/// Both inputs are logical bytes. This includes the conditional seed additions
/// and generates every selected index internally. Later mixing stages and
/// account/keybag validation remain separate.
pub fn run_preparation_word_pass(parameter: &[u8; 16], working: &[u8; 128]) -> PreparationWordPass {
    let mut result = initialize_preparation_state(parameter, working);
    let [mut d, mut e, mut a, mut b] = result.index_states;
    for column in 0..19 {
        for row in 0..20 {
            let selected_row = ((d ^ row as u16) % 20) as usize;
            let selected_column = ((e.wrapping_sub(0x25fb) as u32 + column as u32) % 19) as usize;
            let word = transform_preparation_table_word(
                result.table[row][column],
                result.table[selected_row][selected_column],
                parameter[(a.wrapping_add(4) & 15) as usize],
            );
            result.table[row][column] = word;
            (d, e) = update_preparation_word_index_states(d, e, b, word, parameter, working);
            (a, b) = update_preparation_remaining_states(
                a,
                b,
                row as u16,
                column as u16,
                d,
                e,
                word,
                &mut result.seed,
            );
        }
    }
    result.index_states = [d, e, a, b];
    result
}

/// Construct the logical intermediate preparation seed from logical inputs.
///
/// This composes table generation, all pivot paths and the following seed
/// stage. The seed is an intermediate value; complete account/keybag handling
/// and conversion to the effective AES key remain separate.
pub fn derive_preparation_seed(
    parameter: &[u8; 16],
    working: &[u8; 128],
) -> Result<[u8; 16], Error> {
    let mut result = run_preparation_word_pass(parameter, working);
    run_preparation_downward_pass(&mut result, parameter, working);
    super::native_aac_seed_stage::run(&result, parameter, working)
}

/// Derive the effective AES key for the observed account-preparation profile.
///
/// All inputs are logical bytes. The implementation constructs its own virtual
/// addresses and masking state, and rejects instruction paths outside its
/// translated coverage. The selected account record and working-buffer source
/// must be supplied by the caller. This is a preparation key, separate from a
/// song's content key; account authentication and keybag import remain required.
pub fn derive_preparation_key(
    retained_record: &[u8; 384],
    parameter: &[u8; 16],
    working: &[u8; 128],
) -> Result<[u8; 16], Error> {
    let seed = derive_preparation_seed(parameter, working)?;
    super::native_aac_key_stage::run(retained_record, parameter, &seed)
}

/// Apply all 24 preparation blocks for the observed native AAC profile.
///
/// Inputs must come from the same selected account/request. This constructs
/// preparation material, not an authenticated license or a content key.
/// Unsupported translated control paths return an error.
pub fn prepare_account_material(
    retained_record: &[u8; 384],
    parameter: &[u8; 16],
    working: &[u8; 128],
) -> Result<[u8; 384], Error> {
    let seed = derive_preparation_seed(parameter, working)?;
    super::native_aac_key_stage::prepare(retained_record, parameter, &seed)
}

/// Apply one logical word operation from the first table-transform pass.
///
/// The caller selects the current word, selected table word and logical
/// parameter byte. Generating those indices and updating the seed are separate.
pub fn transform_preparation_table_word(current: u32, selected: u32, parameter_byte: u8) -> u32 {
    current
        .wrapping_sub(selected.rotate_left(15))
        .wrapping_add((PREPARATION_BYTE_MAPS[parameter_byte as usize] ^ 0x9d) as u32)
        .wrapping_add(0x397e30a9)
}

/// Update the first two index states after a logical table-word transform.
///
/// `feedback_state` is the preceding third state, supplied explicitly. This
/// does not update that state or perform the conditional seed operation.
pub fn update_preparation_word_index_states(
    parameter_state: u16,
    working_state: u16,
    feedback_state: u16,
    word: u32,
    parameter: &[u8; 16],
    working: &[u8; 128],
) -> (u16, u16) {
    let word = word as u16;
    let parameter_byte = parameter[(working_state.wrapping_add(5) & 15) as usize] as u16;
    let mapped_parameter =
        WORD_FEEDBACK_MAPS[parameter[((feedback_state ^ 4) & 15) as usize] as usize] as u16;
    let next_parameter_state = parameter_state
        .wrapping_add(0xf9d8u16.wrapping_mul(word))
        .wrapping_add(0x2656u16.wrapping_mul(parameter_byte))
        .wrapping_add(0x2fddu16.wrapping_mul(mapped_parameter))
        .wrapping_add(0x7d31);
    let working_byte = working[(next_parameter_state & 127) as usize] as u16;
    let mapped_working =
        WORD_FEEDBACK_MAPS[256 + working[((feedback_state ^ 20) & 127) as usize] as usize] as u16;
    let next_working_state = working_state
        .wrapping_add(0x2739u16.wrapping_mul(word))
        .wrapping_add(0xc686u16.wrapping_mul(working_byte))
        .wrapping_add(0xc06bu16.wrapping_mul(mapped_working))
        .wrapping_add(0xcbba);
    (next_parameter_state, next_working_state)
}

/// Update the remaining two states and conditionally add to a logical seed byte.
///
/// Supply the row/column counters and the first two already updated states.
/// This handles one observed first-pass word iteration; initialization and
/// composing the full pass remain separate.
pub fn update_preparation_remaining_states(
    auxiliary_state: u16,
    feedback_state: u16,
    row: u16,
    column: u16,
    next_parameter_state: u16,
    next_working_state: u16,
    word: u32,
    seed: &mut [u8; 16],
) -> (u16, u16) {
    let addend = REMAINING_FEEDBACK_MAPS[(auxiliary_state & 255) as usize] as i8 as i16 as u16;
    let next_auxiliary_state = auxiliary_state
        .wrapping_sub(row)
        .wrapping_add(addend)
        .wrapping_add(0x2c1a);
    let control = REMAINING_FEEDBACK_MAPS[256 + (feedback_state & 255) as usize] as u16;
    let next_feedback_state = feedback_state ^ column.wrapping_add(control).wrapping_add(0x9e11);
    if next_working_state.wrapping_sub(0x25fb) >= (next_feedback_state ^ 0x7894) {
        let byte = &mut seed[(next_parameter_state & 15) as usize];
        *byte = byte.wrapping_add(REMAINING_FEEDBACK_MAPS[512 + (word & 255) as usize]);
    }
    (next_auxiliary_state, next_feedback_state)
}

/// Select a neighboring column for an interior downward-copy step.
///
/// `pivot` is the logical word retained for this path. Edge columns use a
/// separate branch and are intentionally rejected here.
pub fn preparation_interior_path_column(
    pivot: u32,
    working_state: u16,
    parameter: &[u8; 16],
    column: usize,
) -> Option<usize> {
    if !(1..18).contains(&column) {
        return None;
    }
    let parameter_byte = parameter[(working_state.wrapping_add(4) & 15) as usize];
    let direction = pivot.wrapping_add(u32::from(parameter_byte)) % 3;
    Some(column + direction as usize - 1)
}

/// Select the next column of a downward-copy path, including both edges.
///
/// States are parameter, working, auxiliary and feedback. The pivot remains
/// fixed while the path advances through rows. Invalid columns return `None`.
pub fn preparation_path_column(
    pivot: u32,
    states: [u16; 4],
    parameter: &[u8; 16],
    working: &[u8; 128],
    column: usize,
) -> Option<usize> {
    match column {
        0 => {
            let byte = working[(states[0] & 127) as usize];
            Some(usize::from(
                pivot.wrapping_add(u32::from(byte)).wrapping_add(1) % 3 == 0,
            ))
        }
        18 => {
            let byte = working[(states[3] & 127) as usize];
            Some(18 - ((pivot ^ u32::from(byte)) & 1) as usize)
        }
        _ => preparation_interior_path_column(pivot, states[1], parameter, column),
    }
}

/// Advance the four logical states for one subsequent downward-copy step.
///
/// States are parameter, working, auxiliary and feedback, in that order.
/// Choosing the path, moving table words and updating the seed are separate.
pub fn advance_preparation_path_states(states: [u16; 4], current: u32, selected: u32) -> [u16; 4] {
    let current = current as u16;
    let selected = selected as u16;
    [
        states[0].wrapping_add(current).wrapping_add(0x5975),
        states[1].wrapping_add(current).wrapping_add(0xd7a9),
        states[2].wrapping_add(selected).wrapping_add(0xcb9e),
        states[3].wrapping_add(selected).wrapping_add(0x84bc),
    ]
}

/// Apply the two seed updates and state changes belonging to a downward copy.
///
/// `column` is the source column before movement. The caller supplies the fixed
/// logical pivot and the current and selected logical table words. Path entry,
/// pivot insertion and subsequent mixing remain separate.
pub fn advance_preparation_path_copy(
    pivot: u32,
    column: usize,
    states: [u16; 4],
    current: u32,
    selected: u32,
    seed: &mut [u8; 16],
) -> Option<[u16; 4]> {
    if column >= 19 {
        return None;
    }
    if (1..18).contains(&column) && pivot % 12 == 0 {
        let byte = &mut seed[(states[3] & 15) as usize];
        *byte = byte.wrapping_add((pivot as u8).wrapping_sub(2));
    }
    let next = advance_preparation_path_states(states, current, selected);
    if pivot & 31 == 0 {
        let byte = &mut seed[(next[3] & 15) as usize];
        *byte = byte.wrapping_sub(next[0] as u8);
    }
    Some(next)
}

/// Move a selected pivot down to the last table row and insert it there.
///
/// The caller selects the initial row and column and supplies the state after
/// pivot preparation. This routine derives every subsequent column, moves the
/// table words, and applies all per-copy state and seed changes. Selecting the
/// pivot and preparing its entry state remain separate operations.
pub fn run_preparation_downward_path(
    table: &mut [[u32; 19]; 20],
    seed: &mut [u8; 16],
    mut states: [u16; 4],
    parameter: &[u8; 16],
    working: &[u8; 128],
    row: usize,
    mut column: usize,
) -> Option<[u16; 4]> {
    if row >= 20 || column >= 19 {
        return None;
    }
    let pivot = table[row][column];
    for current_row in row..19 {
        let selected_column = preparation_path_column(pivot, states, parameter, working, column)?;
        let current = table[current_row][column];
        let selected = table[current_row + 1][selected_column];
        states = advance_preparation_path_copy(pivot, column, states, current, selected, seed)?;
        table[current_row][column] = selected;
        column = selected_column;
    }
    table[19][column] = pivot;
    Some(states)
}

/// Execute all 98 pivot selections and downward paths after the first word pass.
///
/// The input table, seed and states come from `run_preparation_word_pass`.
/// Pivot coordinates, path entry states and both entry/copy seed updates are
/// generated internally from logical inputs. Later preparation remains separate.
pub fn run_preparation_downward_pass(
    result: &mut PreparationWordPass,
    parameter: &[u8; 16],
    working: &[u8; 128],
) {
    let mut outer_states = result.index_states;
    for iteration in 0..98u16 {
        let (row, column, states) = prepare_pivot(
            outer_states,
            iteration,
            parameter,
            working,
            &mut result.seed,
        );
        let next = run_preparation_downward_path(
            &mut result.table,
            &mut result.seed,
            states,
            parameter,
            working,
            row,
            column,
        )
        .expect("pivot indices are bounded by their table dimensions");
        result.index_states = next;
        outer_states = [next[0], next[2], next[1], next[3] ^ 0x7894];
    }
}

fn prepare_pivot(
    [d, e, a, b]: [u16; 4],
    iteration: u16,
    parameter: &[u8; 16],
    working: &[u8; 128],
    seed: &mut [u8; 16],
) -> (usize, usize, [u16; 4]) {
    let map = |number: usize, index: u16| PIVOT_MAPS[number * 256 + (index & 255) as usize];
    let counter = iteration.wrapping_add(0x3b79);
    let wa = working[(a.wrapping_add(20) & 127) as usize];
    let wb = working[((b ^ 20) & 127) as usize];
    let intermediate_d = d ^ (u16::from(wa ^ map(0, u16::from(wb)) ^ 0x33) + 0x3e00);
    let p0 = parameter[((intermediate_d ^ 10) & 15) as usize];
    let p1 = parameter[(e.wrapping_add(5) & 15) as usize];
    let u = e.wrapping_sub(0x25fb)
        ^ u16::from(p0)
            .wrapping_add(u16::from(map(1, u16::from(p1)) ^ 0xc4))
            .wrapping_sub(0xff);
    let v = (b ^ 0x7894)
        .wrapping_add(u16::from(map(3, counter) ^ 0xf6))
        .wrapping_sub(0xff);
    let z = a
        .wrapping_add(iteration.wrapping_mul(iteration))
        .wrapping_add(u16::from(map(2, b) ^ 0x4a))
        .wrapping_add(0x3415);
    let quadratic_byte = map(5, z ^ 0xf90c);
    let mixed_d = intermediate_d ^ (u16::from(map(4, u) ^ 0xb1) + 0x4800);
    let scalar = z ^ 0xf90c ^ (u16::from(map(6, v) ^ 0x29) + 0x2600);
    let operand = u16::from(map(7, mixed_d ^ 0x5362) ^ 0x46) + 0xe00;
    let next_e = (scalar ^ 0x5f41)
        .wrapping_sub(counter)
        .wrapping_add(u16::from(map(8, scalar) ^ 0xe9))
        .wrapping_add(0x8666);
    let next_b = (operand ^ (v ^ 0x62cc) ^ 0x6c83)
        .wrapping_add(u16::from(map(9, counter.wrapping_add(0x87) & 255) ^ 0x3b));
    let next_d = next_b ^ mixed_d ^ 0xbe75;
    let next_a = (u ^ u16::from(quadratic_byte ^ 0x16))
        .wrapping_sub(next_e)
        .wrapping_add(0x901a);
    if (u32::from(next_b) + u32::from(next_e.wrapping_sub(0x4bec))) % 22 == 0 {
        seed[(next_d & 15) as usize] ^= (next_a as u8).wrapping_add(5);
    }
    (
        usize::from(v % 20),
        usize::from(u % 19),
        [next_d, next_e, next_a, next_b],
    )
}

/// Apply the observed final XOR stage to a logical preparation seed.
///
/// `seed` contains logical bytes after the preceding seed updates. `operand`
/// supplies the exact sixteen SDK operand bytes selected by initialization.
/// The result remains logical; it is not asserted to be a content key.
/// Constructing the operand and completing key expansion remain separate.
pub fn finish_preparation_seed_in_place(seed: &mut [u8; 16], operand: &[u8; 16]) {
    const SDK_XOR: [u8; 16] = [
        0xfd, 0x12, 0x36, 0xf0, 0x9b, 0xff, 0x25, 0x29, 0xd0, 0xa2, 0x8a, 0xb0, 0x6e, 0x7a, 0xf5,
        0x3e,
    ];
    for ((byte, &value), mask) in seed.iter_mut().zip(operand).zip(SDK_XOR) {
        *byte ^= value ^ mask;
    }
}

fn decode_position_span(record: &mut [u8]) {
    for (i, byte) in record.iter_mut().enumerate() {
        let index = i as u8;
        let divisor = index.wrapping_mul(2).wrapping_add(1);
        // Newton iteration doubles correct inverse bits. Every odd byte is its
        // own inverse modulo 8, so two iterations give all eight bits.
        let mut inverse = divisor;
        inverse = inverse.wrapping_mul(2u8.wrapping_sub(divisor.wrapping_mul(inverse)));
        inverse = inverse.wrapping_mul(2u8.wrapping_sub(divisor.wrapping_mul(inverse)));
        *byte = byte.wrapping_sub(index).wrapping_mul(inverse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_columns_cover_interior_edges_and_wrapping() {
        let mut parameter = [0; 16];
        let mut working = [0; 128];
        let states = [127, 65535, 0, 126];
        parameter[3] = 255;
        working[127] = 255;
        working[126] = 1;
        // Addition wraps before modulo three, including the left edge's +1.
        assert_eq!(
            preparation_path_column(u32::MAX, states, &parameter, &working, 1),
            Some(2)
        );
        assert_eq!(
            preparation_path_column(u32::MAX, states, &parameter, &working, 0),
            Some(1)
        );
        assert_eq!(
            preparation_path_column(u32::MAX, states, &parameter, &working, 18),
            Some(18)
        );
        assert_eq!(
            preparation_path_column(0, states, &parameter, &working, 18),
            Some(17)
        );
        for column in [19, usize::MAX] {
            assert_eq!(
                preparation_path_column(0, states, &parameter, &working, column),
                None
            );
        }
        assert_eq!(preparation_interior_path_column(0, 0, &parameter, 0), None);
        assert_eq!(preparation_interior_path_column(0, 0, &parameter, 18), None);
    }

    #[test]
    fn downward_path_rejects_invalid_origin_without_mutation() {
        let mut table = [[0x12345678; 19]; 20];
        let mut seed = [0x81; 16];
        let original_table = table;
        let original_seed = seed;
        for (row, column) in [(20, 0), (0, 19), (usize::MAX, usize::MAX)] {
            assert_eq!(
                run_preparation_downward_path(
                    &mut table, &mut seed, [0; 4], &[0; 16], &[0; 128], row, column,
                ),
                None
            );
            assert_eq!(table, original_table);
            assert_eq!(seed, original_seed);
        }
        assert_eq!(
            run_preparation_downward_path(
                &mut table,
                &mut seed,
                [1, 2, 3, 4],
                &[0; 16],
                &[0; 128],
                19,
                18,
            ),
            Some([1, 2, 3, 4])
        );
        assert_eq!(table, original_table);
        assert_eq!(seed, original_seed);
    }

    #[test]
    fn path_state_updates_match_public_original_instruction_vectors() {
        for (states, current, selected, expected) in [
            (
                [39212, 22819, 61765, 48907],
                1370732405,
                773166897,
                [43542, 59457, 21524, 56056],
            ),
            (
                [42886, 29972, 42977, 52764],
                2290256741,
                603389380,
                [35936, 55330, 28995, 20636],
            ),
            (
                [46127, 58692, 52522, 29206],
                749957045,
                2425422539,
                [32089, 11426, 39827, 63901],
            ),
        ] {
            assert_eq!(
                advance_preparation_path_states(states, current, selected),
                expected
            );
        }
    }

    #[test]
    fn full_preparation_seed_matches_public_original_entry_vectors() {
        for (parameter, working, expected) in [
            (
                [0; 16],
                [0; 128],
                [
                    0x86, 0xcd, 0x59, 0x5b, 0x15, 0xe5, 0x80, 0x5b, 0xc6, 0x79, 0x56, 0xd2, 0x2b,
                    0x01, 0x23, 0x30,
                ],
            ),
            (
                std::array::from_fn(|i| i as u8),
                std::array::from_fn(|i| i as u8),
                [
                    0x20, 0x57, 0x9a, 0x4a, 0xa5, 0x94, 0xa9, 0x46, 0x6f, 0xa7, 0xe7, 0x47, 0x1d,
                    0x7c, 0x04, 0xf6,
                ],
            ),
        ] {
            assert_eq!(
                derive_preparation_seed(&parameter, &working).unwrap(),
                expected
            );
        }
    }

    #[test]
    fn complete_downward_pass_matches_public_original_entry_vectors() {
        use sha2::{Digest, Sha256};
        for (parameter, working, expected) in [
            (
                [0; 16],
                [0; 128],
                "3c82c0ed86660104b37b6aea98927d871817d2c8a3e4f13de604477a5764f91f",
            ),
            (
                std::array::from_fn(|i| i as u8),
                std::array::from_fn(|i| i as u8),
                "e9d8b6c2c1778785e821667129a72b5cf08be808fc4c6c046cf29eb512614d1e",
            ),
            (
                [255; 16],
                [255; 128],
                "e216d3cdad7b60aef9492b19d98a5ae1b0243b17e5031c844e54789dc65c03dd",
            ),
        ] {
            let mut result = run_preparation_word_pass(&parameter, &working);
            run_preparation_downward_pass(&mut result, &parameter, &working);
            let mut digest = Sha256::new();
            for row in result.table {
                for word in row {
                    digest.update(word.to_le_bytes());
                }
            }
            digest.update(result.seed);
            for state in result.index_states {
                digest.update(state.to_le_bytes());
            }
            assert_eq!(format!("{:x}", digest.finalize()), expected);
        }
    }

    #[test]
    fn complete_word_pass_matches_public_full_entry_vectors() {
        use sha2::{Digest, Sha256};
        for (parameter, working, expected) in [
            (
                [0; 16],
                [0; 128],
                "b6302138e9f7bc5d2b8ba9d2668aeff451bfda494b8feeb829c84e001a1434dd",
            ),
            (
                std::array::from_fn(|i| i as u8),
                std::array::from_fn(|i| i as u8),
                "3aac6a3d4ae918571d9aff02034db58d1555a326f771dc2410d38be6da67afc0",
            ),
            (
                [255; 16],
                [255; 128],
                "d284c332d949a58692de3907126a8659247aaf07a0f88f3378657a438901d653",
            ),
        ] {
            let result = run_preparation_word_pass(&parameter, &working);
            let mut digest = Sha256::new();
            for row in result.table {
                for word in row {
                    digest.update(word.to_le_bytes());
                }
            }
            digest.update(result.seed);
            for state in result.index_states {
                digest.update(state.to_le_bytes());
            }
            assert_eq!(format!("{:x}", digest.finalize()), expected);
        }
    }

    #[test]
    fn remaining_states_match_public_full_entry_vectors() {
        // Covers both signs of the auxiliary addend and both branch outcomes.
        for (states, word, seed_index, old_byte, new_byte, expected) in [
            (
                [20404, 44003, 0, 0, 14418, 13007],
                1956809968,
                0,
                17,
                17,
                (31617, 13653),
            ),
            (
                [31617, 13653, 1, 0, 48867, 8672],
                1226605386,
                3,
                217,
                240,
                (42906, 43824),
            ),
            (
                [42906, 43824, 2, 0, 63920, 64443],
                3224433996,
                0,
                94,
                224,
                (54112, 13712),
            ),
            (
                [13015, 13700, 11, 0, 46385, 40266],
                2974355536,
                0,
                17,
                17,
                (24316, 43825),
            ),
        ] {
            let mut seed = [17; 16];
            seed[seed_index] = old_byte;
            let result = update_preparation_remaining_states(
                states[0], states[1], states[2], states[3], states[4], states[5], word, &mut seed,
            );
            let mut expected_seed = [17; 16];
            expected_seed[seed_index] = new_byte;
            assert_eq!(result, expected);
            assert_eq!(seed, expected_seed);
        }
    }

    #[test]
    fn word_index_updates_match_public_full_entry_vectors() {
        for (d, e, b, word, parameter, working, expected) in [
            (
                22362,
                46543,
                44003,
                1183951467,
                [0; 16],
                [0; 128],
                (52176, 65080),
            ),
            (
                29570,
                5043,
                44003,
                4021382435,
                [255; 16],
                [255; 128],
                (29777, 49959),
            ),
        ] {
            assert_eq!(
                update_preparation_word_index_states(d, e, b, word, &parameter, &working),
                expected
            );
        }
    }

    #[test]
    fn table_word_operation_matches_original_instruction_vectors() {
        for (current, selected, parameter, expected) in [
            (0, 0, 0, 964571522),
            (u32::MAX, u32::MAX, 255, 964571335),
            (0x12345678, 0xabcdef01, 73, 1412542967),
        ] {
            assert_eq!(
                transform_preparation_table_word(current, selected, parameter),
                expected
            );
        }
    }

    #[test]
    fn initial_table_matches_full_original_entry_vectors() {
        use sha2::{Digest, Sha256};
        // Each expected table came from a complete original entry execution.
        for (parameter, working, expected) in [
            (
                [0; 16],
                [0; 128],
                "5a6a625ef33e27dc9aaf93b51c7dcadc220e874a93194a70c9031feb72d22c39",
            ),
            (
                std::array::from_fn(|i| i as u8),
                std::array::from_fn(|i| i as u8),
                "26a784d114b47b5b51d899acb3d34f7e8c7a2a217e62472d0c655989fed0d62f",
            ),
            (
                [255; 16],
                [255; 128],
                "d7d58598e5a31cb6ec56e9df65c8faaf13efa083ddc1b90790a024a3e65321d6",
            ),
        ] {
            let mut digest = Sha256::new();
            for row in initialize_preparation_table(&parameter, &working) {
                for word in row {
                    digest.update(word.to_le_bytes());
                }
            }
            assert_eq!(format!("{:x}", digest.finalize()), expected);
        }
    }

    #[test]
    fn working_buffer_matches_synthetic_original_instruction_vectors() {
        use sha2::{Digest, Sha256};
        // References execute the original template and byte-update kernels.
        for (words, source, expected) in [
            (
                [0; 2],
                [0; 60],
                "fc99f1b935d1cb1b81d99fd7438224d0b05369e40ad275bf73d49b00671c2136",
            ),
            (
                [0x0706050403020100, 0x0f0e0d0c0b0a0908],
                std::array::from_fn(|i| i as u8),
                "76aa2777c991b670284074062eec438db0e5f5fa1e5144941efefca20fa96b3e",
            ),
            (
                [u64::MAX; 2],
                [255; 60],
                "c9d922987f93695f7e030d404add3cd6f708543af494c8c8f86d13ebbbb7f809",
            ),
        ] {
            let buffer = build_preparation_working_buffer(&words, &source).unwrap();
            assert_eq!(format!("{:x}", Sha256::digest(buffer)), expected);
        }
        let mut buffer = [3; 128];
        assert!(mix_preparation_working_buffer_in_place(&mut buffer, &[0; 2], &[]).is_err());
        assert_eq!(buffer, [3; 128]);
    }

    #[test]
    fn seed_constructor_matches_synthetic_original_instruction_vectors() {
        // References execute the original 40-instruction byte constructor with
        // public inputs and synthetic module, stack and buffer addresses.
        assert_eq!(initialize_preparation_seed(&[0; 16], &[0; 16]), [118; 16]);
        assert_eq!(
            initialize_preparation_seed(&[255; 16], &[255; 16]),
            [11; 16]
        );
        let sequence = std::array::from_fn(|i| i as u8);
        assert_eq!(
            initialize_preparation_seed(&sequence, &sequence),
            [118, 125, 60, 169, 154, 245, 70, 17, 176, 151, 213, 83, 139, 235, 182, 164,]
        );
    }

    #[test]
    fn material_mixer_matches_synthetic_x86_vectors() {
        use sha2::{Digest, Sha256};
        // Expected hashes come from independent concrete executions of the
        // original instruction slice, including its initial u32 underflow.
        let cases = [
            (
                [0; 319],
                "5ae57b4b565d5727d851bc4deabc291fb9b7e4d06967324d9a7897da6a8c40b8",
            ),
            (
                std::array::from_fn(|i| i as u8),
                "0027fa60d90f33c2b6f67fee984346bb28bff524f3e6dfce9913fd543ddf8d2e",
            ),
            (
                [255; 319],
                "d81a0eaf0e9516c92641571f95ce2b51eea17ff8df0589f1b8bd353ecc711124",
            ),
        ];
        for (mut input, expected) in cases {
            mix_disk_material_in_place(&mut input);
            assert_eq!(format!("{:x}", Sha256::digest(input)), expected);
        }
    }

    #[test]
    fn prefix_mixer_matches_synthetic_x86_vectors() {
        for (mut input, expected) in [
            ([0; 16], [0; 16]),
            (
                std::array::from_fn(|i| i as u8),
                [
                    0xf2, 0x97, 0xb6, 0x0d, 0x2f, 0x20, 0x84, 0x6d, 0xea, 0x47, 0x38, 0x09, 0xdf,
                    0x89, 0x17, 0x25,
                ],
            ),
            (
                [255; 16],
                [0, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 255, 255, 0, 0, 0],
            ),
        ] {
            finish_disk_prefix_in_place(&mut input);
            assert_eq!(input, expected);
        }
    }

    #[test]
    fn digest_key_derivation_matches_original_capture_free_executions() {
        // Expected values came from original producer/consumer executions with
        // synthetic inputs, not from the Rust AES formula under test.
        for (digest, expected) in [
            (
                [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                [
                    34, 5, 224, 65, 230, 93, 81, 241, 255, 221, 23, 206, 178, 108, 51, 233,
                ],
            ),
            (
                [
                    255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
                ],
                [
                    194, 2, 228, 215, 192, 60, 33, 197, 173, 106, 104, 90, 14, 118, 242, 8,
                ],
            ),
            (
                [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
                [
                    109, 220, 1, 87, 96, 124, 246, 3, 242, 18, 157, 129, 129, 0, 99, 204,
                ],
            ),
        ] {
            assert_eq!(derive_disk_key_from_digest(&digest), expected);
        }
    }

    #[test]
    fn disk_key_operation_matches_public_aes_vector() {
        let key = [
            0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf,
            0x4f, 0x3c,
        ];
        let material = [
            0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96, 0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93,
            0x17, 0x2a,
        ];
        assert_eq!(
            derive_disk_key_from_material(&key, &material),
            [
                0x3a, 0xd7, 0x7b, 0xb4, 0x0d, 0x7a, 0x36, 0x60, 0xa8, 0x9e, 0xca, 0xf3, 0x24, 0x66,
                0xef, 0x97
            ]
        );
    }

    #[test]
    fn rejects_partial_payload_without_mutating_it() {
        for n in [0, 1, 15, 17, 31] {
            let mut input = vec![0xa5; n];
            let before = input.clone();
            assert!(decrypt_disk_payload_in_place(&[0; 16], &[0; 16], &mut input).is_err());
            assert_eq!(input, before);
        }
    }

    #[test]
    fn all_retained_values_and_wrapping_positions_invert_public_encoding() {
        // Independent forward relation, rather than another inverse routine.
        // This covers every possible input at every position, including 256+.
        for value in 0..=255u32 {
            let mut encoded = std::array::from_fn(|i| {
                let index = i as u32;
                (((2 * index + 1) * value + index) % 256) as u8
            });
            decode_retained_record_in_place(&mut encoded);
            assert!(encoded.iter().all(|&byte| byte == value as u8));
        }
    }
}
