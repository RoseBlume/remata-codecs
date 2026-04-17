//! Lightweight logging utilities for the decoder.
//!
//! This module provides a minimal logging interface that can be used
//! throughout the decoder without introducing external dependencies.
//!
//! # Design Goals
//!
//! - Zero dependency
//! - Compile-time removable via feature flags
//! - Fast in release builds
//! - Useful during parser/debug development
//!
//! # Usage Philosophy
//!
//! Logging in a codec should be:
//!
//! - Cheap in release builds
//! - Verbose only when explicitly enabled
//! - Safe for hot decode paths
//!
//! # Integration
//!
//! Typically controlled via the `debug` feature flag.

use std::fmt;

/// Log levels used by the decoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Extremely verbose debugging (bitstream, parser traces)
    Trace,

    /// General debug information
    Debug,

    /// Normal runtime information
    Info,

    /// Recoverable issues or unexpected states
    Warn,

    /// Fatal errors
    Error,
}

/// Core logging function.
///
/// In debug mode, this prints to stdout.
/// In release mode, this is compiled out unless explicitly enabled.
#[inline(always)]
pub fn log(level: LogLevel, msg: impl fmt::Display) {
    #[cfg(feature = "debug")]
    {
        use std::io::{self, Write};

        let prefix = match level {
            LogLevel::Trace => "[TRACE]",
            LogLevel::Debug => "[DEBUG]",
            LogLevel::Info => "[INFO ]",
            LogLevel::Warn => "[WARN ]",
            LogLevel::Error => "[ERROR]",
        };

        let mut out = io::stdout().lock();
        let _ = writeln!(out, "{} {}", prefix, msg);
    }

    #[cfg(not(feature = "debug"))]
    {
        let _ = level;
        let _ = msg;
    }
}

/// Convenience macro for trace logging.
#[macro_export]
macro_rules! trace {
    ($($arg:tt)*) => {
        $crate::util::log::log(
            $crate::util::log::LogLevel::Trace,
            format_args!($($arg)*),
        )
    };
}

/// Convenience macro for debug logging.
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        $crate::util::log::log(
            $crate::util::log::LogLevel::Debug,
            format_args!($($arg)*),
        )
    };
}

/// Convenience macro for info logging.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        $crate::util::log::log(
            $crate::util::log::LogLevel::Info,
            format_args!($($arg)*),
        )
    };
}

/// Convenience macro for warnings.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {
        $crate::util::log::log(
            $crate::util::log::LogLevel::Warn,
            format_args!($($arg)*),
        )
    };
}

/// Convenience macro for errors.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {
        $crate::util::log::log(
            $crate::util::log::LogLevel::Error,
            format_args!($($arg)*),
        )
    };
}