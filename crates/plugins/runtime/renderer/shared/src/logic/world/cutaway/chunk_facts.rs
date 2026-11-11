//! The facts of the squares of one chunk, kept so that a picture's map of squares is a list of chunks.

use super::runs::CHUNK_SQUARES;
use super::squares::SquareFacts;

/// C30: the levels the cut-away rules work on: the basement below the ground, the ground, and four above it (the roof level over the
/// 3-storey warehouse is 3).
pub const LOWEST_LEVEL: i32 = -1;
pub const HIGHEST_LEVEL: i32 = 4;
/// How many levels that is.
pub const MAP_LEVELS: i32 = HIGHEST_LEVEL - LOWEST_LEVEL + 1;

const CHUNK_AREA: usize = (CHUNK_SQUARES * CHUNK_SQUARES) as usize;

/// The facts of the squares of one chunk on the levels `LOWEST_LEVEL` to `HIGHEST_LEVEL`. A square that does not exist has none.
#[derive(Debug, Clone)]
pub struct ChunkFacts {
	squares: Vec<Option<SquareFacts>>,
}

impl Default for ChunkFacts {
	fn default() -> Self {
		ChunkFacts {
			squares: vec![None; CHUNK_AREA * MAP_LEVELS as usize],
		}
	}
}

impl ChunkFacts {
	/// The facts of the square at (x, y) inside the chunk (0 up to the chunk's edge) on level `z`.
	pub fn get(
		&self,
		x: i32,
		y: i32,
		z: i32,
	) -> Option<&SquareFacts> {
		self.squares.get(slot(x, y, z)?)?.as_ref()
	}

	/// Puts the facts of a square that exists; a place outside the chunk or the levels is ignored.
	pub fn set(
		&mut self,
		(x, y, z): (i32, i32, i32),
		facts: SquareFacts,
	) {
		if let Some(slot) = slot(x, y, z) {
			self.squares[slot] = Some(facts);
		}
	}
}

fn slot(
	x: i32,
	y: i32,
	z: i32,
) -> Option<usize> {
	let inside = |value: i32| (0..CHUNK_SQUARES).contains(&value);
	if !inside(x) || !inside(y) || !(LOWEST_LEVEL..=HIGHEST_LEVEL).contains(&z) {
		return None;
	}
	Some((z - LOWEST_LEVEL) as usize * CHUNK_AREA + (y * CHUNK_SQUARES + x) as usize)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn facts(objects: usize) -> SquareFacts {
		SquareFacts {
			object_count: objects,
			..SquareFacts::default()
		}
	}

	#[test]
	fn a_square_is_found_where_it_was_put_and_nowhere_else() {
		let mut chunk = ChunkFacts::default();
		chunk.set((3, 5, 1), facts(2));
		assert_eq!(chunk.get(3, 5, 1).map(|f| f.object_count), Some(2));
		assert!(chunk.get(3, 5, 0).is_none() && chunk.get(5, 3, 1).is_none());
	}

	#[test]
	fn places_outside_the_chunk_or_the_levels_hold_nothing() {
		let mut chunk = ChunkFacts::default();
		chunk.set((8, 0, 0), facts(1));
		chunk.set((0, 0, HIGHEST_LEVEL + 1), facts(1));
		chunk.set((0, 0, LOWEST_LEVEL - 1), facts(1));
		chunk.set((0, -1, 0), facts(1));
		assert!(chunk.get(8, 0, 0).is_none() && chunk.get(0, 0, HIGHEST_LEVEL + 1).is_none());
		assert!(chunk.get(0, 0, LOWEST_LEVEL - 1).is_none() && chunk.get(0, -1, 0).is_none());
	}

	#[test]
	fn the_basement_and_the_roof_level_above_a_three_storey_building_are_held() {
		let mut chunk = ChunkFacts::default();
		for z in [-1, 0, 3, 4] {
			chunk.set((2, 2, z), facts(z.unsigned_abs() as usize + 1));
		}
		assert_eq!(chunk.get(2, 2, -1).map(|f| f.object_count), Some(2));
		assert_eq!(chunk.get(2, 2, 3).map(|f| f.object_count), Some(4));
		assert_eq!(chunk.get(2, 2, 4).map(|f| f.object_count), Some(5));
		assert!(chunk.get(2, 2, 1).is_none() && chunk.get(2, 2, 2).is_none());
	}
}
