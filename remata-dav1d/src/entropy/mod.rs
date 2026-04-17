//! Entropy decoding subsystem.
//!
//! This module implements the probability-based decoding layer used in AV1.
//! It converts compressed bitstream data into symbolic values used by higher
//! decoding stages.
//!
//! # Role in Pipeline
//!
//! ```text
//! Bitstream → Range Coder → CDF → Symbols → Parser
//! ```
//!
//! # Responsibilities
//!
//! - Range decoding (inverse arithmetic coding)
//! - CDF-based probability models
//! - Symbol decoding (coefficients, modes, flags)
//! - Context adaptation
//!
//! # Design Goals
//!
//! - Deterministic decoding
//! - Bit-exact reproduction of AV1 spec
//! - Cache-friendly probability tables
//! - SIMD-friendly layout for future optimization
//!
//! # Notes
//!
//! This layer is one of the most performance-critical parts of the decoder.

pub mod cdf;
pub mod context;
pub mod range_coder;
pub mod symbols;