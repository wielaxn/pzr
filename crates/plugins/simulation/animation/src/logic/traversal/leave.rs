//! What leaving a traversal state clears (player-traversal TV31).

use super::state_effects::{
	is_collide, is_falling, is_fence, is_get_up, is_knocked_down, is_ladder, is_rope, is_wall,
	is_window,
};
use super::variables::{
	CAN_CLIMB_DOWN_ROPE, CLIMB_FENCE_FINISHED, CLIMB_FENCE_OUTCOME, CLIMB_FENCE_READY_TO_RUN,
	CLIMB_FENCE_STARTED, CLIMB_FENCE_STRUGGLE, CLIMB_LADDER_END, CLIMB_LADDER_LOOP, CLIMB_ROPE,
	CLIMB_WINDOW_END, CLIMB_WINDOW_FINISHED, CLIMB_WINDOW_GET_UP_BACK, CLIMB_WINDOW_GET_UP_FRONT,
	CLIMB_WINDOW_OUTCOME, CLIMB_WINDOW_STARTED, CLIMBING_FENCE, COLLIDE_TYPE, KNOCKED_DOWN,
	BUMP_DONE, FALL_ON_FRONT, GET_UP_QUICK, GET_UP_WALK, LADDER_DIRECTION, LADDER_MOVE_DOWN, ON_FLOOR,
	VAULT_OVER_RUN, VAULT_OVER_SPRINT, empty,
	turn_off, turn_on,
};
use crate::ecs::components::animation_variables::AnimationVariables;

/// Clears the variables of the state the machine has left; a state that is not a traversal state clears nothing.
pub fn leave_state(
	state: &str,
	variables: &mut AnimationVariables,
) {
	if is_fence(state) {
		turn_off(
			&[
				CLIMBING_FENCE,
				CLIMB_FENCE_STARTED,
				CLIMB_FENCE_FINISHED,
				CLIMB_FENCE_STRUGGLE,
				CLIMB_FENCE_READY_TO_RUN,
				VAULT_OVER_RUN,
				VAULT_OVER_SPRINT,
			],
			variables,
		);
		empty(&[CLIMB_FENCE_OUTCOME], variables);
	} else if is_wall(state) {
		turn_off(
			&[
				CLIMB_FENCE_STARTED,
				CLIMB_FENCE_FINISHED,
				CLIMB_FENCE_STRUGGLE,
				CLIMB_FENCE_READY_TO_RUN,
			],
			variables,
		);
		empty(&[CLIMB_FENCE_OUTCOME], variables);
	} else if is_window(state) {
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
		empty(&[CLIMB_WINDOW_OUTCOME], variables);
	} else if is_rope(state) {
		turn_off(&[CLIMB_ROPE, CAN_CLIMB_DOWN_ROPE], variables);
	} else if is_ladder(state) {
		turn_off(&[CLIMB_LADDER_LOOP, CLIMB_LADDER_END, LADDER_MOVE_DOWN], variables);
		empty(&[LADDER_DIRECTION], variables);
	} else if is_collide(state) {
		// The hit is over: the next one sets its own type (TF16).
		empty(&[COLLIDE_TYPE], variables);
	} else if is_falling(state) {
		// pzr:dev D471 leaving the falling state puts the knocked-down flag away, so a severe landing (whose clip sets it at its end) ends standing, as the stock's capture shows for 87 updates; whether the stock knocks the character down a moment later is not measured
		turn_off(&[KNOCKED_DOWN], variables);
	} else if is_knocked_down(state) {
		// The knock-down is over: the get-up that follows does not send the character back (TV28, TV29).
		turn_off(&[KNOCKED_DOWN], variables);
		// pzr:dev D860 leaving the knock-down sets the bump-done flag that the end of its fall clip sets: with a movement key held the sit variant of the reaction clip ends the state first and its own end event does not set it
		turn_on(&[BUMP_DONE], variables);
	} else if is_get_up(state) {
		// The get-up is over: the next fall or vault starts from a clean slate (TV28).
		turn_off(&[ON_FLOOR, FALL_ON_FRONT, BUMP_DONE, GET_UP_WALK, GET_UP_QUICK], variables);
	}
}
