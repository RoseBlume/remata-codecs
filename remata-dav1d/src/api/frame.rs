//! Decoded frame abstraction.
//!
//! A `Frame` represents a fully (or partially) decoded AV1 frame output
//! from the decoder.
//!
//! # Responsibilities
//!
//! - Store pixel data (YUV planes)
//! - Track frame metadata (timestamps, type, dimensions)
//! - Support multiple bit depths (8/10/12)
//! - Provide safe access to pixel buffers
//!
//! # Memory Layout
//!
//! AV1 uses planar YUV:
//!
//! - Plane 0 → Y (luma)
//! - Plane 1 → U (chroma)
//! - Plane 2 → V (chroma)
//!
//! Each plane has:
//! - Data buffer
//! - Stride (bytes per row)
//!
//! # Design Goals
//!
//! - Zero-cost abstractions
//! - Safe access (no raw pointers exposed)
//! - Alignment-friendly for SIMD
//! - Extendable for threading + reference frames

use std::sync::Arc;

/// Pixel storage format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// 4:2:0 chroma subsampling
    Yuv420,
    /// 4:2:2 chroma subsampling
    Yuv422,
    /// 4:4:4 chroma (no subsampling)
    Yuv444,
}

/// Bit depth of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitDepth {
    /// Bit Depth of 8
    Depth8,
    /// Bit Depth of 10
    Depth10,
    /// Bit Depth of 12
    Depth12,
}

impl BitDepth {
    /// Maximum value for this bit depth.
    #[inline(always)]
    pub fn max_value(self) -> u16 {
        match self {
            BitDepth::Depth8 => 255,
            BitDepth::Depth10 => 1023,
            BitDepth::Depth12 => 4095,
        }
    }
}

/// A single image plane (Y, U, or V).
#[derive(Clone, Debug)]
pub struct Plane {
    /// Raw pixel data
    data: Arc<[u8]>,

    /// Bytes per row
    stride: usize,

    /// Width in pixels
    width: usize,

    /// Height in pixels
    height: usize,
}

impl Plane {
    /// Create a new plane.
    pub fn new(data: Arc<[u8]>, stride: usize, width: usize, height: usize) -> Self {
        Self {
            data,
            stride,
            width,
            height,
        }
    }

    /// Raw data slice.
    #[inline(always)]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Stride in bytes.
    #[inline(always)]
    pub fn stride(&self) -> usize {
        self.stride
    }

    /// Width in pixels.
    #[inline(always)]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in pixels.
    #[inline(always)]
    pub fn height(&self) -> usize {
        self.height
    }

    /// Get a row slice.
    #[inline(always)]
    pub fn row(&self, y: usize) -> &[u8] {
        let start = y * self.stride;
        &self.data[start..start + self.stride]
    }
}

/// A decoded AV1 frame.
///
/// # Notes
///
/// - Planes are stored in YUV order
/// - Uses `Arc` for cheap cloning
/// - Safe to share across threads
#[derive(Clone, Debug)]
pub struct Frame {
    /// Luma plane
    y: Plane,

    /// Chroma U plane
    u: Plane,

    /// Chroma V plane
    v: Plane,

    /// Frame width (luma)
    width: usize,

    /// Frame height (luma)
    height: usize,

    /// Pixel format
    format: PixelFormat,

    /// Bit depth
    bit_depth: BitDepth,

    /// Presentation timestamp
    pts: Option<i64>,

    /// Duration
    duration: Option<i64>,

    /// Whether this is a keyframe
    is_keyframe: bool,
}

impl Frame {
    /// Create a new frame.
    pub fn new(
        y: Plane,
        u: Plane,
        v: Plane,
        width: usize,
        height: usize,
        format: PixelFormat,
        bit_depth: BitDepth,
    ) -> Self {
        Self {
            y,
            u,
            v,
            width,
            height,
            format,
            bit_depth,
            pts: None,
            duration: None,
            is_keyframe: false,
        }
    }

    /// Get luma plane.
    #[inline(always)]
    pub fn y(&self) -> &Plane {
        &self.y
    }

    /// Get U plane.
    #[inline(always)]
    pub fn u(&self) -> &Plane {
        &self.u
    }

    /// Get V plane.
    #[inline(always)]
    pub fn v(&self) -> &Plane {
        &self.v
    }

    /// Frame width.
    #[inline(always)]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Frame height.
    #[inline(always)]
    pub fn height(&self) -> usize {
        self.height
    }

    /// Pixel format.
    #[inline(always)]
    pub fn format(&self) -> PixelFormat {
        self.format
    }

    /// Bit depth.
    #[inline(always)]
    pub fn bit_depth(&self) -> BitDepth {
        self.bit_depth
    }

    /// Presentation timestamp.
    #[inline(always)]
    pub fn pts(&self) -> Option<i64> {
        self.pts
    }

    /// Duration.
    #[inline(always)]
    pub fn duration(&self) -> Option<i64> {
        self.duration
    }

    /// Is keyframe.
    #[inline(always)]
    pub fn is_keyframe(&self) -> bool {
        self.is_keyframe
    }

    /// Set PTS.
    pub fn with_pts(mut self, pts: i64) -> Self {
        self.pts = Some(pts);
        self
    }

    /// Set duration.
    pub fn with_duration(mut self, duration: i64) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Mark as keyframe.
    pub fn with_keyframe(mut self, key: bool) -> Self {
        self.is_keyframe = key;
        self
    }
}