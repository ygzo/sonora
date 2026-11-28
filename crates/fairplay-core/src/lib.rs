//! Native account provisioning and FairPlay protocol operations.
#[cfg(any(feature = "protocol", feature = "client"))]
#[rustfmt::skip]
mod digest;
#[cfg(feature = "protocol")]
#[rustfmt::skip]
pub mod protocol;
#[cfg(feature = "client")]
#[rustfmt::skip]
pub mod client;

#[cfg(any(feature = "protocol", feature = "client"))]
#[rustfmt::skip]
mod compact_program;
