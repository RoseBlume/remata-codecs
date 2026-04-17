//! Decode scheduler.
//!
//! This module orchestrates the execution of decoding tasks across threads.
//!
//! # Role
//!
//! The scheduler is responsible for:
//!
//! - Assigning work units (frames, tiles)
//! - Managing dependencies between tasks
//! - Balancing load across worker threads
//! - Ensuring correct execution order
//!
//! # Execution Model
//!
//! ```text
//! Input Queue → Scheduler → Worker Threads → Output Frames
//! ```
//!
//! # Key Challenges
//!
//! - Dependency tracking (reference frames)
//! - Avoiding thread contention
//! - Maintaining deterministic output ordering
//!
//! # Design Goals
//!
//! - Low scheduling overhead
//! - Predictable execution order
//! - Scalability across cores