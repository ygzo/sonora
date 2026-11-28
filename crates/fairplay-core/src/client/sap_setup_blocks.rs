//! Continuous native processing of prepared SAP setup payload blocks.

use super::{SapSetupFeedbackState, SapSetupSeedMaterial};

struct BlockState {
    frame: [u8; 244],
    words: [u32; 4],
    index_xors: [u8; 8],
    word_xors: [u32; 8],
}

impl BlockState {
    fn new(
        feedback: &[u32; 4],
        source: &[u8; 16],
        seed: &[u8; 16],
        first: &[u8; 16],
    ) -> Option<Self> {
        let packed = super::sap_block_initializer_generated::initialize_block_state(
            feedback, source, seed, first,
        )?;
        Some(Self {
            frame: std::array::from_fn(|i| packed[i] as u8),
            words: std::array::from_fn(|i| packed[244 + i]),
            index_xors: std::array::from_fn(|i| packed[248 + 2 * i] as u8),
            word_xors: std::array::from_fn(|i| packed[249 + 2 * i]),
        })
    }

    fn process(&mut self, input: &[u8; 16]) -> Option<[u8; 16]> {
        let packed = super::sap_block_transition_generated::transition(
            &self.frame,
            &self.words,
            &self.index_xors,
            &self.word_xors,
            input,
        )?;
        self.frame = std::array::from_fn(|i| packed[16 + i] as u8);
        self.words = std::array::from_fn(|i| packed[260 + i]);
        Some(std::array::from_fn(|i| packed[i] as u8))
    }
}

pub(super) fn first_block(
    feedback: &[u32; 4],
    source: &[u8; 16],
    seed: &[u8; 16],
    input: &[u8; 16],
) -> Option<[u8; 16]> {
    BlockState::new(feedback, source, seed, input)?.process(input)
}

fn transform(
    feedback: &[u32; 4],
    source: &[u8; 16],
    seed: &[u8; 16],
    payload: &mut [u8],
) -> Option<()> {
    if payload.is_empty() || payload.len() % 16 != 0 || u32::try_from(payload.len()).is_err() {
        return None;
    }
    let first = payload.get(..16)?.try_into().ok()?;
    let mut state = BlockState::new(feedback, source, seed, first)?;
    let mut output = Vec::with_capacity(payload.len());
    for chunk in payload.chunks_exact(16) {
        output.extend_from_slice(&state.process(chunk.try_into().ok()?)?);
    }
    payload.copy_from_slice(&output);
    Some(())
}

/// Transform one complete prepared setup payload, preserving state between blocks.
///
/// First prepare the entire payload with `prepare_sap_setup_payload_with_state`;
/// pass that terminal feedback and the resulting bytes here. Source and imported
/// seed must belong to the same exchange. Source uses the first setup-import byte
/// basis, which differs from raw random-generator output.
///
/// Payload length must be nonzero, divisible by sixteen, and fit in `u32`.
/// Checked lookup failure returns `None` and leaves the payload unchanged.
/// No original executable, runtime addresses or captured account state are needed.
/// This does not validate the surrounding server envelope, create the retained
/// signing pool, or complete account provisioning or endpoint authentication.
pub fn transform_sap_setup_prepared_payload(
    feedback: &SapSetupFeedbackState,
    source: &[u8; 16],
    seed: &SapSetupSeedMaterial,
    payload: &mut [u8],
) -> Option<()> {
    transform(feedback.expose(), source, seed.expose(), payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_payload_matches_fresh_original_state_chains() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/sap_transition_fresh_original_vectors.json"
        ))
        .unwrap();
        let cases = cases.as_array().unwrap();
        assert_eq!(cases.len(), 16);
        for case in cases {
            let feedback = std::array::from_fn(|i| {
                u32::try_from(case["feedback"][i].as_u64().unwrap()).unwrap()
            });
            let source =
                std::array::from_fn(|i| u8::try_from(case["source"][i].as_u64().unwrap()).unwrap());
            let seed =
                std::array::from_fn(|i| u8::try_from(case["seed"][i].as_u64().unwrap()).unwrap());
            let bytes = |name: &str| -> Vec<u8> {
                case[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| u8::try_from(v.as_u64().unwrap()).unwrap())
                    .collect()
            };
            let mut prepared = bytes("prepared");
            let expected = bytes("output");
            assert_eq!(
                transform(&feedback, &source, &seed, &mut prepared),
                Some(())
            );
            assert_eq!(prepared, expected);
        }
    }

    #[test]
    fn invalid_payload_lengths_are_rejected_without_modification() {
        for length in [0, 1, 15, 17, 31, 63] {
            let mut payload = vec![0x5a; length];
            let original = payload.clone();
            assert_eq!(transform(&[0; 4], &[0; 16], &[0; 16], &mut payload), None);
            assert_eq!(payload, original);
        }
    }
}
