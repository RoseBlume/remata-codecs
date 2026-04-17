//! Motion vector handling.
//!
//! Motion vectors define how blocks reference spatial offsets in previous
//! frames during inter prediction.
//!
//! # Role
//!
//! This module handles:
//! - Motion vector decoding
//! - Scaling and clamping
//! - Sub-pixel precision handling
//! - Reference frame coordinate mapping
//!
//! # AV1 Context
//!
//! Motion vectors are central to inter prediction and must be applied
//! precisely to ensure bit-exact reconstruction.
//!
//! # Notes
//!
//! Errors here propagate as visual tearing or frame corruption.