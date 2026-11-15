//! The pointer's place in the world: a screen point turned into the map's square coordinates (spec/ui/scaling.md S16).

/// S16: one square east or south moves the picture this many units across.
const UNITS_PER_SQUARE: f32 = 128.0;
/// S16: one level lifts a point by this many squares up and left.
const SQUARES_PER_LEVEL: f32 = 3.0;
/// Camera F1: the half width and half height of a tile, the step of one square on the screen.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
/// Camera F1: one level lifts a point by this many units.
const LEVEL_HEIGHT_UNITS: f32 = 192.0;
/// Camera F6: the feet of the followed character sit this far below the centre of the picture.
const FEET_BELOW_CENTRE_UNITS: f32 = 56.0;

/// Camera F1, with no pan: the offsets of the picture's corner when the camera follows a character at the place `(x, y, level)` and the world picture is
/// `picture` pixels (the offsets are cut toward zero as the shown ones are).
pub fn followed_offsets(
	place: (f32, f32, f32),
	picture: (f32, f32),
) -> (f32, f32) {
	let across = HALF_TILE_WIDTH_UNITS * (place.0 - place.1) - picture.0 / 2.0;
	let down = HALF_TILE_HEIGHT_UNITS * (place.0 + place.1)
		- LEVEL_HEIGHT_UNITS * place.2
		- picture.1 / 2.0
		- FEET_BELOW_CENTRE_UNITS;
	(across.trunc(), down.trunc())
}

/// S16: the square coordinates `(x, y)` under the window point `point` on floor `level`, for a player whose rectangle starts at `origin`, at world zoom
/// `zoom`, with the camera's `offsets`. The zoomed point is cut to whole numbers before the offsets are added.
pub fn screen_to_iso(
	point: (f32, f32),
	origin: (f32, f32),
	zoom: f32,
	offsets: (f32, f32),
	level: f32,
) -> (f32, f32) {
	let across = ((point.0 - origin.0) * zoom).trunc() + offsets.0;
	let down = ((point.1 - origin.1) * zoom).trunc() + offsets.1;
	let x = (across + 2.0 * down) / UNITS_PER_SQUARE + SQUARES_PER_LEVEL * level;
	let y = (across - 2.0 * down) / -UNITS_PER_SQUARE + SQUARES_PER_LEVEL * level;
	(x, y)
}

#[cfg(test)]
mod tests {
	use super::*;

	// S16, measured in the menu: one step of 128 pixels across adds 1 to X and takes 1 from Y; one step of 64 pixels down adds 1 to both.
	#[test]
	fn the_steps_of_a_pixel_row_and_column_move_the_square_as_measured() {
		let offsets = (100.0, 50.0);
		let (x0, y0) = screen_to_iso((0.0, 0.0), (0.0, 0.0), 1.0, offsets, 0.0);
		let (x1, y1) = screen_to_iso((128.0, 0.0), (0.0, 0.0), 1.0, offsets, 0.0);
		assert_eq!((x1 - x0, y1 - y0), (1.0, -1.0));
		let (x2, y2) = screen_to_iso((0.0, 64.0), (0.0, 0.0), 1.0, offsets, 0.0);
		assert_eq!((x2 - x0, y2 - y0), (1.0, 1.0));
	}

	// S16, measured: a floor adds 3 to both coordinates and the fractions of the point are cut.
	#[test]
	fn a_floor_adds_three_and_the_fractions_of_the_point_are_cut() {
		let offsets = (0.0, 0.0);
		let base = screen_to_iso((640.0, 360.0), (0.0, 0.0), 1.0, offsets, 0.0);
		assert_eq!(screen_to_iso((640.9, 360.9), (0.0, 0.0), 1.0, offsets, 0.0), base);
		let up = screen_to_iso((640.0, 360.0), (0.0, 0.0), 1.0, offsets, 1.0);
		assert_eq!((up.0 - base.0, up.1 - base.1), (3.0, 3.0));
	}

	// Camera F1: the point under the middle of the picture is the character's square, a little up and left on the same floor (the feet sit 56 units low).
	#[test]
	fn the_middle_of_the_picture_is_just_up_and_left_of_the_followed_character() {
		let place = (100.5, 200.5, 0.0);
		let offsets = followed_offsets(place, (1280.0, 720.0));
		let (x, y) = screen_to_iso((640.0, 360.0), (0.0, 0.0), 1.0, offsets, 0.0);
		assert!((x - (place.0 - 0.875)).abs() < 0.05, "{x}");
		assert!((y - (place.1 - 0.875)).abs() < 0.05, "{y}");
	}
}
