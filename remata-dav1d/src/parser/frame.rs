//! Frame header and frame-level parsing.
//!
//! This module interprets AV1 frame OBUs and extracts all metadata required
//! to decode a frame.
//!
//! # Responsibilities
//!
//! - Parse frame headers
//! - Extract reference frame indices
//! - Determine intra/inter prediction mode
//! - Validate frame structure
//! - Extract tile configuration
//!
//! # Role in Pipeline
//!
//! Frame parsing is the central step between entropy decoding and actual
//! pixel reconstruction:
//!
//! ```text
//! OBU → Frame Parser → Prediction + Reconstruction
//! ```
//!
//! # Complexity
//!
//! Frame parsing is one of the most complex parts of AV1 due to:
//! - Reference frame dependencies
//! - Feature flags
//! - Conditional syntax elements
//!
//! # Notes
//!
//! Incorrect parsing here leads to catastrophic decode failure.
//!
//! //! AV1 Frame Header parser.
//!
//! The Frame Header defines per-frame decoding parameters including
//! references, quantization, segmentation, filtering, and tiling.
//!
//! This is one of the most complex parts of the AV1 bitstream.
use crate::bitstream::reader::BitReader;
use crate::error::{Error, Result};

/// Classification of AV1 frame types.
///
/// Frame type determines prediction behavior, reference usage,
/// and decoding strategy.
#[derive(Debug, Copy, Clone)]
pub enum FrameType {
    /// Key frame with no inter prediction.
    KeyFrame,

    /// Inter-coded frame using reference frames.
    InterFrame,

    /// Intra-only frame (no inter prediction, but not key frame).
    IntraOnly,

    /// Switch frame used for stream switching scenarios.
    SwitchFrame,
}

/// Reference frame indices used for inter prediction.
///
/// AV1 supports up to 7 reference frames per frame header.
#[derive(Debug, Copy, Clone)]
pub struct RefFrames {
    /// Array of reference frame indices.
    pub idx: [u8; 7],
}

/// Quantization parameters controlling transform precision.
///
/// These values influence bitrate and reconstruction quality.
#[derive(Debug, Copy, Clone)]
pub struct QuantParams {
    /// Base quantizer index.
    pub base_q_idx: u8,

    /// Delta quant for luma DC coefficients.
    pub delta_q_y_dc: i8,

    /// Delta quant for chroma U DC coefficients.
    pub delta_q_u_dc: i8,

    /// Delta quant for chroma U AC coefficients.
    pub delta_q_u_ac: i8,

    /// Delta quant for chroma V DC coefficients.
    pub delta_q_v_dc: i8,

    /// Delta quant for chroma V AC coefficients.
    pub delta_q_v_ac: i8,
}

/// Loop filter parameters controlling deblocking strength.
#[derive(Debug, Copy, Clone)]
pub struct LoopFilterParams {
    /// Loop filter strength level.
    pub level: u8,

    /// Loop filter sharpness adjustment.
    pub sharpness: u8,
}

/// CDEF (Constrained Directional Enhancement Filter) parameters.
///
/// Used for directional artifact reduction after reconstruction.
#[derive(Debug, Copy, Clone)]
pub struct CdefParams {
    /// Damping factor controlling filter attenuation.
    pub damping: u8,

    /// Filter bit depth selector.
    pub bits: u8,
}

/// Restoration filter configuration.
///
/// Controls post-processing restoration filters applied per frame.
#[derive(Debug, Copy, Clone)]
pub struct RestorationParams {
    /// Enables Wiener restoration filter.
    pub wiener_enabled: bool,

    /// Enables self-guided restoration filter.
    pub sgrproj_enabled: bool,
}

/// Complete AV1 frame header.
///
/// Contains all per-frame decoding state required for:
/// - prediction setup
/// - transform configuration
/// - loop filtering
/// - restoration processing
/// - tiling layout
#[derive(Debug, Copy, Clone)]
pub struct FrameHeader {
    /// Frame type classification.
    pub frame_type: FrameType,

    /// Whether the frame is displayed immediately.
    pub show_frame: bool,

    /// Enables error resilience tools.
    pub error_resilient: bool,

    /// Reference frame indices used for inter prediction.
    pub ref_frames: RefFrames,

    /// Quantization parameters.
    pub quant: QuantParams,

    /// Loop filter parameters.
    pub loop_filter: LoopFilterParams,

