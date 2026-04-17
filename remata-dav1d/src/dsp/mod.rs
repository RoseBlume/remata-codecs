//! Digital Signal Processing (DSP) subsystem.
//!
//! This module contains all performance-critical pixel processing logic
//! used throughout the AV1 decoder.
//!
//! # Role in Architecture
//!
//! ```text
//! Prediction → DSP → Reconstruction → Output Frame
//! ```
//!
//! # Responsibilities
//!
//! - Motion compensation
//! - Intra prediction support functions
//! - Filtering operations (loop filter, interpolation)
//! - Transform-related numeric helpers
//! - SIMD acceleration dispatch
//!
//! # Design Goals
//!
//! - Maximum performance in hot paths
//! - Clear separation between scalar and SIMD implementations
//! - Bit-exact consistency across all backends
//! - Easy extensibility for new ISAs (AVX2, SSE2, NEON)
//!
//! # Architecture
//!
//! ```text
//! dsp/
//! ├── scalar   → reference implementations
//! ├── simd     → architecture-specific optimizations
//! └── mod.rs   → dispatch + abstraction layer
//! ```
//!
//! # Notes
//!
//! DSP is the primary performance bottleneck in AV1 decoding.
//! All SIMD optimization effort converges here.

#[cfg(feature = "simd")]
pub mod simd;

pub mod scalar;