//! The view distance (spec weather WP16, M: 13,464 of 13,464 rows): how far the character sees by day and night, with and without fog.

const SQUARES_PER_STEP: f32 = 3.0;
const BASE_STEPS: f32 = 19.0;
const FOG_STEPS: f32 = 8.0;
const EXTRA_STEPS: f32 = 4.0;
const DAYLIGHT_STEPS: f32 = 7.0;

/// The shortest and longest view in squares, and the view the daylight strength picks between them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDistance {
	pub min: f32,
	pub max: f32,
	pub view: f32,
}

/// WP16, from the final daylight strength and fog intensity.
pub fn view_distance(
	daylight: f32,
	fog: f32,
) -> ViewDistance {
	let min = SQUARES_PER_STEP * (BASE_STEPS - FOG_STEPS * fog);
	let max = SQUARES_PER_STEP
		* (BASE_STEPS - FOG_STEPS * fog + EXTRA_STEPS + DAYLIGHT_STEPS * daylight * (1.0 - fog));
	ViewDistance {
		min,
		max,
		view: min + (max - min) * daylight,
	}
}
