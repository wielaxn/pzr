//! The animation variables a local player's locomotion sets each update (player-locomotion PL-G, PL-T3; the stock player's variable
//! listing in the trace `anim_loco2`).

use pz_player::Gait;

use crate::ecs::components::animation_variables::AnimationVariables;

/// The speed variable of the idle node's blend field at rest (the stock player's `IdleSpeed`).
const IDLE_SPEED: f32 = 0.01;

/// What the player's movement tells the animation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerFacts {
	pub gait: Option<Gait>,
	pub sneaking: bool,
	/// The body's walk and run variables after the surroundings (`AdjustedVariables`).
	pub walk_variable: f32,
	pub run_variable: f32,
	/// The signed walk injury variable.
	pub walk_injury: f32,
	/// A turning clip plays: the body angle is more than 110 degrees off the facing (PL-T3). Only the turn-around is built.
	pub turning_around: bool,
	/// The angle from the body to the facing the keys ask for, in degrees, positive towards south (the way the angle grows): which way
	/// the turn clip turns (the nodes test its sign).
	pub target_twist: f32,
	/// The `momentumScalar`: 0 to 1, up while the player moves and down while it does not (the stock's: +1/30 and -1/15 an update). The
	/// turn clips of a start (below 1) and of a steady walk or run (above 0.999) are told apart by it.
	pub momentum: f32,
}

/// Player-locomotion PL-T3: the body is turning when it is more than this many degrees off the facing, and turns by a 90-degree clip above
/// the second number.
pub const TURNING_FROM_DEGREES: f32 = 1.0;
pub const TURNING_90_FROM_DEGREES: f32 = 65.0;

/// Player-locomotion PL-T3: a turn-around begins only when the body is more than this many degrees off the facing (the body's clip goes
/// on turning after the turn-around has ended, which must not begin another).
pub const TURN_AROUND_STARTS_OVER_DEGREES: f32 = 110.0;

/// Player-locomotion PL-T3: a turn-around plays until the body is within this many degrees of the facing.
pub const TURN_AROUND_ENDS_UNDER_DEGREES: f32 = 45.0;

/// Whether the turn-around (the "turning 180" sub-state) plays now: it begins with the turning clip of the body (a turn of more than 110
/// degrees, PL-T3) and goes on until the body is within 45 degrees of the facing, a longer time than the clip of the body angle runs. It
/// also ends the moment the target goes round to the other side of the body (the sign of the twist changes): the stock's flag fell in that
/// update and a new one began only if the twist was past 110 degrees again in the next (`mash_walk_1`, the keys D, W, S pressed one
/// update each: the flag was true on D, false on W and S, true on D again; a plain 45 degree end kept it true through all of them).
/// `twist_before` is the twist of the update before (the stock's flag follows it).
pub fn turn_around_plays(
	was_playing: bool,
	body_clip_plays: bool,
	twist_degrees: f32,
	twist_before: f32,
) -> bool {
	if was_playing {
		twist_before.abs() > TURN_AROUND_ENDS_UNDER_DEGREES
			&& !target_went_round(twist_degrees, twist_before)
	} else {
		body_clip_plays && twist_degrees.abs() > TURN_AROUND_STARTS_OVER_DEGREES
	}
}

/// Q310: a player that has let go of every key still moves faster than this, in tiles a second, while it glides to a stop. The number is
/// our own: a bit under half of a walk, below which a player is standing for all that is seen and may turn on the spot.
pub const GLIDE_ABOVE_TILES_PER_SECOND: f64 = 1.0;

/// Q310: whether the player glides to a stop now: every key is up, it still moves faster than [`GLIDE_ABOVE_TILES_PER_SECOND`] and it is
/// not in a turn-around (which the stock plays for a body more than 110 degrees off and which is not touched).
pub fn glides_to_a_stop(
	keys_up: bool,
	speed: f64,
	turning_around: bool,
) -> bool {
	keys_up && !turning_around && speed > GLIDE_ABOVE_TILES_PER_SECOND
}

/// Q310: the turn-in-place flags of a gliding player are off: the idle state's turn clips (whose movement would take the budget from the
/// sprint or run that is fading out) do not start, and the body turns by the steady step.
pub fn without_turn_in_place(variables: &mut AnimationVariables) {
	variables.set_flag("isTurning", false);
	variables.set_flag("isTurning90", false);
}

/// PH3: the speed scale of the sneaking walk node (`sneakLimpSpeedScale`) of a player that walks sneaking with a leg injury of more than
/// 0.1 either way: a constant, whatever the size of the injury (measured: injury 0.215 and a fractured lower leg both read 0.6).
const SNEAK_LIMP_SCALE: f32 = 0.6;
const SNEAK_LIMP_INJURY_OVER: f32 = 0.1;
pub const SNEAK_LIMP_VARIABLE: &str = "sneakLimpSpeedScale";

