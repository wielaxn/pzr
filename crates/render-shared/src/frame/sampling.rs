//! How sprites meet the screen's pixels (spec render.sampling.tile.001, `spec/render/final-pass.md` S1, S2).

use crate::projection::PixelRect;

/// S1: a sprite's quad sits on whole pixels of the world picture, which is drawn at zoom 1 whatever the window's zoom
/// (S2). The placement of projection S1 is whole already; this guards against rounding noise.
pub fn snap_to_pixels(rect: PixelRect) -> PixelRect {
	PixelRect {
		left: rect.left.round(),
		top: rect.top.round(),
		..rect
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_whole_pixel_placement_does_not_move() {
		let rect = PixelRect {
			left: 586.0,
			top: 212.0,
			width: 100.0,
			height: 200.0,
		};
		assert_eq!(snap_to_pixels(rect), rect);
	}

	#[test]
	fn a_corner_between_pixels_goes_to_the_nearest_whole_pixel_and_the_size_stays() {
		let rect = PixelRect {
			left: 10.4,
			top: 20.6,
			width: 5.5,
			height: 7.5,
		};
		let snapped = snap_to_pixels(rect);
		assert_eq!((snapped.left, snapped.top), (10.0, 21.0));
		assert_eq!((snapped.width, snapped.height), (5.5, 7.5));
	}
}
