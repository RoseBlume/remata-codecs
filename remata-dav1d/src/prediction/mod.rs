//! Prediction subsystem.
//!
//! This module implements intra-frame and inter-frame prediction logic,
//! which is the core of AV1 compression efficiency.
//!
//! # Role in Pipeline
//!
//! ```text
//! Parser → Prediction → Reconstruction → Output Frame
//! ```
//!
//! # Responsibilities
//!
//! - Intra prediction (within same frame)
//! - Inter prediction (motion-compensated from reference frames)
//! - Motion vector application
//! - Mode decision interpretation
//! - Block-level prediction synthesis
//!
//! # Design Goals
//!
//! - Bit-exact behavior with AV1 specification
//! - Clear separation between intra and inter paths
//! - SIMD-friendly block processing
//! - Deterministic output for all modes
//!
//! # Notes
//!
//! Prediction is one of the most performance-critical stages in the decoder.
//! Most SIMD optimization effort ultimately targets this layer.
pub mod inter;
pub mod intra;
pub mod motion;
pub mod wedge;