/// PH3: 0.6 while the player walks sneaking with a leg injury over 0.1 in size, 1 in every other case (sneaking and running, no injury, not
/// sneaking).
fn sneak_limp_scale(facts: &PlayerFacts) -> f32 {
	let limping = facts.walk_injury.abs() > SNEAK_LIMP_INJURY_OVER;
	if facts.sneaking && facts.gait == Some(Gait::Walk) && limping {
		SNEAK_LIMP_SCALE
	} else {
		1.0
	}
}

/// A twist that changes sign by more than this many degrees in one update is the target going round to the other side of the body; a body
/// that sits on a turn of exactly half a turn shows -179.9 and then +179.9 for the same side.
const TARGET_MOVED_ROUND_DEGREES: f32 = 20.0;

/// Whether the twist went to the other side of the body in the last update (its sign changed and it moved a real angle, the short way).
fn target_went_round(
	twist_degrees: f32,
	twist_before: f32,
) -> bool {
	let moved = ((twist_degrees - twist_before + 540.0).rem_euclid(360.0) - 180.0).abs();
	twist_degrees.signum() != twist_before.signum() && moved > TARGET_MOVED_ROUND_DEGREES
}

/// The variables a freshly made player starts with: the ones the locomotion nodes and transitions read, at the stock values.
pub fn player_defaults() -> AnimationVariables {
	let mut variables = AnimationVariables::default();
	variables.set_number("IdleSpeed", IDLE_SPEED);
	variables.set_number("WalkSpeed", 0.8);
	variables.set_number("WalkInjury", 0.0);
	variables.set_number("RunSpeed", 0.65);
	for flag in [
		"input(run)",
		"isMoving",
		"isRunning",
		"isSprinting",
		"isStrafing",
		"isTurning",
		"isTurningAround",
		"isTurning90",
		"aim",
		"Sneaking",
	] {
		variables.set_flag(flag, false);
	}
	variables
}

/// AIM-F5a: a player that stands and aims counts as turning only while its body turns to the aim (a body less than about 13 degrees off the
/// aim does not turn); the turn clips of the aim play for it and for no other turn.
pub fn with_standing_aim_turning(
	variables: &mut AnimationVariables,
	body_turns_to_aim: bool,
	turning_around: bool,
) {
	variables.set_flag("isTurning", turning_around || body_turns_to_aim);
}

/// Sets the movement variables from the player's facts. `WalkSpeed` is the walk variable while walking or standing and the run variable
/// while running or sprinting (the trace shows 0.8, then 0.65 in the run and the sprint); running and sprinting exclude each other.
///
/// A sprint that starts from rest shows as a run for its first update, then as a sprint: in the stock trace `anim_loco2` the sprint start passes
/// through the run state for one update (the idle-to-run clip begun, the run node held) before the sprint node rises over 0.5 s. The rule is
/// read from that one trace and is unconfirmed (QUESTIONS anim.state.sprintstart.001).
///
/// Returns whether a turn-around began in this update (the event `Turn180Started` is reported for it).
pub fn apply_player_variables(
	variables: &mut AnimationVariables,
	facts: &PlayerFacts,
) -> bool {
	let turn_began = facts.turning_around && !variables.flag("isTurningAround");
	let from_rest = !variables.flag("isMoving");
	let gait = if facts.gait == Some(Gait::Sprint) && from_rest {
		Some(Gait::Run)
	} else {
		facts.gait
	};
	let facts = &PlayerFacts {
		gait,
		..*facts
	};
	let running_gait = matches!(facts.gait, Some(Gait::Run | Gait::Sprint));
	variables.set_flag("isMoving", facts.gait.is_some());
	variables.set_flag("isRunning", facts.gait == Some(Gait::Run));
	variables.set_flag("isSprinting", facts.gait == Some(Gait::Sprint));
	// pzr:dev D096 the variable `input(run)` that ends the run state is set from the gait (running or sprinting); the key itself is not read
	variables.set_flag("input(run)", running_gait);
	variables.set_flag("Sneaking", facts.sneaking);
	variables.set_number(
		"WalkSpeed",
		if running_gait {
			facts.run_variable
		} else {
			facts.walk_variable
		},
	);
	variables.set_number("RunSpeed", facts.run_variable);
	variables.set_number("WalkInjury", facts.walk_injury);
	variables.set_number(SNEAK_LIMP_VARIABLE, sneak_limp_scale(facts));
	// PL-T3: a turn counts as turning when the body is more than a degree off the facing, whether or not the body angle's own clip plays.
	// It is a 90-degree turn when it began more than 65 degrees off, or is a turn-around, and stays one until it is over: the stock's flag
	// was still up at 25 and 3 degrees of a turn that began at 130 (`rest_walk_n`) and at 0.0 of a sprint's (`rest_sprint_n`), which keeps
	// the idle node out until the body has turned all the way round.
	let off = facts.target_twist.abs();
	let turning = facts.turning_around || off > TURNING_FROM_DEGREES;
	let ninety = turning
		&& (facts.turning_around || variables.flag("isTurning90") || off > TURNING_90_FROM_DEGREES);
	variables.set_flag("isTurning", turning);
	variables.set_flag("isTurning90", ninety);
	variables.set_flag("isTurningAround", facts.turning_around);
	variables.set_number("targetTwist", facts.target_twist);
	variables.set_number("momentumScalar", facts.momentum);
	turn_began
}

