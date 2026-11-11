//! Animation stage: the clips' movement is handed to the local player, whose step reads it when the speed source is the clips.

use pz_actors::LocalPlayer;
use pz_entities::Query;
use pz_player::{ClipSpeed, ClipTurn, ClipTurnTravel, TurnTravel};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::root_motion::RootMotion;
use crate::ecs::systems::player_animation_variables::TURN_HEADING_VARIABLE;

type Parts<'a> = (
	&'a RootMotion,
	&'a AnimationVariables,
	&'a mut ClipSpeed,
	&'a mut ClipTurnTravel,
	&'a mut ClipTurn,
	&'a LocalPlayer,
);

pub fn publish_clip_speed(mut players: Query<Parts<'_>>) {
	for (motion, variables, speed, turn_travel, turn, _) in players.iter() {
		turn.0 = (motion.seconds > 0.0)
			.then(|| (f64::from(motion.rotation), f64::from(motion.rotation_weight)));
		speed.0 = (motion.seconds > 0.0).then(|| {
			let [side, forward] = capped_step(motion.local, motion.seconds);
			(
				f64::from(side) / f64::from(motion.seconds),
				f64::from(forward) / f64::from(motion.seconds),
			)
		});
		turn_travel.0 = turn_part(motion, variables);
	}
}

/// The movement of a clip that turns the body goes along a line of its own, not along the angle the body has turned to (the other clips'
/// movement goes along the body angle, as the walk that rises again after the turn does): the heading the body had when the turn-around
/// began, leaned by `turn_lean` (the stock's world movement stays on that line through the whole turn-around: `reversal_run_ad`,
/// `reversal_walk_da`). The player's step puts this part on its line in place of the body angle.
fn turn_part(
	motion: &RootMotion,
	variables: &AnimationVariables,
) -> Option<TurnTravel> {
	if motion.seconds <= 0.0
		|| motion.turning == [0.0, 0.0]
		|| variables.get(TURN_HEADING_VARIABLE).is_none()
	{
		return None;
	}
	let [side, forward] = capped_step(motion.turning, motion.seconds);
	let per_second = f64::from(motion.seconds);
	Some(TurnTravel {
		speed: (f64::from(side) / per_second, f64::from(forward) / per_second),
		heading: f64::from(variables.number(TURN_HEADING_VARIABLE) + motion.turn_lean),
	})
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
