//! Threading and parallel decode subsystem.
//!
//! This module manages parallel execution of AV1 decoding work units,
//! including frame-level and tile-level parallelism.
//!
//! # Role in Pipeline
//!
//! ```text
//! Decoder → Scheduler → Frame Threads / Tile Threads → DSP + Reconstruction
//! ```
//!
//! # Responsibilities
//!
//! - Distribute decode work across CPU cores
//! - Coordinate frame and tile parallelism
//! - Manage synchronization between dependent stages
//! - Prevent race conditions in reference frame usage
//!
//! # Design Goals
//!
//! - Maximize CPU utilization
//! - Minimize synchronization overhead
//! - Preserve deterministic decode order
//! - Support configurable threading modes
//!
//! # Notes
//!
//! AV1 supports multiple parallelism strategies:
//! - Frame-level parallelism
//! - Tile-level parallelism
//! - Wavefront-style decoding (future extension)
pub mod frame_threads;
pub mod scheduler;
pub mod tile_threads;