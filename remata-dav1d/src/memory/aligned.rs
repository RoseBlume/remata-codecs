//! Aligned memory utilities.
//!
//! AV1 decoding benefits heavily from SIMD, which requires properly aligned
//! memory buffers for optimal performance.
//!
//! # Purpose
//!
//! This module provides helpers for:
//! - SIMD-aligned allocation
//! - Cache-line alignment
//! - Safe aligned slices
//!
//! # Notes
//!
//! Misaligned memory can degrade performance significantly on x86 and ARM.
