
//! Core decoder implementation.
//!
//! The `Decoder` is the main entry point for decoding AV1 bitstreams.
//!
//! # Responsibilities
//!
//! - Accept encoded [`Packet`]s
//! - Parse bitstream (OBU → headers → tiles)
//! - Drive decoding pipeline
//! - Output decoded [`Frame`]s
//!
//! # Decode Flow
//!
//! ```text
//! Packet → OBU → Headers → Tiles → Blocks → Frame
//! ```
//!
//! # Design Goals
//!
//! - Stateful but predictable
//! - Streaming-friendly
//! - No unnecessary allocations
//! - Easy to extend incrementally
//!
//! # Current State
//!
//! This is an early skeleton. Many components are placeholders and will
//! be filled in as the decoder grows.

use std::collections::VecDeque;

use crate::{
    api::{frame::Frame, packet::Packet},
    config::Config,
    error::{Error, Result},
};

/// Main AV1 decoder.
///
/// This struct owns all decoding state and acts as the orchestrator
/// for the entire pipeline.
///
/// # Lifecycle
///
/// ```ignore
/// let mut decoder = Decoder::new(config);
/// decoder.send_packet(packet)?;
/// let frame = decoder.receive_frame()?;
/// ```
///
/// # Threading
///
/// Designed to be extended with:
/// - Tile threading
/// - Frame threading
///
/// # Internal Queues
///
/// - Packet queue → input buffering
/// - Frame queue → decoded output
#[derive(Debug)]
pub struct Decoder {
    /// Decoder configuration.
    config: Config,

    /// Input packet queue.
    packets: VecDeque<Packet>,

    /// Output frame queue.
    frames: VecDeque<Frame>,

    /// Whether the decoder has been initialized with sequence headers.
    initialized: bool,

    /// The Decoder State
    state: DecodeState,

    /// End-of-stream flag.
    eos: bool,
}

impl Decoder {
    /// Create a new decoder instance.
    ///
    /// # Example
    ///
    /// ```
    /// use remata_dav1d::decoder::Decoder;
    /// use remata_dav1d::config::Config;
    ///
    /// let decoder = Decoder::new(Config::default());
    /// ```
    pub fn new(config: Config) -> Self {
        Self {
            config,
            packets: VecDeque::new(),
            frames: VecDeque::new(),
            state: DecodeState::AwaitingInput,
            initialized: false,
            eos: false,
        }
    }

    /// Send a packet into the decoder.
    ///
    /// This queues encoded data for decoding.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Decoder is already at end-of-stream
    /// - Packet is invalid
    pub fn send_packet(&mut self, packet: Packet) -> Result<()> {
        if self.eos {
            return Err(Error::invalid("cannot send packet after EOS"));
        }

        if packet.is_empty() {
            return Err(Error::invalid("empty packet"));
        }

        self.packets.push_back(packet);
        Ok(())
    }

    /// Signal end-of-stream.
    ///
    /// After calling this:
    /// - No more packets should be sent
    /// - Decoder will flush remaining frames
    pub fn send_eos(&mut self) {
        self.eos = true;
    }

    /// Attempt to receive a decoded frame.
    ///
    /// # Returns
    ///
    /// - `Ok(Some(frame))` → frame ready
    /// - `Ok(None)` → need more input
    /// - `Err(_)` → decode error
    ///
    /// # Behavior
    ///
    /// This function drives decoding internally:
    /// - Consumes packets
    /// - Produces frames
    pub fn receive_frame(&mut self) -> Result<Option<Frame>> {
        // If we already have frames ready, return immediately
        if let Some(frame) = self.frames.pop_front() {
            return Ok(Some(frame));
        }

        // Try to decode more data
        self.decode_step()?;

        // Check again after decoding
        Ok(self.frames.pop_front())
    }

    /// Perform a single decode step.
    ///
    /// This is where the actual decoding pipeline will live.
    ///
    /// # Current State
    ///
    /// Placeholder implementation:
    /// - Pops one packet
    /// - Does nothing with it yet
    fn decode_step(&mut self) -> Result<()> {
        loop {
            match self.state {
                DecodeState::AwaitingInput => {
                    if self.packets.is_empty() {
                        if self.eos {
                            self.state = DecodeState::Eos;
                            continue;
                        }
                        return Ok(());
                    }

                    self.state = DecodeState::ParseSequence;
                }

                DecodeState::ParseSequence => {
                    // In a real implementation:
                    // - Initialize BitReader
                    // - Parse OBUs until sequence header is found

                    if !self.initialized {
                        // Placeholder: assume first packet initializes decoder
                        self.initialized = true;
                    }

                    self.state = DecodeState::ParseFrame;
                }

                DecodeState::ParseFrame => {
                    // TODO:
                    // - Parse frame header from bitstream
                    // - Validate references, dimensions, etc.

                    self.state = DecodeState::DecodeTiles;
                }

                DecodeState::DecodeTiles => {
                    // TODO:
                    // - Tile parsing
                    // - Block decoding
                    // - Prediction + transform

                    self.state = DecodeState::OutputFrame;
                }

                DecodeState::OutputFrame => {
                    // TODO:
                    // Replace with real frame construction

                    // Placeholder: no actual decoded frame yet
                    // Eventually this will construct Frame from buffers

                    self.state = DecodeState::AwaitingInput;

                    return Ok(());
                }

                DecodeState::Eos => {
                    return Ok(());
                }
            }
        }
    }
    /// Flush decoder state.
    ///
    /// Clears all internal buffers.
    pub fn flush(&mut self) {
        self.packets.clear();
        self.frames.clear();
        self.initialized = false;
        self.eos = false;
        self.state = DecodeState::AwaitingInput;
    }

    /// Returns whether the decoder has been initialized.
    #[inline(always)]
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Returns whether end-of-stream has been reached.
    #[inline(always)]
    pub fn is_eos(&self) -> bool {
        self.eos
    }

    /// Get a reference to the config.
    #[inline(always)]
    pub fn config(&self) -> &Config {
        &self.config
    }
}

/// Internal decode state machine.
///
/// This tracks where we are in the AV1 decoding pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecodeState {
    /// Waiting for input packets.
    AwaitingInput,

    /// Parsing sequence header.
    ParseSequence,

    /// Parsing frame header.
    ParseFrame,

    /// Decoding tiles / blocks.
    DecodeTiles,

    /// Producing output frame.
    OutputFrame,

    /// End of stream reached.
    Eos,
}