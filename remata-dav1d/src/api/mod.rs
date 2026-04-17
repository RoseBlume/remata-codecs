//! Public API layer of the decoder.
//!
//! This module defines the external interface exposed to users of the
//! decoder crate. It acts as a stable boundary between internal decoding
//! logic and application-level usage.
//!
//! # Role in Architecture
//!
//! ```text
//! Application → API → Decoder Core → Bitstream / DSP / Reconstruction
//! ```
//!
//! # Responsibilities
//!
//! - Define public data structures (Frame, Packet, Timestamp)
//! - Provide stable interface for decoding input/output
//! - Abstract internal complexity of AV1 pipeline
//! - Ensure forward compatibility of external API
//!
//! # Design Goals
//!
//! - Minimal and stable public surface
//! - No exposure of internal decoder state
//! - Clear separation from implementation details
//! - Safe ownership and borrowing semantics
//!
//! # Notes
//!
//! This layer must remain stable across internal refactors.
//! Internal modules may change freely, but API must not break consumers.

pub mod frame;
pub mod packet;
pub mod timestamp;