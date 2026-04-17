//! SIMD dispatch layer.
//!
//! This module selects the best available SIMD implementation at runtime
//! or compile-time depending on feature flags.
//!
//! # Responsibilities
//!
//! - CPU feature detection
//! - Function pointer selection
//! - Fallback to scalar implementations
//!
//! # Performance Model
//!
//! Dispatch should happen once during initialization.
//! Hot decode loops must NOT branch here repeatedly.
//!
//! # Strategy
//!
//! 1. Detect CPU capabilities
//! 2. Select best ISA backend
//! 3. Store function pointers in decoder context
//! 4. Use indirect calls in hot loops

// #[cfg(target_arch = "x86_64")]
// use super::x86;

// use super::scalar;

// /// Selected SIMD backend for current runtime.
// #[derive(Debug, Clone, Copy)]
// pub enum SimdBackend {
//     /// Scalar fallback (always available)
//     Scalar,

//     /// SSE2 backend (baseline x86 SIMD)
//     Sse2,

//     /// AVX2 backend (high performance x86 SIMD)
//     Avx2,
// }

// /// Detect best available SIMD backend.
// ///
// /// # Behavior
// ///
// /// Priority:
// /// AVX2 > SSE2 > Scalar
// pub fn detect_backend() -> SimdBackend {
//     #[cfg(target_arch = "x86_64")]
//     {
//         if std::is_x86_feature_detected!("avx2") {
//             return SimdBackend::Avx2;
//         }

//         if std::is_x86_feature_detected!("sse2") {
//             return SimdBackend::Sse2;
//         }
//     }

//     SimdBackend::Scalar
// }

// /// Example: motion compensation function pointer type.
// ///
// /// Real implementation will expand this into a full vtable-like struct.
// pub type McFn = fn(dst: &mut [u8], src: &[u8], stride: usize);

// /// Resolve motion compensation function.
// pub fn get_mc_fn(backend: SimdBackend) -> McFn {
//     match backend {
//         SimdBackend::Avx2 => {
//             #[cfg(all(target_arch = "x86_64", feature = "avx2"))]
//             {
//                 return x86::avx2::mc::mc_8x8;
//             }
//             scalar::mc::mc_8x8
//         }

//         SimdBackend::Sse2 => {
//             #[cfg(all(target_arch = "x86_64", feature = "sse2"))]
//             {
//                 return x86::sse2::mc::mc_8x8;
//             }
//             scalar::mc::mc_8x8
//         }

//         SimdBackend::Scalar => scalar::mc::mc_8x8,
//     }
// }