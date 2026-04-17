//! Intra-frame prediction.
//!
//! Intra prediction reconstructs blocks using only already-decoded pixels
//! within the same frame.
//!
//! # AV1 Context
//!
//! Each block predicts its content from neighboring pixels using modes such as:
//!
//! - DC prediction
//! - Horizontal prediction
//! - Vertical prediction
//! - Directional angular prediction
//!
//! # Role
//!
//! Intra prediction is used for:
//! - Keyframes
//! - Intra-coded blocks inside inter frames
//!
//! # Characteristics
//!
//! - No dependency on reference frames
//! - Highly spatially local
//! - Very SIMD-friendly