//! Radio and television channels, scripts, broadcasts and lines, read from `RadioData.xml` files.
//! spec: data.radio.data.001 (`spec/data/radio-data.md`).
//!
//! - [`reader`]: one file into channels (acceptance rules, exit options, colours, errors).
//! - [`air_time`]: the custom air time token in a line's text.
//! - [`registry`]: file discovery and order, registration by frequency, loop counts and advert segments.
//! - [`types`]: the records.
//!
//! Line text comes from the translation table through the caller's text function ([`crate::translations`]).
//! Airing the lines and the meaning of their effect codes belong to later specs.

pub mod air_time;
pub mod reader;
pub mod registry;
pub mod types;

pub use reader::{SetupError, SkippedFile, read_radio_file};
pub use registry::{
    RadioSource, RadioWorld, build_radio_world, mod_radio_files, radio_files_below,
};
pub use types::{Broadcast, RadioChannel, RadioFile, RadioLine, RadioScript};
