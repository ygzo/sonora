//! Native seed-to-F1 transformations for the identified CoreFP build.
//!
//! Offline binary comparisons and bounded proofs support this implementation;
//! native CoreFP equivalence and service acceptance remain unverified.

#[allow(unused_parens)]
#[path = "device_guid_f1_producer_generated.rs"]
mod producer_generated;

#[allow(unused_parens)]
#[path = "device_guid_f1_consumer_generated.rs"]
mod consumer_generated;

/// Derive the 18-byte F1 field from the retained 16 Android-ID bytes.
///
/// This runs both transformations (producer 0x25DA and consumer 0x498) for
/// the CoreFP build identified in `docs/guid-producer-investigation.md`.
/// Pass the unchanged seed retained by `DeviceGuidSeed`, without hashing,
/// hex decoding, lowercasing or replacing it with a newly supplied identity.
///
/// No Android library, CoreFP image, captured account state or interpreter is
/// required at runtime. Public offline comparisons and bounded LLVM/Z3 proofs
/// support the port; native CoreFP and service acceptance are not established.
pub fn derive_device_guid_field1(seed: &[u8; 16]) -> [u8; 18] {
    let intermediate = derive_device_guid_field1_intermediate(seed);
    let result = consume_device_guid_field1_intermediate(&intermediate);
    let mut field = [0; 18];
    field.copy_from_slice(&result[..18]);
    field
}

fn consume_device_guid_field1_intermediate(input: &[u8]) -> [u8; 20] {
    use consumer_generated::{consumer_material_network, initial_consumer_state, CONSUMER_TABLE64};
    // Private entry: the producer above guarantees a nonempty 80..=200 span.
    debug_assert!((80..=200).contains(&input.len()));
    let mut material = std::array::from_fn::<_, 328, _>(|i| input[i % input.len()] ^ 0x47);
    for iteration in 0..1312 {
        let destination = iteration % 328;
        let a = material[(iteration + 315) % 328].rotate_left(3);
        let b = material[(iteration + 271) % 328].rotate_left(5);
        let c = material[(iteration + 173) % 328].rotate_left(7);
        material[destination] = (a ^ material[destination]).wrapping_add(b).wrapping_sub(c);
    }
    let network = consumer_material_network(material.map(|v| v ^ 0x47), CONSUMER_TABLE64);
    let initial = initial_consumer_state(&network.locals);
    finish_state(
        initial,
        &network.first64,
        &network.table64,
        &network.material328,
    )
}

/// Run the complete first F1 transformation on the retained 16-byte seed.
///
/// This implements CoreFP's 0x25DA producer and returns its 80..=200-byte
/// intermediate. Use the original Android-ID bytes, without hex decoding,
/// hashing or case conversion. No Android library, binary image, captured
/// exchange state or interpreter is used at runtime.
///
/// This is not the final 18-byte F1 field. Use `derive_device_guid_field1` to
/// run the separate 0x498 consumer as well. Whole-producer public
/// fixtures and bounded LLVM/Z3 checks support this port; native CoreFP and
/// service acceptance have not been established.
pub fn derive_device_guid_field1_intermediate(seed: &[u8; 16]) -> Vec<u8> {
    use producer_generated::{initial_producer_bytes, producer_material_network, PRODUCER_TABLE64};
    let length = device_guid_field1_intermediate_length(seed);
    let material = prepare_device_guid_field1_material(seed);
    let network = producer_material_network(material, PRODUCER_TABLE64);
    let mut state = vec![0x72; length];
    state[..32].copy_from_slice(&initial_producer_bytes(&network.locals));
    for material in [
        network.first64.as_slice(),
        network.table64.as_slice(),
        network.material328.as_slice(),
    ] {
        for (index, &byte) in material.iter().enumerate() {
            state[index % length] ^= byte ^ 0x54;
        }
    }
    for iteration in 0..256 {
        let destination = iteration % length;
        // The producer reduces each offset before subtraction. This differs
        // from the consumer tail's 32-bit wrapping subtraction below.
        let a = (length + destination - 7 % length) % length;
        let b = (length + destination - 37 % length) % length;
        let c = (length + destination - 177 % length) % length;
        let byte = state[destination]
            ^ (state[a] ^ 0x47).rotate_left(1)
            ^ (state[b] ^ 0x47).rotate_left(6)
            ^ (state[c] ^ 0x47).rotate_left(5);
        state[destination] = byte;
    }
    state
}

