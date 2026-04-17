# TODO.md — remata-dav1d (Pure Rust AV1 Decoder)

---

## 🧭 Project Initialization

- [X] Setup crate root → `src/lib.rs`
- [X] Wire module tree → all `mod.rs`
- [X] Add lints & denies → `src/lib.rs`
- [X] Setup feature flags → `Cargo.toml`
- [X] Add logging hooks → `src/util/log.rs`

---

## 📦 Core API Design

- [X] Define `Decoder` struct → `src/decoder.rs`
- [X] Implement decode state machine → `src/decoder.rs`
- [X] Define `Config` → `src/config.rs`
- [X] Define error enum → `src/error.rs`
- [X] Implement `Result<T>` alias → `src/error.rs`
- [X] Define `Packet` → `src/api/packet.rs`
- [X] Define `Frame` → `src/api/frame.rs`
- [X] Define timestamps → `src/api/timestamp.rs`
- [X] Re-export public API → `src/lib.rs`

---

## 📥 Bitstream Layer

- [X] Bit reader struct → `src/bitstream/reader.rs`
- [X] Implement `read_bit` → `reader.rs`
- [X] Implement `read_bits(n)` → `reader.rs`
- [X] Implement alignment logic → `reader.rs`
- [X] EOF + bounds checks → `reader.rs`
- [X] Signed/unsigned parsing → `reader.rs`
- [X] LEB128 decoding → `src/bitstream/leb128.rs`
- [X] Unit tests → `reader.rs`, `leb128.rs`
- [X] OBU parsing entry → `src/bitstream/obu.rs`

---

## 📦 OBU Parsing

- [X] OBU enum → `src/bitstream/obu.rs`
- [X] Parse OBU headers → `obu.rs`
- [X] Parse extension headers → `obu.rs`
- [X] Parse payload size → `obu.rs`
- [X] Validate OBUs → `obu.rs`
- [X] Iterator over OBUs → `obu.rs`

---

## 📜 Sequence Header

- [X] Define struct → `src/parser/sequence.rs`
- [X] Parse profile → `sequence.rs`
- [X] Parse timing info → `sequence.rs`
- [X] Parse frame size → `sequence.rs`
- [X] Parse color config → `sequence.rs`
- [X] Validate constraints → `sequence.rs`

---

## 🎞 Frame Header

- [X] Define struct → `src/parser/frame.rs`
- [X] Parse frame type → `frame.rs`
- [X] Parse refs → `frame.rs`
- [X] Parse quant params → `frame.rs`
- [X] Parse segmentation → `frame.rs` + `segmentation.rs`
- [X] Parse loop filter params → `frame.rs`
- [X] Parse CDEF → `frame.rs`
- [X] Parse restoration → `frame.rs`
- [X] Parse tiles → `src/parser/tile.rs`

---

## 🧠 Entropy Coding

- [X] Range decoder core → `src/entropy/range_coder.rs`
- [X] Normalize logic → `range_coder.rs`
- [X] CDF tables → `src/entropy/cdf.rs`
- [X] Context modeling → `src/entropy/context.rs`
- [X] Symbol decoding → `src/entropy/symbols.rs`
- [X] Adaptive updates → `cdf.rs`
- [X] Tests → all entropy files

---

## 🔢 Symbol Decoding

- [X] Coefficient decoding → `symbols.rs`
- [X] Partition decoding → `symbols.rs`
- [X] Skip flags → `symbols.rs`
- [X] Intra/inter flags → `symbols.rs`

---

## 🧱 Block Parsing

- [X] Superblock structure → `parser/tile.rs`
- [X] Recursive partitioning → `tile.rs`
- [X] Block context tracking → `entropy/context.rs`

---

## 🎨 Intra Prediction

- [ ] DC prediction → `src/prediction/intra.rs`
- [ ] Vertical prediction → `intra.rs`
- [ ] Horizontal prediction → `intra.rs`
- [ ] Directional prediction → `intra.rs`
- [ ] Palette mode → `intra.rs`

---

## 🚀 Inter Prediction

