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
/// degrees, PL-T3) and goes on until the body is within 45 degrees of the facing, a longer time than the clip of the body angle runs.
pub fn turn_around_plays(
	was_playing: bool,
	body_clip_plays: bool,
	twist_degrees: f32,
) -> bool {
	if was_playing {
		twist_degrees.abs() > TURN_AROUND_ENDS_UNDER_DEGREES
	} else {
		body_clip_plays && twist_degrees.abs() > TURN_AROUND_STARTS_OVER_DEGREES
	}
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
	// PL-T3: a turn counts as turning when the body is more than a degree off the facing, as a 90-degree turn above 65 degrees (and not a
	// turn-around), whether or not the body angle's own clip plays.
	let off = facts.target_twist.abs();
	variables.set_flag("isTurning", facts.turning_around || off > TURNING_FROM_DEGREES);
	variables.set_flag("isTurning90", !facts.turning_around && off > TURNING_90_FROM_DEGREES);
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
	fn a_turn_around_goes_on_until_the_body_is_within_45_degrees() {
		assert!(turn_around_plays(false, true, 170.0));
		assert!(
			!turn_around_plays(false, true, 60.0),
			"the clip still turning after the end does not begin another"
		);
		assert!(!turn_around_plays(false, false, 170.0));
		assert!(turn_around_plays(true, false, 60.0));
		assert!(!turn_around_plays(true, false, -44.0));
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
