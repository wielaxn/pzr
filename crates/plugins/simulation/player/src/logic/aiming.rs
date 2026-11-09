//! The facing an aiming player takes (spec player-locomotion PL-T1, PL-T5).

/// A mouse point closer to the player than this many squares gives no direction (the mouse is on the player), and the facing stays.
const NO_DIRECTION_WITHIN: f64 = 1e-6;

/// PL-T1, PL-T5: the direction from the player at `from` to the mouse point `to`, in radians (east 0, south a quarter turn), the facing the
/// aiming player takes at once and without rounding to eight directions. `None` when the point is on the player.
pub fn aim_facing(
	from: (f64, f64),
	to: (f64, f64),
) -> Option<f64> {
	let (east, south) = (to.0 - from.0, to.1 - from.1);
	(east.hypot(south) > NO_DIRECTION_WITHIN).then(|| south.atan2(east))
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

	#[test]
	fn the_facing_is_the_direction_to_the_point() {
		assert_eq!(aim_facing((5.0, 5.0), (8.0, 5.0)), Some(0.0));
		assert_eq!(aim_facing((5.0, 5.0), (5.0, 9.0)), Some(FRAC_PI_2));
		assert_eq!(aim_facing((5.0, 5.0), (3.0, 3.0)), Some(-3.0 * FRAC_PI_4));
	}

	/// PL-T5: an angle between two of the eight directions stays between them.
	#[test]
	fn the_facing_is_not_rounded_to_eight_directions() {
		let facing = aim_facing((0.0, 0.0), (2.0, -1.0)).expect("a direction");
		assert!((facing.to_degrees() + 26.565).abs() < 0.01, "{facing}");
	}

	#[test]
	fn a_point_on_the_player_gives_no_direction() {
		assert_eq!(aim_facing((5.0, 5.0), (5.0, 5.0)), None);
	}
}
