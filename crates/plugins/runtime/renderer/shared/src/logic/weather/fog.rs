//! The row fog (spec weather-draw.md WD7, ledger `render.weather.fog.001`): for each diagonal row of squares that crosses the picture, a
//! rectangle of 192 pixels over every unbroken run of outdoor squares without a room, drawn with the fog shader. Quality 0 draws every row,
//! quality 1 every second row.

use crate::projection::Camera;

use super::options::FogQuality;

/// The floor levels that carry fog.
pub const FOG_LEVELS: [i32; 2] = [0, 1];
/// The alpha factor of the second floor level at quality 0.
const SECOND_LEVEL_ALPHA: f32 = 0.5;
const RECT_PAD_X: f64 = 64.0;
const RECT_ABOVE_CORNER: f64 = 160.0;
const RECT_BELOW_CORNER: f64 = 32.0;
const TILE_HALF_WIDTH: f64 = 64.0;
const TILE_HALF_HEIGHT: f64 = 32.0;
const LEVEL_HEIGHT: f64 = 192.0;
/// The offsets added to the noise of a row, by the row's number modulo 30. Their sizes (0 up to 0.9) are the spec's; the values are our own.
// pzr:dev D780 the thirty per-row noise offsets of the fog are our own values between 0 and 0.9 (the stock's table is not in the spec); the fog pattern differs by row, not statistically
pub const ROW_OFFSETS: [f32; 30] = [
	0.00, 0.37, 0.71, 0.12, 0.55, 0.88, 0.24, 0.63, 0.05, 0.46, 0.80, 0.19, 0.69, 0.33, 0.90, 0.09,
	0.52, 0.77, 0.28, 0.60, 0.15, 0.84, 0.42, 0.02, 0.66, 0.31, 0.74, 0.21, 0.49, 0.58,
];

/// What the fog shader is given besides the rectangles, by quality and by where the player is (spec WD7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogLook {
	/// The heights of the irregular fade at the top and the bottom of a rectangle.
	pub top_height: f32,
	pub bottom_height: f32,
	/// The clear ellipse round the player: its alpha at the centre and its radius factor.
	pub circle_alpha: f32,
	pub circle_radius: f32,
}

impl FogLook {
	/// The look at a quality with the player outdoors or in a room.
	pub fn of(
		quality: FogQuality,
		player_in_room: bool,
	) -> FogLook {
		let high = quality != FogQuality::Medium;
		let (top_height, bottom_height) = if high {
			(0.38, 0.24)
		} else {
			(0.32, 0.32)
		};
		let (circle_alpha, circle_radius) = match (player_in_room, high) {
			(false, true) => (0.1, 2.5),
			(false, false) => (0.16, 3.0),
			(true, true) => (0.0, 1.25),
			(true, false) => (0.0, 1.5),
		};
		FogLook {
			top_height,
			bottom_height,
			circle_alpha,
			circle_radius,
		}
	}
}

/// One rectangle of fog in the world picture's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogRect {
	pub left: f32,
	pub top: f32,
	pub width: f32,
	pub height: f32,
	/// The row's offset into the noise.
	pub row_offset: f32,
	/// The row's depth key (`x + y + 2 z`) counted from the frame's smallest key.
	pub depth_key: f32,
	/// 1 on the ground level, `SECOND_LEVEL_ALPHA` above it at quality 0.
	pub layer_alpha: f32,
}

/// The rows the fog draws: the picture's squares of the given levels (the levels of `FOG_LEVELS` it takes), `outdoors` telling whether a square has no room.
pub fn fog_rects(
	camera: &Camera,
	smallest_key: i32,
	quality: FogQuality,
	levels: &[i32],
	outdoors: &dyn Fn(i32, i32, i32) -> bool,
) -> Vec<FogRect> {
	let mut rects = Vec::new();
	for &level in levels {
		let layer_alpha = if level == 0 || quality == FogQuality::Medium {
			1.0
		} else {
			SECOND_LEVEL_ALPHA
		};
		let (first, last) = row_range(camera, level);
		for row in first..=last {
			if quality == FogQuality::Medium && row % 2 != 0 {
				continue;
			}
			push_runs_of_row(&mut rects, camera, level, row, smallest_key, layer_alpha, outdoors);
		}
	}
	rects
}

