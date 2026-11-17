//! Reading and writing vanilla saves, save version 251.
//!
//! The codecs here turn the bytes of a save file into plain data and back, with no engine state.
//! Re-encoding what was read gives the same bytes; parts without a specified layout are kept as
//! raw bytes (entity component payloads, map items, items the kind table does not know, and a
//! hutch or vehicle animal block that does not decode). It reads chunk files with their squares,
//! objects and dead bodies, the player and vehicle blobs of the databases, and the small world
//! files. Specs: `spec/save/`; harness `save_roundtrip`.

pub mod animal;
pub mod body;
pub mod character;
pub mod chunk;
pub mod database;
pub mod error;
pub mod item;
pub mod lua_table;
pub mod object;
pub mod player;
pub mod vehicle;
pub mod world;

mod crc32;
mod reader;
mod save_string;
mod writer;

pub use crc32::crc32;
pub use error::{SaveError, SaveErrorKind, SaveResult};
pub use reader::Reader;
pub use save_string::SaveString;
pub use writer::Writer;
