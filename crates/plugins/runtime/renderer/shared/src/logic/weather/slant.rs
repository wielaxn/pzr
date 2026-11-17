//! The direction of streaks and flakes (spec weather-draw.md WD6, ledger `render.weather.precip.wind.001`).

/// Where the angle of a layer is measured from: 90 degrees is straight down.
const STRAIGHT_DOWN: f32 = 90.0;
/// Degrees of slant a full wind angle factor gives.
const SLANT_DEGREES_PER_FACTOR: f32 = 54.0;
const FULL_TURN_HALF: f32 = 180.0;

/// The angle of a layer in degrees from the right-hand axis down toward the bottom of the screen: the wind angle's sign picks the side, the
/// gust (squared) and the layer's factor the size. Exactly 0 wind angle is straight down.
pub fn layer_angle_degrees(
	wind_angle: f32,
	gust_squared: f32,
	slant_factor: f32,
) -> f32 {
	let reach = SLANT_DEGREES_PER_FACTOR * slant_factor;
	if wind_angle > 0.0 {
		lerp(gust_squared, STRAIGHT_DOWN, reach)
	} else if wind_angle < 0.0 {
		lerp(gust_squared.abs(), STRAIGHT_DOWN, FULL_TURN_HALF - reach)
	} else {
		STRAIGHT_DOWN
	}
}

/// A particle's own angle: the layer's angle plus its random offset, the offset shrinking in the gust.
pub fn particle_angle_degrees(
	layer_angle: f32,
	offset_degrees: f32,
	gust_squared: f32,
) -> f32 {
	layer_angle + offset_degrees * (1.0 - 0.5 * gust_squared)
}

fn lerp(
	t: f32,
	from: f32,
	to: f32,
) -> f32 {
	from + t * (to - from)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn no_wind_angle_is_straight_down() {
		assert_eq!(layer_angle_degrees(0.0, 1.0, 0.6), 90.0);
	}

	#[test]
	fn rain_at_a_full_gust_slants_57_6_degrees_from_the_vertical_to_the_right_or_the_left() {
		assert!((90.0 - layer_angle_degrees(1.0, 1.0, 0.6) - 57.6).abs() < 1e-3);
		assert!((layer_angle_degrees(-0.2, 1.0, 0.6) - 90.0 - 57.6).abs() < 1e-3);
	}

	#[test]
	fn a_gust_of_0_6_squared_slants_about_21_degrees_from_the_vertical() {
		let from_vertical = 90.0 - layer_angle_degrees(0.5, 0.36, 0.6);
		assert!((from_vertical - 20.7).abs() < 0.1);
	}
}
