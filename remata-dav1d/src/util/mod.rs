//! Utility subsystem.
//!
//! This module provides foundational helper functionality used across the
//! entire AV1 decoder.
//!
//! # Role in Architecture
//!
//! ```text
//! util → used by ALL subsystems (dsp, transform, parser, reconstruction)
//! ```
//!
//! # Responsibilities
//!
//! - Mathematical helpers
//! - Logging utilities
//! - Clamping and numeric safety functions
//! - General-purpose low-level helpers
//!
//! # Design Goals
//!
//! - Zero dependency
//! - No architectural coupling to decode pipeline
//! - Fast, inlinable functions
//! - Safe, deterministic behavior
//!
//! # Notes
//!
//! This module should remain stable and minimal.
//! Anything domain-specific (AV1 logic) does NOT belong here.

pub mod clamp;
pub mod log;
pub mod math;