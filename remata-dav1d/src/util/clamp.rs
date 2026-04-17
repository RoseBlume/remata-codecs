//! Clamp utilities for pixel and numeric safety.
//!
//! This module provides a collection of small, heavily inlined helpers used
//! throughout the decoder to constrain values within valid ranges.
//!
//! Clamping is *extremely common* in video decoding pipelines:
//!
//! - Preventing overflow when reconstructing pixels
//! - Ensuring values stay within bit-depth limits
//! - Avoiding undefined behavior in SIMD and arithmetic
//!
//! In AV1 decoding specifically, clamping is required after:
//!
//! - Inverse transforms
//! - Prediction + residual reconstruction
//! - Loop filtering
//! - Film grain synthesis
//!
//! # Design Goals
//!
//! - Zero-cost abstractions (fully inlined)
//! - No panics
//! - Branch-minimized where possible
//! - Clear semantics over cleverness
//!
//! # Bit Depth Context
//!
//! AV1 supports multiple bit depths:
//!
//! - 8-bit   → range: [0, 255]
//! - 10-bit  → range: [0, 1023]
//! - 12-bit  → range: [0, 4095]
//!
//! These helpers are used to enforce those constraints safely.

/// Clamp a value between a minimum and maximum (inclusive).
///
/// # Description
///
/// This is the fundamental clamp operation used everywhere in the decoder.
/// It ensures that `value` is always within `[min, max]`.
///
/// # Behavior
///
/// - If `value < min`, returns `min`
/// - If `value > max`, returns `max`
/// - Otherwise, returns `value`
///
/// # Examples
///
/// ```
/// use remata_dav1d::util::clamp::clamp;
///
/// assert_eq!(clamp(5, 0, 10), 5);
/// assert_eq!(clamp(-1, 0, 10), 0);
/// assert_eq!(clamp(20, 0, 10), 10);
/// ```
///
/// # Performance Notes
///
/// This function is marked `#[inline(always)]` because:
///
/// - It is called in extremely hot loops
/// - Function call overhead would be measurable
///
/// # Safety
///
/// This function is completely safe and does not panic.
///
/// # Usage in Decoder
///
/// Used in:
/// - Pixel reconstruction
/// - Loop filters
/// - Motion compensation
#[inline(always)]
pub fn clamp<T>(value: T, min: T, max: T) -> T
where
    T: PartialOrd,
{
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Clamp an `i32` to 8-bit unsigned range.
///
/// # Description
///
/// Converts a signed 32-bit integer into a valid 8-bit pixel value.
///
/// # Range
///
/// Output range: `[0, 255]`
///
/// # Examples
///
/// ```
/// use remata_dav1d::util::clamp::clamp_u8;
///
/// assert_eq!(clamp_u8(300), 255);
/// assert_eq!(clamp_u8(-20), 0);
/// assert_eq!(clamp_u8(128), 128);
/// ```
///
/// # Decoder Context
///
/// This is one of the most frequently used operations in 8-bit decode paths.
///
/// After reconstruction:
/// - Residuals may push values outside valid range
/// - This ensures valid output pixels
///
/// # Performance
///
/// Designed to compile to a minimal number of instructions.
///
/// Often optimized into:
/// - SIMD min/max
/// - Saturating instructions (on some architectures)
#[inline(always)]
pub fn clamp_u8(value: i32) -> u8 {
    clamp(value, 0, 255) as u8
}

/// Clamp an `i32` to 10-bit unsigned range.
///
/// # Range
///
/// `[0, 1023]`
///
/// # Usage
///
/// Used for high bit-depth AV1 streams.
///
/// # Notes
///
/// 10-bit is very common in HDR video.
#[inline(always)]
pub fn clamp_u10(value: i32) -> u16 {
    clamp(value, 0, 1023) as u16
}

/// Clamp an `i32` to 12-bit unsigned range.
///
/// # Range
///
/// `[0, 4095]`
///
/// # Usage
///
/// Used in professional / high dynamic range workflows.
#[inline(always)]
pub fn clamp_u12(value: i32) -> u16 {
    clamp(value, 0, 4095) as u16
}

/// Clamp a value to a signed range.
///
/// # Description
///
/// Useful when working with intermediate transform coefficients.
///
/// # Examples
///
/// ```
/// use remata_dav1d::util::clamp::clamp_i32;
///
/// assert_eq!(clamp_i32(50, -10, 10), 10);
/// assert_eq!(clamp_i32(-20, -10, 10), -10);
/// ```
#[inline(always)]
pub fn clamp_i32(value: i32, min: i32, max: i32) -> i32 {
    clamp(value, min, max)
}

/// Saturating add followed by clamp.
///
/// # Description
///
/// Adds two values and clamps the result into a given range.
///
/// This is commonly used in:
/// - Reconstruction (prediction + residual)
/// - Filter accumulation
///
/// # Example
///
/// ```
/// use remata_dav1d::util::clamp::clamp_add;
///
/// assert_eq!(clamp_add(200, 100, 0, 255), 255);
/// ```
#[inline(always)]
pub fn clamp_add(value: i32, add: i32, min: i32, max: i32) -> i32 {
    clamp(value + add, min, max)
}

/// Saturating subtraction followed by clamp.
///
/// # Description
///
/// Subtracts a value and clamps the result.
///
/// # Example
///
/// ```
/// use remata_dav1d::util::clamp::clamp_sub;
///
/// assert_eq!(clamp_sub(10, 20, 0, 255), 0);
/// ```
#[inline(always)]
pub fn clamp_sub(value: i32, sub: i32, min: i32, max: i32) -> i32 {
    clamp(value - sub, min, max)
}

/// Clamp to bit depth dynamically.
///
/// # Description
///
/// Clamps based on runtime bit depth.
///
/// # Arguments
///
/// - `value`: input value
/// - `bit_depth`: typically 8, 10, or 12
///
/// # Behavior
///
/// Computes:
///
/// ```text
/// max = (1 << bit_depth) - 1
/// ```
///
/// and clamps into `[0, max]`.
///
/// # Example
///
/// ```
/// use remata_dav1d::util::clamp::clamp_bd;
///
/// assert_eq!(clamp_bd(2000, 10), 1023);
/// ```
#[inline(always)]
pub fn clamp_bd(value: i32, bit_depth: u8) -> i32 {
    let max = (1 << bit_depth) - 1;
    clamp(value, 0, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_clamp() {
        assert_eq!(clamp(5, 0, 10), 5);
        assert_eq!(clamp(-1, 0, 10), 0);
        assert_eq!(clamp(11, 0, 10), 10);
    }

    #[test]
    fn test_clamp_u8() {
        assert_eq!(clamp_u8(300), 255);
        assert_eq!(clamp_u8(-10), 0);
    }

    #[test]
    fn test_clamp_bd() {
        assert_eq!(clamp_bd(5000, 12), 4095);
        assert_eq!(clamp_bd(-10, 8), 0);
    }
}