//! Error types for the AV1 decoder.
//!
//! This module defines all error conditions that can occur during decoding.
//!
//! # Design Goals
//!
//! - Strongly typed errors (no stringly-typed mistakes)
//! - Lightweight (cheap to propagate)
//! - Easy to extend as decoder grows
//! - Clear mapping to decoder pipeline stages
//!
//! # Error Categories
//!
//! The decoder pipeline roughly looks like:
//!
//! ```text
//! Bitstream → OBU → Headers → Entropy → Reconstruction → Output
//! ```
//!
//! Errors are grouped accordingly so debugging is easier.
//!
//! # Usage
//!
//! ```
//! use remata_dav1d::error::{Error, Result};
//!
//! fn example() -> Result<()> {
//!     Err(Error::InvalidData("example"))
//! }
//! ```
//!
//! # Philosophy
//!
//! - Prefer returning errors over panicking
//! - Panic only for programmer bugs (not user input)
//! - All external data is untrusted
//!
//! This is especially important for a codec, which must be robust
//! against malformed or malicious bitstreams.

use core::fmt;

/// Result alias used throughout the decoder.
pub type Result<T> = core::result::Result<T, Error>;

/// Main error type for the decoder.
///
/// This enum is intentionally non-exhaustive in spirit (even if not marked),
/// meaning new variants will likely be added as implementation grows.
#[derive(Debug, Clone, Copy)]
pub enum Error {
    // =========================
    // Bitstream Errors
    // =========================

    /// Unexpected end of input data.
    ///
    /// Typically occurs when:
    /// - Bitstream is truncated
    /// - Incorrect size parsing
    UnexpectedEof,

    /// Bitstream contains invalid or malformed data.
    ///
    /// This is a general-purpose error for:
    /// - Invalid syntax elements
    /// - Corrupt bitstreams
    InvalidData(&'static str),

    /// Value read from bitstream is out of allowed range.
    ///
    /// Example:
    /// - Invalid quantization parameter
    /// - Illegal frame size
    InvalidValue {
        /// The Name of the invalid value
        name: &'static str,
        /// The value itself
        value: i64,
    },

    // =========================
    // OBU / Parsing Errors
    // =========================

    /// Invalid OBU header or structure.
    InvalidObu,

    /// Unsupported OBU type.
    UnsupportedObuType(u8),

    /// Sequence header is invalid or unsupported.
    InvalidSequenceHeader,

    /// Frame header is invalid.
    InvalidFrameHeader,

    // =========================
    // Feature / Capability Errors
    // =========================

    /// Feature is not supported by this decoder.
    ///
    /// Example:
    /// - Unsupported profile
    /// - Unsupported bit depth
    Unsupported(&'static str),

    /// Bitstream uses a valid AV1 feature that is not yet implemented.
    ///
    /// Useful during incremental development.
    NotImplemented(&'static str),

    // =========================
    // Entropy / Decoding Errors
    // =========================

    /// Range coder failure.
    ///
    /// Usually indicates:
    /// - Corrupt entropy stream
    /// - Internal decoding bug
    EntropyFailure,

    /// Invalid probability model or CDF state.
    InvalidCdf,

    // =========================
    // Reconstruction Errors
    // =========================

    /// Motion vector out of bounds.
    InvalidMotionVector,

    /// Reference frame missing or invalid.
    MissingReferenceFrame,

    /// Pixel buffer issue (size mismatch, etc.)
    InvalidBuffer,

    // =========================
    // Threading Errors
    // =========================

    /// Thread synchronization failure.
    ThreadError,

    /// Work scheduling failure.
    SchedulerError,

    // =========================
    // Generic / External
    // =========================

    /// I/O error (optional, for container integration later).
    Io,

    /// Catch-all error.
    ///
    /// Use sparingly.
    Other(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnexpectedEof => write!(f, "unexpected end of input"),
            Error::InvalidData(msg) => write!(f, "invalid data: {}", msg),
            Error::InvalidValue { name, value } => {
                write!(f, "invalid value for {}: {}", name, value)
            }

            Error::InvalidObu => write!(f, "invalid OBU"),
            Error::UnsupportedObuType(t) => write!(f, "unsupported OBU type: {}", t),
            Error::InvalidSequenceHeader => write!(f, "invalid sequence header"),
            Error::InvalidFrameHeader => write!(f, "invalid frame header"),

            Error::Unsupported(feature) => write!(f, "unsupported feature: {}", feature),
            Error::NotImplemented(feature) => write!(f, "not implemented: {}", feature),

            Error::EntropyFailure => write!(f, "entropy decoding failure"),
            Error::InvalidCdf => write!(f, "invalid CDF state"),

            Error::InvalidMotionVector => write!(f, "invalid motion vector"),
            Error::MissingReferenceFrame => write!(f, "missing reference frame"),
            Error::InvalidBuffer => write!(f, "invalid buffer"),

            Error::ThreadError => write!(f, "threading error"),
            Error::SchedulerError => write!(f, "scheduler error"),

            Error::Io => write!(f, "I/O error"),
            Error::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// Convenience helper for invalid data errors.
    #[inline(always)]
    pub fn invalid(msg: &'static str) -> Self {
        Error::InvalidData(msg)
    }

    /// Convenience helper for unimplemented features.
    #[inline(always)]
    pub fn unimplemented(feature: &'static str) -> Self {
        Error::NotImplemented(feature)
    }

    /// Convenience helper for unsupported features.
    #[inline(always)]
    pub fn unsupported(feature: &'static str) -> Self {
        Error::Unsupported(feature)
    }
}