    /// CDEF filter parameters.
    pub cdef: CdefParams,

    /// Restoration filter parameters.
    pub restoration: RestorationParams,

    /// Number of tile columns in frame.
    pub tile_cols: u32,

    /// Number of tile rows in frame.
    pub tile_rows: u32,
}

/// Parse frame type from bitstream.
///
/// Determines decoding strategy and reference behavior.
///
/// # Errors
/// Returns error if invalid frame type is encountered.
fn parse_frame_type(reader: &mut BitReader) -> Result<FrameType> {
    let frame_type = reader.read_bits(2)? as u8;

    Ok(match frame_type {
        0 => FrameType::KeyFrame,
        1 => FrameType::InterFrame,
        2 => FrameType::IntraOnly,
        3 => FrameType::SwitchFrame,
        _ => return Err(Error::invalid("Invalid frame type")),
    })
}

/// Parse reference frame indices.
///
/// AV1 allows up to 7 reference frame slots for inter prediction.
fn parse_refs(reader: &mut BitReader) -> Result<RefFrames> {
    let mut idx = [0u8; 7];

    for i in 0..7 {
        idx[i] = reader.read_bits(3)? as u8;
    }

    Ok(RefFrames { idx })
}

/// Parse quantization parameters.
///
/// Controls transform scaling and reconstruction fidelity.
fn parse_quant(reader: &mut BitReader) -> Result<QuantParams> {
    Ok(QuantParams {
        base_q_idx: reader.read_bits(8)? as u8,
        delta_q_y_dc: reader.read_s(8)? as i8,
        delta_q_u_dc: reader.read_s(8)? as i8,
        delta_q_u_ac: reader.read_s(8)? as i8,
        delta_q_v_dc: reader.read_s(8)? as i8,
        delta_q_v_ac: reader.read_s(8)? as i8,
    })
}

/// Parse loop filter parameters.
///
/// Defines deblocking filter strength and behavior.
fn parse_loop_filter(reader: &mut BitReader) -> Result<LoopFilterParams> {
    Ok(LoopFilterParams {
        level: reader.read_bits(6)? as u8,
        sharpness: reader.read_bits(3)? as u8,
    })
}

/// Parse CDEF parameters.
///
/// Controls directional artifact suppression.
fn parse_cdef(reader: &mut BitReader) -> Result<CdefParams> {
    Ok(CdefParams {
        damping: reader.read_bits(2)? as u8,
        bits: reader.read_bits(2)? as u8,
    })
}

/// Parse restoration filter parameters.
///
/// Determines post-processing reconstruction filtering.
fn parse_restoration(reader: &mut BitReader) -> Result<RestorationParams> {
    let wiener_enabled = reader.read_bit()? != 0;
    let sgrproj_enabled = reader.read_bit()? != 0;

    Ok(RestorationParams {
        wiener_enabled,
        sgrproj_enabled,
    })
}

/// Parse AV1 frame header.
///
/// Extracts all per-frame decoding configuration required for:
/// prediction, transform, filtering, restoration, and tiling.
///
/// # Errors
/// Returns error if bitstream is malformed or invalid.
pub fn parse_frame_header(reader: &mut BitReader) -> Result<FrameHeader> {
    // Frame type parsing.
    let frame_type = parse_frame_type(reader)?;

    // Whether frame should be displayed immediately.
    let show_frame = reader.read_bit()? != 0;

    // Enables error resilience tools.
    let error_resilient = reader.read_bit()? != 0;

    // Reference frame selection.
    let ref_frames = parse_refs(reader)?;

    // Quantization configuration.
    let quant = parse_quant(reader)?;

    // Loop filter configuration.
    let loop_filter = parse_loop_filter(reader)?;

    // CDEF configuration.
    let cdef = parse_cdef(reader)?;

    // Restoration filter configuration.
    let restoration = parse_restoration(reader)?;

    // Number of tile columns.
    let tile_cols = reader.read_bits(4)? as u32;

    // Number of tile rows.
    let tile_rows = reader.read_bits(4)? as u32;

    // Validate tile configuration.
    if tile_cols == 0 || tile_rows == 0 {
        return Err(Error::invalid("Invalid tile configuration"));
    }

    Ok(FrameHeader {
        frame_type,
        show_frame,
        error_resilient,
        ref_frames,
        quant,
        loop_filter,
        cdef,
        restoration,
        tile_cols,
        tile_rows,
    })
}