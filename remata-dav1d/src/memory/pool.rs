//! Memory pool for frame and DSP buffers.
//!
//! Instead of allocating frequently during decode, buffers are reused
//! from a preallocated pool.
//!
//! # Benefits
//!
//! - Reduces heap allocations
//! - Improves cache locality
//! - Stabilizes decode performance
//!
//! # Use Case
//!
//! Used for:
//! - Frame buffers
//! - Temporary DSP working memory
//! - Tile decoding scratch space

/// Simple buffer pool.
#[derive(Debug)]
pub struct MemoryPool {
    /// Available buffers
    pub free: Vec<Vec<u8>>,

    /// In-use buffers
    pub used: Vec<Vec<u8>>,
}

impl MemoryPool {
    /// Create a new pool.
    pub fn new() -> Self {
        Self {
            free: Vec::new(),
            used: Vec::new(),
        }
    }

    /// Allocate or reuse a buffer.
    pub fn alloc(&mut self, size: usize) -> Vec<u8> {
        if let Some(mut buf) = self.free.pop() {
            buf.resize(size, 0);
            self.used.push(buf.clone());
            buf
        } else {
            let buf = vec![0u8; size];
            self.used.push(buf.clone());
            buf
        }
    }

    /// Return buffer to pool.
    pub fn recycle(&mut self, buf: Vec<u8>) {
        self.free.push(buf);
    }

    /// Reset pool state.
    pub fn reset(&mut self) {
        self.free.append(&mut self.used);
    }
}