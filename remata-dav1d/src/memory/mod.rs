//! Memory management subsystem.
//!
//! This module handles allocation, reuse, and lifetime management of all
//! decoding buffers used throughout the AV1 pipeline.
//!
//! # Role in Pipeline
//!
//! ```text
//! Decoder → Memory Pool → Frame Buffers → DSP / Reconstruction
//! ```
//!
//! # Responsibilities
//!
//! - Frame buffer allocation
//! - Reference frame storage
//! - Memory pooling for performance
//! - Alignment for SIMD operations
//!
//! # Design Goals
//!
//! - Minimize allocations during decode
//! - Ensure cache-friendly layouts
//! - Support reference frame reuse
//! - Provide SIMD-aligned buffers
//!
//! # Notes
//!
//! Memory is one of the most performance-critical subsystems in a decoder.
//! Allocation should be amortized, not per-operation.

pub mod aligned;
pub mod pool;
pub mod refs;