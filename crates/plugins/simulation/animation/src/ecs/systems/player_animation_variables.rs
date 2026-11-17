//! Animation stage: the local player's locomotion becomes animation variables.

use pz_actors::LocalPlayer;
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::logic::movement::Movement;
use pz_actors::placement::Facing;
use pz_entities::{Res, Time};
use pz_player::logic::shortest_angle::closest;
use pz_player::{
	AdjustedVariables, Aiming, BodyTurn, ClipSpeed, Locomotion, SmoothStop, StrafeVariables,
};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::ecs::systems::hold_body_without_nodes::plays_nothing;
use crate::logic::aim_variables::apply_aim_variables;
use crate::logic::player_variables::{
	PlayerFacts, apply_player_variables, glides_to_a_stop, with_standing_aim_turning,
	without_turn_flags, without_turn_in_place,
};
use crate::logic::turn_flags::{TURNING_OVER_DEGREES, TurnAround, TurnAroundChange, degrees_of};

/// The event the turn-around states wait for (`idle` and `movement` add `turning180` as a child on it).
const TURN_STARTED_EVENT: &str = "Turn180Started";

/// The event that ends the turn-around states when the direction has moved away from the one the turn-around began at (AS25, AS26).
const TURN_TARGET_CHANGED_EVENT: &str = "Turn180TargetChanged";

/// The momentum (`momentumScalar`) climbs to 1 in this many seconds while the player moves and falls to 0 in the second number while it
/// does not: the stock's debug variable rises 0.0303 an update (33 updates, every start of the `player_motion` core and `owner2` captures)
/// and falls 0.0667 an update (15 updates, `anim_turns`; the earlier trace of the rise there read 0.0333, 30 updates).
const MOMENTUM_RISE_SECONDS: f32 = 0.55;
const MOMENTUM_FALL_SECONDS: f32 = 0.25;

/// The body angle in radians (single precision) at the end of the update before, which the twist is measured from (AS25, AS25a).
/// A movement key is held, as the key state says, also in a state that keeps the gait it had (the get-up leaves for the walk or the run on it).
const PRESSED_MOVEMENT_VARIABLE: &str = "pressedMovement";

const BODY_ANGLE_VARIABLE: &str = "bodyAngle";

/// The direction in degrees the turn-around began at (AS25).
const TURN_START_DIRECTION_VARIABLE: &str = "turnStartDirection";

type PlayerParts<'a> = (
	&'a Locomotion,
	&'a AdjustedVariables,
	&'a Movement,
	&'a mut BodyTurn,
	&'a Facing,
	&'a Aiming,
	&'a StrafeVariables,
	Option<&'a ClipSpeed>,
	&'a Moodles,
	&'a Animator,
	&'a mut AnimationVariables,
	&'a mut ReportedEvents,
	&'a LocalPlayer,
);

/// How long the player has been moving, in seconds of the rise time (an internal variable): the momentum climbs by the update's seconds while
/// the player moves and falls the faster by the ratio of the two times while it does not. The scalar is this over the rise time, so it is
/// exactly 1 once the rise time has passed (the stock's reads 1.0 at the 33rd update of a start, where adding a step of 1/33 each update
/// stays 0.0000005 under).
const MOMENTUM_SECONDS_VARIABLE: &str = "momentumSeconds";

fn momentum_seconds(
	before: f32,
	moving: bool,
	seconds: f32,
) -> f32 {
	let step = if moving {
		seconds
	} else {
		-seconds * MOMENTUM_RISE_SECONDS / MOMENTUM_FALL_SECONDS
	};
	(before + step).clamp(0.0, MOMENTUM_RISE_SECONDS)
}

/// The turn-around flag of this update and the twist in degrees that the flags and the turn nodes see, from the body angle at the end of
/// the update before and the angle the keys turn the body to (AS25, AS25a). The twist is the shortest angle between the two, taken in
/// radians; it is the value the body step leaves while the direction does not change and the new one when it does, which is the same
/// computation.
fn turn_around_of_this_update(
	variables: &AnimationVariables,
	body_angle: f64,
	facing: f64,
) -> (TurnAround, TurnAroundChange, f32) {
	let wanted = facing as f32;
	let body_before = if variables.is_set(BODY_ANGLE_VARIABLE) {
		variables.number(BODY_ANGLE_VARIABLE)
	} else {
		body_angle as f32
	};
	let twist = degrees_of(closest(body_before, wanted));
	let direction = degrees_of(wanted);
	let before = TurnAround {
		up: variables.flag("isTurningAround"),
		start_direction: variables.number(TURN_START_DIRECTION_VARIABLE),
	};
	let turning = twist.abs() > TURNING_OVER_DEGREES;
	let (now, change) = before.next(turning, twist, direction);
	(now, change, twist)
}

