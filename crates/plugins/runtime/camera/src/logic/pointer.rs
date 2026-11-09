//! The pointer pair the game reads (spec camera P10): one integer pair made from the window pointer, read by the pan, the aim point and
//! the picking alike.

use crate::types::window_size::WindowSize;

/// P10: the pair's row is this many rows above the window pointer's, except at the top row.
const ROWS_ABOVE_THE_WINDOW_POINTER: f32 = 1.0;

/// P10: the pair the game reads for the window pointer `window_pointer` (pixels of the window): the column cut toward zero, the row cut
/// toward zero and one up (row 0 stays 0), then, unless the cursor is locked, both cut to the window (`0..=width - 1`, `0..=height - 1`),
/// so a pointer dragged out of the window reads as the nearest edge point.
pub fn game_pointer(
	window_pointer: (f32, f32),
	window: WindowSize,
	cursor_locked: bool,
) -> (f32, f32) {
	let column = window_pointer.0.trunc();
	let row = whole_row_above(window_pointer.1);
	if cursor_locked {
		return (column, row);
	}
	let last_column = window.0.saturating_sub(1) as f32;
	let last_row = window.1.saturating_sub(1) as f32;
	(column.clamp(0.0, last_column), row.clamp(0.0, last_row))
}

fn whole_row_above(row: f32) -> f32 {
	let whole = row.trunc();
	if whole == 0.0 {
		0.0
	} else {
		whole - ROWS_ABOVE_THE_WINDOW_POINTER
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::pan_target::aim_pan_target;
	use crate::logic::view_geometry::Viewport;

	const WINDOW: WindowSize = (1280, 720);

	fn viewport() -> Viewport {
		Viewport {
			left: 0,
			top: 0,
			width: 1280,
			height: 720,
		}
	}

	/// P10, measured: the script's pointers were read one row up.
	#[test]
	fn the_row_is_one_less_and_the_column_whole() {
		assert_eq!(game_pointer((1240.0, 360.0), WINDOW, false), (1240.0, 359.0));
		assert_eq!(game_pointer((640.0, 160.0), WINDOW, false), (640.0, 159.0));
		assert_eq!(game_pointer((100.7, 60.9), WINDOW, false), (100.0, 59.0));
	}

	#[test]
	fn the_top_row_stays_the_top_row() {
		assert_eq!(game_pointer((10.0, 0.0), WINDOW, false).1, 0.0);
		assert_eq!(game_pointer((10.0, 0.6), WINDOW, false).1, 0.0);
	}

	/// P10: the pair is cut to the window unless the cursor is locked.
	#[test]
	fn a_pointer_outside_the_window_reads_as_the_edge() {
		assert_eq!(game_pointer((2000.0, 100.0), WINDOW, false), (1279.0, 99.0));
		assert_eq!(game_pointer((-30.0, 100.0), WINDOW, false), (0.0, 99.0));
		assert_eq!(game_pointer((300.0, 900.0), WINDOW, false), (300.0, 719.0));
		assert_eq!(game_pointer((300.0, -20.0), WINDOW, false), (300.0, 0.0));
		assert_eq!(game_pointer((2000.0, 100.0), WINDOW, true), (2000.0, 99.0));
	}

	/// P3 with P10, measured: the pointer `(1240, 360)` gave the target `(1294.9, -3.8)`.
	#[test]
	fn the_aim_pan_target_of_the_shifted_pair() {
		let target = aim_pan_target(game_pointer((1240.0, 360.0), WINDOW, false), viewport());
		assert!((target.0 - 1294.9).abs() < 0.1 && (target.1 + 3.8).abs() < 0.1, "{target:?}");
	}

	/// P10: beyond the edge the target keeps the direction of the edge point.
	#[test]
	fn a_pointer_beyond_the_edge_gives_the_target_of_the_edge_point() {
		let beyond = aim_pan_target(game_pointer((2000.0, 100.0), WINDOW, false), viewport());
		let edge = aim_pan_target(game_pointer((1279.0, 100.0), WINDOW, false), viewport());
		assert_eq!(beyond, edge);
	}
}
