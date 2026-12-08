//! The colour of a moodle's background (spec/ui/body-and-moodles.md BM3).

/// The grey of level 0, which the level mixes away from.
const NEUTRAL: [f32; 3] = [0.5, 0.5, 0.5];
/// The level at which the background has the highlight colour whole.
const FULL_LEVEL: f32 = 4.0;

/// Grey mixed linearly toward the highlight colour by `level / 4`: level 1 a quarter of the way, level 4 the colour itself.
pub fn background_colour(
	level: u8,
	highlight: [f32; 4],
) -> [f32; 3] {
	let share = f32::from(level.min(FULL_LEVEL as u8)) / FULL_LEVEL;
	[0, 1, 2].map(|channel| NEUTRAL[channel] + (highlight[channel] - NEUTRAL[channel]) * share)
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: ui.body.moodle.draw.001
	// spec BM3 and P6.4: level 1 is a quarter of the way from grey to red, level 2 (0.75, 0.25, 0.25), level 4 pure red.
	#[test]
	fn the_background_goes_from_grey_to_the_highlight_by_quarters() {
		let red = [1.0, 0.0, 0.0, 1.0];
		assert_eq!(background_colour(1, red), [0.625, 0.375, 0.375]);
		assert_eq!(background_colour(2, red), [0.75, 0.25, 0.25]);
		assert_eq!(background_colour(4, red), [1.0, 0.0, 0.0]);
		assert_eq!(background_colour(3, [0.0, 1.0, 0.0, 1.0]), [0.125, 0.875, 0.125]);
	}
}
