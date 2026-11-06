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
mod tests {
	use super::*;
	use crate::draw_table::DrawTable;
	use crate::plant_pictures::ErosionSwitches;
	use crate::position::ErosionTables;
	use crate::season::{Season, SeasonOnDate};
	use crate::square::SquareObject;

	const FLOOR: &str = "blends_natural_01_38";

	fn date() -> SeasonOnDate {
		SeasonOnDate {
			season: Season::Summer,
			day: 86,
			length: 142,
		}
	}

	/// A table of zeros: every square draws 0, so any noise value above 50 starts a tree.
	fn tables() -> ErosionTables {
		ErosionTables::new(DrawTable::uniform(0)).expect("the spec tables parse")
	}

	fn floor_only_squares(first_x: i32, first_y: i32) -> Vec<ChunkSquare> {
		(first_y..first_y + 8)
			.flat_map(|y| (first_x..first_x + 8).map(move |x| (x, y)))
			.map(|(x, y)| ChunkSquare {
				x,
				y,
				objects: vec![FLOOR.to_owned()],
				exterior: true,
				holds_wall: false,
			})
			.collect()
	}

	#[test]
	fn a_chunk_gives_one_result_per_square_in_the_order_given() {
		let tables = tables();
		let env = ErosionEnv {
			tables: &tables,
			clock: 100,
			date: date(),
		};
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		let squares = floor_only_squares(10656, 9344);
		let chunk = visit_chunk(&env, &mut plants, 1332, 1168, &squares);
		assert_eq!((chunk.chunk_x, chunk.chunk_y), (1332, 1168));
		assert_eq!(chunk.squares.len(), 64);
		for (square, eroded) in squares.iter().zip(&chunk.squares) {
			assert!(
				matches!(&eroded.objects[0], SquareObject::Map(name) if name == &square.objects[0])
			);
		}
	}

	#[test]
	fn growth_follows_the_squares_own_noise_value() {
		let tables = tables();
		let env = ErosionEnv {
			tables: &tables,
			clock: 100,
			date: date(),
		};
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		let squares = floor_only_squares(10656, 9344);
		let chunk = visit_chunk(&env, &mut plants, 1332, 1168, &squares);
		let mut trees = 0;
		for (square, eroded) in squares.iter().zip(&chunk.squares) {
			let noise_value = tables.square_noise(square.x, square.y).value;
			// Draw 0 is below every chance above 0, and the tree chance is above 0 from a noise value of 54.
			let grows_a_tree = noise_value >= 54;
			let is_tree = eroded
				.record
				.is_some_and(|record| record.category == crate::Category::Tree);
			assert_eq!(is_tree, grows_a_tree, "noise value {noise_value}");
			trees += usize::from(is_tree);
		}
		assert!(trees < squares.len());
	}

	#[test]
	fn a_square_that_is_not_exterior_is_left_alone() {
		let tables = tables();
		let env = ErosionEnv {
			tables: &tables,
			clock: 100,
			date: date(),
		};
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		let mut squares = floor_only_squares(10656, 9344);
		for square in &mut squares {
			square.exterior = false;
		}
		let chunk = visit_chunk(&env, &mut plants, 1332, 1168, &squares);
		assert!(
			chunk
				.squares
				.iter()
				.all(|eroded| eroded.record.is_none() && eroded.objects.len() == 1)
		);
	}

	#[test]
	fn a_later_visit_shows_what_the_clock_has_reached_and_changes_nothing_else() {
		let tables = tables();
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		// A region where the noise is high enough for trees, found by looking at the squares' own noise values.
		let squares: Vec<ChunkSquare> = (0..400)
			.map(|i| ChunkSquare {
				x: 10_000 + i,
				y: 9_000 + i / 3,
				objects: vec![FLOOR.to_owned()],
				exterior: true,
				holds_wall: false,
			})
			.filter(|square| tables.square_noise(square.x, square.y).value >= 60)
			.collect();
		assert!(
			squares.len() > 10,
			"{} squares with a high noise value",
			squares.len()
		);
		let early = ErosionEnv {
			tables: &tables,
			clock: 0,
			date: date(),
		};
		let mut chunk = visit_chunk(&early, &mut plants, 0, 0, &squares);
		let objects_in =
			|chunk: &ChunkErosion| chunk.squares.iter().map(|s| s.objects.len()).sum::<usize>();
		let at_start = objects_in(&chunk);
		revisit_chunk(&early, &mut plants, &mut chunk);
		assert_eq!(
			objects_in(&chunk),
			at_start,
			"nothing new at the same clock"
		);
		let late = ErosionEnv {
			tables: &tables,
			clock: 100,
			date: date(),
		};
		revisit_chunk(&late, &mut plants, &mut chunk);
		let grown = objects_in(&chunk);
		assert!(grown > at_start, "{at_start} then {grown}");
		revisit_chunk(&late, &mut plants, &mut chunk);
		assert_eq!(objects_in(&chunk), grown);
	}

	#[test]
	fn an_empty_chunk_is_fine() {
		let tables = tables();
		let env = ErosionEnv {
			tables: &tables,
			clock: 0,
			date: date(),
		};
		let mut plants = PlantPictures::new(ErosionSwitches::FAITHFUL);
		let chunk = visit_chunk(&env, &mut plants, 0, 0, &[]);
		assert!(chunk.squares.is_empty());
	}
}
