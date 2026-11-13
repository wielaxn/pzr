//! What every harness probe (`examples/probe` of a crate) needs and none of them should write twice: the local
//! paths, the common command-line options, the cases file of harnesses that name mods (`cases`), JSON lines (`ordered`, written by `serde_json`), JSON files (`files`), the values a domain crate's rule gives to a dump line of the `pz-content` probe (`rule_values`), the sim case runners' golden results, report and read comparison (`sim_cases`) and the dump line encodings of the harness format
//! (`tools/parity/data_items/README.md`).
//!
//! Only probes and benchmarks use this crate, as a dev dependency. It knows nothing about game data, so it depends on
//! no other workspace crate and any crate's probe or benchmark may use it. It also holds the counting allocator that
//! benchmarks report allocations with (`counting_alloc`), the one place in this crate that needs `unsafe`.

pub mod cases;
pub mod cone_face;
pub mod cone_fit;
pub mod config;
pub mod counting_alloc;
pub mod dump;
pub mod files;
pub mod options;
pub mod ordered;
pub mod rule_values;
pub mod sim_cases;