- [ ] Motion vectors → `src/prediction/motion.rs`
- [ ] Motion compensation → `src/prediction/inter.rs`
- [ ] Subpixel interpolation → `src/dsp/scalar/mc.rs`
- [ ] Reference fetching → `src/memory/refs.rs`
- [ ] Compound prediction → `prediction/inter.rs`
- [ ] Wedge masks → `prediction/wedge.rs`

---

## 🔄 Transform & Quantization

- [ ] Inverse transforms → `src/transform/inverse.rs`
- [ ] Quantization → `src/transform/quant.rs`
- [ ] Scan orders → `src/transform/scan.rs`
- [ ] DSP transform kernels → `src/dsp/scalar/transform.rs`

---

## 🧱 Reconstruction

- [ ] Combine prediction + residual → `src/reconstruction/mod.rs`
- [ ] Pixel clipping → `src/util/clamp.rs`
- [ ] Bit depth handling → `reconstruction/mod.rs`

---

## 🧼 Loop Filter

- [ ] Edge filtering → `src/reconstruction/loop_filter.rs`
- [ ] Vertical/horizontal passes → `loop_filter.rs`
- [ ] Strength logic → `loop_filter.rs`
- [ ] DSP filters → `src/dsp/scalar/filters.rs`

---

## 🌫 CDEF

- [ ] Direction detection → `src/reconstruction/cdef.rs`
- [ ] Apply filtering → `cdef.rs`

---

## 🧪 Loop Restoration

- [ ] Wiener filter → `src/reconstruction/restoration.rs`
- [ ] Self-guided filter → `restoration.rs`

---

## 🎞 Film Grain

- [ ] Parse params → `src/reconstruction/film_grain.rs`
- [ ] Grain synthesis → `film_grain.rs`
- [ ] Apply grain → `film_grain.rs`

---

## 🧵 Threading

- [ ] Tile threading → `src/threading/tile_threads.rs`
- [ ] Frame threading → `src/threading/frame_threads.rs`
- [ ] Scheduler → `src/threading/scheduler.rs`
- [ ] Sync primitives → threading modules

---

## ⚡ SIMD Optimization

- [ ] Scalar baseline → `src/dsp/scalar/*`
- [ ] x86 SSE2 → `src/dsp/simd/x86/sse2.rs`
- [ ] x86 AVX2 → `src/dsp/simd/x86/avx2.rs`
- [ ] ARM NEON → `src/dsp/simd/arm/neon.rs`
- [ ] Dispatch logic → `src/dsp/simd/dispatch.rs`

---

## 🧠 Memory Management

- [ ] Aligned allocation → `src/memory/aligned.rs`
- [ ] Buffer pool → `src/memory/pool.rs`
- [ ] Reference frames → `src/memory/refs.rs`

---

## 📂 Container Support

- [ ] IVF parsing (temporary) → `src/api/packet.rs`
- [ ] Stream handling → `decoder.rs`

---

## 🧪 Testing

- [ ] Unit tests → each module
- [ ] Integration tests → `decoder.rs`
- [ ] Conformance tests → parser + entropy
- [ ] Fuzzing → bitstream + entropy

---

## 📊 Benchmarking

- [ ] Decode benchmarks → `decoder.rs`
- [ ] Transform benchmarks → `transform/*`
- [ ] SIMD vs scalar → `dsp/*`

---

## 📚 Documentation

- [ ] Module docs → all `mod.rs`
- [ ] Public API docs → `lib.rs`
- [ ] Examples → `decoder.rs`

---

## 🚀 Milestones

- [ ] Bitstream parsing works → `bitstream/*`
- [ ] Headers parsed → `parser/*`
- [ ] Intra decode works → `prediction/intra.rs`
- [ ] Full decode (no filters) → `decoder.rs`
- [ ] Full compliance → entire crate
- [ ] Performance tuning → `dsp/*`, `threading/*`

---

## 🧩 Stretch Goals

- [ ] WASM support → `lib.rs`
- [ ] Low latency mode → `decoder.rs`
- [ ] GPU experiments → future `dsp/gpu/`

---
