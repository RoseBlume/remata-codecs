//! Symbol decoding layer.
//!
//! This module maps entropy-coded values into meaningful syntax elements.
//!
//! # Role in Pipeline
//!
//! ```text
//! RangeCoder → CDF → Symbol → Parser
//! ```
//!
//! # Responsibilities
//!
//! - Decode syntax elements (modes, motion vectors, transforms)
//! - Interpret raw entropy outputs
//! - Provide structured values to parser layer
//!
//! # Notes
//!
//! This is a thin semantic layer over entropy decoding.
//! AV1 symbol decoding layer.
//!
//! Converts raw entropy bits into semantic syntax elements.


use crate::entropy::range_coder::RangeDecoder;
use crate::entropy::cdf::CdfTable;
use crate::entropy::context::Context;
use crate::error::Result;

/// Symbol decoder engine.
///
/// Converts entropy-coded values into AV1 syntax elements.
#[derive(Debug)]
pub struct SymbolDecoder<'a> {
    /// Range decoder backend.
    pub rc: RangeDecoder<'a>,

    /// Entropy context state.
    pub ctx: Context,
}

impl<'a> SymbolDecoder<'a> {
    /// Creates a new symbol decoder.
    pub fn new(rc: RangeDecoder<'a>) -> Self {
        Self {
            rc,
            ctx: Context::new(),
        }
    }

    /// Decodes a generic symbol using a CDF table.
    #[inline]
    pub fn decode(&mut self, cdf: &CdfTable) -> Result<usize> {
        let symbol = self.rc.decode_symbol(&cdf.cdf[..cdf.len])?;
        self.ctx.update(symbol);
        Ok(symbol)
    }

    /// Decodes a boolean flag using a probability value.
    #[inline]
    pub fn decode_bool(&mut self, prob: u16) -> Result<bool> {
        self.rc.decode_bit(prob)
    }

    // ------------------------------------------------------------
    // 🎯 Partition decoding
    // ------------------------------------------------------------

    /// Decodes block partition type.
    ///
    /// Determines how a superblock is subdivided.
    pub fn decode_partition(&mut self, cdf: &CdfTable) -> Result<u8> {
        let p = self.decode(cdf)?;
        Ok(p as u8)
    }

    // ------------------------------------------------------------
    // 🎯 Skip flags
    // ------------------------------------------------------------

    /// Decodes skip flag for a block.
    ///
    /// If true, residual is not decoded and prediction is used directly.
    pub fn decode_skip(&mut self, prob: u16) -> Result<bool> {
        self.decode_bool(prob)
    }

    // ------------------------------------------------------------
    // 🎯 Intra / Inter flags
    // ------------------------------------------------------------

    /// Decodes intra/inter prediction mode flag.
    ///
    /// - true → inter prediction
    /// - false → intra prediction
    pub fn decode_intra_inter(&mut self, prob: u16) -> Result<bool> {
        self.decode_bool(prob)
    }

    // ------------------------------------------------------------
    // 🎯 Coefficient decoding
    // ------------------------------------------------------------

    /// Decodes a transform coefficient symbol.
    ///
    /// This is the core entropy-driven residual decoding step.
    ///
    /// Returns coefficient value index (not dequantized value).
    pub fn decode_coeff(&mut self, cdf: &CdfTable) -> Result<i16> {
        let sym = self.decode(cdf)?;
        Ok(sym as i16)
    }
}