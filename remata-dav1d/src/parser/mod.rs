//! High-level parsing subsystem.
//!
//! This module translates low-level bitstream structures (OBUs, bits,
//! entropy symbols) into structured decode-ready data used by the decoder.
//!
//! # Role in Pipeline
//!
//! ```text
//! Bitstream → OBU → Parser → Frame / Sequence / Tile structures
//! ```
//!
//! # Responsibilities
//!
//! - Interpret AV1 syntax structure
//! - Coordinate sequence, frame, and tile parsing
//! - Bridge entropy decoding and reconstruction
//! - Validate structural correctness of bitstream
//!
//! # Design Goals
//!
//! - Strict adherence to AV1 specification
//! - Stateless parsing functions where possible
//! - Clear separation between parsing and decoding
//! - Minimal allocation pressure
//!
//! # Notes
//!
//! This layer is NOT responsible for:
//! - Motion compensation
//! - Pixel reconstruction
//! - Entropy modeling
//!
//! It only produces structured data for downstream stages.
pub mod frame;
pub mod segmentation;
pub mod sequence;
pub mod tile;