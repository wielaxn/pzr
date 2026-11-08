//! The game's option files: sandbox options and presets, server options and start-up flags, client options.
//!
//! - [`sandbox`]: the 269 sandbox options, their files, presets, the world save and derived values
//!   (spec `spec/data/sandbox-options.md`).
//! - [`server`], [`server_start`]: the 144 server options, `<server>.ini`, flags and the spawn files
//!   (spec `spec/data/server-options.md`).
//! - [`client`]: `options.ini` (spec `spec/data/client-options.md`).
//! - [`mod_options`]: options declared by mods in `sandbox-options.txt`.
//!
//! The option tables are measured from the game and compiled in from `spec/data/*.tsv`; no file of the install is
//! needed except the shipped presets and their constants file, which callers pass in as text. The helpers they share with
//! the other readers (the script text format, number text) are in `pz-data`.
//!
//! The engine-side harness probe is `examples/data_options_probe` (`cargo run -p pz-data-options --example
//! data_options_probe -- options`), compared by `tools/parity/data_options/compare.py`.

pub mod client;
pub mod ini;
pub mod lua_data;
pub mod mod_options;
pub mod option;
pub mod sandbox;
pub mod server;
pub mod server_start;
mod tables;

pub use client::ClientOptions;
pub use option::{OptionDef, OptionKind, OptionSet, OptionValue, Rejection, SetError};
pub use sandbox::SandboxOptions;
pub use server::ServerOptions;
