//! Which stop calls the player's own input makes every update (spec player-interaction PJ5, timed-actions TA15).

use super::stop_call::StopCall;

/// What the player is doing by its own input, and what the head action allows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InputFacts {
	/// The player moves by its own input this update.
	pub moving: bool,
	/// The movement is a run or a sprint.
	pub running: bool,
	/// The aim input is held.
	pub aiming: bool,
	/// The player follows a path (a walk the action or the pathfinder drives).
	pub following_path: bool,
	/// The head action owns the character's animation (`setOverrideAnimation`): the walk and run calls are not made.
	pub animation_overridden: bool,
}

/// The stop calls to make this update, in order. The walking call is made while the player moves with no path and no action-owned animation (the
/// running call when the movement is a run or a sprint) and while it follows a path; the aiming call is made while the aim input is held.
pub fn input_stop_calls(facts: InputFacts) -> Vec<StopCall> {
	let mut calls = Vec::new();
	if facts.following_path {
		calls.push(StopCall::Walking);
	} else if facts.moving && !facts.animation_overridden {
		calls.push(if facts.running {
			StopCall::Running
		} else {
			StopCall::Walking
		});
	}
	if facts.aiming {
		calls.push(StopCall::Aiming);
	}
	calls
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn standing_still_makes_no_call() {
		assert!(input_stop_calls(InputFacts::default()).is_empty());
	}

	#[test]
	fn walking_and_running_make_their_own_call() {
		let walking = InputFacts {
			moving: true,
			..InputFacts::default()
		};
		assert_eq!(input_stop_calls(walking), vec![StopCall::Walking]);
		let running = InputFacts {
			running: true,
			..walking
		};
		assert_eq!(input_stop_calls(running), vec![StopCall::Running]);
	}

	#[test]
	fn an_action_that_owns_the_animation_is_not_stopped_by_moving() {
		let facts = InputFacts {
			moving: true,
			animation_overridden: true,
			..InputFacts::default()
		};
		assert!(input_stop_calls(facts).is_empty());
	}

	#[test]
	fn a_path_follower_makes_the_walking_call_and_an_aiming_one_the_aiming_call() {
		let facts = InputFacts {
			following_path: true,
			aiming: true,
			..InputFacts::default()
		};
		assert_eq!(input_stop_calls(facts), vec![StopCall::Walking, StopCall::Aiming]);
	}
}
