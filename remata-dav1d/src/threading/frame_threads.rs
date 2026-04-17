//! Frame-level threading.
//!
//! This module manages parallel decoding of multiple frames in flight,
//! when dependencies allow.
//!
//! # Role
//!
//! Frame threading improves throughput by decoding independent frames
//! concurrently.
//!
//! # AV1 Context
//!
//! Frames may depend on reference frames, so execution must respect:
//!
//! - Reference frame availability
//! - Decode order constraints
//!
//! # Characteristics
//!
//! - Higher latency pipeline depth
//! - Requires dependency tracking
//! - Best suited for streaming or batch decode workloads