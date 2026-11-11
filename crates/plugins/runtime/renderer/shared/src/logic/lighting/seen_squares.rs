//! What the player has seen: a bit per square, kept per chunk and level until the chunk unloads (`spec/render/vision-darkening.md` VD1).

use std::sync::Arc;

use pz_core::LocalPlayerId;
use pz_vision::{ChunkSeen, SeenMemory};
use pz_world::SquarePos;

/// The squares the local player has seen, kept from picture to picture.
///
/// The memory is the vision plugin's [`SeenMemory`]: a square is seen from the first picture in which it is can-see. In single player the stock
/// saves the memory with the chunk; ours is kept in memory only, so a world that is loaded again starts unseen (the save plugin has no
/// extension point for it yet). Chunks are not dropped from it either (no chunk unloads in the renderer's world yet).
// pzr:dev D151 the squares the player has seen are kept in memory and not saved with the chunks, where the stock saves them in single player
#[derive(Debug, Default, Clone)]
pub struct SeenSquares {
	/// Shared with the pictures made from it: a mark copies it only while an older picture still holds the old one.
	memory: Arc<SeenMemory>,
	/// Rises with every square newly seen: what a cached picture of the light is compared with.
	version: u64,
}

/// The only local player.
const PLAYER: LocalPlayerId = LocalPlayerId::FIRST;

impl SeenSquares {
	/// Marks the square seen. Returns whether it was new.
	pub fn mark(
		&mut self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		let pos = SquarePos::new(x, y, level);
		if self.memory.is_seen(PLAYER, pos) {
			return false;
		}
		Arc::make_mut(&mut self.memory).mark_seen(PLAYER, pos);
		self.version += 1;
		true
	}

	/// The seen bits of one chunk on one level.
	pub fn chunk_bits(
		&self,
		chunk: (i32, i32),
		level: i32,
	) -> ChunkSeen {
		self.memory.chunk_bits(PLAYER, chunk, level)
	}

	/// How many times a square was newly seen: the same number is the same memory.
	pub fn version(&self) -> u64 {
		self.version
	}

	pub fn is_seen(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		self.memory.is_seen(PLAYER, SquarePos::new(x, y, level))
	}

	/// Forgets every square: the world is a new one.
	pub fn forget_everything(&mut self) {
		if self.version != 0 {
			self.memory = Arc::new(SeenMemory::new());
			self.version += 1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_square_is_seen_from_the_first_time_it_is_marked_on_its_level() {
		let mut seen = SeenSquares::default();
		assert!(!seen.is_seen(10, 20, 0));
		assert!(seen.mark(10, 20, 0));
		assert!(!seen.mark(10, 20, 0), "the second mark is not new");
		assert!(seen.is_seen(10, 20, 0));
		assert!(!seen.is_seen(10, 20, 1), "the level above is another square");
	}

	#[test]
	fn forgetting_empties_the_memory() {
		let mut seen = SeenSquares::default();
		seen.mark(1, 2, 0);
		seen.forget_everything();
		assert!(!seen.is_seen(1, 2, 0));
	}
}
