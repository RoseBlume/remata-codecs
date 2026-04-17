//! Low-level mathematical utilities.
//!
//! This module provides fundamental math operations used throughout the
//! decoder, especially in DSP, transform, and prediction stages.
//!
//! # Role
//!
//! AV1 decoding requires many small, fast mathematical operations such as:
//!
//! - Fixed-point arithmetic
//! - Saturation and clamping helpers
//! - Integer square roots
//! - Bit manipulation utilities
//! - Linear interpolation helpers
//!
//! # Design Philosophy
//!
//! - Prefer integer math over floating point
//! - Avoid allocations entirely
//! - Ensure deterministic outputs across platforms
//! - Optimize for SIMD compatibility
//!
//! # AV1 Context
//!
//! Many operations here support:
//! - Motion compensation interpolation
//! - Transform scaling
//! - Loop filtering thresholds
//! - Quantization adjustments
//!
//! # Notes
//!
//! This module acts as the "mathematical backbone" of the decoder.
//! It must remain stable and carefully validated.

/// Fixed-point scaling factor used in many AV1 computations.
///
/// AV1 frequently uses fixed-point math instead of floating point for
/// determinism and performance reasons.
pub const FIXED_POINT_SHIFT: u32 = 14;

/// Integer linear interpolation helper.
///
/// Used in motion compensation and filtering operations.
///
/// Computes:
/// ```text
/// a * (1 - t) + b * t
/// ```
/// in fixed-point form.
pub fn lerp(a: i32, b: i32, t: i32) -> i32 {
    ((a * (256 - t)) + (b * t)) >> 8
}

/// Integer square root approximation.
///
/// Used in various prediction and normalization steps.
///
/// Returns the floor of √x.
pub fn isqrt(mut op: u32) -> u32 {
    let mut res = 0u32;
    let mut one = 1u32 << 30;

    while one > op {
        one >>= 2;
    }

    while one != 0 {
        if op >= res + one {
            op -= res + one;
            res = (res >> 1) + one;
        } else {
            res >>= 1;
        }
        one >>= 2;
    }

    res
}

/// Absolute difference helper.
///
/// Common in motion estimation and filtering.
pub fn abs_diff(a: i32, b: i32) -> i32 {
    (a - b).abs()
}

/// Clamp value into range.
///
/// Used heavily across prediction and reconstruction stages.
pub fn clamp_i32(x: i32, min: i32, max: i32) -> i32 {
    x.max(min).min(max)
}

/// Multiply two fixed-point values.
///
/// Assumes 14-bit fixed-point scaling.
pub fn fixed_mul(a: i32, b: i32) -> i32 {
    (a * b) >> FIXED_POINT_SHIFT
}