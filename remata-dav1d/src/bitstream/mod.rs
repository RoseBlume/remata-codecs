//! Bitstream parsing subsystem.
//!
//! This module provides low-level tools for reading and interpreting
//! compressed AV1 bitstreams.
//!
//! # Role in Architecture
//!
//! ```text
//! Raw Bytes → Bitstream Reader → OBU Parser → Entropy Decoder
//! ```
//!
//! # Responsibilities
//!
//! - Bit-level reading (BitReader)
//! - Variable-length integer decoding (LEB128)
//! - OBU parsing and dispatch
//! - Byte alignment handling
//! - Bounds checking and EOF safety
//!
//! # Design Goals
//!
//! - Safe, deterministic bit access
//! - Minimal abstraction overhead
//! - Clear separation between parsing and decoding
//! - Robust error handling for malformed streams
//!
//! # AV1 Context
//!
//! AV1 bitstreams are structured into OBUs (Open Bitstream Units),
//! which must be parsed before entropy decoding begins.
//!
//! # Notes
//!
//! This is the first stage of the decoder pipeline and defines all
//! downstream correctness.
pub mod reader;
pub mod leb128;
pub mod obu;