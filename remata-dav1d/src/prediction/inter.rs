//! Inter-frame prediction.
//!
//! Inter prediction reconstructs blocks using motion-compensated data
//! from previously decoded reference frames.
//!
//! # AV1 Context
//!
//! Each block is predicted using:
//!
//! - Reference frame index
//! - Motion vector (MV)
//! - Interpolation filter
//!
//! # Role
//!
//! Inter prediction is responsible for:
//! - Temporal redundancy removal
//! - Frame-to-frame motion modeling
//! - High compression efficiency
//!
//! # Complexity
//!
//! This is one of the most complex parts of the decoder due to:
//! - Sub-pixel motion vectors
//! - Multiple reference frames
//! - Compound prediction modes