//! Finds the loaded chunks that changed since they were last written.

use pz_entities::Res;
use pz_world::Terrain;

use crate::ecs::handoffs::DirtyChunks;
use crate::types::DirtyChunk;

/// Lists every loaded chunk with its dirty bit set, with the revision it has now, in chunk order. The world plugin sets the bit and
/// raises the revision on every edit of a chunk; this is the save layer's one reading of that.
pub fn collect_dirty_chunks(terrain: Res<Terrain>) -> DirtyChunks {
	let dirty = terrain
		.view()
		.loaded_chunks()
		.filter(|chunk| chunk.is_dirty())
		.map(|chunk| DirtyChunk {
			pos: chunk.pos(),
			revision: chunk.revision(),
		})
		.collect();
	DirtyChunks(dirty)
}
