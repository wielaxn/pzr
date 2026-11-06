//! Read-only parsers for the user's install data: the core every data crate shares. The script kinds have crates of
//! their own above this one (`pz-data-items`, `pz-data-vehicles`, `pz-data-characters`, `pz-data-entity-scripts`,
//! `pz-data-presentation`), as have the tile definitions, the maps, the options, the appearance files and the text
//! tables; `pz-content` reads every script kind once and holds the mod folders.
//!
//! - [`script`]: the text format every script kind shares (comments, blocks, entries), the order in which the
//!   base game's and mods' script files are read, the value readers every kind uses (`script::values`) and the
//!   shared reader of the small kinds (`script::kind`). spec: data.scripts.grammar.001, data.scripts.order.001.
//! - [`xml`]: the small XML reader and its inheritance resolution.
//! - [`profanity`], [`misc_formats`]: the profanity word check, tracer files, sprite padding and workshop tags (spec
//!   `spec/data/misc-formats.md`).
//! - [`hashing`] and [`tables`] hold the hash orders and
//!   the install's translation tables; [`json`] is the lenient JSON reader of the text files and
//!   [`text_number`] writes and reads numbers the way the option files do. The readers of the translation tables and
//!   of the radio data built on them are in `pz-data-text`.
//!
//! Nothing here writes to the install. Problems inside scripts are reported as [`script::LoadProblem`]s and do
//! not stop the load (the game logs them and carries on); only unreadable folders are [`DataError`]s. The
//! parser never panics on any input text.
//!
//! The engine-side harness probe is `examples/formats_probe` (`misc`), compared by
//! `tools/parity/data_misc_formats/compare.py`.

mod error;
pub mod hashing;
pub mod json;
pub mod misc_formats;
pub mod profanity;
pub mod script;
pub mod tables;
#[cfg(any(test, feature = "testing"))]
pub mod test_support;
pub mod text_number;
pub mod xml;

pub use error::DataError;
