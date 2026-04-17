//! Film grain synthesis.
//!
//! AV1 supports film grain synthesis to preserve perceptual quality
//! while allowing aggressive compression.
//!
//! # Role
//!
//! Instead of transmitting grainy detail directly, AV1:
//!
//! - Encodes a film grain model in the bitstream
//! - Reconstructs grain during decoding
//!
//! # Purpose
//!
//! - Preserve natural texture appearance
//! - Improve subjective quality at low bitrates
//! - Reduce visible banding and flat surfaces
//!
//! # Characteristics
//!
//! - Purely perceptual enhancement
//! - Not required for correctness
//! - Highly configurable per frame