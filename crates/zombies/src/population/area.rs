//! The loaded area of players, as a set of chunks (spec `sim/zombie-population.md`, "Inputs" and P21).
//!
//! The server loaded 256 to 576 chunks round the oracle's bot, in shapes that depended on the place (24 by 16 chunks in the town,
//! 16 by 24 or 24 by 24 elsewhere), so the shape is a parameter and the harness gives the exact chunks of each census. Population
//! follows the union of the areas, not the number of players: a second player on the same square adds nothing (P21).

use std::collections::BTreeSet;

use pz_world::view::ChunkPos;
use pz_world::zombie_map::CHUNK_SQUARES;

/// How far the loaded area reaches from the player's chunk, in chunks, in each direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadedAreaShape {
	/// Chunks to the west of the player's chunk.
	pub west: i32,
	/// Chunks to the east.
	pub east: i32,
	/// Chunks to the north.
	pub north: i32,
	/// Chunks to the south.
	pub south: i32,
}

impl Default for LoadedAreaShape {
	/// The 24 by 16 chunks the oracle's bot had in the town (`B_base_1`: 10 to the west, 13 east, 7 north, 8 south).
	fn default() -> Self {
		LoadedAreaShape {
			west: 10,
			east: 13,
			north: 7,
			south: 8,
		}
	}
}

impl LoadedAreaShape {
	/// The chunks round a player standing at `(x, y)` in squares.
	pub fn chunks_around(&self, (x, y): (f64, f64)) -> impl Iterator<Item = ChunkPos> + use<> {
		let side = f64::from(CHUNK_SQUARES);
		let (centre_x, centre_y) = ((x / side).floor() as i32, (y / side).floor() as i32);
		let shape = *self;
		(centre_y - shape.north..=centre_y + shape.south).flat_map(move |chunk_y| {
			(centre_x - shape.west..=centre_x + shape.east).map(move |chunk_x| (chunk_x, chunk_y))
		})
	}

	/// The union of the areas of several players.
	pub fn union_around(&self, players: &[(f64, f64)]) -> BTreeSet<ChunkPos> {
		players
			.iter()
			.flat_map(|&player| self.chunks_around(player))
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_town_shape_is_384_chunks_and_two_players_on_one_square_are_the_same_area() {
		let shape = LoadedAreaShape::default();
		let one = shape.union_around(&[(10640.5, 9400.5)]);
		assert_eq!(one.len(), 384);
		assert_eq!(one.first(), Some(&(1320, 1168)));
		assert_eq!(one.last(), Some(&(1343, 1183)));
		assert_eq!(
			shape.union_around(&[(10640.5, 9400.5), (10642.5, 9400.5)]),
			one
		);
	}
}
