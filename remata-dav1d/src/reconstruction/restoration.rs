//! Loop restoration filters.
//!
//! AV1 uses restoration filters to improve visual quality after in-loop
//! filtering stages.
//!
//! # Role
//!
//! This module applies advanced post-processing filters such as:
//!
//! - Wiener filtering
//! - Self-guided restoration
//! - Non-linear adaptive filtering
//!
//! # Purpose
//!
//! Restoration improves:
//! - Smooth gradients
//! - Reduces compression artifacts
//! - Enhances fine detail stability
//!
//! # AV1 Context
//!
//! Restoration is applied after CDEF and before film grain synthesis.