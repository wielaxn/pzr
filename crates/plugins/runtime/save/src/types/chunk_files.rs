use pz_world::view::ChunkPos;

/// A loaded chunk that changed since it was last written, and the revision it had when it was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirtyChunk {
	pub pos: ChunkPos,
	pub revision: u32,
}

/// The bytes of one chunk file, for the chunk it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkFileBytes {
	pub chunk: DirtyChunk,
	pub bytes: Vec<u8>,
}
