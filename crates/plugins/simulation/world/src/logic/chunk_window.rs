//! The square of chunks a client keeps loaded around the player (spec/sim/live-start.md LS8): how wide it is for a window of a size, which chunks a
//! start asks for and in what order, and the tile bounds the Lua reads off it.

use pz_data_maps::grid::{CHUNK_SQUARES, chunk_of};

use crate::view::{ChunkPos, SquareArea};

/// The window size the grid width is measured against: the width grows with the window up to this size (LS8, measured at 1280 by 720 only).
const REFERENCE_SCREEN: (f64, f64) = (1920.0, 1080.0);
/// The grid width of the reference window before the growth factor, and the factor.
const BASE_GRID_WIDTH: f64 = 13.0;
const GROWTH_FACTOR: f64 = 1.5;
/// The widest window, in chunks.
const WIDEST_GRID: i32 = 19;
/// The float error the width's floor is read through: `13 * (1280 / 1920) * 1.5` is 13 in the rules and 12.999... in the arithmetic.
const FLOOR_TOLERANCE: f64 = 1e-9;

/// `G` chunks by `G` chunks around a centre chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkWindow {
	centre: ChunkPos,
	width: i32,
}

/// The width of the window for a screen of `width` by `height` pixels: `floor(13 * min(1, max(w / 1920, h / 1080)) * 1.5)`, one more when even, at
/// most 19. That is 13 at 1280 by 720 and 19 from 1920 by 1080 up.
pub fn grid_width_for_screen(
	width: u32,
	height: u32,
) -> i32 {
	let scale = (f64::from(width) / REFERENCE_SCREEN.0)
		.max(f64::from(height) / REFERENCE_SCREEN.1)
		.min(1.0);
	let grown = (BASE_GRID_WIDTH * scale * GROWTH_FACTOR + FLOOR_TOLERANCE).floor() as i32;
	let odd = if grown % 2 == 0 {
		grown + 1
	} else {
		grown
	};
	odd.min(WIDEST_GRID)
}

/// The squares of one chunk, on every level.
pub fn area_of_chunk(chunk: ChunkPos) -> SquareArea {
	SquareArea::new(
		(chunk.0 * CHUNK_SQUARES, chunk.1 * CHUNK_SQUARES),
		((chunk.0 + 1) * CHUNK_SQUARES, (chunk.1 + 1) * CHUNK_SQUARES),
	)
}

impl ChunkWindow {
	/// The window of `width` chunks (made odd when even) centred on `centre`.
	pub fn new(
		centre: ChunkPos,
		width: i32,
	) -> ChunkWindow {
		ChunkWindow {
			centre,
			width: width.max(1) | 1,
		}
	}

	/// The window centred on the chunk that holds the square (`x`, `y`).
	pub fn around_square(
		x: i32,
		y: i32,
		width: i32,
	) -> ChunkWindow {
		ChunkWindow::new((chunk_of(x), chunk_of(y)), width)
	}

	pub fn centre(&self) -> ChunkPos {
		self.centre
	}

	/// How many chunks wide the window is.
	pub fn width(&self) -> i32 {
		self.width
	}

	/// The first chunk of the window along each axis.
	fn first_chunk(&self) -> ChunkPos {
		(self.centre.0 - self.width / 2, self.centre.1 - self.width / 2)
	}

	/// The tile (square) bounds the Lua reads: the lowest square of the window and the square after the highest, per axis.
	pub fn tile_bounds(&self) -> SquareArea {
		let (x, y) = self.first_chunk();
		SquareArea::new(
			(x * CHUNK_SQUARES, y * CHUNK_SQUARES),
			((x + self.width) * CHUNK_SQUARES, (y + self.width) * CHUNK_SQUARES),
		)
	}

	/// The chunks a start asks for: x outer, y inner, only those that touch `bounds` (the map's squares) when it is given.
	pub fn requested_chunks(
		&self,
		bounds: Option<SquareArea>,
	) -> Vec<ChunkPos> {
		let (first_x, first_y) = self.first_chunk();
		(first_x..first_x + self.width)
			.flat_map(|x| (first_y..first_y + self.width).map(move |y| (x, y)))
			.filter(|chunk| bounds.is_none_or(|area| area.touches_chunk(*chunk)))
			.collect()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_width_follows_the_window_up_to_nineteen() {
		assert_eq!(grid_width_for_screen(1280, 720), 13);
		assert_eq!(grid_width_for_screen(1920, 1080), 19);
		assert_eq!(grid_width_for_screen(3840, 2160), 19);
		assert_eq!(grid_width_for_screen(1600, 900), 17);
		assert_eq!(grid_width_for_screen(800, 600), 11);
	}

	#[test]
	fn a_window_is_odd_and_centred_on_the_chunk_of_the_square() {
		let window = ChunkWindow::around_square(10718, 9989, 13);
		assert_eq!(window.centre(), (1339, 1248));
		assert_eq!(window.width(), 13);
		assert_eq!(ChunkWindow::new((0, 0), 12).width(), 13);
	}

	#[test]
	fn the_tile_bounds_run_from_the_sixth_chunk_before_the_centre() {
		let bounds = ChunkWindow::around_square(10718, 9989, 13).tile_bounds();
		assert_eq!(bounds.low, (8 * (1339 - 6), 8 * (1248 - 6)));
		assert_eq!(bounds.high, (8 * (1339 - 6 + 13), 8 * (1248 - 6 + 13)));
		assert_eq!(bounds.high.0 - bounds.low.0, 13 * 8);
	}

	#[test]
	fn the_area_of_a_chunk_is_its_eight_by_eight_squares() {
		let area = area_of_chunk((3, -1));
		assert_eq!((area.low, area.high), ((24, -8), (32, 0)));
		assert_eq!(area.chunks().collect::<Vec<_>>(), vec![(3, -1)]);
	}

	#[test]
	fn the_chunks_come_x_outer_y_inner() {
		let chunks = ChunkWindow::new((10, 20), 3).requested_chunks(None);
		assert_eq!(chunks.len(), 9);
		assert_eq!(chunks[0], (9, 19));
		assert_eq!(chunks[1], (9, 20));
		assert_eq!(chunks[3], (10, 19));
		assert_eq!(chunks[8], (11, 21));
	}

	#[test]
	fn a_chunk_outside_the_maps_squares_is_not_asked_for() {
		let bounds = SquareArea::new((0, 0), (16, 16));
		let chunks = ChunkWindow::new((0, 0), 3).requested_chunks(Some(bounds));
		assert_eq!(chunks, vec![(0, 0), (0, 1), (1, 0), (1, 1)]);
	}
}
