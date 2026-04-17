//! Sequence header parsing.
//!
//! The sequence parser extracts global stream configuration from the AV1
//! sequence header OBU.
//!
//! # Role
//!
//! Sequence headers define parameters that apply to the entire stream:
//!
//! - Profile and level constraints
//! - Maximum frame dimensions
//! - Color configuration
//! - Bit depth
//! - Feature flags (e.g., film grain, superres)
//!
//! # Importance
//!
//! Sequence headers MUST be parsed before any frame decoding can occur.
//!
//! # Output
//!
//! Produces a structured sequence configuration used by:
//! - Decoder initialization
//! - Memory allocation
//! - Feature gating

//! AV1 Sequence Header parser.
//!
//! The Sequence Header defines global stream configuration and MUST be
//! parsed before any frame decoding occurs.
//!
//! It establishes decoding constraints, dimensions, profile, and color
//! configuration.

use crate::bitstream::reader::BitReader;
use crate::error::{Error, Result};

/// AV1 profile.
#[derive(Debug, Copy, Clone)]
pub enum Profile {
    /// Profile 0
    Profile0,
    /// Profile 1
    Profile1,
    /// Profile 2
    Profile2,
    /// Profile #
    ProfileUnknown(u8),
}

/// Color primaries.
#[derive(Debug, Copy, Clone)]
pub enum ColorPrimaries {
    /// Bt709
    Bt709,
    /// Bt601
    Bt601,
    /// Bt2020
    Bt2020,
    /// Unknown Color Primary
    Unknown(u8),
}

/// Transfer characteristics.
#[derive(Debug, Copy, Clone)]
pub enum TransferCharacteristics {
    /// Bt709
    Bt709,
    /// Bt1886
    Bt1886,
    /// Bt2020 10-bit
    Bt2020_10bit,
    /// Unknown #
    Unknown(u8),
}

/// Matrix coefficients.
#[derive(Debug, Copy, Clone)]
pub enum MatrixCoefficients {
    /// Identity Matrix Coefficient
    Identity,
    /// Bt709 Matrix Coefficient
    Bt709,
    /// Bit2020Ncl Matrix Coefficient
    Bt2020Ncl,
    /// Unknown Matrix Coefficient
    Unknown(u8),
}

/// Sequence header configuration.
///
/// This struct represents all global decoder constraints.
#[derive(Debug, Copy, Clone)]
pub struct SequenceHeader {
    /// AV1 profile.
    pub profile: Profile,

    /// Maximum frame width.
    pub max_frame_width: u32,

    /// Maximum frame height.
    pub max_frame_height: u32,

    /// Bit depth (8, 10, 12).
    pub bit_depth: u8,

    /// Indicates monochrome stream.
    pub monochrome: bool,

    /// Color configuration.
    pub color_primaries: ColorPrimaries,

    /// Transfer function.
    pub transfer_characteristics: TransferCharacteristics,

    /// Matrix coefficients.
    pub matrix_coefficients: MatrixCoefficients,

    /// Frame ID numbers present.
    pub frame_id_numbers_present: bool,

    /// Timing info present.
    pub timing_info_present: bool,
}

/// Parse AV1 sequence header.
///
/// This function reads the global configuration that defines how all
/// subsequent frames must be decoded.
///
/// # Errors
/// Returns error if bitstream is invalid or truncated.
pub fn parse_sequence_header(reader: &mut BitReader) -> Result<SequenceHeader> {
    // -------------------------
    // 1. Sequence profile
    // -------------------------
    let profile_raw = reader.read_bits(3)? as u8;

    let profile = match profile_raw {
        0 => Profile::Profile0,
        1 => Profile::Profile1,
        2 => Profile::Profile2,
        v => Profile::ProfileUnknown(v),
    };

    // -------------------------
    // 2. Still picture flag
    // -------------------------
    let still_picture = reader.read_bit()? != 0;

    // Reserved bit
    let _ = reader.read_bit()?;

    // -------------------------
    // 3. Timing info
    // -------------------------
    let timing_info_present = reader.read_bit()? != 0;

    if timing_info_present {
        let _num_units_in_display_tick = reader.read_bits(32)?;
        let _time_scale = reader.read_bits(32)?;
        let _equal_picture_interval = reader.read_bit()?;
    }

    // -------------------------
    // 4. Frame dimensions
    // -------------------------
    let max_frame_width = reader.read_bits(32)? as u32;
    let max_frame_height = reader.read_bits(32)? as u32;

    // -------------------------
    // 5. Bit depth
    // -------------------------
    let high_bitdepth = reader.read_bit()? != 0;

    let bit_depth = if high_bitdepth {
        let twelve_bit = reader.read_bit()? != 0;
        if twelve_bit { 12 } else { 10 }
    } else {
        8
    };

    // -------------------------
    // 6. Monochrome flag
    // -------------------------
    let monochrome = if high_bitdepth {
        reader.read_bit()? != 0
    } else {
        false
    };

    // -------------------------
    // 7. Color config
    // -------------------------
    let color_primaries = match reader.read_bits(8)? as u8 {
        1 => ColorPrimaries::Bt709,
        6 => ColorPrimaries::Bt601,
        9 => ColorPrimaries::Bt2020,
        v => ColorPrimaries::Unknown(v),
    };

    let transfer_characteristics = match reader.read_bits(8)? as u8 {
        1 => TransferCharacteristics::Bt709,
        2 => TransferCharacteristics::Bt1886,
        14 => TransferCharacteristics::Bt2020_10bit,
        v => TransferCharacteristics::Unknown(v),
    };

    let matrix_coefficients = match reader.read_bits(8)? as u8 {
        0 => MatrixCoefficients::Identity,
        1 => MatrixCoefficients::Bt709,
        9 => MatrixCoefficients::Bt2020Ncl,
        v => MatrixCoefficients::Unknown(v),
    };

    // -------------------------
    // 8. Frame ID behavior
    // -------------------------
    let frame_id_numbers_present = reader.read_bit()? != 0;

    // -------------------------
    // 9. Validation
    // -------------------------
    if max_frame_width == 0 || max_frame_height == 0 {
        return Err(Error::invalid("Invalid frame dimensions"));
    }

    if still_picture && timing_info_present {
        // allowed but uncommon; no error
    }

    // -------------------------
    // 10. Construct result
    // -------------------------
    Ok(SequenceHeader {
        profile,
        max_frame_width,
        max_frame_height,
        bit_depth,
        monochrome,
        color_primaries,
        transfer_characteristics,
        matrix_coefficients,
        frame_id_numbers_present,
        timing_info_present,
    })
}