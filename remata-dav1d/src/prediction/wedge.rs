//! Wedge and compound prediction support.
//!
//! AV1 supports compound prediction modes where two predictors are blended
//! using spatial masks (wedges).
//!
//! # Role
//!
//! This module handles:
//! - Weighted blending of two prediction sources
//! - Wedge mask interpretation
//! - Compound mode evaluation
//!
//! # Purpose
//!
//! Compound prediction improves compression efficiency by:
//! - Combining multiple motion hypotheses
//! - Reducing prediction error
//!
//! # Complexity
//!
//! This is a high-performance blending stage that benefits heavily from SIMD.