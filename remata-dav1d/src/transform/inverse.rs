//! Inverse transform implementations.
//!
//! This module performs the mathematical inversion of transform-coded
//! coefficients back into spatial domain pixels.
//!
//! # AV1 Context
//!
//! AV1 uses multiple transform types:
//!
//! - IDCT (Discrete Cosine Transform)
//! - ADST (Asymmetric Discrete Sine Transform)
//! - Identity transform (for lossless or special cases)
//!
//! # Role
//!
//! This stage is responsible for:
//! - Converting frequency coefficients into pixel residuals
//! - Supporting multiple transform sizes
//! - Handling transform type selection per block
//!
//! # Complexity
//!
//! This is one of the most mathematically intensive parts of decoding
//! and is heavily optimized in SIMD implementations.