/// The first and last row (`x + y`) of a level whose rectangles can reach the picture.
fn row_range(
	camera: &Camera,
	level: i32,
) -> (i32, i32) {
	let top_of_picture = camera.offset_y as f64 + LEVEL_HEIGHT * f64::from(level);
	let first = ((top_of_picture - RECT_BELOW_CORNER) / TILE_HALF_HEIGHT).floor() as i32;
	let last = ((top_of_picture + f64::from(camera.height) + RECT_ABOVE_CORNER) / TILE_HALF_HEIGHT)
		.ceil() as i32;
	(first, last)
}

fn push_runs_of_row(
	rects: &mut Vec<FogRect>,
	camera: &Camera,
	level: i32,
	row: i32,
	smallest_key: i32,
	layer_alpha: f32,
	outdoors: &dyn Fn(i32, i32, i32) -> bool,
) {
	let (first_d, last_d) = column_range(camera, row);
	let mut run: Option<(i32, i32)> = None;
	let mut d = first_d;
	while d <= last_d {
		let (x, y) = ((row + d) / 2, (row - d) / 2);
		if outdoors(x, y, level) {
			run = Some(match run {
				Some((start, _)) => (start, d),
				None => (d, d),
			});
		} else if let Some((start, end)) = run.take() {
			rects.push(rect_of_run(camera, level, row, (start, end), smallest_key, layer_alpha));
		}
		d += 2;
	}
	if let Some(run) = run {
		rects.push(rect_of_run(camera, level, row, run, smallest_key, layer_alpha));
	}
}

/// The first and last `x - y` of a row (with the parity of the row) whose rectangle can reach the picture.
fn column_range(
	camera: &Camera,
	row: i32,
) -> (i32, i32) {
	let first = ((camera.offset_x as f64 - 2.0 * RECT_PAD_X) / TILE_HALF_WIDTH).floor() as i32;
	let last = ((camera.offset_x as f64 + f64::from(camera.width) + RECT_PAD_X) / TILE_HALF_WIDTH)
		.ceil() as i32;
	let with_parity = |d: i32| {
		if (d - row).rem_euclid(2) == 0 {
			d
		} else {
			d + 1
		}
	};
	(with_parity(first), last)
}

fn rect_of_run(
	camera: &Camera,
	level: i32,
	row: i32,
	(first_d, last_d): (i32, i32),
	smallest_key: i32,
	layer_alpha: f32,
) -> FogRect {
	let corner_y = TILE_HALF_HEIGHT * f64::from(row)
		- LEVEL_HEIGHT * f64::from(level)
		- camera.offset_y as f64;
	let left = TILE_HALF_WIDTH * f64::from(first_d) - camera.offset_x as f64 - RECT_PAD_X;
	let right = TILE_HALF_WIDTH * f64::from(last_d) - camera.offset_x as f64 + RECT_PAD_X;
	FogRect {
		left: left as f32,
		top: (corner_y - RECT_ABOVE_CORNER) as f32,
		width: (right - left) as f32,
		height: (RECT_ABOVE_CORNER + RECT_BELOW_CORNER) as f32,
		row_offset: ROW_OFFSETS[row.unsigned_abs() as usize % ROW_OFFSETS.len()],
		depth_key: (row + 2 * level - smallest_key) as f32,
		layer_alpha,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn camera() -> Camera {
		Camera {
			offset_x: 0,
			offset_y: 0,
			zoom: 1.0,
			width: 1280,
			height: 720,
		}
	}

	#[test]
	fn open_ground_makes_one_rectangle_per_row_and_level() {
		let rects = fog_rects(&camera(), 0, FogQuality::High, &FOG_LEVELS, &|_, _, _| true);
		let rows = rects.iter().filter(|r| r.layer_alpha == 1.0).count();
		assert!(rows > 20 && rows < 40, "{rows}");
		assert!(rects.iter().all(|r| r.height == 192.0));
	}

	#[test]
	fn a_room_breaks_a_row_into_two_runs() {
		let all = fog_rects(&camera(), 0, FogQuality::High, &FOG_LEVELS, &|_, _, _| true).len();
		let broken = fog_rects(&camera(), 0, FogQuality::High, &FOG_LEVELS, &|x, y, _| x - y != 4).len();
		assert!(broken > all);
	}

	#[test]
	fn the_medium_quality_draws_every_second_row() {
		let high = fog_rects(&camera(), 0, FogQuality::High, &FOG_LEVELS, &|_, _, _| true).len();
		let medium = fog_rects(&camera(), 0, FogQuality::Medium, &FOG_LEVELS, &|_, _, _| true).len();
		assert!(medium < high && medium * 2 >= high / 2);
	}
}
