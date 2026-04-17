//! LEB128 (Little Endian Base 128) decoding.
//!
//! AV1 uses unsigned LEB128 for encoding sizes (e.g., OBU lengths).
//!
//! # Format
//!
//! Each byte:
//! - Lower 7 bits → data
//! - MSB (bit 7) → continuation flag
//!
//! ```text
//! 0xxxxxxx → last byte
//! 1xxxxxxx → more bytes follow
//! ```
//!
//! # Example
//!
//! ```text
//! 0xE5 0x8E 0x26 → 624485
//! ```

use crate::error::{Error, Result};

/// Read an unsigned LEB128 value.
///
/// # Behavior
///
/// - Reads up to 8 bytes (max for AV1)
/// - Stops when MSB = 0
///
/// # Errors
///
/// - Unexpected EOF
/// - Overflow / too many bytes
pub fn read_uleb128(data: &[u8], offset: &mut usize) -> Result<u64> {
    let mut result: u64 = 0;
    let mut shift = 0;

    for i in 0..8 {
        if *offset >= data.len() {
            return Err(Error::UnexpectedEof);
        }

        let byte = data[*offset];
        *offset += 1;

        let value = (byte & 0x7F) as u64;
        result |= value << shift;

        // If MSB is not set, this is the last byte
        if (byte & 0x80) == 0 {
            return Ok(result);
        }

        shift += 7;

        // Prevent overflow
        if shift >= 64 {
            return Err(Error::invalid("LEB128 overflow"));
        }

        // AV1 restricts to max 8 bytes
        if i == 7 {
            return Err(Error::invalid("LEB128 too large"));
        }
    }

    Err(Error::invalid("invalid LEB128"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_byte() {
        let data = [0x7F];
        let mut offset = 0;

        let val = read_uleb128(&data, &mut offset).unwrap();
        assert_eq!(val, 127);
        assert_eq!(offset, 1);
    }

    #[test]
    fn test_multi_byte() {
        // Example from spec: 624485
        let data = [0xE5, 0x8E, 0x26];
        let mut offset = 0;

        let val = read_uleb128(&data, &mut offset).unwrap();
        assert_eq!(val, 624485);
        assert_eq!(offset, 3);
    }

    #[test]
    fn test_zero() {
        let data = [0x00];
        let mut offset = 0;

        let val = read_uleb128(&data, &mut offset).unwrap();
        assert_eq!(val, 0);
    }

    #[test]
    fn test_eof() {
        let data = [0x80]; // continuation but no next byte
        let mut offset = 0;

        assert!(read_uleb128(&data, &mut offset).is_err());
    }

    #[test]
    fn test_too_large() {
        let data = [0xFF; 9]; // exceeds AV1 limit
        let mut offset = 0;

        assert!(read_uleb128(&data, &mut offset).is_err());
    }
}