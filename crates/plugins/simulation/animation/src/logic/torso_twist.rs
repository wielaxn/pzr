//! The twist and shoulder twist angles stepping toward their goals (spec animation-clips AC19).

use crate::ecs::components::torso_twist::TorsoTwist;

/// AC19: the base step of an angle is `0.15 * m` radians, `m` the update's length in seconds times 60 times the speed bias 0.8 (so 0.12 radians
/// an update at 60 updates a second and normal speed).
const BASE_ANGLE_STEP: f32 = 0.15;
const ANGLE_SPEED_BIAS: f32 = 0.8;
const REFERENCE_UPDATES_PER_SECOND: f32 = 60.0;
/// AC19: the twist moves at the base step times the twist delta variable (0.9 in the stock states measured: the twist went 6.19 degrees an
/// update), the shoulder twist at 0.55 of that.
const TWIST_DELTA: f32 = 0.9;
const SHOULDER_SPEED_SHARE: f32 = 0.55;

/// AC19: the angles after one update of `seconds`. The target twist is the signed turn from the body angle to the wanted angle, `maximum` the
/// most the twist may be (radians, positive). The twist moves toward the target held within the maximum and the shoulder twist toward the
/// new twist; neither passes its goal.
pub fn step_torso_twist(
	before: TorsoTwist,
	target: f32,
	maximum: f32,
	seconds: f32,
) -> TorsoTwist {
	let step = BASE_ANGLE_STEP * ANGLE_SPEED_BIAS * seconds * REFERENCE_UPDATES_PER_SECOND;
	let twist = step_toward(before.twist, target.clamp(-maximum, maximum), step * TWIST_DELTA);
	let shoulder = step_toward(before.shoulder, twist, step * TWIST_DELTA * SHOULDER_SPEED_SHARE);
	TorsoTwist {
		target,
		twist,
		shoulder,
	}
}

/// `value` moved toward `goal` by at most `step`, not past it.
fn step_toward(
	value: f32,
	goal: f32,
	step: f32,
) -> f32 {
	let remaining = goal - value;
	if remaining.abs() <= step {
		goal
	} else {
		value + step * remaining.signum()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TICK: f32 = 1.0 / 60.0;

	fn degrees(angles: TorsoTwist) -> (f32, f32) {
		(angles.twist.to_degrees(), angles.shoulder.to_degrees())
	}

	/// The stock's walking turn (`pose_turn_e_s`): the key changes at update 60 with the target twist at 86 degrees falling 3.44 an update.
	/// The twist reads 5.57, 11.76, 15.00 at updates 60 to 62 and the shoulder twist 9.59 at 62.
	#[test]
	fn the_twist_and_the_shoulder_twist_climb_at_their_rates() {
		let mut angles = TorsoTwist {
			twist: (-0.617f32).to_radians(),
			shoulder: (-0.617f32).to_radians(),
			..TorsoTwist::default()
		};
		let mut seen = Vec::new();
		for update in 0..3 {
			let target = (85.945f32 - 3.44 * update as f32).to_radians();
			angles = step_torso_twist(angles, target, 15f32.to_radians(), TICK);
			seen.push(degrees(angles));
		}
		let want = [(5.57, 2.79), (11.76, 6.19), (15.0, 9.59)];
		for ((twist, shoulder), (want_twist, want_shoulder)) in seen.into_iter().zip(want) {
			assert!((twist - want_twist).abs() < 0.02, "twist {twist} against {want_twist}");
			assert!(
				(shoulder - want_shoulder).abs() < 0.02,
				"shoulder {shoulder} against {want_shoulder}"
			);
		}
	}

	/// V37 d: 193 ramp steps of the stock's twist measured 6.187 to 6.188 degrees an update (0.15 x 0.8 x 0.9 radians).
	#[test]
	fn the_twist_climbs_6_19_degrees_an_update() {
		let mut angles = TorsoTwist::default();
		for update in 1..=4 {
			angles = step_torso_twist(angles, 2.0, 1.2, TICK);
			let climbed = angles.twist.to_degrees();
			assert!((climbed - 6.19 * update as f32).abs() < 0.01, "update {update}: {climbed}");
		}
	}

	#[test]
	fn a_step_does_not_pass_its_goal() {
		let angles = step_torso_twist(TorsoTwist::default(), 0.01, 0.26, TICK);
		assert_eq!((angles.twist, angles.shoulder), (0.01, 0.01));
	}

	#[test]
	fn the_twist_is_held_within_the_maximum_either_way() {
		let mut angles = TorsoTwist::default();
		for _ in 0..30 {
			angles = step_torso_twist(angles, -2.0, 0.26, TICK);
		}
		assert!((angles.twist + 0.26).abs() < 1e-6 && (angles.shoulder + 0.26).abs() < 1e-6);
	}

	#[test]
	fn standing_at_the_wanted_angle_has_no_twist() {
		let angles = step_torso_twist(TorsoTwist::default(), 0.0, 0.26, TICK);
		assert_eq!(angles, TorsoTwist::default());
	}

	#[test]
	fn the_step_follows_the_length_of_the_update() {
		let slow = step_torso_twist(TorsoTwist::default(), 1.0, 1.2, 1.0 / 30.0);
		let quick = step_torso_twist(TorsoTwist::default(), 1.0, 1.2, TICK);
		assert!((slow.twist / quick.twist - 2.0).abs() < 1e-4);
	}
}
