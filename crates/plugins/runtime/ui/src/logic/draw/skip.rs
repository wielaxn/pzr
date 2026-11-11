//! The skip rules by position (spec/ui/drawing.md D5, D25).

/// The row below which nothing is drawn.
pub const LOWEST_ROW: i32 = 4096;
/// How far above the screen a line of text may start and still be drawn (D25).
pub const TEXT_ROWS_ABOVE_SCREEN: i32 = 100;

/// A quad whose cut top is `top` and whose height is `height` is skipped when it lies wholly above the screen or starts below row 4096.
/// Nothing skips at the left or right edge (D5).
pub fn is_off_screen(
	top: i32,
	height: i32,
) -> bool {
	top.saturating_add(height) < 0 || top > LOWEST_ROW
}

/// The same for a line of text: it is drawn when its top is up to 100 rows above the screen (D25).
pub fn is_text_off_screen(top: i32) -> bool {
	top.saturating_add(TEXT_ROWS_ABOVE_SCREEN) < 0 || top > LOWEST_ROW
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_quad_is_skipped_above_the_screen_and_below_row_4096() {
		assert!(is_off_screen(-30, 20));
		assert!(!is_off_screen(-5, 20));
		assert!(!is_off_screen(-20, 20));
		assert!(is_off_screen(4097, 10));
		assert!(!is_off_screen(4096, 10));
	}

	#[test]
	fn text_may_start_a_hundred_rows_above_the_screen() {
		assert!(!is_text_off_screen(-100));
		assert!(is_text_off_screen(-101));
		assert!(is_text_off_screen(4097));
	}
}
