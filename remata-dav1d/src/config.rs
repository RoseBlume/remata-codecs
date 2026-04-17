//! Decoder configuration.
//!
//! This module defines all user-configurable options for the decoder.
//!
//! # Design Goals
//!
//! - Sensible defaults (works out of the box)
//! - Low overhead (cheap to copy)
//! - Extensible without breaking API
//! - Separate policy (config) from mechanism (decoder)
//!
//! # Philosophy
//!
//! The config should:
//! - Control *how* decoding happens (performance, threading)
//! - NOT control *what* gets decoded (bitstream decides that)
//!
//! # Future Extensions
//!
//! This will grow to include:
//! - Threading strategies
//! - SIMD toggles
//! - Low-latency modes
//! - Debug/trace flags

/// Decoder configuration.
///
/// This struct controls performance and behavior of the decoder.
///
/// # Usage
///
/// ```
/// use remata_dav1d::config::Config;
///
/// let config = Config::default()
///     .with_threads(4)
///     .with_low_latency(true);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Config {
    /// Number of worker threads.
    ///
    /// - `0` = auto-detect (recommended default)
    /// - `1` = single-threaded
    pub threads: usize,

    /// Enable tile-based parallelism.
    pub tile_threads: bool,

    /// Enable frame-level parallelism.
    pub frame_threads: bool,

    /// Low-latency mode.
    ///
    /// Reduces buffering and reordering at the cost of compression efficiency.
    pub low_latency: bool,

    /// Enable SIMD optimizations.
    ///
    /// If disabled, only scalar paths will be used.
    pub enable_simd: bool,

    /// Debug logging.
    pub debug: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            threads: 0,              // auto
            tile_threads: true,
            frame_threads: false,    // harder to implement, off by default
            low_latency: false,
            enable_simd: true,
            debug: false,
        }
    }
}

impl Config {
    /// Create a new config with default values.
    #[inline(always)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set number of threads.
    #[inline(always)]
    pub fn with_threads(mut self, threads: usize) -> Self {
        self.threads = threads;
        self
    }

    /// Enable or disable tile threading.
    #[inline(always)]
    pub fn with_tile_threads(mut self, enabled: bool) -> Self {
        self.tile_threads = enabled;
        self
    }

    /// Enable or disable frame threading.
    #[inline(always)]
    pub fn with_frame_threads(mut self, enabled: bool) -> Self {
        self.frame_threads = enabled;
        self
    }

    /// Enable or disable low latency mode.
    #[inline(always)]
    pub fn with_low_latency(mut self, enabled: bool) -> Self {
        self.low_latency = enabled;
        self
    }

    /// Enable or disable SIMD.
    #[inline(always)]
    pub fn with_simd(mut self, enabled: bool) -> Self {
        self.enable_simd = enabled;
        self
    }

    /// Enable or disable debug mode.
    #[inline(always)]
    pub fn with_debug(mut self, enabled: bool) -> Self {
        self.debug = enabled;
        self
    }

    /// Resolve actual thread count.
    ///
    /// Converts `threads = 0` into a real number based on the system.
    ///
    /// # Notes
    ///
    /// This should be called internally by the decoder, not by users.
    pub fn resolved_threads(&self) -> usize {
        if self.threads == 0 {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
        } else {
            self.threads
        }
    }
}