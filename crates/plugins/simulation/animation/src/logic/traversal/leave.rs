//! What leaving a traversal state clears (player-traversal TV31).

use super::state_effects::{is_fence, is_ladder, is_rope, is_wall, is_window};
use super::variables::{
	CAN_CLIMB_DOWN_ROPE, CLIMB_FENCE_FINISHED, CLIMB_FENCE_OUTCOME, CLIMB_FENCE_READY_TO_RUN,
	CLIMB_FENCE_STARTED, CLIMB_FENCE_STRUGGLE, CLIMB_LADDER_END, CLIMB_LADDER_LOOP, CLIMB_ROPE,
	CLIMB_WINDOW_END, CLIMB_WINDOW_FINISHED, CLIMB_WINDOW_GET_UP_BACK, CLIMB_WINDOW_GET_UP_FRONT,
	CLIMB_WINDOW_OUTCOME, CLIMB_WINDOW_STARTED, CLIMBING_FENCE, LADDER_DIRECTION, LADDER_MOVE_DOWN,
	VAULT_OVER_RUN, VAULT_OVER_SPRINT, empty, turn_off,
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
	}
}
