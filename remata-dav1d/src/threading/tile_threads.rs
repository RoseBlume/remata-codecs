//! Tile-level threading.
//!
//! AV1 divides frames into spatial tiles that can be decoded independently.
//!
//! # Role
//!
//! This module distributes tile groups across worker threads.
//!
//! # AV1 Context
//!
//! Each tile:
//! - Contains a spatial region of a frame
//! - Can be decoded independently after headers are parsed
//!
//! # Benefits
//!
//! - High parallel efficiency within a single frame
//! - Reduced decode latency
//! - Better CPU cache utilization
//!
//! # Constraints
//!
//! - Requires shared reference frame access
//! - Must synchronize final frame assembly