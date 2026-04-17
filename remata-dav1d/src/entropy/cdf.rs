//! Cumulative Distribution Function (CDF) tables.
//!
//! AV1 uses adaptive probability models stored as CDFs.
//! These tables drive entropy decoding decisions.
//!
//! # Role
//!
//! CDFs define the probability distribution for:
//! - Block modes
//! - Motion vectors
//! - Transform types
//! - Coefficient levels
//!
//! # Structure
//!
//! A CDF is a monotonically increasing array representing cumulative
//! probabilities scaled to a fixed range.

/// Maximum number of symbols per CDF.
pub const MAX_CDF_SIZE: usize = 16;

/// A CDF table representing cumulative probabilities.
///
/// Values are stored in fixed-point (15-bit scale).
#[derive(Debug, Clone, Copy)]
pub struct CdfTable {
    /// Cumulative probability values.
    pub cdf: [u16; MAX_CDF_SIZE],

    /// Number of valid entries.
    pub len: usize,
}

impl CdfTable {
    /// Creates a new uniform CDF.
    pub fn uniform(len: usize) -> Self {
        let mut cdf = [0u16; MAX_CDF_SIZE];

        for i in 0..len {
            cdf[i] = ((i + 1) * (32768 / len)) as u16;
        }

        Self { cdf, len }
    }

    /// Returns probability threshold at index.
    pub fn get(&self, idx: usize) -> u16 {
        self.cdf[idx]
    }

    /// Updates CDF toward observed symbol (adaptive update).
    pub fn update(&mut self, symbol: usize) {
        if symbol >= self.len {
            return;
        }

        let mut prev = 0u16;

        for i in 0..self.len {
            let target = if i <= symbol { 1 } else { 0 };
            let updated = self.cdf[i] as i32 + (target - 1) * 2;

            self.cdf[i] = updated.clamp(prev as i32, 32768) as u16;
            prev = self.cdf[i];
        }
    }
}


#[cfg(test)]
mod tests {
    use crate::entropy::cdf::CdfTable;

    #[test]
    fn cdf_uniform_build() {
        let cdf = CdfTable::uniform(4);
        assert_eq!(cdf.len, 4);
    }

    #[test]
    fn context_update() {
        let mut ctx = crate::entropy::context::Context::new();
        ctx.update(3);
        assert_ne!(ctx.id(), 0);
    }
}