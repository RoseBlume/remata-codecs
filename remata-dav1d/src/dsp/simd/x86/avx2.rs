//! AVX2 SIMD backend (256-bit vector operations).
//!
//! This module contains high-performance implementations of
//! compute-heavy AV1 operations using AVX2 instructions.
//!
//! # Target
//!
//! - x86_64 CPUs with AVX2 support
//!
//! # Use Cases
//!
//! - Motion compensation
//! - Inverse transforms
//! - Loop filtering
//! - Pixel blending
//!
//! # Performance Notes
//!
//! AVX2 offers significant throughput improvements over SSE2,
//! especially for block-based operations (8x8, 16x16, 32x32).
