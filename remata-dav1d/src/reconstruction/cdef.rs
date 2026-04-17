//! Constrained Directional Enhancement Filter (CDEF).
//!
//! CDEF is an in-loop filter used in AV1 to reduce ringing artifacts
//! and improve directional edge clarity.
//!
//! # Role
//!
//! - Reduces ringing artifacts from transform coding
//! - Enhances directional edges
//! - Applies per-block adaptive filtering
//!
//! # AV1 Context
//!
//! CDEF operates after loop filtering but before restoration:
//!
//! ```text
//! Prediction → Transform → Loop Filter → CDEF → Restoration
//! ```
//!
//! # Key Idea
//!
//! - Detect edge direction
//! - Apply directional smoothing
//! - Preserve sharp structure