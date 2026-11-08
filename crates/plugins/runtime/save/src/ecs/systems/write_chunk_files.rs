//! Writes the new chunk files to the save folder.

use std::fs;
use std::io;
use std::path::Path;

use pz_entities::{In, Res};
use pz_world::build::SaveOverlay;

use crate::ecs::handoffs::{RewrittenFiles, WrittenFiles};
use crate::types::{SkipReason, SkippedChunk};

/// The suffix of the file a chunk is written to before it replaces the old one, so a crash in the middle leaves the old file whole.
const UNFINISHED_SUFFIX: &str = ".part";

/// Writes each changed file. A file that cannot be written is reported and left as it was.
pub fn write_chunk_files(
	files: In<RewrittenFiles>,
	save: Res<SaveOverlay>,
) -> WrittenFiles {
	let mut results = WrittenFiles::default();
	for file in &files.changed {
		match replace_file(&save.chunk_path(file.chunk.pos), &file.bytes) {
			Ok(()) => results.written.push(file.chunk),
			Err(error) => results.failed.push(SkippedChunk {
				pos: file.chunk.pos,
				reason: SkipReason::NotWritten(error.to_string()),
			}),
		}
	}
	results
}

/// Writes the bytes next to the file and moves them over it.
fn replace_file(
	path: &Path,
	bytes: &[u8],
) -> io::Result<()> {
	let mut unfinished = path.as_os_str().to_owned();
	unfinished.push(UNFINISHED_SUFFIX);
	fs::write(&unfinished, bytes)?;
	fs::rename(&unfinished, path)
}
