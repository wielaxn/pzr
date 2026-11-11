//! The colour of anything drawn at a place inside a square: a dropped item, a corpse (`spec/render/lighting-draw.md` LD5, `lighting-grid.md` LG5).

use super::light::Light;

/// The bilinear mix of a square's four floor vertex colours at the fractions (`fx`, `fy`) across the square, x first: the north edge between
/// vertices 0 and 1 and the south edge between 3 and 2, then y between the two. The fractions are held to 0..1. Returns fractions of full light.
pub fn interpolate_floor_light(
	floor_vertices: [Light; 4],
	fx: f32,
	fy: f32,
) -> [f32; 3] {
	let (fx, fy) = (fx.clamp(0.0, 1.0), fy.clamp(0.0, 1.0));
	let [north_west, north_east, south_east, south_west] = floor_vertices.map(Light::fractions);
	let mix = |from: [f32; 3], to: [f32; 3], by: f32| {
		[0, 1, 2].map(|channel| from[channel] + (to[channel] - from[channel]) * by)
	};
	let north = mix(north_west, north_east, fx);
	let south = mix(south_west, south_east, fx);
	mix(north, south, fy)
}

#[cfg(test)]
mod tests {
	use super::*;

	const CORNERS: [Light; 4] =
		[Light::grey(0), Light::grey(255), Light::grey(255), Light::grey(0)];

	#[test]
	fn the_corners_read_their_own_colours() {
		assert_eq!(interpolate_floor_light(CORNERS, 0.0, 0.0), [0.0; 3]);
		assert_eq!(interpolate_floor_light(CORNERS, 1.0, 0.0), [1.0; 3]);
		assert_eq!(interpolate_floor_light(CORNERS, 1.0, 1.0), [1.0; 3]);
		assert_eq!(interpolate_floor_light(CORNERS, 0.0, 1.0), [0.0; 3]);
	}

	#[test]
	fn the_middle_is_the_mean_and_x_is_mixed_first() {
		assert_eq!(interpolate_floor_light(CORNERS, 0.5, 0.5), [0.5; 3]);
		let ramp = interpolate_floor_light(CORNERS, 0.25, 0.9);
		assert!((ramp[0] - 0.25).abs() < 1e-6, "an east-west ramp does not depend on y: {ramp:?}");
	}

	#[test]
	fn fractions_are_held_to_the_square() {
		assert_eq!(interpolate_floor_light(CORNERS, 3.0, -2.0), [1.0; 3]);
	}
}
