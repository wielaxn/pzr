//! The systems of one save, in the order they run.

pub mod collect_dirty_chunks;
pub mod mark_chunks_saved;
pub mod raise_autosave;
pub mod raise_flagged_save;
pub mod read_saved_files;
pub mod report_save;
pub mod rewrite_chunk_files;
pub mod write_chunk_files;
