//! The wind's direction in degrees from the wind angle intensity (spec weather WP17a, M: 9,780 of 9,780 samples).

const DEGREES_PER_TURN: f32 = 360.0;
const FORWARD_RANGE: (f32, f32) = (45.0, 225.0);
const BACK_RANGE: (f32, f32) = (45.0, 0.0);
const WRAP_RANGE: (f32, f32) = (360.0, 180.0);
const WRAP_FROM_INTENSITY: f32 = -0.25;

fn lerp(
	share: f32,
	from: f32,
	to: f32,
) -> f32 {
	from + share * (to - from)
}

/// The wind direction, 0 up to 360 degrees, for an intensity from -1 to 1.
pub fn wind_angle_degrees(intensity: f32) -> f32 {
	let degrees = if intensity > 0.0 {
		lerp(intensity, FORWARD_RANGE.0, FORWARD_RANGE.1)
	} else if intensity > WRAP_FROM_INTENSITY {
		lerp(intensity.abs(), BACK_RANGE.0, BACK_RANGE.1)
	} else {
		lerp(intensity.abs() + WRAP_FROM_INTENSITY, WRAP_RANGE.0, WRAP_RANGE.1)
	};
	degrees.rem_euclid(DEGREES_PER_TURN)
}
