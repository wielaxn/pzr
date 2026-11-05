# Third-party notices

Third-party code the workspace links, with its licence (from each crate's `Cargo.toml`), the crate that uses it and
why. Every licence here is permissive. Before any release the licence texts must be shipped with binaries
(docs/clean-room.md, "Before anything goes public", step 5). Tools such as Python's Pillow, used only by harness
scripts on a developer machine, are not linked and are not listed.

The table was last checked on 2026-11-03 with `cargo tree -p pz-assets -e normal,dev`; the wgpu rows (added the same day with the first renderer slice) come from `cargo tree -p pz-render-vanilla -p pz-render-shared -e normal --target x86_64-unknown-linux-gnu`. The hecs and spin rows (and the hecs mention on foldhash and hashbrown) were added 2026-11-03 from `cargo tree -p pz-entities -e normal`. Crates used only by
`xtask` and the spikes are not listed yet.

## Dependencies of the program (used directly by `pz-*` crates)

These are linked into the engine, the client or the server, and ship with them. Sorted by the first workspace crate that uses each. A row can also be used as a dev-dependency by other crates (said in the "Used by" column); it still ships.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| png | 0.18.1 | MIT OR Apache-2.0 | pz-assets, pz-render-shared | PNG decoding of texture pack pages and depth pictures (spec texture-packs.md D1, D2; draw-order.md D1); the offscreen render writes its picture with the same crate's encoder |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | pz-assets (probe only, dev-dependency), pz-erosion, pz-render-shared | pixel hashes in the harness output; the offscreen render hashes its own PNG for the sidecar; pz-erosion checks the SHA-256 fingerprint of the draw table file (spec erosion.md, Constants) |
| hecs | 0.11.2 (pinned with `=`) | MIT OR Apache-2.0 | pz-entities | the component store behind the entity facade (architecture "Simulation storage"; spike `docs/plans/spikes/entity-store.md`). No other crate depends on it |
| serde_json | 1.0.154 | MIT OR Apache-2.0 | pz-settings (tests, dev-dependency only), pz-protocol (`protocol_probe` example, dev-dependency only), pz-erosion (`erosion_probe` example, dev-dependency only), pz-render-shared, pz-render-vanilla (example) | reads `datagrams.jsonl` and writes the harness report; reads scene files and writes render sidecars |
| crc32fast | 1.5.4 | MIT OR Apache-2.0 | png, flate2, pz-protocol | chunk checksums; pz-protocol checks the CRC-32 in the inflated chunk header (spec P3.6) |
| flate2 | 1.1.10 | MIT OR Apache-2.0 | png, pz-protocol | inflate; pz-protocol inflates the zlib stream of a map chunk download (spec packets-first-set P3.2) |
| wgpu | 30.0.1 | MIT OR Apache-2.0 | pz-render-vanilla | GPU API for the vanilla view and the offscreen render (docs/design/architecture.md: wgpu with WGSL); Vulkan backend and WGSL front end only |
| serde | 1.0.229 | MIT OR Apache-2.0 | pz-settings | derives the settings file layout and the serialisable server-wide switch values |
| toml | 1.2.0 | MIT OR Apache-2.0 | pz-settings | reads the settings file `pzr-settings.toml` and reports the line and column of a mistake (docs/design/engine-settings.md); reader and serde support only, no writer |

## Development-only dependencies (used directly by `pz-*` crates)

Used only by tests, benchmarks, probes or examples (`dev-dependencies`). They are not linked into the shipped program and need no licence text in a release, but stay listed for the audit. Today: the XML reader comparison and the square-list layout benchmark.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| quick-xml | 0.42.0 | MIT | pz-data (`xml_bench` example, dev-dependency only) | XML reader candidate benchmarked against the in-house reader; not used by the engine |
| roxmltree | 0.21.2 | MIT OR Apache-2.0 | pz-data (`xml_bench` example, dev-dependency only) | same |
| xmlparser | 0.13.6 | MIT OR Apache-2.0 | pz-data (`xml_bench` example, dev-dependency only) | same |
| smallvec | 1.16.4 (pinned with `=`) | MIT OR Apache-2.0 | pz-entities (`entities_bench` example, dev-dependency only) | one of the square-list layouts the edit-rate benchmark compares; not used by the engine (already in the lockfile through wgpu's dependencies) |

## Dependencies of the program's dependencies (transitive)

Pulled in by the crates above, grouped by the dependency that brings them (the `png` stack, `sha2`, `hecs`, `serde_json`, `toml` and `serde`, `wgpu`). Sorted by that parent, then by name.

| Crate | Version | Licence | Used by | Why |
|---|---|---|---|---|
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | crc32fast, sha2 | build configuration |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | digest | hashing buffers |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | digest | hashing traits |
| generic-array | 0.14.7 | MIT | digest | fixed-size arrays |
| simd-adler32 | 0.3.10 | MIT | fdeflate, miniz_oxide | checksums |
| typenum | 1.20.1 | MIT OR Apache-2.0 | generic-array | type-level numbers |
| spin | 0.12.3 | MIT | hecs | mutex and lazily built tables inside hecs |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | miniz_oxide | checksums |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | png | flag types |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | png | inflate |
| miniz_oxide | 0.8.9, 0.9.1 | MIT OR Zlib OR Apache-2.0 | png, flate2 | inflate |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | serde | derive macros (build time) |
| itoa | 1.0.18 | MIT OR Apache-2.0 | serde_json | integer formatting |
| memchr | 2.8.3 | Unlicense OR MIT | serde_json | byte search |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | serde_json, serde, toml | serialization traits |
| zmij | 1.0.23 | MIT | serde_json | float formatting |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | sha2 | CPU feature detection |
| digest | 0.10.7 | MIT OR Apache-2.0 | sha2 | hashing traits |
| serde_spanned | 1.1.2 | MIT OR Apache-2.0 | toml | source spans in TOML errors |
| toml_datetime | 1.1.2 | MIT OR Apache-2.0 | toml | TOML date types |
| toml_parser | 1.1.5 | MIT OR Apache-2.0 | toml | TOML parser |
| winnow | 1.0.4 | MIT | toml_parser | parser combinators |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| arrayvec | 0.7.8 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| bit-set | 0.10.0 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bit-vec | 0.9.1 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| codespan-reporting | 0.13.1 | Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| document-features | 0.2.12 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| foldhash | 0.2.0 | Zlib | wgpu (and its dependencies), hecs | supporting crate of wgpu and hecs |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| half | 2.7.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | wgpu (and its dependencies), hecs | supporting crate of wgpu and hecs |
| indexmap | 2.14.2 | Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| libc | 0.2.191 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| libloading | 0.8.9 | ISC | wgpu (and its dependencies) | supporting crate of wgpu |
| libm | 0.2.16 | MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| litrs | 1.0.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| log | 0.4.35 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| naga | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| naga-types | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| ordered-float | 5.5.1 | MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| presser | 0.3.1 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| profiling | 1.0.18 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| quote | 1.0.47 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | wgpu (and its dependencies) | supporting crate of wgpu |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| smallvec | 1.16.4 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| syn | 2.0.119 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| syn | 3.0.9 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | wgpu (and its dependencies) | supporting crate of wgpu |
| wgpu-core | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-core-deps-windows-linux-android | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-hal | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-naga-bridge | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| wgpu-types | 30.0.1 | MIT OR Apache-2.0 | wgpu | part of the wgpu project (validation, shader translation, Vulkan backend) |
| zerocopy | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
| zerocopy-derive | 0.8.63 | BSD-2-Clause OR Apache-2.0 OR MIT | wgpu (and its dependencies) | supporting crate of wgpu |
