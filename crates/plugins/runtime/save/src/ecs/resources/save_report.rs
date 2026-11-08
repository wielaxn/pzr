use pz_world::view::ChunkPos;

use crate::types::SkippedChunk;

/// What the saves of this run did, for the host and the tests to read.
#[derive(Debug, Default)]
pub struct SaveReport {
	/// How many saves ran.
	pub saves: u32,
	/// The chunks whose file was written by the last save, in chunk order.
	pub written: Vec<ChunkPos>,
	/// The chunks the last save found dirty, whose file already held what the world holds.
	pub unchanged: Vec<ChunkPos>,
	/// The dirty chunks the last save left out, and why. They stay dirty, so the next save tries them again.
	pub skipped: Vec<SkippedChunk>,
}
