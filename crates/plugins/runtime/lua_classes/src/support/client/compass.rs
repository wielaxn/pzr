//! The eight compass directions in the order of the enum `IsoDirections` (measured on the stock, run `createnames`: the ordinals, `RotLeft`, `RotRight`
//! and `Rot180` of all eight): a step to the left is the next one.

/// The directions by name, north first, then to the left around to north-east.
pub const COMPASS: [&str; 8] = ["N", "NW", "W", "SW", "S", "SE", "E", "NE"];

/// The place of a direction in the compass; north for a name that is none.
pub fn place_of(name: &str) -> usize {
	COMPASS.iter().position(|candidate| *candidate == name).unwrap_or(0)
}

/// The direction `steps` eighths of a circle to the left of `name` (negative: to the right).
pub fn turned(
	name: &str,
	steps: i64,
) -> &'static str {
	let to = (place_of(name) as i64 + steps).rem_euclid(COMPASS.len() as i64) as usize;
	COMPASS[to]
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_step_left_of_south_is_south_east_and_a_step_right_is_south_west() {
		assert_eq!(turned("S", 1), "SE");
		assert_eq!(turned("S", -1), "SW");
		assert_eq!(turned("N", -1), "NE");
		assert_eq!(turned("S", 4), "N");
	}
}
