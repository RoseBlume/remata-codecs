//! Scalar motion compensation.
//!
//! Motion compensation reconstructs pixel blocks using reference frames
//! and motion vectors.
//!
//! # AV1 Context
//!
//! Each block is predicted from:
//! - A reference frame
//! - A motion vector
//! - An interpolation filter
//!
//! # This Implementation
//!
//! This is a naive pixel copy / linear interpolation baseline.

use super::filters::clamp8;

/// Copy an 8x8 block (no motion).
#[inline]
pub fn mc_8x8(dst: &mut [u8], src: &[u8], stride: usize) {
    for y in 0..8 {
        let dst_row = y * stride;
        let src_row = y * stride;

        dst[dst_row..dst_row + 8]
            .copy_from_slice(&src[src_row..src_row + 8]);
    }
}

/// Simple bilinear interpolation (horizontal).
pub fn mc_blend_8x8(dst: &mut [u8], src: &[u8], stride: usize, weight: u8) {
    let w0 = 256 - weight as i32;
    let w1 = weight as i32;

    for y in 0..8 {
        for x in 0..8 {
            let a = src[y * stride + x] as i32;
            let b = src[y * stride + x + 1] as i32;

            let val = (a * w0 + b * w1) >> 8;
            dst[y * stride + x] = clamp8(val);
        }
    }
}