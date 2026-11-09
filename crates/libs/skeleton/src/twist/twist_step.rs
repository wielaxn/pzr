use std::f32::consts::PI;

use glam::Quat;

use crate::blend::blend_rotations;

/// A full turn this close to half a turn is taken as exactly half: the head points opposite to the twist angle and nothing is turned.
const OPPOSITE_WITHIN: f32 = 1e-6;

/// How many twist bones share the turn: the number of twist bones minus one (spec animation-clips AC19b).
const BONES_SHARING_THE_TURN: f32 = 4.0;

/// One step of the twist (spec animation-clips AC19b): the full turn `full_turn` blended with no turn by the fraction `weight / 4`, with the
/// engine's rotation blend (spherical, but with plain linear weights for turns under about 52 degrees, which makes the step a little short
/// of `weight / 4` of the turn). Radians about the vertical. Nothing is turned when the head points exactly opposite to the twist angle.
pub fn twist_step(full_turn: f32, weight: f32) -> f32 {
	if PI - full_turn.abs() <= OPPOSITE_WITHIN {
		return 0.0;
	}
	let share = weight / BONES_SHARING_THE_TURN;
	let step = blend_rotations(Quat::IDENTITY, Quat::from_rotation_y(full_turn), share);
	2.0 * step.y.atan2(step.w)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_step_is_a_quarter_of_the_turn_at_full_weight_and_a_little_short() {
		let turn = (-12.09f32).to_radians();
		let step = twist_step(turn, 1.0);
		assert!(
			(step.to_degrees() + 3.02).abs() < 0.01,
			"{}",
			step.to_degrees()
		);
	}

	#[test]
	fn the_step_scales_with_the_weight() {
		let turn = 0.3;
		let three_quarters = twist_step(turn, 0.75);
		assert!((three_quarters / twist_step(turn, 1.0) - 0.75).abs() < 0.01);
		assert_eq!(twist_step(turn, 0.0), 0.0);
	}

	#[test]
	fn a_head_pointing_exactly_opposite_is_not_turned() {
		assert_eq!(twist_step(PI, 1.0), 0.0);
		assert_eq!(twist_step(-PI, 1.0), 0.0);
		assert!(twist_step(PI - 0.01, 1.0) > 0.7);
	}
}