/// Compute the first F1 transformation's output size from the retained seed.
///
/// The seed is the original 16 Android-ID UTF-8 bytes, without hex decoding or
/// hashing. This returns 80..=200 bytes. It determines allocation size only;
/// it does not construct the intermediate bytes or the final F1 field.
///
/// The recurrence and encoded count were verified against CoreFP's x86
/// instructions; public fixtures also exercise the complete producer routine.
pub fn device_guid_field1_intermediate_length(seed: &[u8; 16]) -> usize {
    let mut state = 5u32;
    for index in 0..371 {
        state = (state + 120 * (u32::from(seed[index % 16]) % 121)) % 121;
    }
    80 + state as usize
}

/// Prepare the producer's 328-byte material through its first mixing loop.
///
/// The seed is the unchanged 16 Android-ID bytes. The returned bytes retain
/// CoreFP's XOR-0x54 encoding at image boundary 0x2F8D76, after 1,312 in-place
/// updates. Subsequent material transformations are still required before
/// constructing the variable-length intermediate or final F1 field.
///
/// All source bytes are read before each destination write. The update was
/// lifted to LLVM and checked with Z3; public fixtures compare every update
/// and all 328 output bytes against complete binary-backed producer runs.
pub fn prepare_device_guid_field1_material(seed: &[u8; 16]) -> [u8; 328] {
    // Work in logical bytes and restore the storage encoding at the boundary.
    let mut state = std::array::from_fn::<_, 328, _>(|i| seed[i % 16]);
    for iteration in 0..1312 {
        let destination = iteration % 328;
        let a = state[(iteration + 315) % 328].rotate_left(3);
        let b = state[(iteration + 271) % 328].rotate_left(5);
        let c = state[(iteration + 173) % 328].rotate_left(7);
        state[destination] = (a ^ state[destination]).wrapping_add(b).wrapping_sub(c);
    }
    state.map(|byte| byte ^ 0x54)
}

/// Finish F1 from the internal state/material at CoreFP's first fold boundary.
///
/// `initial_state` is the 20-byte state after initialization and byte additions,
/// immediately before the loop at image 0x2F83D8. The three material spans are
/// the 64, 64 and 328 encoded bytes consumed by the subsequent folds, in order.
/// Each source byte is XOR-decoded with 0x47 during folding. The resulting
/// state undergoes 256 in-place updates; F1 is its first 18 bytes.
///
/// This is a partial operation: it does not construct these buffers from an
/// Android ID, execute the complete consumer, or establish service acceptance.
/// The supported CoreFP build and verification are in
/// `docs/guid-producer-investigation.md`.
pub fn finish_device_guid_field1(
    initial_state: [u8; 20],
    first64: &[u8; 64],
    second64: &[u8; 64],
    material328: &[u8; 328],
) -> [u8; 18] {
    let state = finish_state(initial_state, first64, second64, material328);
    let mut field = [0; 18];
    field.copy_from_slice(&state[..18]);
    field
}

