//! Animation stage: the clips' movement is handed to the local player, whose step reads it when the speed source is the clips.

use pz_actors::LocalPlayer;
use pz_entities::Query;
use pz_player::{BodyTurn, ClipSpeed, ClipTravelAngle, ClipTurn};

use crate::ecs::components::root_motion::RootMotion;

type Parts<'a> = (
	&'a RootMotion,
	&'a BodyTurn,
	&'a mut ClipSpeed,
	&'a mut ClipTravelAngle,
	&'a mut ClipTurn,
	&'a LocalPlayer,
);

/// The movement of the update goes to the player with the body angle of this update: the player moves by it one update later (AC16a, AC16b).
pub fn publish_clip_speed(mut players: Query<Parts<'_>>) {
	for (motion, body, speed, travel_angle, turn, _) in players.iter() {
		turn.0 = (motion.seconds > 0.0)
			.then(|| (f64::from(motion.rotation), f64::from(motion.rotation_weight)));
		speed.0 = (motion.seconds > 0.0).then(|| {
			let [side, forward] = capped_step(motion.local, motion.seconds);
			(
				f64::from(side) / f64::from(motion.seconds),
				f64::from(forward) / f64::from(motion.seconds),
			)
		});
		travel_angle.0 = Some(body.0.angle);
	}
}

/// The fastest steady gait (the sprint, 6.35 tiles a second) times 1.5, in tiles an update at 60 updates a second, and 0.01: no clip moves
/// the player further in one update. A step beyond it is a fault of the clips (a restart that releases travel at once); it is scaled back
/// to the cap so that it cannot jump a wall's edge test, and logged in debug builds.
pub const MAX_STEP_TILES: f32 = 6.35 * 1.5 / 60.0 + 0.01;

/// The cap for an update of `seconds` (the 1/60 s of the cap scales with the update).
fn cap_for(seconds: f32) -> f32 {
	MAX_STEP_TILES * (seconds * 60.0).max(1.0)
}

fn capped_step(
	[side, forward]: [f32; 2],
	seconds: f32,
) -> [f32; 2] {
	let (length, cap) = (side.hypot(forward), cap_for(seconds));
	if length <= cap {
		return [side, forward];
	}
	debug_assert!(false, "a clip step of {length} tiles in one update");
	let scale = cap / length;
	[side * scale, forward * scale]
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_step_within_the_cap_passes_and_a_larger_one_is_scaled_back() {
		assert_eq!(capped_step([0.01, 0.1], 1.0 / 60.0), [0.01, 0.1]);
	}

	#[test]
	#[cfg(not(debug_assertions))]
	fn a_huge_step_is_scaled_to_the_cap() {
		let [side, forward] = capped_step([3.0, 4.0], 1.0 / 60.0);
		assert!((side.hypot(forward) - MAX_STEP_TILES).abs() < 1e-6);
		assert!(side > 0.0 && forward > side);
	}
}