#[cfg(test)]
mod tests {
	use super::*;

	fn facts(gait: Option<Gait>) -> PlayerFacts {
		PlayerFacts {
			gait,
			sneaking: false,
			walk_variable: 0.8,
			run_variable: 0.65,
			walk_injury: 0.0,
			turning_around: false,
			target_twist: 0.0,
			momentum: 1.0,
		}
	}

	#[test]
	fn a_walk_while_sneaking_with_a_leg_injury_plays_at_six_tenths() {
		let scale = |gait, sneaking, injury: f32| {
			let mut variables = player_defaults();
			let facts = PlayerFacts {
				sneaking,
				walk_injury: injury,
				..facts(gait)
			};
			apply_player_variables(&mut variables, &facts);
			variables.number(SNEAK_LIMP_VARIABLE)
		};
		assert_eq!(scale(Some(Gait::Walk), true, 0.215), 0.6);
		assert_eq!(scale(Some(Gait::Walk), true, 1.0), 0.6);
		assert_eq!(scale(Some(Gait::Walk), true, -0.5), 0.6);
		assert_eq!(scale(Some(Gait::Walk), true, 0.0), 1.0);
		assert_eq!(scale(Some(Gait::Walk), true, 0.05), 1.0);
		assert_eq!(scale(Some(Gait::Run), true, -0.248), 1.0, "a sneak-run with a wound");
		assert_eq!(scale(Some(Gait::Walk), false, 0.215), 1.0);
	}

	#[test]
	fn a_turn_around_goes_on_until_the_body_is_within_45_degrees() {
		assert!(turn_around_plays(false, true, 170.0, 170.0));
		assert!(
			!turn_around_plays(false, true, 60.0, 60.0),
			"the clip still turning after the end does not begin another"
		);
		assert!(!turn_around_plays(false, false, 170.0, 170.0));
		assert!(turn_around_plays(true, false, 60.0, 62.0));
		assert!(!turn_around_plays(true, false, -44.0, -44.0));
	}

	#[test]
	fn a_turn_around_ends_when_the_target_goes_round_to_the_other_side() {
		assert!(!turn_around_plays(true, true, 113.0, -162.0), "the twist went from -162 to +113");
		assert!(turn_around_plays(true, true, -147.0, -140.0), "the same side goes on");
		assert!(
			turn_around_plays(true, true, 179.9, -179.9),
			"half a turn is the same side either way"
		);
	}

	#[test]
	fn a_player_glides_while_every_key_is_up_and_it_still_moves_fast_without_a_turn_around() {
		assert!(glides_to_a_stop(true, 4.0, false));
		assert!(!glides_to_a_stop(false, 4.0, false), "a key is down");
		assert!(!glides_to_a_stop(true, 0.5, false), "standing for all that is seen");
		assert!(!glides_to_a_stop(true, 4.0, true), "a turn-around is left to the stock's clips");
	}

	#[test]
	fn a_gliding_player_has_no_turn_in_place_flags() {
		let mut variables = player_defaults();
		let mut turning = facts(None);
		turning.target_twist = 40.0;
		apply_player_variables(&mut variables, &turning);
		assert!(variables.flag("isTurning"));
		without_turn_in_place(&mut variables);
		assert!(!variables.flag("isTurning") && !variables.flag("isTurning90"));
	}

	#[test]
	fn walk_speed_is_the_variable_of_the_gait_in_use() {
		let mut variables = player_defaults();
		apply_player_variables(&mut variables, &facts(Some(Gait::Walk)));
		assert_eq!(variables.number("walkspeed"), 0.8);
		assert!(variables.flag("isMoving") && !variables.flag("isRunning"));
		apply_player_variables(&mut variables, &facts(Some(Gait::Run)));
		assert_eq!(variables.number("walkspeed"), 0.65);
		assert!(variables.flag("isRunning") && !variables.flag("isSprinting"));
		apply_player_variables(&mut variables, &facts(None));
		assert!(!variables.flag("isMoving"));
		assert_eq!(variables.number("idlespeed"), IDLE_SPEED);
	}
}
