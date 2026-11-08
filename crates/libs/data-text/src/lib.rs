//! Readers for the texts the game shows.
//!
//! - [`translations`]: language folders, the 30 text tables, `getText` and the named lookups, argument formatting (spec
//!   `spec/data/translations.md`).
//! - [`radio`]: radio and television channels, scripts, broadcasts and lines (spec `spec/data/radio-data.md`).
//!
//! The file format helpers they share with the other readers (the lenient JSON reader, the number text helper, the small
//! XML reader) are in `pz-data`.
//!
//! The engine-side harness probe is `examples/data_text_probe` (`cargo run -p pz-data-text --example data_text_probe --
//! translations|radio`), compared by `tools/parity/data_{translations,radio}/compare.py`.

pub mod radio;
pub mod translations;
