//! The calls that stop a character's running action (spec timed-actions TA6, player-interaction PJ5).

use super::engine_action::EngineAction;

/// Which stop call was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopCall {
	/// Stops the action whatever its flags are.
	Everything,
	/// The character walks by its own input: stops an action with the stop-on-walk flag.
	Walking,
	/// The character runs: stops an action with the stop-on-run flag.
	Running,
	/// The aim input is held: stops an action with the stop-on-aim flag.
	Aiming,
}

impl StopCall {
	/// Whether the call stops `action`.
	pub fn stops(
		self,
		action: &EngineAction,
	) -> bool {
		match self {
			StopCall::Everything => true,
			StopCall::Walking => action.stop_on_walk,
			StopCall::Running => action.stop_on_run,
			StopCall::Aiming => action.stop_on_aim,
		}
	}

	/// Whether an action that has not started yet is told it was interrupted while it waited (the aiming call never tells it).
	pub fn interrupts_waiting_action(self) -> bool {
		self != StopCall::Aiming
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::timed_action::engine_action::ActionSettings;

	fn action_with(
		walk: bool,
		run: bool,
		aim: bool,
	) -> EngineAction {
		EngineAction::new(ActionSettings {
			stop_on_walk: walk,
			stop_on_run: run,
			stop_on_aim: aim,
			..ActionSettings::default()
		})
	}

	#[test]
	fn the_plain_call_stops_every_action() {
		assert!(StopCall::Everything.stops(&action_with(false, false, false)));
	}

	#[test]
	fn each_variant_stops_only_the_action_that_has_its_flag() {
		let walker = action_with(true, false, false);
		assert!(StopCall::Walking.stops(&walker));
		assert!(!StopCall::Running.stops(&walker));
		assert!(!StopCall::Aiming.stops(&walker));
		assert!(StopCall::Aiming.stops(&action_with(false, false, true)));
		assert!(StopCall::Running.stops(&action_with(false, true, false)));
	}

	#[test]
	fn only_the_aiming_call_leaves_a_waiting_action_alone() {
		assert!(StopCall::Walking.interrupts_waiting_action());
		assert!(!StopCall::Aiming.interrupts_waiting_action());
	}
}
