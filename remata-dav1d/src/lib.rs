//! Pure Rust AV1 decoder core library.
//!
//! This crate aims to implement a full AV1 decoding pipeline, entirely in Safe Rust
//!
//! # Architecture
//!
//! The decoder is structured as a pipeline:
//!
//! ```text
//! Packet → Bitstream → OBU → Frames → Reconstruction → Output
//! ```
//!
//! # Design Goals
//!
//! - Safety-first (no unsafe unless audited)
//! - Deterministic decoding
//! - SIMD-friendly architecture
//! - Streaming support
//!
//! # Notes
//!
//! This crate is under active development. Many modules are still skeletal.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::nursery)]
#![deny(unused_results)]
#![warn(missing_debug_implementations)]
#![warn(missing_copy_implementations)]

// =========================
// Core modules
// =========================

pub mod api;
pub mod bitstream;
pub mod config;
pub mod decoder;
pub mod dsp;
pub mod entropy;
pub mod error;
pub mod memory;
pub mod parser;
pub mod prediction;
pub mod reconstruction;
pub mod threading;
pub mod transform;
pub mod util;

// =========================
// Re-exports (public API)
// =========================

pub use crate::config::Config;
pub use crate::decoder::Decoder;
pub use crate::error::{Error, Result};
pub use crate::api::{
    frame::Frame,
    packet::Packet,
    timestamp::{Timestamp, Timebase, Timing},
};