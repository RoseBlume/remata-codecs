//! x86 SIMD backend (AVX2 / SSE2).
//!
//! This module contains all x86-specific SIMD implementations.
//!
//! # Organization
//!
//! ```text
//! x86/
//! ├── avx2/   → 256-bit SIMD (high performance)
//! └── sse2/   → 128-bit SIMD (baseline)
//! ```
//!
//! # Design Goals
//!
//! - Separate ISA implementations cleanly
//! - Avoid mixing AVX2 and SSE2 logic
//! - Enable compile-time feature gating
//!
//! # Notes
//!
//! - AVX2 is preferred when available
//! - SSE2 is guaranteed fallback on x86_64

pub mod avx2;
pub mod sse2;