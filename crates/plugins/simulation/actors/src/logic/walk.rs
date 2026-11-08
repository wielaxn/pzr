//! Walking the local player: the step one tick of a held direction makes.

/// How fast the local player walks, in squares a second.
// pzr:dev D048 the player walks at one fixed speed through walls; the walk clip's speed is not measured (spec movement-combat M2 has only a lower bound of 1.1), so this is the client session's constant
pub const WALK_SQUARES_PER_SECOND: f64 = 1.6;

/// The step in squares (east, south) that walking in the world direction `direction` (a vector of length 1, or 0 for standing) for
/// `seconds` makes.
pub fn walk_step(
	direction: (f64, f64),
	seconds: f64,
) -> (f64, f64) {
	let reach = WALK_SQUARES_PER_SECOND * seconds;
	(direction.0 * reach, direction.1 * reach)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn standing_makes_no_step() {
		assert_eq!(walk_step((0.0, 0.0), 1.0), (0.0, 0.0));
	}

	#[test]
	fn a_second_of_walking_covers_the_walking_speed() {
		let (east, south) = walk_step((0.6, -0.8), 1.0);
		assert!((east.hypot(south) - WALK_SQUARES_PER_SECOND).abs() < 1e-9);
	}

	#[test]
	fn the_step_is_in_the_direction_asked() {
		let (east, south) = walk_step((1.0, 0.0), 0.5);
		assert!(east > 0.0 && south == 0.0);
	}
}
