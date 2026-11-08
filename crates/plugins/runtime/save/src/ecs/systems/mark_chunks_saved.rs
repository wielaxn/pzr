//! Tells the world which chunks are now on disk.

use pz_entities::{In, ResMut};
use pz_world::Terrain;

use crate::ecs::handoffs::{RewrittenFiles, WrittenFiles};

/// Clears the dirty bit of the chunks that were written and of those whose file already held what the world holds. A chunk that was
/// refused or failed stays dirty. The chunk's revision is not touched, so a picture cached on it is not made again.
pub fn mark_chunks_saved(
	rewritten: In<RewrittenFiles>,
	written: In<WrittenFiles>,
	mut terrain: ResMut<Terrain>,
) {
	for chunk in rewritten.unchanged.iter().chain(&written.written) {
		terrain.mark_chunk_saved(chunk.pos);
	}
}
