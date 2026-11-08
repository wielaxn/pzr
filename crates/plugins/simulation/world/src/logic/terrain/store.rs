//! The chunks a world has made, kept in ascending chunk y, then chunk x, so every walk over them has one fixed order.

use std::collections::BTreeMap;
use std::collections::btree_map;

use super::chunk::Chunk;
use crate::view::ChunkPos;

/// The loaded chunks of a world.
#[derive(Debug, Clone, Default)]
pub struct ChunkStore {
	chunks: BTreeMap<(i32, i32), Chunk>,
}

impl ChunkStore {
	pub fn new() -> ChunkStore {
		ChunkStore::default()
	}

	pub fn get(
		&self,
		pos: ChunkPos,
	) -> Option<&Chunk> {
		self.chunks.get(&(pos.1, pos.0))
	}

	pub fn contains(
		&self,
		pos: ChunkPos,
	) -> bool {
		self.chunks.contains_key(&(pos.1, pos.0))
	}

	/// Adds a chunk, replacing one at the same place.
	pub fn insert(
		&mut self,
		chunk: Chunk,
	) {
		self.chunks.insert((chunk.pos.1, chunk.pos.0), chunk);
	}

	pub fn get_mut(
		&mut self,
		pos: ChunkPos,
	) -> Option<&mut Chunk> {
		self.chunks.get_mut(&(pos.1, pos.0))
	}

	pub fn remove(
		&mut self,
		pos: ChunkPos,
	) -> Option<Chunk> {
		self.chunks.remove(&(pos.1, pos.0))
	}

	pub fn len(&self) -> usize {
		self.chunks.len()
	}

	pub fn is_empty(&self) -> bool {
		self.chunks.is_empty()
	}

	/// The chunks in ascending chunk y, then chunk x.
	pub fn iter(&self) -> btree_map::Values<'_, (i32, i32), Chunk> {
		self.chunks.values()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::terrain::ChunkOrigin;

	#[test]
	fn chunks_are_found_by_position_and_walked_in_row_order() {
		let mut store = ChunkStore::new();
		for pos in [(5, 2), (1, 3), (9, 2)] {
			store.insert(Chunk::new(pos, ChunkOrigin::Created));
		}
		assert!(store.contains((1, 3)) && !store.contains((3, 1)));
		let order: Vec<ChunkPos> = store.iter().map(|chunk| chunk.pos).collect();
		assert_eq!(order, [(5, 2), (9, 2), (1, 3)]);
		assert!(store.remove((9, 2)).is_some() && store.len() == 2);
	}
}
