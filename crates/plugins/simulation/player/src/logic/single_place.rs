//! The place kept in single precision (PL-M7): each update's step is added to a 32-bit coordinate in single precision, so a step is
//! always a whole number of the spacings of the floats at that place and the steady speed depends on the key direction.

/// A number as a 32-bit float holds it. The step of an update is taken as one, and so is the place it is added to: the sum of two floats
/// made here in 64 bits is exact, so one more rounding to a float is the single-precision addition (round to nearest, ties to even).
pub fn stored(coordinate: f64) -> f64 {
	f64::from(coordinate as f32)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The spacing of the floats at a coordinate in [8192, 16384).
	const SPACING_HIGH: f64 = 1.0 / 1024.0;
	/// The spacing of the floats at a coordinate in [4096, 8192).
	const SPACING_MIDDLE: f64 = 1.0 / 2048.0;

	const START: (f64, f64) = (10690.5, 9377.5);

	fn spacings_moved(
		from: (f64, f64),
		step: (f64, f64),
	) -> (f64, f64) {
		let moved = (stored(from.0 + stored(step.0)), stored(from.1 + stored(step.1)));
		((moved.0 - from.0) / SPACING_HIGH, (moved.1 - from.1) / SPACING_HIGH)
	}

	/// PL-M7: W or S alone (step 26.33 spacings on each axis) moves 26 spacings on each axis, every update.
	#[test]
	fn the_diagonal_step_is_26_spacings_each_axis() {
		let mut place = START;
		for _ in 0..60 {
			let moved = spacings_moved(place, (0.025709, 0.025709));
			assert_eq!(moved, (26.0, 26.0));
			place = (place.0 + 26.0 * SPACING_HIGH, place.1 + 26.0 * SPACING_HIGH);
		}
	}

	/// PL-M7: D alone (26.62 and -26.05 spacings) moves 27 and -26.
	#[test]
	fn the_east_step_is_27_and_minus_26_spacings() {
		assert_eq!(spacings_moved(START, (0.025986, -0.025431)), (27.0, -26.0));
	}

	/// PL-M7: two keys (37.23 spacings on one axis, 0.2 on the other) move 37 and 0.
	#[test]
	fn the_two_key_step_is_37_and_0_spacings() {
		assert_eq!(spacings_moved(START, (0.036358, 0.000196)), (37.0, 0.0));
	}

	/// PL-M7: a place in [4096, 8192) has the spacing 2^-11.
	#[test]
	fn the_spacing_halves_below_8192() {
		let place = 6000.5;
		let moved = stored(place + stored(0.025709));
		let spacings = (moved - place) / SPACING_MIDDLE;
		assert_eq!(spacings, spacings.round());
		assert_eq!(spacings, 53.0);
	}

	#[test]
	fn a_stored_coordinate_is_a_float() {
		let coordinate = stored(10690.500123456);
		assert_eq!(coordinate, f64::from(coordinate as f32));
		assert!((coordinate - 10690.500123456).abs() <= SPACING_HIGH / 2.0);
	}
}
