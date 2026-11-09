//! The size of the placeholder body and its outline.
//!
//! The numbers are the stock body's bounding box in the idle pose at zoom 1: 42 pixels wide, from 113 rows above the feet row down to 5
//! rows above it (`tests/oracle/anim/check_charfaces.py` on run `char-g1`: x -21 to +20 or +21, rows -113 to -5 for NE, E, SE and SW;
//! `spec/render/models-scene.md` MS4). The picture is part of the world picture, so at another zoom the final pass scales it with
//! everything else: 42 pixels divided by the zoom, as the stock body is (`check_charsize.py`).

/// Width of the body in world-picture pixels (`models-scene.md` MS4: "42 pixels wide").
pub const BODY_WIDTH_PIXELS: u32 = 42;
/// Rows from the feet row up to the top of the body (`check_charfaces.py`: -113 for the tallest idle poses).
pub const BODY_TOP_ABOVE_FEET: u32 = 113;
/// Rows from the feet row up to the bottom of the body (`check_charfaces.py`: -5 in every facing).
pub const BODY_BOTTOM_ABOVE_FEET: u32 = 5;
/// Rows the body covers.
pub const BODY_HEIGHT_PIXELS: u32 = BODY_TOP_ABOVE_FEET - BODY_BOTTOM_ABOVE_FEET + 1;
/// Columns left of the feet column that the body covers (`check_charfaces.py`: -21).
pub const BODY_LEFT_OF_FEET: u32 = BODY_WIDTH_PIXELS / 2;
/// The capsule's end caps are half circles of this radius, so the body is as wide as the caps.
pub const CAP_RADIUS_PIXELS: f32 = BODY_WIDTH_PIXELS as f32 / 2.0;
/// How far the edge of the capsule fades out, in pixels: one pixel of coverage, so the edge is not jagged.
const EDGE_SOFTNESS_PIXELS: f32 = 1.0;

/// How much of the pixel at (`column`, `row`) of the body picture the capsule covers, 0 to 1. Rows count from the top of the body.
pub fn coverage(
	column: u32,
	row: u32,
) -> f32 {
	let point = (column as f32 + 0.5, row as f32 + 0.5);
	let centre_column = CAP_RADIUS_PIXELS;
	let top_centre = CAP_RADIUS_PIXELS;
	let bottom_centre = BODY_HEIGHT_PIXELS as f32 - CAP_RADIUS_PIXELS;
	let nearest_row = point.1.clamp(top_centre, bottom_centre);
	let distance = ((point.0 - centre_column).powi(2) + (point.1 - nearest_row).powi(2)).sqrt();
	((CAP_RADIUS_PIXELS - distance) / EDGE_SOFTNESS_PIXELS + 0.5).clamp(0.0, 1.0)
}

/// Rows above the feet row of the picture's row `row` (0 is the top row).
pub fn rows_above_feet(row: u32) -> u32 {
	BODY_TOP_ABOVE_FEET - row
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_body_is_as_wide_and_as_tall_as_the_stocks_idle_bounding_box() {
		assert_eq!(BODY_WIDTH_PIXELS, 42);
		assert_eq!(BODY_HEIGHT_PIXELS, 109);
		assert_eq!(rows_above_feet(0), 113);
		assert_eq!(rows_above_feet(BODY_HEIGHT_PIXELS - 1), 5);
	}

	#[test]
	fn the_middle_is_covered_and_the_corners_are_not() {
		assert_eq!(coverage(21, 50), 1.0);
		assert_eq!(coverage(0, 0), 0.0);
		assert_eq!(coverage(41, 108), 0.0);
		assert_eq!(coverage(0, 50), 1.0, "the straight sides reach the picture's edge");
	}

	#[test]
	fn the_caps_are_round() {
		assert!(coverage(21, 0) > 0.9, "the top of the head is covered");
		assert_eq!(coverage(2, 2), 0.0, "the corner above the cap is empty");
	}
}
