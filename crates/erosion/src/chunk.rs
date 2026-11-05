//! The chunk-load hook (spec `spec/data/erosion.md`, R10, R50): every square of level 0 is visited once when its
//! chunk loads, and again when the clock or the date changes.
//!
//! Plain functions: the caller (the world loader) hands in the squares of the chunk in the order it wants them
//! visited (rows `y` outer, columns `x` inner, as the harness does, because the plant picture cycle depends on the
//! order, R38) and keeps the result with the chunk.

use crate::decision::{SquareInput, SquareNumbers};
use crate::plant_pictures::PlantPictures;
use crate::square::{ErosionEnv, SquareErosion};

/// A square of level 0 as the map leaves it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkSquare {
	pub x: i32,
	pub y: i32,
	/// Sprite names in list order; the first is the floor.
	pub objects: Vec<String>,
	/// Outdoors and open to the sky.
	pub exterior: bool,
	/// Some object of the square has the wall object type (R12).
	pub holds_wall: bool,
}

/// The erosion of one chunk: a result for each square handed in, in the same order.
#[derive(Debug, Clone)]
pub struct ChunkErosion {
	pub chunk_x: i32,
	pub chunk_y: i32,
	pub squares: Vec<SquareErosion>,
}

/// The first visit of the squares of the chunk with these chunk numbers. The squares' numbers (noise value, draw
/// number) come from their positions and the chunk's soil class from the chunk numbers (R1 to R7).
pub fn visit_chunk(
	env: &ErosionEnv<'_>,
	plants: &mut PlantPictures,
	chunk_x: i32,
	chunk_y: i32,
	squares: &[ChunkSquare],
) -> ChunkErosion {
	let soil = env.tables.chunk_soil(chunk_x, chunk_y).class;
	let squares = squares
		.iter()
		.map(|square| {
			let numbers = SquareNumbers {
				noise_value: env.tables.square_noise(square.x, square.y).value,
				soil,
				draw: env.tables.draw_number(square.x, square.y),
			};
			let input = SquareInput {
				x: square.x,
				y: square.y,
				objects: &square.objects,
				exterior: square.exterior,
				holds_wall: square.holds_wall,
			};
			SquareErosion::first_visit(env, plants, &input, &numbers)
		})
		.collect();
	ChunkErosion {
		chunk_x,
		chunk_y,
		squares,
	}
}

/// A later visit of a loaded chunk after the clock or the date changed (R50).
pub fn revisit_chunk(env: &ErosionEnv<'_>, plants: &mut PlantPictures, chunk: &mut ChunkErosion) {
	for square in &mut chunk.squares {
		square.revisit(env, plants);
	}
}

#[cfg(test)]
mod tests;