pub fn player_animation_variables(
	time: Res<Time>,
	smooth_stop: Res<SmoothStop>,
	mut players: pz_entities::Query<PlayerParts<'_>>,
) {
	let seconds = time.delta() as f32;
	for (
		locomotion,
		adjusted,
		movement,
		body,
		facing,
		aiming,
		strafe,
		clip_speed,
		moodles,
		animator,
		variables,
		events,
		_,
	) in players.iter()
	{
		let (turn_around, change, twist) =
			turn_around_of_this_update(variables, body.0.angle, facing.0);
		let moving_seconds = momentum_seconds(
			variables.number(MOMENTUM_SECONDS_VARIABLE),
			locomotion.gait.is_some(),
			seconds,
		);
		variables.set_number(MOMENTUM_SECONDS_VARIABLE, moving_seconds);
		let nothing_played_last_update = plays_nothing(animator);
		let turning_around = turn_around.up;
		let turn_began = apply_player_variables(
			variables,
			&PlayerFacts {
				gait: locomotion.gait,
				sneaking: locomotion.sneaking,
				walk_variable: adjusted.0.walk,
				run_variable: adjusted.0.run,
				walk_injury: movement.variables.walk_injury,
				turning_around,
				target_twist: twist,
				momentum: moving_seconds / MOMENTUM_RISE_SECONDS,
			},
		);
		variables.set_number(TURN_START_DIRECTION_VARIABLE, turn_around.start_direction);
		variables.set_flag(PRESSED_MOVEMENT_VARIABLE, locomotion.held.moving);
		// LM2: the update after one in which nothing played has no turn flags and no body turn (QUESTIONS `anim.state.nonode.reset.001`)
		if nothing_played_last_update {
			without_turn_flags(variables);
			body.0.take_back_last_step();
		}
		variables.set_number(BODY_ANGLE_VARIABLE, body.0.angle as f32);
		// pzr:ext Q310 a player that has let go of every key and still moves fast does not start the turn-in-place clip; the sprint or run fades out as it does for a straight body
		let speed =
			clip_speed.and_then(|clip| clip.0).map_or(0.0, |(side, forward)| side.hypot(forward));
		if smooth_stop.0 && glides_to_a_stop(locomotion.gait.is_none(), speed, turning_around) {
			without_turn_in_place(variables);
		}
		if aiming.0 && locomotion.gait.is_none() {
			with_standing_aim_turning(variables, body.0.is_turning_to_aim(), turning_around);
		}
		apply_aim_variables(variables, aiming.0, strafe, moodles.level(MoodleType::Endurance));
		if turn_began && !nothing_played_last_update {
			events.report(TURN_STARTED_EVENT);
		}
		if change == TurnAroundChange::TargetChanged && !nothing_played_last_update {
			events.report(TURN_TARGET_CHANGED_EVENT);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SECONDS: f32 = 1.0 / 60.0;

	#[test]
	fn the_momentum_is_exactly_one_after_its_rise_time_and_falls_by_the_ratio_of_the_times() {
		let mut seconds = 0.0;
		let mut updates = 0;
		while seconds / MOMENTUM_RISE_SECONDS < 1.0 {
			seconds = momentum_seconds(seconds, true, SECONDS);
			updates += 1;
		}
		assert_eq!(updates, 33, "0.55 s at 60 updates a second");
		assert_eq!(seconds / MOMENTUM_RISE_SECONDS, 1.0);
		let fallen = momentum_seconds(seconds, false, SECONDS) / MOMENTUM_RISE_SECONDS;
		assert!((fallen - (1.0 - SECONDS / MOMENTUM_FALL_SECONDS)).abs() < 1e-6, "{fallen}");
		assert_eq!(momentum_seconds(0.0, false, SECONDS), 0.0, "it never goes below 0");
	}
}
