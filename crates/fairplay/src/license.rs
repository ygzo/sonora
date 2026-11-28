//! FairPlay Streaming license exchange for an Apple Music native account.

use crate::client::{NativeAccountClient, Transport, parse_simplified_fps_response};
use crate::protocol::{self, KnownRecordExcessMode as Mode, SpcFirstField as Field};
use crate::{Result, error};

/// Requests a content context for a playlist key using fresh random input and a Unix timestamp.
pub fn acquire(
    transport: &mut impl Transport,
    account: &NativeAccountClient,
    song: &str,
    uri: &str,
    random: &[u8; 44],
    seconds: u64,
) -> Result<protocol::ckc::Cbc2ContextCandidate> {
    let word = |n| u32::from_le_bytes(random[n..n + 4].try_into().unwrap());
    let mut words = protocol::SpcWordPool::from_cold_inputs(protocol::SpcColdInputs {
        seed: word(0),
        working: std::array::from_fn(|i| word(4 + 4 * i)),
        feedback: std::array::from_fn(|i| word(20 + 4 * i)),
    });
    let initialization = protocol::SpcInitializationWords::generate(&mut words);
    let (movie, prepared) = account.prepare_spc_request_with_movie_id(&mut words)?;
    let playback = protocol::spc::playback_state_for_default_profile(seconds, movie);
    let order = [
        Field::StableGlobal,
        Field::ArSeed,
        Field::AssetId,
        Field::Transaction,
        Field::VersionUsed,
        Field::SupportedVersions,
        Field::Lookup90ac,
        Field::Field82c2,
        Field::ReturnRequest,
        Field::StreamingIndicator,
        Field::FieldA8f4,
        Field::PlaybackState,
        Field::RequestedAuxiliary,
        Field::Field7796,
        Field::Capabilities,
        Field::FieldD43f,
    ];
    let policy = protocol::SpcFirstSegmentPolicy {
        order,
        excess_modes: order.map(|field| match field {
            Field::StableGlobal | Field::Capabilities => Mode::OffsetCoordinateHash,
            Field::ArSeed | Field::Field82c2 => Mode::DirectCoordinateHash,
            _ => Mode::InitializerOnly,
        }),
        return_known_references: [
            Field::AssetId,
            Field::Transaction,
            Field::RequestedAuxiliary,
        ],
    };
    let first = prepared.build_first_segment(
        &initialization,
        word(36),
        uri.as_bytes(),
        &playback,
        &policy,
    )?;
    let tail = prepared.build_tail(&initialization, word(40))?;
    let sealed = prepared.seal_segments(&first, &tail)?;
    for offline in [true, false] {
        let request = account.simplified_fps_request(song, uri, sealed.packet(), offline)?;
        let response = transport.execute(&request)?;
        if response.status != 200 {
            return Err(crate::client::Error::HttpStatus(response.status).into());
        }
        let response = parse_simplified_fps_response(&response.body)?;
        if offline && response.status() == -1004 {
            continue;
        }
        let ckc = response.ckc().ok_or("license service rejected the key")?;
        return Ok(sealed.exchange().cbc2_context_candidate(ckc)?);
    }
    error("no license returned")
}
