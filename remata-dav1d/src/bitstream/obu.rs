//! AV1 OBU (Open Bitstream Unit) types.
//!
//! OBUs are the fundamental building blocks of an AV1 bitstream.
//! Each OBU carries a specific kind of information required for decoding,
//! such as sequence configuration, frame data, or metadata.
//!
//! # AV1 Context
//!
//! The AV1 bitstream is organized as a sequence of OBUs:
//!
//! ```text
//! Sequence Header OBU → Frame OBUs → Tile Group OBUs → Metadata OBUs
//! ```
//!
//! Each OBU begins with a header that specifies its type, which determines
//! how the payload should be parsed and interpreted.
//!
//! # Variants
//!
//! ## SequenceHeader
//! Contains global stream configuration.
//!
//! This includes:
//! - Profile and level information
//! - Frame dimensions constraints
//! - Color configuration
//! - Bit depth settings
//!
//! This OBU must be parsed before decoding any frames.
//!
//!
//! ## Frame
//! Contains a compressed frame payload.
//!
//! This is the primary decoding unit and includes:
//! - Frame header
//! - Tile layout information
//! - Compressed block data
//!
//!
//! ## TileGroup
//! Contains one or more tiles belonging to a frame.
//!
//! AV1 supports spatial tiling for parallel decoding.
//! Tile groups allow independent decoding of sub-regions of a frame.
//!
//!
//! ## Metadata
//! Contains auxiliary stream information.
//!
//! This may include:
//! - HDR metadata
//! - Timing metadata
//! - User-defined or application-specific data
//!
//! # Notes
//!
//! - Not all streams include all OBU types.
//! - OBUs may appear in different orders depending on container format.
//! - Some OBUs are required for correct decoding (e.g., SequenceHeader).
//!
//! # Design Intent
//!




use crate::bitstream::leb128::read_uleb128;
use crate::bitstream::reader::BitReader;
use crate::error::{Error, Result};

/// AV1 Open Bitstream Unit type.
///
/// This enum represents the subset of OBU types required for decoding.
///
/// Unknown values are preserved for forward compatibility.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ObuType {
    /// Global sequence configuration header.
    SequenceHeader,

    /// Encoded frame payload.
    Frame,

    /// Tile group containing one or more spatial tiles.
    TileGroup,

    /// Auxiliary metadata (HDR, timing, application data).
    Metadata,

    /// Unknown or unsupported OBU type.
    Unknown(u8),
}

/// Parsed Open Bitstream Unit.
///
/// This is a zero-copy view into the input buffer.
#[derive(Debug)]
pub struct Obu<'a> {
    /// Parsed OBU type classification.
    pub obu_type: ObuType,

    /// Whether extension header is present.
    pub extension_flag: bool,

    /// Whether size field is explicitly encoded.
    pub has_size_field: bool,

    /// Temporal layer identifier (if extension present).
    pub temporal_id: u8,

    /// Spatial layer identifier (if extension present).
    pub spatial_id: u8,

    /// Size of OBU payload in bytes.
    pub size: usize,

    /// Slice of the original input containing payload data.
    pub payload: &'a [u8],
}

/// Internal OBU header representation used during parsing.
#[derive(Debug)]
struct ObuHeader {
    /// Decoded OBU type.
    pub obu_type: ObuType,

    /// Indicates presence of extension header.
    pub extension_flag: bool,

    /// Indicates presence of explicit size field.
    pub has_size_field: bool,
}

/// Parse the OBU header byte.
///
/// This function extracts:
/// - forbidden bit
/// - OBU type
/// - extension flag
/// - size flag
fn parse_obu_header(reader: &mut BitReader) -> Result<ObuHeader> {
    let header = reader.read_byte()?;

    let forbidden_bit = (header >> 7) & 0x01;
    if forbidden_bit != 0 {
        return Err(Error::invalid("OBU forbidden bit set"));
    }

    let obu_type_raw = (header >> 3) & 0x0F;
    let extension_flag = ((header >> 2) & 0x01) != 0;
    let has_size_field = ((header >> 1) & 0x01) != 0;

    let obu_type = match obu_type_raw {
        1 => ObuType::SequenceHeader,
        2 => ObuType::Frame,
        4 => ObuType::TileGroup,
        5 => ObuType::Metadata,
        v => ObuType::Unknown(v),
    };

    Ok(ObuHeader {
        obu_type,
        extension_flag,
        has_size_field,
    })
}

/// Parse the OBU extension header.
///
/// Returns:
/// - temporal_id
/// - spatial_id
fn parse_extension_header(reader: &mut BitReader) -> Result<(u8, u8)> {
    let ext = reader.read_byte()?;

    let temporal_id = (ext >> 5) & 0x07;
    let spatial_id = (ext >> 3) & 0x03;

    Ok((temporal_id, spatial_id))
}

/// Parse OBU size field.
///
/// Uses LEB128 when size is explicitly present.
/// Otherwise consumes remaining stream.
fn parse_obu_size(reader: &mut BitReader, has_size_field: bool) -> Result<usize> {
    if has_size_field {
        let size = read_uleb128(reader.data(), &mut reader.byte_pos())?;
        Ok(size as usize)
    } else {
        Ok(reader.remaining_bytes())
    }
}

/// Validate that OBU size does not exceed available buffer.
fn validate_obu(size: usize, remaining: usize) -> Result<()> {
    if size > remaining {
        return Err(Error::UnexpectedEof);
    }
    Ok(())
}

/// Parse a single OBU from input stream.
///
/// Returns:
/// - Parsed OBU
/// - Updated byte offset
pub fn parse_obu<'a>(input: &'a [u8], offset: &mut usize) -> Result<Obu<'a>> {
    let mut reader = BitReader::new(&input[*offset..]);

    let header = parse_obu_header(&mut reader)?;

    let (temporal_id, spatial_id) = if header.extension_flag {
        parse_extension_header(&mut reader)?
    } else {
        (0, 0)
    };

    let size = parse_obu_size(&mut reader, header.has_size_field)?;

    let start = reader.byte_offset();

    validate_obu(size, input.len().saturating_sub(*offset + start))?;

    // let end = start + size;

    let base = *offset + start;
    let payload = &input[base..base + size];

    *offset = base + size;

    Ok(Obu {
        obu_type: header.obu_type,
        extension_flag: header.extension_flag,
        has_size_field: header.has_size_field,
        temporal_id,
        spatial_id,
        size,
        payload,
    })
}

/// Iterator over a sequence of OBUs in a bitstream.
///
/// This allows streaming decode without manual offset management.
#[derive(Debug)]
pub struct ObuIterator<'a> {
    /// Input buffer being parsed.
    input: &'a [u8],

    /// Current byte offset in stream.
    offset: usize,
}

impl<'a> ObuIterator<'a> {
    /// Create a new OBU iterator from input buffer.
    pub fn new(input: &'a [u8]) -> Self {
        Self { input, offset: 0 }
    }
}

impl<'a> Iterator for ObuIterator<'a> {
    type Item = Result<Obu<'a>>;

    /// Returns the next parsed OBU from the stream.
    fn next(&mut self) -> Option<Self::Item> {
        if self.offset >= self.input.len() {
            return None;
        }

        match parse_obu(self.input, &mut self.offset) {
            Ok(obu) => Some(Ok(obu)),
            Err(e) => Some(Err(e)),
        }
    }
}