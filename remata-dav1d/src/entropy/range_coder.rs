//! Range-based arithmetic decoder.
//!
//! This module implements the core range decoding algorithm used in AV1.
//!
//! # Overview
//!
//! Range coding is a form of entropy decoding that maintains a numeric
//! interval `[low, high]` which shrinks as symbols are decoded.
//!
//! # Role
//!
//! It is responsible for:
//! - Reading bits from the bitstream
//! - Maintaining decoding state
//! - Producing raw probability decisions
//!
//! # AV1 Context
//!
//! All entropy-coded syntax elements ultimately pass through this layer.
//!
//! # Notes
//!
//! Accuracy is critical: any deviation breaks bitstream compatibility.
//! AV1 range decoder core.
//!
//! This module implements the entropy decoding engine used by AV1.
//!
//! It is responsible for:
//! - maintaining probability ranges
//! - decoding symbols from the bitstream
//! - renormalizing state
//!
//! All higher-level entropy decoding (CDFs, symbols) depend on this core.

use crate::bitstream::reader::BitReader;
use crate::error::{Result};

/// Maximum range value used in AV1 entropy coding.
const TOP_VALUE: u32 = 1 << 24;

/// Minimum allowed range before renormalization.
const BOTTOM_RANGE: u32 = 1 << 15;

/// Range decoder state.
///
/// Maintains the current entropy decoding interval and input buffer state.
#[derive(Debug)]
pub struct RangeDecoder<'a> {
    /// Current range size.
    pub range: u32,

    /// Current code value.
    pub value: u32,

    /// Bit-level input reader.
    pub reader: BitReader<'a>,
}

impl<'a> RangeDecoder<'a> {
    /// Creates a new range decoder from input bitstream.
    ///
    /// Initializes decoder state and primes the value buffer.
    pub fn new(reader: BitReader<'a>) -> Result<Self> {
        let mut dec = Self {
            range: TOP_VALUE,
            value: 0,
            reader,
        };

        dec.init()?;
        Ok(dec)
    }

    /// Initializes decoder by filling initial value buffer.
    fn init(&mut self) -> Result<()> {
        // AV1 initializes with 128-bit style priming (simplified here)
        for _ in 0..3 {
            self.value = (self.value << 8) | (self.reader.read_byte()? as u32);
        }
        Ok(())
    }

    /// Returns the current available range.
    #[inline(always)]
    pub fn get_range(&self) -> u32 {
        self.range
    }

    /// Returns current code value.
    #[inline(always)]
    pub fn get_value(&self) -> u32 {
        self.value
    }

    /// Normalizes decoder state.
    ///
    /// Ensures that range stays within valid bounds by shifting in new bits
    /// from the bitstream.
    #[inline]
    pub fn normalize(&mut self) -> Result<()> {
        while self.range < BOTTOM_RANGE {
            self.range <<= 8;
            self.value = (self.value << 8)
                | (self.reader.read_byte()? as u32);
        }

        Ok(())
    }

    /// Subtracts probability interval for symbol decoding.
    ///
    /// Returns whether symbol falls in lower or upper subrange.
    pub fn decode_bit(&mut self, prob: u16) -> Result<bool> {
        self.normalize()?;

        let split = 1 + (((self.range - 1) * (prob as u32)) >> 15);

        let bit = self.value >= split;

        if bit {
            self.range -= split;
            self.value -= split;
        } else {
            self.range = split;
        }

        Ok(bit)
    }

    /// Decode a symbol using a CDF probability model.
    ///
    /// This is the core AV1 entropy decoding primitive.
    pub fn decode_symbol(&mut self, cdf: &[u16]) -> Result<usize> {
        let mut low = 0usize;
        let mut high = cdf.len() - 1;

        loop {
            if low == high {
                return Ok(low);
            }

            let mid = (low + high) >> 1;
            let bit = self.decode_bit(cdf[mid])?;

            if bit {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
    }
}