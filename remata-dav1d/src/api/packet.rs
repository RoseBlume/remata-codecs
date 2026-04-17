//! Encoded input packet abstraction.
//!
//! A `Packet` represents a chunk of encoded AV1 bitstream data passed into
//! the decoder. This is typically one of:
//!
//! - A full frame (common in IVF)
//! - A temporal unit
//! - A partial chunk of a stream (streaming mode)
//!
//! # Design Goals
//!
//! - Support zero-copy where possible
//! - Allow owned or borrowed data
//! - Carry timing metadata
//! - Be cheap to clone (Arc-backed)
//!
//! # Usage in Decoder
//!
//! ```text
//! Demuxer → Packet → Decoder → Frame
//! ```
//!
//! The decoder consumes `Packet`s via something like:
//!
//! ```ignore
//! decoder.send_packet(packet)?;
//! ```
//!
//! # Notes
//!
//! This is intentionally *format-agnostic*:
//! - IVF, MP4, Annex-B all map into this type
//! - Container parsing happens upstream

use std::sync::Arc;

/// A chunk of encoded AV1 bitstream data.
///
/// This is the primary input unit to the decoder.
///
/// # Memory Model
///
/// Internally uses `Arc<[u8]>` to allow:
/// - Cheap cloning
/// - Shared ownership between threads
/// - Zero-copy slicing
///
/// # Fields
///
/// - `data`: Raw encoded bytes
/// - `pts`: Presentation timestamp
/// - `dts`: Decode timestamp (optional)
/// - `is_keyframe`: Whether this packet begins a keyframe
/// - `duration`: Optional frame duration
///
/// # Thread Safety
///
/// This type is `Send + Sync` and safe to pass across threads.
#[derive(Clone, Debug)]
pub struct Packet {
    /// Encoded AV1 bitstream data.
    data: Arc<[u8]>,

    /// Presentation timestamp (in arbitrary timebase).
    pts: Option<i64>,

    /// Decode timestamp (used for reordering).
    dts: Option<i64>,

    /// Duration of this packet.
    duration: Option<i64>,

    /// Whether this packet contains a keyframe.
    is_keyframe: bool,
}

impl Packet {
    /// Create a new packet from owned data.
    ///
    /// # Example
    ///
    /// ```
    /// use remata_dav1d::api::packet::Packet;
    ///
    /// let pkt = Packet::new(vec![0u8; 1024]);
    /// ```
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data: Arc::from(data),
            pts: None,
            dts: None,
            duration: None,
            is_keyframe: false,
        }
    }

    /// Create a packet from shared data.
    ///
    /// Useful when data is already in an `Arc`.
    pub fn from_arc(data: Arc<[u8]>) -> Self {
        Self {
            data,
            pts: None,
            dts: None,
            duration: None,
            is_keyframe: false,
        }
    }

    /// Create a packet from a byte slice (copies data).
    pub fn from_slice(data: &[u8]) -> Self {
        Self::new(data.to_vec())
    }

    /// Returns the raw encoded bytes.
    #[inline(always)]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns the size of the packet in bytes.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns true if the packet is empty.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Set presentation timestamp.
    pub fn with_pts(mut self, pts: i64) -> Self {
        self.pts = Some(pts);
        self
    }

    /// Set decode timestamp.
    pub fn with_dts(mut self, dts: i64) -> Self {
        self.dts = Some(dts);
        self
    }

    /// Set duration.
    pub fn with_duration(mut self, duration: i64) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Mark as keyframe.
    pub fn with_keyframe(mut self, is_keyframe: bool) -> Self {
        self.is_keyframe = is_keyframe;
        self
    }

    /// Get presentation timestamp.
    #[inline(always)]
    pub fn pts(&self) -> Option<i64> {
        self.pts
    }

    /// Get decode timestamp.
    #[inline(always)]
    pub fn dts(&self) -> Option<i64> {
        self.dts
    }

    /// Get duration.
    #[inline(always)]
    pub fn duration(&self) -> Option<i64> {
        self.duration
    }

    /// Returns true if this is a keyframe packet.
    #[inline(always)]
    pub fn is_keyframe(&self) -> bool {
        self.is_keyframe
    }

    /// Convert into raw data (consumes packet).
    ///
    /// If this is the only reference, this avoids a copy.
    pub fn into_inner(self) -> Arc<[u8]> {
        self.data
    }
}

impl From<Vec<u8>> for Packet {
    fn from(data: Vec<u8>) -> Self {
        Self::new(data)
    }
}

impl From<&[u8]> for Packet {
    fn from(data: &[u8]) -> Self {
        Self::from_slice(data)
    }
}