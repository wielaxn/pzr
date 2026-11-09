use std::f32::consts::{PI, TAU};

/// An angle brought into the range from minus pi up to pi.
pub fn wrap_angle(angle: f32) -> f32 {
	(angle + PI).rem_euclid(TAU) - PI
}

/// The full turn the upper body is asked for (spec animation-clips AC19b): from where the head points to the twist angle, the short way
/// round. The head is measured on the mixed pose before any twist bone has turned.
pub fn full_turn(twist_angle: f32, head_heading: f32) -> f32 {
	wrap_angle(twist_angle - head_heading)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_turn_goes_the_short_way_round() {
		assert!((full_turn(0.0, 0.2) + 0.2).abs() < 1e-6);
		let near_back = full_turn(3.0, -3.0);
		assert!((near_back - (6.0 - TAU)).abs() < 1e-5, "{near_back}");
	}

	#[test]
	fn a_head_already_at_the_twist_angle_asks_for_nothing() {
		assert_eq!(full_turn(0.7, 0.7), 0.0);
	}
}
