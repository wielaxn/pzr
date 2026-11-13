//! What ends the running action at an update (spec timed-actions TA7, TA9; player-interaction PJ3).

use super::engine_action::EngineAction;

/// What the end rules decide for the action at the end of an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
	/// Nothing ends it.
	Continue,
	/// It is performed and completed. `then_stop`: the stop flag was set too, so after that it is removed with its stop call.
	Perform {
		then_stop: bool,
	},
	/// It is stopped (called `stop` when it had started) and removed.
	Stop,
}

/// The end rules. An action that is no longer valid is stopped. A finished or forced-complete action is performed; with the stop flag also set it is
/// then stopped as well (TA9). An action forced to stop is stopped.
pub fn ending_of(
	action: &EngineAction,
	valid: bool,
) -> Ending {
	if !valid {
		return Ending::Stop;
	}
	if action.is_finished() || action.force_complete {
		return Ending::Perform {
			then_stop: action.force_stop,
		};
	}
	if action.force_stop {
		return Ending::Stop;
	}
	Ending::Continue
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::timed_action::engine_action::ActionSettings;

	fn running(max_time: f64) -> EngineAction {
		let mut action = EngineAction::new(ActionSettings {
			max_time,
			..ActionSettings::default()
		});
		action.begin();
		action
	}

	#[test]
	fn an_invalid_action_is_stopped() {
		assert_eq!(ending_of(&running(10.0), false), Ending::Stop);
	}

	#[test]
	fn an_action_with_time_left_goes_on() {
		assert_eq!(ending_of(&running(10.0), true), Ending::Continue);
	}

	#[test]
	fn a_finished_action_is_performed() {
		let mut done = running(2.0);
		done.count(2.0);
		assert_eq!(
			ending_of(&done, true),
			Ending::Perform {
				then_stop: false
			}
		);
	}

	#[test]
	fn a_forced_complete_action_is_performed_and_a_forced_stop_one_is_stopped() {
		let mut forced = running(10.0);
		forced.force_complete = true;
		assert_eq!(
			ending_of(&forced, true),
			Ending::Perform {
				then_stop: false
			}
		);
		let mut stopped = running(10.0);
		stopped.force_stop = true;
		assert_eq!(ending_of(&stopped, true), Ending::Stop);
	}

	#[test]
	fn both_flags_perform_and_then_stop() {
		let mut both = running(10.0);
		both.force_complete = true;
		both.force_stop = true;
		assert_eq!(
			ending_of(&both, true),
			Ending::Perform {
				then_stop: true
			}
		);
	}
}
