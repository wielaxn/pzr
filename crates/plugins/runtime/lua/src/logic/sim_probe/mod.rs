//! The probe host: the sim API over a world, installed beside the host API of a dedicated server, with the shipped Lua of the install
//! booted, so that the Lua probes of `tests/oracle/items/` run on our engine the way the stock server's sim runner runs them on the stock
//! (spec/sim/inventory-engine.md, "Harness").
//!
//! - [`ProbeHost`]: one booted VM over a fresh world. [`ProbeHost::run`] gives a probe source its `ctx` and returns the JSON lines the probe
//!   emitted, in the stock's line format.
//! - [`ProbeFiles`]: the probe files of a folder joined into one chunk, in the order the stock runs them.

mod probe_files;
mod probe_host;

pub use probe_files::{ProbeFiles, ProbeSet};
pub use probe_host::{ProbeHost, ProbeRun};
