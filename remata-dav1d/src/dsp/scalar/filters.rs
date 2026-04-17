//! Scalar filtering operations.
//!
//! Includes basic convolution-style filters used in:
//! - Loop filtering (deblocking)
//! - Restoration stages
//! - Interpolation helpers
//!
//! # Notes
//!
//! These implementations are intentionally straightforward.
//! SIMD versions must match output exactly.

/// Simple horizontal 2-tap filter.
///
/// Used as a building block for interpolation.
#[inline(always)]
pub fn filter2(a: i32, b: i32, w0: i32, w1: i32) -> i32 {
    (a * w0 + b * w1) >> 4
}

/// Simple 4-tap filter.
///
/// Common in AV1 interpolation filters.
#[inline(always)]
pub fn filter4(a: i32, b: i32, c: i32, d: i32, w: [i32; 4]) -> i32 {
    (a * w[0] + b * w[1] + c * w[2] + d * w[3]) >> 4
}

/// Clip value to 8-bit range.
#[inline(always)]
pub fn clamp8(x: i32) -> u8 {
    x.clamp(0, 255) as u8
}

/// Basic box blur (for testing / fallback filtering).
pub fn box_blur(src: &[u8], dst: &mut [u8], width: usize, height: usize, stride: usize) {
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let idx = y * stride + x;

            let sum = src[idx - 1]
                + src[idx + 1]
                + src[idx - stride]
                + src[idx + stride];

            dst[idx] = (sum / 4) as u8;
        }
    }
}