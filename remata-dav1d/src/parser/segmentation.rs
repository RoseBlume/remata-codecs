//! Segmentation parsing.
//!
//! AV1 segmentation allows per-block parameter adjustments based on
//! segmentation maps.
//!
//! # Purpose
//!
//! Segmentation enables:
//! - Adaptive quantization
//! - Loop filter adjustments
//! - Feature masking per region
//!
//! # Responsibilities
//!
//! - Parse segmentation map enable flags
//! - Decode segment feature data
//! - Apply segment-based overrides
//!
//! # Notes
//!
//! This system is critical for compression efficiency and perceptual quality.

//! AV1 Segmentation subsystem.
//!
//! Segmentation allows per-block adjustment of decoding parameters such as:
//! - Quantization
//! - Loop filter strength
//! - Prediction behavior
//!
//! It is one of the key tools for adaptive compression in AV1.

use crate::bitstream::reader::BitReader;
use crate::error::{Result};

/// Maximum number of segmentation features in AV1.
pub const SEG_LVL_MAX: usize = 8;

/// Number of segmentation feature domains.
///
/// AV1 defines multiple feature control dimensions such as:
/// - Quantizer delta
/// - Loop filter delta
/// - Prediction skip
/// - Reference frame override
pub const SEG_FEATURES: usize = 8;

/// Segmentation feature types.
///
/// Each feature controls a different aspect of block decoding.
#[derive(Debug, Copy, Clone)]
pub enum SegFeature {
    /// Quantizer offset for this segment.
    Quantizer,

    /// Loop filter strength adjustment.
    LoopFilter,

    /// Reference frame override.
    ReferenceFrame,

    /// Skip prediction flag.
    Skip,

    /// Global motion override (rarely used in baseline).
    GlobalMotion,

    /// Reserved or unsupported feature type.
    Reserved(u8),
}

/// Segmentation feature data.
///
/// Each segment may enable or disable specific features,
/// and assign per-feature values.
#[derive(Debug, Copy, Clone)]
pub struct SegFeatureData {
    /// Whether this feature is enabled for a segment.
    pub enabled: bool,

    /// Feature value (meaning depends on feature type).
    pub value: i16,
}

/// Segmentation configuration for a frame.
///
/// This structure defines how frame regions are partitioned into segments
/// and how each segment modifies decoding behavior.
#[derive(Debug)]
pub struct Segmentation {
    /// Whether segmentation is enabled for this frame.
    pub enabled: bool,

    /// Whether segmentation updates are signaled in this frame.
    pub update_map: bool,

    /// Whether segmentation data is updated.
    pub update_data: bool,

    /// Absolute or delta mode for segment data.
    pub absolute_mode: bool,

    /// Feature data per segment per feature.
    ///
    /// Indexed as:
    /// `[segment_id][feature_id]`
    pub features: [[SegFeatureData; SEG_FEATURES]; SEG_LVL_MAX],
}

/// Parse segmentation enable flags.
///
/// Determines whether segmentation is active for the frame.
fn parse_segmentation_flags(reader: &mut BitReader) -> Result<(bool, bool, bool, bool)> {
    let enabled = reader.read_bit()? != 0;
    let update_map = if enabled {
        reader.read_bit()? != 0
    } else {
        false
    };

    let update_data = if enabled {
        reader.read_bit()? != 0
    } else {
        false
    };

    let absolute_mode = if enabled {
        reader.read_bit()? != 0
    } else {
        false
    };

    Ok((enabled, update_map, update_data, absolute_mode))
}

/// Parse segmentation feature for a single segment.
///
/// Reads feature enable flag and value if present.
fn parse_segment_feature(reader: &mut BitReader) -> Result<SegFeatureData> {
    let enabled = reader.read_bit()? != 0;

    let value = if enabled {
        reader.read_s(8)? as i16
    } else {
        0
    };

    Ok(SegFeatureData { enabled, value })
}

/// Parse full segmentation structure.
///
/// This reads all segmentation configuration for a frame.
///
/// # Behavior
///
/// - Reads segmentation enable flags
/// - Parses feature map for all segments
/// - Initializes default values if disabled
pub fn parse_segmentation(reader: &mut BitReader) -> Result<Segmentation> {
    let (enabled, update_map, update_data, absolute_mode) =
        parse_segmentation_flags(reader)?;

    let mut features = [[SegFeatureData {
        enabled: false,
        value: 0,
    }; SEG_FEATURES]; SEG_LVL_MAX];

    if enabled {
        // -----------------------------
        // Parse segmentation feature data
        // -----------------------------
        if update_data {
            for seg in 0..SEG_LVL_MAX {
                for feat in 0..SEG_FEATURES {
                    features[seg][feat] = parse_segment_feature(reader)?;
                }
            }
        }

        // -----------------------------
        // Map update (simplified)
        // -----------------------------
        if update_map {
            let _probability = reader.read_bits(8)?;
        }
    }

    Ok(Segmentation {
        enabled,
        update_map,
        update_data,
        absolute_mode,
        features,
    })
}