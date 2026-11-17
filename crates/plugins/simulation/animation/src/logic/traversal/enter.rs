//! What entering a traversal state sets (player-traversal TV31, TV16, TV34).
//!
//! The one who starts a traversal sets the outcome the climb will have before the action state machine sees the start event (TV6, TV12,
//! TF11); entering keeps it and says `success` when none was set.

use super::state_effects::{
	is_fence, is_get_up, is_knocked_down, is_ladder, is_ladder_down, is_rope, is_wall, is_window,
};
use super::variables::{
	GET_UP_QUICK, GET_UP_WALK, CLIMB_FENCE_FINISHED, CLIMB_FENCE_OUTCOME, CLIMB_FENCE_READY_TO_RUN, CLIMB_FENCE_STARTED,
	CLIMB_FENCE_STRUGGLE, CLIMB_LADDER_END, CLIMB_LADDER_LOOP, CLIMB_ROPE, CLIMB_WINDOW_END,
	CLIMB_WINDOW_FINISHED, CLIMB_WINDOW_GET_UP_BACK, CLIMB_WINDOW_GET_UP_FRONT,
	CLIMB_WINDOW_OUTCOME, CLIMB_WINDOW_STARTED, CLIMBING_FENCE, LADDER_DIRECTION, LADDER_MOVE_DOWN,
	ON_FLOOR, SUCCESS, VAULT_OVER_RUN, VAULT_OVER_SPRINT, turn_off,
};
use crate::ecs::components::animation_variables::AnimationVariables;
use pz_player::HeldKeys;

const RUNNING: &str = "isRunning";
const SPRINTING: &str = "isSprinting";
const LADDER_UP_DIRECTION: &str = "Up";
const LADDER_DOWN_DIRECTION: &str = "Down";

/// Sets the variables of the state the machine has entered; a state that is not a traversal state sets nothing.
pub fn enter_state(
	state: &str,
	held: HeldKeys,
	variables: &mut AnimationVariables,
) {
	if is_fence(state) {
		enter_fence(variables);
	} else if is_wall(state) {
		enter_wall(variables);
	} else if is_window(state) {
		enter_window(variables);
	} else if is_rope(state) {
		variables.set_flag(CLIMB_ROPE, true);
	} else if is_ladder(state) {
		enter_ladder(state, variables);
	} else if is_knocked_down(state) {
		// The character lies on the floor: the get-up after a heavy landing is chosen by it (TV26, TV28).
		variables.set_flag(ON_FLOOR, true);
	} else if is_get_up(state) {
		enter_get_up(held, variables);
	}
}

/// TV28: the get-up goes on walking when a movement key is held and quickly when the run is held, which chooses the scramble
/// clip that ends in the walk or in the run. The keys are the ones held now: a vault keeps the gait it had, not the keys.
fn enter_get_up(
	held: HeldKeys,
	variables: &mut AnimationVariables,
) {
	variables.set_flag(GET_UP_WALK, held.moving);
	variables.set_flag(GET_UP_QUICK, held.hurrying);
}

/// The outcome the starter set, or `success`.
fn keep_outcome(
	name: &str,
	variables: &mut AnimationVariables,
) {
	if variables.text(name).is_empty() {
		variables.set_text(name, SUCCESS);
	}
}

/// TV31: the climbing flag on, the start and finish flags off, the outcome, and the gait at the moment of entry decides which vault clip
/// plays: neither flag is set for the walk with the interact key, which plays the start and end clips.
fn enter_fence(variables: &mut AnimationVariables) {
	variables.set_flag(CLIMBING_FENCE, true);
	turn_off(&[CLIMB_FENCE_STARTED, CLIMB_FENCE_FINISHED, CLIMB_FENCE_STRUGGLE], variables);
	keep_outcome(CLIMB_FENCE_OUTCOME, variables);
	let (running, sprinting) = (variables.flag(RUNNING), variables.flag(SPRINTING));
	variables.set_flag(VAULT_OVER_RUN, running);
	variables.set_flag(VAULT_OVER_SPRINT, sprinting);
}

/// TV15: the wall climb uses the fence variables; whether it struggles was drawn by the starter and stays.
fn enter_wall(variables: &mut AnimationVariables) {
	turn_off(&[CLIMB_FENCE_STARTED, CLIMB_FENCE_FINISHED, CLIMB_FENCE_READY_TO_RUN], variables);
	keep_outcome(CLIMB_FENCE_OUTCOME, variables);
}

/// TV10, TV32: the start clip plays until it sets its flag.
fn enter_window(variables: &mut AnimationVariables) {
	turn_off(
		&[
			CLIMB_WINDOW_STARTED,
			CLIMB_WINDOW_END,
			CLIMB_WINDOW_FINISHED,
			CLIMB_WINDOW_GET_UP_BACK,
			CLIMB_WINDOW_GET_UP_FRONT,
		],
		variables,
	);
	keep_outcome(CLIMB_WINDOW_OUTCOME, variables);
}

/// TV16: a ladder climb begins with the get-on clip (the loop flag false) and the direction of its state.
fn enter_ladder(
	state: &str,
	variables: &mut AnimationVariables,
) {
	turn_off(&[CLIMB_LADDER_LOOP, CLIMB_LADDER_END, LADDER_MOVE_DOWN], variables);
	set_ladder_direction(state, variables);
}

/// The direction the ladder's state climbs: `Up` in `climbLadder`, `Down` in `climbLadderDown`.
pub fn set_ladder_direction(
	state: &str,
	variables: &mut AnimationVariables,
) {
	let direction = if is_ladder_down(state) {
		LADDER_DOWN_DIRECTION
	} else {
		LADDER_UP_DIRECTION
	};
	variables.set_text(LADDER_DIRECTION, direction);
}
