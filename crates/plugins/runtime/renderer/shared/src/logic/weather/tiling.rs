//! How a rectangle of particles repeats over the picture (spec weather-draw.md WD4): the grid's origin is the negative camera offset modulo
//! the rectangle's size, so the layers keep their place in the world picture as the camera moves.

use super::channels::WeatherView;

/// The places (top-left corners, in picture pixels) of the copies of a `width` by `height` rectangle that reach into the picture, one copy
/// more before the picture's edge so a sprite that hangs over its rectangle's edge shows in the copy after it.
pub fn tile_origins(
	view: &WeatherView,
	width: f32,
	height: f32,
) -> Vec<(f32, f32)> {
	let start_x = -view.camera_offset.0.rem_euclid(width) - width;
	let start_y = -view.camera_offset.1.rem_euclid(height) - height;
	let (picture_w, picture_h) = (view.picture.0 as f32, view.picture.1 as f32);
	let mut origins = Vec::new();
	let mut y = start_y;
	while y < picture_h {
		let mut x = start_x;
		while x < picture_w {
			origins.push((x, y));
			x += width;
		}
		y += height;
	}
	origins
}

/// Whether a rectangle with its centre at `centre` and reach `reach` around it touches the picture.
pub fn touches_picture(
	view: &WeatherView,
	centre: [f32; 2],
	reach: f32,
) -> bool {
	centre[0] + reach >= 0.0
		&& centre[1] + reach >= 0.0
		&& centre[0] - reach <= view.picture.0 as f32
		&& centre[1] - reach <= view.picture.1 as f32
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_picture_of_1280_by_720_takes_the_cells_it_reaches_and_one_more_before() {
		let view = WeatherView::new((1280, 720), 1.0);
		assert_eq!(tile_origins(&view, 512.0, 512.0).len(), 4 * 3);
	}

	#[test]
	fn the_grid_follows_the_camera() {
		let mut view = WeatherView::new((1280, 720), 1.0);
		view.camera_offset = (100.0, 0.0);
		assert_eq!(tile_origins(&view, 512.0, 512.0)[0], (-612.0, -512.0));
	}
}
