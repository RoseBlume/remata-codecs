//! Timestamp utilities for the decoder.
//!
//! This module defines time-related types used throughout the decoding pipeline.
//!
//! # Concepts
//!
//! Video decoding uses multiple time representations:
//!
//! - **PTS (Presentation Timestamp)** → when to display a frame
//! - **DTS (Decode Timestamp)** → when to decode a frame
//! - **Duration** → how long a frame is displayed
//!
//! # Why this matters
//!
//! AV1 streams may:
//! - Reorder frames (especially with B-frames)
//! - Have variable frame durations
//! - Use arbitrary timebases
//!
//! # Design Goals
//!
//! - Lightweight (Copy types)
//! - No floating point (avoid precision issues)
//! - Container-agnostic
//! - Easy conversion to seconds when needed

/// A rational timebase.
///
/// Represents `num / den` seconds per unit.
///
/// # Example
///
/// ```
/// use remata_dav1d::api::timestamp::Timebase;
///
/// // 1/1000 → milliseconds
/// let tb = Timebase::new(1, 1000);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timebase {
    /// Numerator
    pub num: u32,
    /// Denominator
    pub den: u32,
}

impl Timebase {
    /// Create a new timebase.
    pub const fn new(num: u32, den: u32) -> Self {
        Self { num, den }
    }

    /// Convert a timestamp value into seconds (f64).
    ///
    /// # Notes
    ///
    /// Floating point is only used at the boundary for display/logging.
    pub fn to_seconds(self, value: i64) -> f64 {
        (value as f64) * (self.num as f64) / (self.den as f64)
    }
}

impl Default for Timebase {
    /// Default to microseconds (1/1_000_000).
    fn default() -> Self {
        Self { num: 1, den: 1_000_000 }
    }
}

/// A timestamp value.
///
/// Wrapper around `i64` to make intent explicit.
///
/// # Notes
///
/// - Can represent PTS or DTS
/// - May be negative in some streams
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(i64);

impl Timestamp {
    /// Create a new timestamp.
    #[inline(always)]
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Get raw value.
    #[inline(always)]
    pub const fn value(self) -> i64 {
        self.0
    }

    /// Convert to seconds using a timebase.
    #[inline(always)]
    pub fn to_seconds(self, tb: Timebase) -> f64 {
        tb.to_seconds(self.0)
    }
}

impl From<i64> for Timestamp {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

/// Frame timing information.
///
/// This bundles all timing-related metadata for a frame or packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    /// Presentation timestamp
    pub pts: Option<Timestamp>,

    /// Decode timestamp
    pub dts: Option<Timestamp>,

    /// Frame duration
    pub duration: Option<Timestamp>,

    /// Timebase used for interpretation
    pub timebase: Timebase,
}

impl Timing {
    /// Create empty timing with default timebase.
    pub fn new() -> Self {
        Self {
            pts: None,
            dts: None,
            duration: None,
            timebase: Timebase::default(),
        }
    }

    /// Set PTS.
    #[inline(always)]
    pub fn with_pts(mut self, pts: Timestamp) -> Self {
        self.pts = Some(pts);
        self
    }

    /// Set DTS.
    #[inline(always)]
    pub fn with_dts(mut self, dts: Timestamp) -> Self {
        self.dts = Some(dts);
        self
    }

    /// Set duration.
    #[inline(always)]
    pub fn with_duration(mut self, duration: Timestamp) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Set timebase.
    #[inline(always)]
    pub fn with_timebase(mut self, tb: Timebase) -> Self {
        self.timebase = tb;
        self
    }
}

impl Default for Timing {
    fn default() -> Self {
        Self::new()
    }
}