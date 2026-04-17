//! SSE2 SIMD backend (128-bit vector operations).
//!
//! This module provides baseline SIMD acceleration for x86_64 systems
//! that do not support AVX2.
//!
//! # Role
//!
//! SSE2 acts as the compatibility SIMD layer.
//! It ensures that all x86_64 CPUs benefit from vectorization.
//!
//! # Performance
//!
//! - Slower than AVX2
//! - Still significantly faster than scalar
//!
//! # Coverage
//!
//! - Motion compensation
//! - Basic filtering
//! - Pixel operations
