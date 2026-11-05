//! What every harness probe (`examples/probe` of a crate) needs and none of them should write twice: the local
//! paths, the common command-line options, JSON text and the dump line encodings of the harness format
//! (`tools/parity/data_items/README.md`).
//!
//! Only probes and benchmarks use this crate, as a dev dependency. It knows nothing about game data, so it depends on
//! no other workspace crate and any crate's probe or benchmark may use it. It also holds the counting allocator that
//! benchmarks report allocations with (`counting_alloc`), the one place in this crate that needs `unsafe`.

pub mod config;
pub mod counting_alloc;
pub mod dump;
pub mod json;
pub mod options;
