//! The open-window and close-window states of the local player: their variables and events, and what leaving them clears (spec world-interaction
//! WI12, WI16; the action group's `openwindow` and `closewindow` states and their nodes).

use pz_actors::WindowTaskKind;

use crate::ecs::components::animation_variables::AnimationVariables;

/// The state the machine is in while a window opens.
pub const OPEN_WINDOW_STATE: &str = "openwindow";
/// The state the machine is in while a window shuts.
pub const CLOSE_WINDOW_STATE: &str = "closewindow";

/// The event that leaves the gait's state for the climb through a window (player-traversal TV10).
pub const CLIMB_WINDOW_EVENT: &str = "EventClimbWindow";

/// The flags the two states stay in while they are true (`bOpenWindow` and `bCloseWindow` are the states' exit conditions).
pub const OPEN_WINDOW_FLAG: &str = "bOpenWindow";
pub const CLOSE_WINDOW_FLAG: &str = "bCloseWindow";
/// The events that start the states from `idle`.
pub const OPEN_WINDOW_EVENT: &str = "EventOpenWindow";
pub const CLOSE_WINDOW_EVENT: &str = "EventCloseWindow";
/// The variables the nodes of the states read to pick the clip: the start clip plays while they are empty.
pub const OPEN_WINDOW_OUTCOME: &str = "OpenWindowOutcome";
pub const CLOSE_WINDOW_OUTCOME: &str = "CloseWindowOutcome";

/// The values of the outcome variables.
pub const OUTCOME_SUCCESS: &str = "success";
pub const OUTCOME_STRUGGLE: &str = "struggle";
pub const OUTCOME_FAIL: &str = "fail";

/// The events of the nodes. A clip's end says which clip it was by its parameter.
pub const ANIM_LOOPED_EVENT: &str = "WindowAnimLooped";
pub const OPEN_ATTEMPT_EVENT: &str = "WindowOpenAttempt";
pub const OPEN_SUCCESS_EVENT: &str = "WindowOpenSuccess";
pub const CLOSE_SUCCESS_EVENT: &str = "WindowCloseSuccess";
/// The parameter of the looped event at the end of the start clip.
pub const START_PARAMETER: &str = "start";
/// The parameters of the looped event at the end of the clip that ends the state.
pub const SUCCESS_PARAMETER: &str = "success";
pub const FAIL_PARAMETER: &str = "fail";

/// The machine's state for the task.
pub fn state_of(kind: WindowTaskKind) -> &'static str {
	match kind {
		WindowTaskKind::Open => OPEN_WINDOW_STATE,
		WindowTaskKind::Close => CLOSE_WINDOW_STATE,
	}
}

fn flag_of(kind: WindowTaskKind) -> &'static str {
	match kind {
		WindowTaskKind::Open => OPEN_WINDOW_FLAG,
		WindowTaskKind::Close => CLOSE_WINDOW_FLAG,
	}
}

fn event_of(kind: WindowTaskKind) -> &'static str {
	match kind {
		WindowTaskKind::Open => OPEN_WINDOW_EVENT,
		WindowTaskKind::Close => CLOSE_WINDOW_EVENT,
	}
}

fn outcome_of(kind: WindowTaskKind) -> &'static str {
	match kind {
		WindowTaskKind::Open => OPEN_WINDOW_OUTCOME,
		WindowTaskKind::Close => CLOSE_WINDOW_OUTCOME,
	}
}

pub fn is_open_window(state: &str) -> bool {
	state.eq_ignore_ascii_case(OPEN_WINDOW_STATE)
}

pub fn is_close_window(state: &str) -> bool {
	state.eq_ignore_ascii_case(CLOSE_WINDOW_STATE)
}

/// Whether the machine is in the state of the task.
pub fn is_in_state_of(
	kind: WindowTaskKind,
	state: &str,
) -> bool {
	state.eq_ignore_ascii_case(state_of(kind))
}

/// The task starts: the state's flag goes on and the event is the one `idle` waits for. The outcome is empty, so the start clip plays first.
pub fn begin(
	kind: WindowTaskKind,
	variables: &mut AnimationVariables,
) -> &'static str {
	variables.set_flag(flag_of(kind), true);
	variables.set_text(outcome_of(kind), "");
	event_of(kind)
}

/// The state ends: the flag goes off, which is the state's exit condition, and the outcome is cleared.
pub fn end(
	kind: WindowTaskKind,
	variables: &mut AnimationVariables,
) {
	variables.set_flag(flag_of(kind), false);
	variables.set_text(outcome_of(kind), "");
}

/// Sets the outcome the nodes pick their clip by.
pub fn set_outcome(
	kind: WindowTaskKind,
	outcome: &str,
	variables: &mut AnimationVariables,
) {
	variables.set_text(outcome_of(kind), outcome);
}

/// Leaving a window state clears its flag and outcome, whichever way it was left (a hit reaction, a fall).
pub fn leave_state(
	state: &str,
	variables: &mut AnimationVariables,
) {
	if is_open_window(state) {
		end(WindowTaskKind::Open, variables);
	} else if is_close_window(state) {
		end(WindowTaskKind::Close, variables);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn beginning_sets_the_flag_and_clears_the_outcome_and_ending_puts_the_flag_off() {
		let mut variables = AnimationVariables::default();
		variables.set_text(OPEN_WINDOW_OUTCOME, OUTCOME_SUCCESS);
		assert_eq!(begin(WindowTaskKind::Open, &mut variables), OPEN_WINDOW_EVENT);
		assert!(variables.flag(OPEN_WINDOW_FLAG) && variables.text(OPEN_WINDOW_OUTCOME).is_empty());
		set_outcome(WindowTaskKind::Open, OUTCOME_STRUGGLE, &mut variables);
		leave_state("openWindow", &mut variables);
		assert!(
			!variables.flag(OPEN_WINDOW_FLAG) && variables.text(OPEN_WINDOW_OUTCOME).is_empty()
		);
		assert_eq!(begin(WindowTaskKind::Close, &mut variables), CLOSE_WINDOW_EVENT);
		assert!(variables.flag(CLOSE_WINDOW_FLAG));
	}
}
