//! Reference frame management.
//!
//! AV1 uses inter-frame prediction, meaning frames depend on previously
//! decoded frames (reference frames).
//!
//! # Role
//!
//! This module manages:
//! - Storage of decoded reference frames
//! - Lookup by reference index
//! - Lifecycle management (refresh, replace)
//!
//! # AV1 Context
//!
//! Each frame may reference up to several previous frames for prediction.

use crate::api::frame::Frame;

/// Reference frame buffer.
#[derive(Debug)]
pub struct ReferenceFrames {
    /// Stored reference frames
    pub frames: Vec<Option<Frame>>,
}

impl ReferenceFrames {
    /// Create a new reference buffer.
    pub fn new(size: usize) -> Self {
        Self {
            frames: vec![None; size],
        }
    }

    /// Store a reference frame.
    pub fn store(&mut self, idx: usize, frame: Frame) {
        if let Some(slot) = self.frames.get_mut(idx) {
            *slot = Some(frame);
        }
    }

    /// Get reference frame.
    pub fn get(&self, idx: usize) -> Option<&Frame> {
        self.frames.get(idx)?.as_ref()
    }

    /// Clear all references.
    pub fn clear(&mut self) {
        for f in &mut self.frames {
            *f = None;
        }
    }

    /// Mark frame as refreshed (replace slot).
    pub fn refresh(&mut self, idx: usize, frame: Frame) {
        self.store(idx, frame);
    }
}