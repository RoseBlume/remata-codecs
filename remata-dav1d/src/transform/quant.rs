//! Quantization inverse scaling.
//!
//! AV1 compresses coefficients using quantization.
//! This module reverses that process during decoding.
//!
//! # Role
//!
//! - Dequantize transform coefficients
//! - Apply quantization step sizes
//! - Restore approximate original signal magnitude
//!
//! # AV1 Context
//!
//! Quantization is lossy, meaning:
//! - Exact reconstruction is impossible
//! - Decoder must match encoder scaling rules exactly
//!
//! # Notes
//!
//! This stage directly impacts:
//! - Sharpness
//! - Compression artifacts
//! - Overall visual fidelity