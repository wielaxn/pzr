//! Saving: the dirty chunks of the world written back to the chunk files of a vanilla save (design: `docs/design/ecs.md`
//! sections 9.5 and 37).
//!
//! The file formats are the codecs of `pz-save`, shared libraries; nothing here changes a byte of the format. This crate decides
//! what is written and when.
//!
//! - [`logic`]: the pure rule that puts the world's state into a saved chunk record ([`logic::rewrite_chunk`]), with the reasons a chunk
//!   cannot be written yet.
//! - [`types`]: the plain data the systems hand to each other.
//! - [`ecs`]: [`SavePlugin`], the [`SaveTrigger`], [`SaveReport`] and handoff types, and the systems of one save, in order:
//!   `raise_autosave`, `collect_dirty_chunks`, `read_saved_files`, `rewrite_chunk_files`, `write_chunk_files`, `mark_chunks_saved`,
//!   `report_save`.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::plugin::SavePlugin;
pub use ecs::resources::save_report::SaveReport;
pub use ecs::resources::save_trigger::SaveTrigger;
pub use ecs::save_now::save_now;
