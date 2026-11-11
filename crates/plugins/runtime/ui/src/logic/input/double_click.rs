//! The double click rule (spec/ui/input.md I12).

/// The farthest apart two presses of a double click may be on either axis, in pixels (`UIManager.getDoubleClickDist`).
pub const DOUBLE_CLICK_DISTANCE: f32 = 5.0;
/// The longest time between the two presses of a double click, in milliseconds (`UIManager.getDoubleClickInterval`).
pub const DOUBLE_CLICK_INTERVAL_MS: f64 = 500.0;

/// Whether a press at `(x2, y2)` that comes `elapsed_ms` after a press at `(x1, y1)` is a double click: the positions are cut to whole
/// pixels and may differ by up to the distance on each axis, and the time may be up to the interval.
pub fn is_double_click(
	x1: f32,
	y1: f32,
	x2: f32,
	y2: f32,
	elapsed_ms: f64,
) -> bool {
	let (dx, dy) = ((x2.trunc() - x1.trunc()).abs(), (y2.trunc() - y1.trunc()).abs());
	dx <= DOUBLE_CLICK_DISTANCE
		&& dy <= DOUBLE_CLICK_DISTANCE
		&& elapsed_ms <= DOUBLE_CLICK_INTERVAL_MS
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_press_five_pixels_away_in_time_is_a_double_click_and_six_is_not() {
		assert!(is_double_click(10.0, 10.0, 15.0, 10.0, 100.0));
		assert!(!is_double_click(10.0, 10.0, 16.0, 10.0, 100.0));
	}

	#[test]
	fn five_hundred_milliseconds_count_and_five_hundred_and_sixty_six_do_not() {
		assert!(is_double_click(0.0, 0.0, 0.0, 0.0, 500.0));
		assert!(!is_double_click(0.0, 0.0, 0.0, 0.0, 566.0));
	}

	#[test]
	fn positions_are_cut_to_whole_pixels_before_they_are_compared() {
		assert!(is_double_click(10.9, 0.0, 15.2, 0.0, 10.0));
	}
}
