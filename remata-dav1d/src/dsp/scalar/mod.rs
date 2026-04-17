//! Scalar DSP implementations (reference backend).
//!
//! This module contains the pure Rust, non-SIMD implementations of all
//! signal processing operations used in the AV1 decoder.
//!
//! # Purpose
//!
//! Scalar code is the **reference implementation**:
//! - Must be correct above all else
//! - Used as fallback when SIMD is unavailable
//! - Used for validation against optimized paths
//!
//! # Design Goals
//!
//! - Readable and verifiable
//! - Deterministic output
//! - No unsafe code
//! - Bit-exact compatibility with SIMD versions
//!
//! # Structure
//!
//! ```text
//! scalar/
//! ├── mc         → motion compensation
//! ├── filters    → loop filters / convolution
//! └── transform  → inverse transforms
//! ```

pub mod filters;
pub mod mc;
pub mod transform;