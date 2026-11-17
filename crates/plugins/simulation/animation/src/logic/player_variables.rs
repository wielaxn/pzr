//! The animation variables a local player's locomotion sets each update (player-locomotion PL-G, PL-T3; the stock player's variable
//! listing in the trace `anim_loco2`).

use pz_player::Gait;

use super::traversal::variables::publish_traversal_variables;
use super::turn_flags::{TURNING_90_OVER_DEGREES, TURNING_OVER_DEGREES};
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
	/// The turn-around flag of this update (animation-state AS25, `logic::turn_flags`).
	pub turning_around: bool,
	/// The twist (animation-state AS25): the angle from the body at the end of the update before to the direction the keys give now, in
	/// degrees, positive towards south (the way the angle grows). The turn flags test its size and the nodes of the turn clips its sign.
	pub target_twist: f32,
	/// The `momentumScalar`: 0 to 1, up while the player moves and down while it does not (the stock's: +1/30 and -1/15 an update). The
	/// turn clips of a start (below 1) and of a steady walk or run (above 0.999) are told apart by it.
	pub momentum: f32,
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

/// LM2: the three turn flags are off. The update after one in which no node played has them off whatever the twist is (the stock's rows:
/// all 56 such updates read 000 with a twist of 40 to 143 degrees); the next update works them out again.
pub fn without_turn_flags(variables: &mut AnimationVariables) {
	for flag in ["isTurning", "isTurning90", "isTurningAround"] {
		variables.set_flag(flag, false);
	}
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
	// the knock-down nodes that react to a hit read it: the player's own is the text `false` (measured: with a movement key held the fall's knock-down
	// plays the walking reaction clip and lasts 46 updates, with none the fall clip's 81)
	variables.set_text("fromBehind", "false");
	publish_traversal_variables(&mut variables);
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
/// Returns whether a turn-around began in this update (the event `Turn180Started` is reported for it).
pub fn apply_player_variables(
	variables: &mut AnimationVariables,
	facts: &PlayerFacts,
) -> bool {
	let turn_began = facts.turning_around && !variables.flag("isTurningAround");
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
	// AS25 (a), (b): a turn counts as turning when the twist is more than a degree. It is a 90-degree turn when it began more than 65
	// degrees off, or is a turn-around, and stays one until it is over: the stock's flag was still up at 25 and 3 degrees of a turn that
	// began at 130 (`rest_walk_n`) and at 0.0 of a sprint's (`rest_sprint_n`), which keeps the idle node out until the body has turned
	// all the way round.
	let off = facts.target_twist.abs();
	let turning = facts.turning_around || off > TURNING_OVER_DEGREES;
	let ninety = turning
		&& (facts.turning_around || variables.flag("isTurning90") || off > TURNING_90_OVER_DEGREES);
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
	fn a_player_glides_while_every_key_is_up_and_it_still_moves_fast_without_a_turn_around() {
		assert!(glides_to_a_stop(true, 4.0, false));
		assert!(!glides_to_a_stop(false, 4.0, false), "a key is down");
		assert!(!glides_to_a_stop(true, 0.5, false), "standing for all that is seen");
		assert!(!glides_to_a_stop(true, 4.0, true), "a turn-around is left to the stock's clips");
	}

	#[test]
	fn the_turn_flags_can_be_put_down_whatever_the_twist_is() {
		let mut variables = player_defaults();
		let mut turning = facts(Some(Gait::Sprint));
		turning.target_twist = 120.0;
		turning.turning_around = true;
		apply_player_variables(&mut variables, &turning);
		assert!(
			variables.flag("isTurning")
				&& variables.flag("isTurning90")
				&& variables.flag("isTurningAround")
		);
		without_turn_flags(&mut variables);
		assert!(
			!variables.flag("isTurning")
				&& !variables.flag("isTurning90")
				&& !variables.flag("isTurningAround")
		);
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
