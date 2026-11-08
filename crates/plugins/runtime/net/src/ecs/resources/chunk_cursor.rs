//! What the net layer has seen of the world's chunks.

use std::collections::BTreeMap;

use crate::logic::changes::ChunkPos;

/// The revision of each chunk when the net layer last read it. The net layer is one reader of what changed in the world (ecs.md 9.5),
/// with a cursor of its own beside the renderer's and the save layer's.
#[derive(Debug, Default)]
pub struct ChunkCursor(pub BTreeMap<ChunkPos, u32>);
