//! Puts the world's state into the files of the dirty chunks.

use pz_entities::{In, Res};
use pz_world::Terrain;
use pz_world::build::SaveOverlay;

use crate::ecs::handoffs::{ReadFiles, RewrittenFiles};
use crate::logic::rewrite_chunk_bytes;
use crate::types::{ChunkFileBytes, SkippedChunk};

/// Makes the new bytes of each file from the old bytes and the chunk as the world has it now. A file the world's state does not change
/// is reported as unchanged, and a chunk that cannot be rewritten is set aside with its reason.
pub fn rewrite_chunk_files(
	files: In<ReadFiles>,
	terrain: Res<Terrain>,
	save: Res<SaveOverlay>,
) -> RewrittenFiles {
	let view = terrain.view();
	let mut rewritten = RewrittenFiles::default();
	for file in &files.found {
		let Some(chunk) = view.chunk(file.chunk.pos) else {
			continue;
		};
		let outcome =
			rewrite_chunk_bytes(&file.bytes, |bytes| save.decode_chunk(bytes), chunk, view.tiles());
		match outcome {
			Ok(bytes) if bytes == file.bytes => rewritten.unchanged.push(file.chunk),
			Ok(bytes) => rewritten.changed.push(ChunkFileBytes {
				chunk: file.chunk,
				bytes,
			}),
			Err(reason) => rewritten.refused.push(SkippedChunk {
				pos: file.chunk.pos,
				reason,
			}),
		}
	}
	rewritten
}
