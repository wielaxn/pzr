//! Animation stage: the local player's locomotion becomes animation variables.

use pz_actors::LocalPlayer;
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::logic::movement::Movement;
use pz_actors::placement::Facing;
use pz_entities::{Res, Time};
use pz_player::logic::turning::shortest_turn;
use pz_player::{
	AdjustedVariables, Aiming, BodyTurn, ClipSpeed, Locomotion, SmoothStop, StrafeVariables,
};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::logic::aim_variables::apply_aim_variables;
use crate::logic::player_variables::{
	PlayerFacts, apply_player_variables, glides_to_a_stop, turn_around_plays,
	with_standing_aim_turning, without_turn_in_place,
};

/// The event the turn-around states wait for (`idle` and `movement` add `turning180` as a child on it).
const TURN_STARTED_EVENT: &str = "Turn180Started";

/// The momentum (`momentumScalar`) climbs to 1 in this many seconds while the player moves and falls to 0 in the second number while it
/// does not: the stock's debug variable rises 0.0303 an update (33 updates, every start of the `player_motion` core and `owner2` captures)
/// and falls 0.0667 an update (15 updates, `anim_turns`; the earlier trace of the rise there read 0.0333, 30 updates).
const MOMENTUM_RISE_SECONDS: f32 = 0.55;
const MOMENTUM_FALL_SECONDS: f32 = 0.25;

type PlayerParts<'a> = (
	&'a Locomotion,
	&'a AdjustedVariables,
	&'a Movement,
	&'a BodyTurn,
	&'a Facing,
	&'a Aiming,
	&'a StrafeVariables,
	Option<&'a ClipSpeed>,
	&'a Moodles,
	&'a mut AnimationVariables,
	&'a mut ReportedEvents,
	&'a LocalPlayer,
);

/// The body angle (radians, east 0, south a quarter turn) at which the turn-around began: the movement of the turn goes along it.
pub const TURN_HEADING_VARIABLE: &str = "turnHeading";

/// A target that jumps by more than this many degrees in one update while the body turns is a new turn (the keys flipped again).
const NEW_TURN_FROM_DEGREES: f32 = 90.0;

/// The heading the movement of a turn goes along: the body angle of the update before the turn began. While the body is not turning it
/// follows the body angle, so the update a turn begins in still finds the angle before it; a target that flips in the middle of a turn
/// takes the body angle of that moment.
fn keep_the_turn_heading(
	variables: &mut AnimationVariables,
	body_angle: f32,
	target_twist: f32,
	twist_before: f32,
) {
	let turning = variables.flag("isTurningAround") || variables.flag("isTurning");
	let flipped = (target_twist - twist_before + 540.0).rem_euclid(360.0) - 180.0;
	if !turning || (flipped.abs() > NEW_TURN_FROM_DEGREES && variables.flag("isTurningAround")) {
		variables.set_number(TURN_HEADING_VARIABLE, body_angle);
	}
}

/// The `momentumScalar` the turn nodes test: it climbs while the player moves and falls when it does not.
fn momentum(
	before: f32,
	moving: bool,
	seconds: f32,
) -> f32 {
	let step = if moving {
		seconds / MOMENTUM_RISE_SECONDS
	} else {
		-seconds / MOMENTUM_FALL_SECONDS
	};
	(before + step).clamp(0.0, 1.0)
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
		variables,
		events,
		_,
	) in players.iter()
	{
		let target_twist = shortest_turn(body.0.angle, facing.0).to_degrees() as f32;
		// The turn-around ends one update after the twist is within 45 degrees: the stock's flag follows the twist of the update before
		// (`reversal_walk_da`: 47.1 and 39.3 degrees still turning, 31.9 not).
		let was_turning_around = variables.flag("isTurningAround");
		let twist_before = variables.number("targetTwist");
		let turning_around = turn_around_plays(
			was_turning_around,
			body.0.is_turning_with_clip(),
			target_twist,
			twist_before,
		);
		let turn_began = apply_player_variables(
			variables,
			&PlayerFacts {
				gait: locomotion.gait,
				sneaking: locomotion.sneaking,
				walk_variable: adjusted.0.walk,
				run_variable: adjusted.0.run,
				walk_injury: movement.variables.walk_injury,
				turning_around,
				target_twist,
				momentum: momentum(
					variables.number("momentumScalar"),
					locomotion.gait.is_some(),
					seconds,
				),
			},
		);
		// pzr:ext Q310 a player that has let go of every key and still moves fast does not start the turn-in-place clip; the sprint or run fades out as it does for a straight body
		let speed =
			clip_speed.and_then(|clip| clip.0).map_or(0.0, |(side, forward)| side.hypot(forward));
		if smooth_stop.0 && glides_to_a_stop(locomotion.gait.is_none(), speed, turning_around) {
			without_turn_in_place(variables);
		}
		if aiming.0 && locomotion.gait.is_none() {
			with_standing_aim_turning(variables, body.0.is_turning_to_aim(), turning_around);
		}
		keep_the_turn_heading(variables, body.0.angle as f32, target_twist, twist_before);
		apply_aim_variables(variables, aiming.0, strafe, moodles.level(MoodleType::Endurance));
		if turn_began {
			events.report(TURN_STARTED_EVENT);
		}
	}
}
