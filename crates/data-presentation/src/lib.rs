//! Readers for the script kinds that describe how things look and sound, above the shared script format of `pz-data`.
//!
//! - [`model_scripts`]: `model` blocks and their attachments (spec `spec/data/models.md`).
//! - [`sound_scripts`]: `sound` blocks and their clips (spec `spec/data/sounds.md`).
//! - [`small_kinds`]: mannequins, sound timelines, clocks, physics shapes, animation meshes, engine RPM tables and
//!   runtime animations (spec `spec/data/small-kinds.md`).
//!
//! Each kind is read from the blocks `pz_data::script` hands out, with the value readers and the shared kind reader of
//! `pz_data::script`. The layer above, `pz-content`, reads every script kind once and feeds these readers.

pub mod model_scripts;
pub mod small_kinds;
pub mod sound_scripts;
