//! Reads the files the dirty chunks were loaded from.

use std::fs;

use pz_entities::{In, Res};
use pz_world::build::SaveOverlay;

use crate::ecs::handoffs::{DirtyChunks, ReadFiles};
use crate::types::{ChunkFileBytes, SkipReason, SkippedChunk};

/// Reads the file of every dirty chunk from the save folder. A chunk with no file or an unreadable one is set aside with its reason.
pub fn read_saved_files(
	dirty: In<DirtyChunks>,
	save: Res<SaveOverlay>,
) -> ReadFiles {
	let mut files = ReadFiles::default();
	for &chunk in &dirty.0 {
		let path = save.chunk_path(chunk.pos);
		match fs::read(&path) {
			Ok(bytes) => files.found.push(ChunkFileBytes {
				chunk,
				bytes,
			}),
			Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
				// pzr:dev D019 a chunk with no saved file is left as it was and listed, since the world cannot make a record to start from
				files.unread.push(skipped(chunk.pos, SkipReason::NoFile));
			}
			Err(error) => {
				let reason = SkipReason::Unreadable(format!("{}: {error}", path.display()));
				files.unread.push(skipped(chunk.pos, reason));
			}
		}
	}
	files
}

fn skipped(
	pos: pz_world::view::ChunkPos,
	reason: SkipReason,
) -> SkippedChunk {
	SkippedChunk {
		pos,
		reason,
	}
}
