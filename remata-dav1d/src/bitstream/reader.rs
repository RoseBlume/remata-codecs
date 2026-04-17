//! Bit-level reader for AV1 bitstreams.
//!
//! This is one of the most critical components of the decoder.
//! It provides safe, efficient access to individual bits and bit ranges.
//!
//! # Design Goals
//!
//! - Fast (inlined, minimal branching)
//! - Safe (bounds-checked)
//! - Simple (predictable behavior)
//! - AV1-friendly (MSB-first)
//!
//! # Bit Order
//!
//! AV1 uses MSB-first bit packing.
//!
//! Example:
//!
//! ```text
//! Byte: 0b10110000
//! Bits: 1 0 1 1 0 0 0 0
//!       ↑
//!     first read_bit()
//! ```

use crate::error::{Error, Result};

/// Bit-level reader.
#[derive(Debug)]
pub struct BitReader<'a> {
    /// Underlying byte buffer.
    data: &'a [u8],

    /// Current byte position.
    byte_pos: usize,

    /// Current bit position within byte (0 = MSB, 7 = LSB).
    bit_pos: u8,
}

impl<'a> BitReader<'a> {
    /// Create a new bit reader.
    #[inline]
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_pos: 0,
        }
    }

    /// Returns true if we've reached end of buffer.
    #[inline(always)]
    pub fn is_eof(&self) -> bool {
        self.byte_pos >= self.data.len()
    }

    /// Ensure there is at least one bit available.
    #[inline(always)]
    fn ensure_bits(&self) -> Result<()> {
        if self.is_eof() {
            Err(Error::UnexpectedEof)
        } else {
            Ok(())
        }
    }

    /// Read a single bit.
    ///
    /// # Returns
    ///
    /// `0` or `1`
    #[inline(always)]
    pub fn read_bit(&mut self) -> Result<u8> {
        self.ensure_bits()?;

        let byte = self.data[self.byte_pos];
        let shift = 7 - self.bit_pos;
        let bit = (byte >> shift) & 1;

        self.bit_pos += 1;

        if self.bit_pos == 8 {
            self.bit_pos = 0;
            self.byte_pos += 1;
        }

        Ok(bit)
    }

    /// Read `n` bits (up to 64).
    ///
    /// # Arguments
    ///
    /// - `n`: number of bits (0–64)
    ///
    /// # Returns
    ///
    /// Value packed into lower bits of `u64`
    ///
    /// # Errors
    ///
    /// - EOF
    /// - Invalid bit count
    #[inline]
    pub fn read_bits(&mut self, n: u8) -> Result<u64> {
        if n > 64 {
            return Err(Error::invalid("cannot read more than 64 bits"));
        }

        let mut value = 0u64;

        for _ in 0..n {
            value = (value << 1) | (self.read_bit()? as u64);
        }

        Ok(value)
    }

    /// Align to next byte boundary.
    ///
    /// Discards remaining bits in current byte.
    #[inline(always)]
    pub fn align(&mut self) {
        if self.bit_pos != 0 {
            self.bit_pos = 0;
            self.byte_pos += 1;
        }
    }

    /// Read a full byte (aligned).
    ///
    /// Automatically aligns first.
    pub fn read_byte(&mut self) -> Result<u8> {
        self.align();

        if self.byte_pos >= self.data.len() {
            return Err(Error::UnexpectedEof);
        }

        let byte = self.data[self.byte_pos];
        self.byte_pos += 1;
        Ok(byte)
    }

    /// Read unsigned integer (n bits).
    ///
    /// Alias for clarity in parsing code.
    #[inline(always)]
    pub fn read_u(&mut self, n: u8) -> Result<u64> {
        self.read_bits(n)
    }

    /// Read signed integer (n bits, two's complement).
    ///
    /// # Behavior
    ///
    /// Interprets the highest bit as sign.
    ///
    /// # Example
    ///
    /// For 4 bits:
    ///
    /// ```text
    /// 0111 →  7
    /// 1111 → -1
    /// ```
    pub fn read_s(&mut self, n: u8) -> Result<i64> {
        if n == 0 {
            return Ok(0);
        }

        let value = self.read_bits(n)? as i64;
        let shift = 64 - n;

        // Sign-extend
        Ok((value << shift) >> shift)
    }

    /// Peek bits without consuming.
    ///
    /// # Notes
    ///
    /// Used rarely but helpful for lookahead.
    pub fn peek_bits(&self, n: u8) -> Result<u64> {
        let mut clone = self.clone();
        clone.read_bits(n)
    }

    /// Get current bit position (absolute).
    ///
    /// Useful for debugging / tracing.
    pub fn position(&self) -> usize {
        self.byte_pos * 8 + self.bit_pos as usize
    }

    /// Returns the current byte-aligned offset into the input buffer.
    ///
    /// # Behavior
    ///
    /// - If bit_pos == 0 → returns exact byte index
    /// - If bit_pos != 0 → returns next byte (i.e. logical read position)
    ///
    /// # Why this matters
    ///
    /// OBU + LEB128 operate on byte boundaries, while BitReader may be mid-bit.
    /// This gives a safe interop point without corrupting state.
    #[inline(always)]
    pub fn byte_offset(&self) -> usize {
        if self.bit_pos == 0 {
            self.byte_pos
        } else {
            // We are mid-byte; LEB128 must start at NEXT byte boundary
            self.byte_pos + 1
        }
    }

    /// Returns the underlying input buffer.
    ///
    /// This is useful for container-level parsing (OBU, LEB128),
    /// but should NOT be used for bit-level logic.
    #[inline(always)]
    pub fn data(&self) -> &[u8] {
        self.data
    }

    /// Returns the current byte-aligned position.
    ///
    /// If the reader is mid-byte, this returns the next byte boundary.
    /// This is required for interoperating with byte-based parsing
    /// (e.g., LEB128, OBU size fields).
    #[inline(always)]
    pub fn byte_pos(&self) -> usize {
        if self.bit_pos == 0 {
            self.byte_pos
        } else {
            self.byte_pos + 1
        }
    }

    /// Returns number of remaining bytes in the buffer,
    /// adjusted for current byte position.
    ///
    /// If mid-byte, the current byte is considered already consumed
    /// for container-level parsing purposes.
    #[inline(always)]
    pub fn remaining_bytes(&self) -> usize {
        if self.byte_pos >= self.data.len() {
            0
        } else if self.bit_pos == 0 {
            self.data.len() - self.byte_pos
        } else {
            self.data.len().saturating_sub(self.byte_pos + 1)
        }
    }
    
    /// Remaining bits.
    pub fn remaining_bits(&self) -> usize {
        (self.data.len().saturating_sub(self.byte_pos)) * 8 - self.bit_pos as usize
    }
}

