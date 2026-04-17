//! Entropy context modeling.
//!
//! AV1 uses context-adaptive probability models to improve compression efficiency.
//!
//! This module stores, updates, and derives entropy contexts based on:
//! - block structure (partitioning)
//! - prediction mode hints
//! - local texture complexity
//! - motion activity
//!
//! Contexts determine which CDF model is selected during decoding.

/// Context identifier used for selecting CDF models.
///
/// Each syntax element (partition, mode, coeff) may have multiple contexts.
pub type ContextId = usize;

/// Block-aware entropy context state.
///
/// This is the central adaptive state used by entropy decoding.
#[derive(Debug, Copy, Clone, Default)]
pub struct Context {
    /// Current context index used for CDF selection.
    pub id: ContextId,

    /// Internal adaptive state value.
    ///
    /// Influences probability model evolution over time.
    pub state: u8,

    /// Block complexity estimate (0–255).
    ///
    /// Higher values indicate more spatial detail.
    pub complexity: u8,

    /// Motion activity estimate (0–255).
    ///
    /// Higher values indicate stronger inter prediction likelihood.
    pub motion: u8,

    /// Partition depth influence.
    ///
    /// Deeper blocks tend to have different entropy characteristics.
    pub depth: u8,
}

impl Context {
    /// Creates a new default entropy context.
    pub fn new() -> Self {
        Self {
            id: 0,
            state: 0,
            complexity: 0,
            motion: 0,
            depth: 0,
        }
    }

    // ------------------------------------------------------------
    // 🎯 Core update logic (existing behavior preserved)
    // ------------------------------------------------------------

    /// Updates context based on decoded symbol.
    ///
    /// This maintains backward compatibility with simple entropy updates.
    pub fn update(&mut self, symbol: usize) {
        self.state = ((self.state as usize + symbol) % 8) as u8;
        self.id = self.state as usize;
    }

    /// Returns current context index.
    pub fn id(&self) -> usize {
        self.id
    }

    // ------------------------------------------------------------
    // 🧱 Block-aware context tracking (NEW)
    // ------------------------------------------------------------

    /// Updates context using block partitioning information.
    ///
    /// This links entropy modeling directly with spatial structure.
    pub fn update_from_partition(&mut self, depth: usize, is_split: bool) {
        self.depth = depth as u8;

        if is_split {
            self.complexity = self.complexity.saturating_add(2);
        } else {
            self.complexity = self.complexity.saturating_sub(1);
        }

        self.recompute_id();
    }

    /// Updates context using motion activity signal.
    ///
    /// Used by inter prediction to bias entropy models.
    pub fn update_motion(&mut self, has_motion: bool) {
        if has_motion {
            self.motion = self.motion.saturating_add(3);
        } else {
            self.motion = self.motion.saturating_sub(1);
        }

        self.recompute_id();
    }

    /// Updates context using prediction mode hint.
    ///
    /// Helps separate intra vs inter probability spaces.
    pub fn update_prediction_mode(&mut self, is_intra: bool) {
        if is_intra {
            self.state = self.state.saturating_add(1);
        } else {
            self.state = self.state.saturating_sub(1);
        }

        self.recompute_id();
    }

    // ------------------------------------------------------------
    // 🧠 Internal model
    // ------------------------------------------------------------

    /// Recomputes context index from internal state.
    ///
    /// This is the mapping layer between:
    /// - spatial features
    /// - entropy CDF selection
    fn recompute_id(&mut self) {
        let combined = (self.state as usize)
            + (self.complexity as usize / 8)
            + (self.motion as usize / 8)
            + (self.depth as usize);

        self.id = combined % 16;
    }
}