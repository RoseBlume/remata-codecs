//! Transform subsystem.
//!
//! This module implements inverse transforms used in AV1 decoding to
//! reconstruct spatial pixel data from frequency-domain coefficients.
//!
//! # Role in Pipeline
//!
//! ```text
//! Entropy → Coefficients → Inverse Transform → Spatial Pixels
//! ```
//!
//! # Responsibilities
//!
//! - Inverse discrete cosine transform (IDCT)
//! - Inverse asymmetric discrete sine transform (ADST variants)
//! - Quantization inverse scaling
//! - Scan order handling
//!
//! # Design Goals
//!
//! - Bit-exact AV1 compliance
//! - Multiple block size support (4x4 → 64x64)
//! - SIMD-friendly decomposition
//! - Deterministic numerical output
//!
//! # Notes
//!
//! Transform correctness is critical: even small numerical errors
//! propagate visibly into reconstruction artifacts.
pub mod inverse;
pub mod quant;
pub mod scan;