impl<'a> Clone for BitReader<'a> {
    fn clone(&self) -> Self {
        Self {
            data: self.data,
            byte_pos: self.byte_pos,
            bit_pos: self.bit_pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_bit() {
        let data = [0b1010_0000];
        let mut r = BitReader::new(&data);

        assert_eq!(r.read_bit().unwrap(), 1);
        assert_eq!(r.read_bit().unwrap(), 0);
        assert_eq!(r.read_bit().unwrap(), 1);
        assert_eq!(r.read_bit().unwrap(), 0);
    }

    #[test]
    fn test_read_bits() {
        let data = [0b1101_0000];
        let mut r = BitReader::new(&data);

        assert_eq!(r.read_bits(4).unwrap(), 0b1101);
    }

    #[test]
    fn test_alignment() {
        let data = [0b1111_0000, 0b1010_1010];
        let mut r = BitReader::new(&data);

        let _ = r.read_bits(4).unwrap();
        r.align();

        assert_eq!(r.read_byte().unwrap(), 0b1010_1010);
    }

    #[test]
    fn test_signed() {
        let data = [0b1111_0000];
        let mut r = BitReader::new(&data);

        assert_eq!(r.read_s(4).unwrap(), -1);
    }

    #[test]
    fn test_eof() {
        let data = [];
        let mut r = BitReader::new(&data);

        assert!(r.read_bit().is_err());
    }
}

#[test]
fn test_read_bits_across_bytes() {
    let data = [0b1010_1010, 0b0101_0101];
    let mut r = BitReader::new(&data);

    assert_eq!(r.read_bits(8).unwrap(), 0b1010_1010);
    assert_eq!(r.read_bits(8).unwrap(), 0b0101_0101);
}

#[test]
fn test_read_bits_mixed() {
    let data = [0b1101_0110, 0b1000_0000];
    let mut r = BitReader::new(&data);

    assert_eq!(r.read_bits(3).unwrap(), 0b110);
    assert_eq!(r.read_bits(5).unwrap(), 0b10110);
    assert_eq!(r.read_bits(1).unwrap(), 1);
}

#[test]
fn test_align_noop() {
    let data = [0xAA];
    let mut r = BitReader::new(&data);

    r.align(); // already aligned
    assert_eq!(r.read_byte().unwrap(), 0xAA);
}

#[test]
fn test_peek_bits() {
    let data = [0b1111_0000];
    let mut r = BitReader::new(&data);

    assert_eq!(r.peek_bits(4).unwrap(), 0b1111);
    assert_eq!(r.read_bits(4).unwrap(), 0b1111);
}

#[test]
fn test_remaining_bits() {
    let data = [0xFF, 0x00];
    let mut r = BitReader::new(&data);

    assert_eq!(r.remaining_bits(), 16);
    let _ = r.read_bits(4).unwrap();
    assert_eq!(r.remaining_bits(), 12);
}

#[test]
fn test_position_tracking() {
    let data = [0xFF];
    let mut r = BitReader::new(&data);

    assert_eq!(r.position(), 0);
    let _ = r.read_bits(3).unwrap();
    assert_eq!(r.position(), 3);
}