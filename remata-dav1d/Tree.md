# Project Tree

```sh
rav1d/
├── Cargo.toml
├── README.md
├── LICENSE
│
├── src/
│   ├── lib.rs
│   ├── decoder.rs          # Public API (Decoder)
│   ├── config.rs           # Settings / threading config
│   ├── error.rs
│   │
│   ├── api/
│   │   ├── packet.rs       # Encoded input
│   │   ├── frame.rs        # Decoded output
│   │   └── timestamp.rs
│   │
│   ├── bitstream/
│   │   ├── reader.rs       # Bit-level reader
│   │   ├── leb128.rs
│   │   └── obu.rs          # OBU parsing
│   │
│   ├── parser/
│   │   ├── sequence.rs     # Sequence headers
│   │   ├── frame.rs        # Frame headers
│   │   ├── tile.rs
│   │   └── segmentation.rs
│   │
│   ├── entropy/
│   │   ├── range_coder.rs  # Core entropy decoder
│   │   ├── cdf.rs
│   │   ├── symbols.rs
│   │   └── context.rs
│   │
│   ├── prediction/
│   │   ├── intra.rs
│   │   ├── inter.rs
│   │   ├── motion.rs
│   │   └── wedge.rs
│   │
│   ├── transform/
│   │   ├── inverse.rs      # IDCT, ADST, etc.
│   │   ├── quant.rs
│   │   └── scan.rs
│   │
│   ├── reconstruction/
│   │   ├── loop_filter.rs
│   │   ├── cdef.rs
│   │   ├── restoration.rs  # Wiener / SGR
│   │   └── film_grain.rs
│   │
│   ├── dsp/
│   │   ├── mod.rs
│   │   ├── scalar/
│   │   │   ├── mc.rs       # Motion compensation
│   │   │   ├── transform.rs
│   │   │   └── filters.rs
│   │   │
│   │   ├── simd/
│   │   │   ├── x86/
│   │   │   │   ├── avx2.rs
│   │   │   │   └── sse2.rs
│   │   │   ├── arm/
│   │   │   │   └── neon.rs
│   │   │   └── dispatch.rs
│   │
│   ├── threading/
│   │   ├── mod.rs
│   │   ├── tile_threads.rs
│   │   ├── frame_threads.rs
│   │   └── scheduler.rs
│   │
│   ├── memory/
│   │   ├── aligned.rs
│   │   ├── pool.rs
│   │   └── refs.rs         # Reference frame management
│   │
│   └── util/
│       ├── math.rs
│       ├── log.rs
│       └── clamp.rs
│
├── benches/
│   ├── decode.rs
│   └── transform.rs
│
├── tests/
│   ├── conformance.rs      # AOM test vectors
│   ├── fuzz.rs
│   └── regression.rs
│
├── fuzz/
│   └── targets/
│       ├── obu.rs
│       └── entropy.rs
│
└── tools/
    ├── ivf_demuxer.rs
    └── dump_obu.rs
```
