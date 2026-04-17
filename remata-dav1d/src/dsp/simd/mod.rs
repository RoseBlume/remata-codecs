//! SIMD acceleration layer (portable dispatch).
//!
//! This module provides architecture-agnostic SIMD dispatch for the decoder.
//!
//! # Purpose
//!
//! AV1 decoding is extremely compute-heavy (motion compensation, inverse transforms,
//! loop filtering). SIMD acceleration is critical for performance.
//!
//! # Architecture
//!
//! ```text
//!            ┌──────────────┐
//!            │   dispatch   │
//!            └──────┬───────┘
//!                   │
//!     ┌─────────────┼─────────────┐
//!     │             │             │
//!   x86            ARM           scalar
//! (AVX2/SSE2)     (NEON)        fallback
//! ```
//!
//! # Responsibilities
//!
//! - Detect CPU capabilities
//! - Route calls to optimized implementations
//! - Provide safe fallback scalar paths
//!
//! # Design Goals
//!
//! - Zero overhead dispatch in hot paths (after init)
//! - Feature-gated ISA modules
//! - Deterministic fallback behavior
//!
//! # Notes
//!
//! This layer does NOT implement algorithms.
//! It only selects the best available implementation.

pub mod dispatch;
#[cfg(target_arch = "x86_64")]
pub mod x86;

#[cfg(target_arch = "aarch64")]
pub mod arm;