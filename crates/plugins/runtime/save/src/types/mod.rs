//! Plain data of a save that is not an ECS type.

mod chunk_files;
mod skip;

pub use chunk_files::{ChunkFileBytes, DirtyChunk};
pub use skip::{SkipReason, SkippedChunk};
