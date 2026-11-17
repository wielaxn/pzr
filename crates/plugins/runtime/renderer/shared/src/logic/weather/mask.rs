//! The indoors mask (spec weather-draw.md WD8, ledger `render.weather.mask.001`): a player in a building has no precipitation and no cloud over
//! the footprint of that building: its floor diamonds, and the walls on its boundary swept up from the floor. A player outdoors has no mask.

use crate::projection::Camera;

const TILE_HALF_WIDTH: f64 = 64.0;
const TILE_HALF_HEIGHT: f64 = 32.0;
const TILE_HEIGHT: f64 = 64.0;
const LEVEL_HEIGHT: f64 = 192.0;
/// How far above the floor of a boundary square the wall pieces reach (measured on the pictures of `r_wx_mask`: the footprint plus 96 pixels).
// pzr:dev D784 the walls of the player's building are masked as the floor diamond swept up 96 pixels over the squares on its north and west boundary, not from the wall and door pieces the stock paints
const WALL_REACH: i32 = 96;
const WALL_STEP: i32 = 4;
const COVERED: u8 = 255;

/// The pixels the precipitation and the clouds leave alone: 255 where the player's building is.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherMask {
	pub width: u32,
	pub height: u32,
	pub coverage: Vec<u8>,
}

impl WeatherMask {
	fn empty(
		width: u32,
		height: u32,
	) -> WeatherMask {
		WeatherMask {
			width,
			height,
			coverage: vec![0; (width * height) as usize],
		}
	}

	pub fn covers(
		&self,
		x: u32,
		y: u32,
	) -> bool {
		x < self.width && y < self.height && self.coverage[(y * self.width + x) as usize] == COVERED
	}

	pub fn covered_pixels(&self) -> usize {
		self.coverage.iter().filter(|&&c| c == COVERED).count()
	}

	/// Paints the diamond whose north corner is at `corner`, `lift` pixels higher.
	fn paint_diamond(
		&mut self,
		corner: (f64, f64),
		lift: i32,
	) {
		let top = corner.1 - f64::from(lift);
		for row in 0..TILE_HEIGHT as i32 {
			let y = (top as i32) + row;
			if y < 0 || y >= self.height as i32 {
				continue;
			}
			let from_middle = (f64::from(row) + 0.5 - TILE_HALF_HEIGHT).abs();
			let half = TILE_HALF_WIDTH * (1.0 - from_middle / TILE_HALF_HEIGHT);
			let (left, right) =
				((corner.0 - half).round() as i32, (corner.0 + half).round() as i32);
			for x in left.max(0)..right.min(self.width as i32) {
				self.coverage[(y as u32 * self.width + x as u32) as usize] = COVERED;
			}
		}
	}
}

/// The mask of a building on a level: every square of the picture that `in_building` says belongs to it, its floor, and the wall reach above
/// the squares that have a square outside the building to the north, west or north-west.
pub fn building_mask(
	camera: &Camera,
	level: i32,
	in_building: &dyn Fn(i32, i32, i32) -> bool,
) -> WeatherMask {
	let mut mask = WeatherMask::empty(camera.width, camera.height);
	let level_lift = LEVEL_HEIGHT * f64::from(level);
	let first_row = ((camera.offset_y as f64 + level_lift) / TILE_HALF_HEIGHT).floor() as i32 - 3;
	let last_row = ((camera.offset_y as f64 + level_lift + f64::from(camera.height))
		/ TILE_HALF_HEIGHT)
		.ceil() as i32
		+ 2;
	let first_d = (camera.offset_x as f64 / TILE_HALF_WIDTH).floor() as i32 - 2;
	let last_d =
		((camera.offset_x as f64 + f64::from(camera.width)) / TILE_HALF_WIDTH).ceil() as i32 + 2;
	for row in first_row..=last_row {
		for d in first_d..=last_d {
			if (d - row).rem_euclid(2) != 0 {
				continue;
			}
			let (x, y) = ((row + d) / 2, (row - d) / 2);
			if !in_building(x, y, level) {
				continue;
			}
			let corner = (
				TILE_HALF_WIDTH * f64::from(d) - camera.offset_x as f64,
				TILE_HALF_HEIGHT * f64::from(row) - level_lift - camera.offset_y as f64,
			);
			mask.paint_diamond(corner, 0);
			if has_an_outside_neighbour(x, y, level, in_building) {
				let mut lift = WALL_STEP;
				while lift <= WALL_REACH {
					mask.paint_diamond(corner, lift);
					lift += WALL_STEP;
				}
			}
		}
	}
	mask
}

/// Whether the north, west or north-west neighbour of a square is not of the building.
fn has_an_outside_neighbour(
	x: i32,
	y: i32,
	level: i32,
	in_building: &dyn Fn(i32, i32, i32) -> bool,
) -> bool {
	[(0, -1), (-1, 0), (-1, -1)].iter().any(|&(dx, dy)| !in_building(x + dx, y + dy, level))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn camera() -> Camera {
		Camera {
			offset_x: -640,
			offset_y: -100,
			zoom: 1.0,
			width: 1280,
			height: 720,
		}
	}

	#[test]
	fn a_square_of_the_building_covers_its_floor_diamond() {
		let mask = building_mask(&camera(), 0, &|x, y, _| (x, y) == (0, 0));
		// the diamond of one square holds about half of its 128 x 64 box
		let pixels = mask.covered_pixels();
		assert!(pixels > 4000, "{pixels}");
		assert!(mask.covers(640, 100 + 32));
	}

	#[test]
	fn nothing_outside_the_building_is_covered() {
		let mask = building_mask(&camera(), 0, &|_, _, _| false);
		assert_eq!(mask.covered_pixels(), 0);
	}

	#[test]
	fn the_walls_reach_above_the_boundary_squares() {
		let tall =
			building_mask(&camera(), 0, &|x, y, _| (0..3).contains(&x) && (0..3).contains(&y));
		let bare_floor = 9 * 4096;
		assert!(tall.covered_pixels() > bare_floor / 2);
		assert!(tall.covers(640, 100 - 50));
	}
}
