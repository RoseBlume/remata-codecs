//! In-loop deblocking filter.
//!
//! The loop filter reduces blocking artifacts at block boundaries caused
//! by block-based transform coding.
//!
//! # Role
//!
//! Applied immediately after prediction + transform reconstruction:
//!
//! - Smooths block edges
//! - Preserves sharp edges where appropriate
//! - Improves visual quality
//!
//! # AV1 Context
//!
//! The loop filter operates on:
//! - Vertical edges
//! - Horizontal edges
//! - Based on strength derived from quantization parameters
//!
//! # Complexity
//!
//! This stage is highly sensitive to:
//! - Block boundaries
//! - Motion activity
//! - Quantization strength