//! The pure rules of saving: how the world's state goes into a saved chunk record.

mod rewrite;
mod state_fields;

pub use rewrite::{rewrite_chunk, rewrite_chunk_bytes};