fn finish_state(
    mut state: [u8; 20],
    first64: &[u8; 64],
    second64: &[u8; 64],
    material328: &[u8; 328],
) -> [u8; 20] {
    for material in [
        first64.as_slice(),
        second64.as_slice(),
        material328.as_slice(),
    ] {
        for (index, &byte) in material.iter().enumerate() {
            state[index % 20] ^= byte ^ 0x47;
        }
    }
    for iteration in 0..256u32 {
        // Wrap in 32 bits before taking the remainder. Signed subtraction or
        // reducing negative offsets modulo 20 would change early iterations.
        let base = 20u32.wrapping_add(iteration);
        let a = (base.wrapping_sub(7) % 20) as usize;
        let b = (base.wrapping_sub(37) % 20) as usize;
        let c = (base.wrapping_sub(177) % 20) as usize;
        let destination = (iteration % 20) as usize;
        let byte = state[destination]
            ^ state[a].rotate_left(1)
            ^ state[b].rotate_left(6)
            ^ state[c].rotate_left(5);
        state[destination] = byte;
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode<const N: usize>(row: &serde_json::Value, field: &str) -> [u8; N] {
        let text = row[field].as_str().unwrap();
        assert_eq!(text.len(), 2 * N);
        std::array::from_fn(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
    }

    #[test]
    fn producer_sizes_match_ten_complete_binary_runs() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/guid_f1_producer_length.json")).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 10);
        for case in cases {
            let seed = decode::<16>(case, "input_hex");
            assert_eq!(
                device_guid_field1_intermediate_length(&seed),
                case["expected_length"].as_u64().unwrap() as usize,
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn full_first_transform_matches_twelve_complete_binary_runs() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/guid_f1_producer.json")).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 12);
        for case in cases {
            let seed = decode::<16>(case, "input_seed_hex");
            let text = case["expected_intermediate_hex"].as_str().unwrap();
            let expected: Vec<u8> = (0..text.len() / 2)
                .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
                .collect();
            assert_eq!(
                derive_device_guid_field1_intermediate(&seed),
                expected,
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn producer_material_matches_ten_complete_binary_runs() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/guid_f1_producer_material.json")).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 10);
        for case in cases {
            let seed = decode::<16>(case, "input_hex");
            let expected = decode::<328>(case, "encoded_material328_hex");
            assert_eq!(
                prepare_device_guid_field1_material(&seed),
                expected,
                "{}",
                case["name"]
            );
        }
    }

    fn consumer_vectors() -> serde_json::Value {
        serde_json::from_str(include_str!("fixtures/guid_f1_consumer.json")).unwrap()
    }

    #[test]
    fn complete_consumer_matches_seventeen_binary_runs() {
        let vectors = consumer_vectors();
        let cases = vectors["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 17);
        for case in cases {
            let text = case["input_hex"].as_str().unwrap();
            let input: Vec<u8> = (0..text.len() / 2)
                .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
                .collect();
            assert_eq!(
                consume_device_guid_field1_intermediate(&input),
                decode::<20>(case, "expected20_hex"),
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn complete_seed_to_field_matches_twelve_two_stage_binary_runs() {
        let vectors = consumer_vectors();
        let mut checked = 0;
        for case in vectors["cases"].as_array().unwrap() {
            if case["seed_hex"].is_null() {
                continue;
            }
            let seed = decode::<16>(case, "seed_hex");
            let expected = decode::<20>(case, "expected20_hex");
            assert_eq!(
                derive_device_guid_field1(&seed),
                expected[..18],
                "{}",
                case["name"]
            );
            checked += 1;
        }
        assert_eq!(checked, 12);
    }

    #[test]
    fn tail_matches_complete_binary_consumer_for_six_public_inputs() {
        // Expected results come from the entire x86 consumer, before extracting
        // the tail inputs. Fixtures use only a public synthetic identity and
        // five one-byte perturbations, with no account/capture data.
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("fixtures/guid_f1_tail.json")).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 6);
        for case in cases {
            let initial = decode::<20>(case, "initial_state_hex");
            let first = decode::<64>(case, "first64_hex");
            let second = decode::<64>(case, "second64_hex");
            let third = decode::<328>(case, "material328_hex");
            let expected = decode::<20>(case, "expected20_hex");
            assert_eq!(
                finish_state(initial, &first, &second, &third),
                expected,
                "{}",
                case["name"]
            );
            assert_eq!(
                finish_device_guid_field1(initial, &first, &second, &third),
                expected[..18]
            );
        }
    }
}
