//! Reconstruction subsystem.
//!
//! This module performs final pixel reconstruction after prediction.
//! It applies in-loop and post-processing filters defined by the AV1
//! specification to produce the final decoded frame.
//!
//! # Role in Pipeline
//!
//! ```text
//! Prediction → Reconstruction → Display Frame
//! ```
//!
//! # Responsibilities
//!
//! - Apply inverse transforms (via transform module)
//! - Perform loop filtering (deblocking + CDEF)
//! - Apply restoration filters
//! - Add film grain synthesis
//! - Final pixel clamping and output preparation
//!
//! # Design Goals
//!
//! - Bit-exact compliance with AV1 spec
//! - Modular filter stages
//! - SIMD-friendly block operations
//! - Deterministic output
//!
//! # Notes
//!
//! Reconstruction is the final stage that ensures visual correctness.
//! Errors here directly affect decoded image quality.
pub mod cdef;
pub mod film_grain;
pub mod loop_filter;
pub mod restoration;
