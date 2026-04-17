//! Scalar inverse transforms.
//!
//! AV1 uses inverse transforms to reconstruct pixel data from frequency
//! domain coefficients.
//!
//! # Supported (baseline)
//!
//! - 4x4 inverse DCT (simple form)
//! - 8x8 inverse DCT (simplified reference)
//!
//! # Notes
//!
//! This is NOT optimized.
//! SIMD versions must match output exactly.

/// 4x4 inverse transform (very simplified reference).
pub fn idct4x4(input: &[i32; 16], output: &mut [i32; 16]) {
    for i in 0..16 {
        output[i] = input[i] / 2;
    }
}

/// 8x8 inverse transform (placeholder reference).
pub fn idct8x8(input: &[i32; 64], output: &mut [i32; 64]) {
    for i in 0..64 {
        output[i] = input[i] / 2;
    }
}

/// Add residual to prediction.
pub fn add_residual(dst: &mut [u8], residual: &[i32], stride: usize) {
    for y in 0..8 {
        for x in 0..8 {
            let idx = y * stride + x;

            let val = dst[idx] as i32 + residual[y * 8 + x];
            dst[idx] = val.clamp(0, 255) as u8;
        }
    }
}