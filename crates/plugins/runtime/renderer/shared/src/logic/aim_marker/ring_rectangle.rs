//! Where the ring's picture lies on the window (spec render.aimring.place.001, AR6).

use super::pixel_rect::PixelRect;

/// The ring picture's size in the install, in pixels (`media/ui/isocursor.png`). spec: aim-ring AR6.
pub const RING_PICTURE_WIDTH: i32 = 128;
pub const RING_PICTURE_HEIGHT: i32 = 256;

/// The ring picture's rectangle for the pointer pair and the camera's zoom: the picture is `1 / zoom` of its size, centred on the pair.
pub fn ring_rectangle(
	pointer: (i32, i32),
	zoom: f32,
) -> PixelRect {
	let width = scaled_size(RING_PICTURE_WIDTH, zoom);
	let height = scaled_size(RING_PICTURE_HEIGHT, zoom);
	PixelRect {
		left: pointer.0 - width / 2,
		top: pointer.1 - height / 2,
		width,
		height,
	}
}

/// A size of the picture at a zoom: cut down to whole pixels.
fn scaled_size(
	size: i32,
	zoom: f32,
) -> i32 {
	(size as f32 / zoom).floor() as i32
}

/// The window row of a row of the picture's own pixels: the row's place in the stretched picture.
pub fn picture_row_on_window(
	rect: &PixelRect,
	picture_row: i32,
) -> i32 {
	rect.top + picture_row * rect.height / RING_PICTURE_HEIGHT
}

#[cfg(test)]
mod tests {
	use super::*;

	const POINTER: (i32, i32) = (900, 299);

	fn rect_at(zoom: f32) -> (i32, i32, i32, i32) {
		let rect = ring_rectangle(POINTER, zoom);
		(rect.left, rect.top, rect.width, rect.height)
	}

	#[test]
	fn at_zoom_one_the_picture_is_whole_and_centred_on_the_pair() {
		assert_eq!(rect_at(1.0), (836, 171, 128, 256));
	}

	#[test]
	fn at_zoom_one_and_a_quarter_the_picture_is_a_fifth_smaller() {
		assert_eq!(rect_at(1.25), (849, 197, 102, 204));
	}

	#[test]
	fn zooming_out_makes_the_picture_larger() {
		let (_, _, width, height) = rect_at(0.5);
		assert_eq!((width, height), (256, 512));
		let (_, _, width, height) = rect_at(0.25);
		assert_eq!((width, height), (512, 1024));
	}

	#[test]
	fn the_pole_starts_on_row_301_at_zoom_one_and_a_quarter() {
		const POLE_FIRST_ROW: i32 = 131;
		assert_eq!(picture_row_on_window(&ring_rectangle(POINTER, 1.25), POLE_FIRST_ROW), 301);
	}

	#[test]
	fn the_pole_starts_131_rows_below_the_top_at_zoom_one() {
		const POLE_FIRST_ROW: i32 = 131;
		assert_eq!(picture_row_on_window(&ring_rectangle(POINTER, 1.0), POLE_FIRST_ROW), 171 + 131);
	}
}
