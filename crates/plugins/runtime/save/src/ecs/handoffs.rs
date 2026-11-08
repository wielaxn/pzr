//! What the systems of one save hand to each other. Each lives until the end of the tick.

use pz_entities::Handoff;

use crate::types::{ChunkFileBytes, DirtyChunk, SkippedChunk};

macro_rules! handoff_with_clear {
	($name:ident { $($field:ident: $type:ty),+ $(,)? }) => {
		impl Handoff for $name {
			fn clear(&mut self) {
				$(self.$field.clear();)+
			}
		}
	};
}

/// The loaded chunks that changed since they were last written.
#[derive(Debug, Default)]
pub struct DirtyChunks(pub Vec<DirtyChunk>);

impl Handoff for DirtyChunks {
	fn clear(&mut self) {
		self.0.clear();
	}
}

/// The files of the dirty chunks as they are on disk, and the chunks whose file could not be read.
#[derive(Debug, Default)]
pub struct ReadFiles {
	pub found: Vec<ChunkFileBytes>,
	pub unread: Vec<SkippedChunk>,
}

handoff_with_clear!(ReadFiles { found: Vec<ChunkFileBytes>, unread: Vec<SkippedChunk> });

/// The files with the world's state put in: those that changed, the chunks whose file stayed the same, and the chunks that could not be
/// rewritten.
#[derive(Debug, Default)]
pub struct RewrittenFiles {
	pub changed: Vec<ChunkFileBytes>,
	pub unchanged: Vec<DirtyChunk>,
	pub refused: Vec<SkippedChunk>,
}

handoff_with_clear!(RewrittenFiles {
	changed: Vec<ChunkFileBytes>,
	unchanged: Vec<DirtyChunk>,
	refused: Vec<SkippedChunk>,
});

/// The chunks whose file was written, and those whose file could not be.
#[derive(Debug, Default)]
pub struct WrittenFiles {
	pub written: Vec<DirtyChunk>,
	pub failed: Vec<SkippedChunk>,
}

handoff_with_clear!(WrittenFiles { written: Vec<DirtyChunk>, failed: Vec<SkippedChunk> });
