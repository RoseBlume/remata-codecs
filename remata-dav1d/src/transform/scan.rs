//! Coefficient scan order handling.
//!
//! Transform coefficients are encoded in a specific order optimized for
//! entropy coding efficiency.
//!
//! # Role
//!
//! This module handles:
//! - Mapping between 1D entropy stream and 2D block layout
//! - Zig-zag and AV1-specific scan patterns
//! - Block size-dependent ordering
//!
//! # AV1 Context
//!
//! Different block types use different scan orders depending on:
//! - Transform type
//! - Block size
//! - Prediction mode
//!
//! # Importance
//!
//! Incorrect scan order results in severely corrupted reconstruction.