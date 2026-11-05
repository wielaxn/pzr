//! The numbers a square's whole fate follows from (spec `spec/data/erosion.md`, R1 to R7): the draw number, the
//! pick among options, the magic number, the noise value and the chunk's soil class.

use std::path::Path;

use crate::draw_table::DrawTable;
use crate::error::ErosionError;
use crate::tables::SpecTables;

/// Draw numbers are percent; a pick scales the draw by `draw / DRAW_SCALE` (R2).
const DRAW_SCALE: f32 = 100.0;
/// The magic number is a pick among this many options, over the same count (R3).
const MAGIC_OPTIONS: usize = 100;
/// The square noise is read at the position divided by this (R5); the soil noises at the chunk number divided by
/// the other (R6).
const SQUARE_NOISE_DIVISOR: f32 = 10.0;
const CHUNK_NOISE_DIVISOR: f32 = 5.0;
/// Squares per side of a chunk.
pub const CHUNK_SIDE: i32 = 8;
/// The noise float is brought to a whole number from 0 to 99 by this factor (R5).
const NOISE_VALUE_SCALE: f32 = 100.0;

/// The draw table with the spec tables: everything that turns a position into numbers.
#[derive(Debug, Clone)]
pub struct ErosionTables {
	pub spec: SpecTables,
	pub draw: DrawTable,
}

/// The soil of one chunk (R6, R7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChunkSoil {
	pub moisture: f32,
	pub minerals: f32,
	pub class: u8,
}

/// The noise of one square (R5): the float and its whole-number cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SquareNoise {
	pub float: f32,
	pub value: i32,
}

impl ErosionTables {
	/// The built-in spec tables with a checked draw table.
	pub fn new(draw: DrawTable) -> Result<ErosionTables, ErosionError> {
		Ok(ErosionTables {
			spec: SpecTables::built_in()?,
			draw,
		})
	}

	/// Loads the draw table file and builds the tables; fails with a message naming the prepare step when the file
	/// is missing or wrong.
	pub fn load(draw_table_path: &Path) -> Result<ErosionTables, ErosionError> {
		ErosionTables::new(DrawTable::load(draw_table_path)?)
	}

	/// R1: the draw number of the world square (x, y).
	pub fn draw_number(&self, x: i32, y: i32) -> u8 {
		self.draw.draw_number(x, y)
	}

	/// R5: the noise of the square, from the layered square noise at (x / 10, y / 10).
	pub fn square_noise(&self, x: i32, y: i32) -> SquareNoise {
		let float = self.spec.square_noise.at(
			x as f32 / SQUARE_NOISE_DIVISOR,
			y as f32 / SQUARE_NOISE_DIVISOR,
		);
		SquareNoise {
			float,
			value: (float * NOISE_VALUE_SCALE) as i32,
		}
	}

	/// R6, R7: moisture, minerals and soil class of the chunk with these chunk numbers.
	pub fn chunk_soil(&self, chunk_x: i32, chunk_y: i32) -> ChunkSoil {
		let (x, y) = (
			chunk_x as f32 / CHUNK_NOISE_DIVISOR,
			chunk_y as f32 / CHUNK_NOISE_DIVISOR,
		);
		let moisture = self.spec.moisture_noise.at(x, y);
		let minerals = self.spec.minerals_noise.at(x, y);
		ChunkSoil {
			moisture,
			minerals,
			class: self.spec.soil_class(moisture, minerals),
		}
	}

	/// The soil class of the chunk that holds the world square (x, y).
	pub fn soil_class_at(&self, x: i32, y: i32) -> u8 {
		self.chunk_soil(x.div_euclid(CHUNK_SIDE), y.div_euclid(CHUNK_SIDE))
			.class
	}
}

/// R2: the index `min(floor(draw / 100 * options), options - 1)`, in 32-bit floats; 0 when there are no options.
pub fn pick(draw: u8, options: usize) -> usize {
	if options == 0 {
		return 0;
	}
	let scaled = (f32::from(draw) / DRAW_SCALE) * options as f32;
	(scaled as usize).min(options - 1)
}

/// R3: the magic number of a square, from its draw number.
pub fn magic_number(draw: u8) -> f32 {
	pick(draw, MAGIC_OPTIONS) as f32 / DRAW_SCALE
}

#[cfg(test)]
mod tests;
