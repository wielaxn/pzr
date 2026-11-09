//! The gaits the toggle options keep on, between updates.

use crate::types::gait_toggles::GaitToggles;
use crate::types::key_flow::KeyFlow;

/// PL-I4: two presses of the run key within this many updates are a double tap.
const DOUBLE_TAP_WINDOW_UPDATES: u32 = 30;

/// The forced gaits the toggles keep on, and the keys as they were at the last update (a press is the edge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleState {
	pub force_run: bool,
	pub force_sprint: bool,
	/// A double tap of the run key started a sprint; it lasts while the run key is held.
	double_tap_sprint: bool,
	/// Updates since the run key last went down; large once the window has passed.
	updates_since_run_press: u32,
	run_was_down: bool,
	sprint_was_down: bool,
}

impl Default for ToggleState {
	fn default() -> ToggleState {
		ToggleState {
			force_run: false,
			force_sprint: false,
			double_tap_sprint: false,
			updates_since_run_press: DOUBLE_TAP_WINDOW_UPDATES + 1,
			run_was_down: false,
			sprint_was_down: false,
		}
	}
}

impl ToggleState {
	/// PL-I4: a press switches the forced gait on; it stays on until there is no move direction. Returns the gait keys the decision
	/// should see: held or forced. A press is a key that went down since the last update; the edge of the held state is taken for one too.
	pub fn update(
		&mut self,
		toggles: GaitToggles,
		moving: bool,
		run_down: bool,
		sprint_down: bool,
	) -> (bool, bool) {
		let run = KeyFlow {
			down: run_down,
			presses: 0,
		};
		let sprint = KeyFlow {
			down: sprint_down,
			presses: 0,
		};
		self.update_with_presses(toggles, moving, run, sprint)
	}

	/// Like [`ToggleState::update`], with the presses the keys had since the last update: a tap that is up again at the update still
	/// switches the gait on (toggle options) or counts as a tap of a double tap. Returns (run wanted, sprint wanted).
	pub fn update_with_presses(
		&mut self,
		toggles: GaitToggles,
		moving: bool,
		run: KeyFlow,
		sprint: KeyFlow,
	) -> (bool, bool) {
		let run_presses = run.presses_given(self.run_was_down);
		let sprint_presses = sprint.presses_given(self.sprint_was_down);
		if toggles.toggle_to_run && run_presses > 0 {
			self.force_run = true;
		}
		if toggles.toggle_to_sprint && sprint_presses > 0 {
			self.force_sprint = true;
		}
		self.follow_double_tap(toggles, run, run_presses);
		if !moving {
			self.force_run = false;
			self.force_sprint = false;
		}
		self.run_was_down = run.down;
		self.sprint_was_down = sprint.down;
		(run.down || self.force_run, sprint.down || self.force_sprint || self.double_tap_sprint)
	}

	/// PL-I4: a second press of the run key within the window starts a sprint that lasts while the run key is held.
	fn follow_double_tap(
		&mut self,
		toggles: GaitToggles,
		run: KeyFlow,
		run_presses: u32,
	) {
		self.updates_since_run_press = self.updates_since_run_press.saturating_add(1);
		let second_press =
			run_presses >= 2 || self.updates_since_run_press <= DOUBLE_TAP_WINDOW_UPDATES;
		if toggles.double_tap_to_sprint && run_presses > 0 && second_press {
			self.double_tap_sprint = true;
		}
		if run_presses > 0 {
			self.updates_since_run_press = 0;
		}
		if !run.down {
			self.double_tap_sprint = false;
		}
	}

	/// PL-G4: a sprint put back to a run switches the sprint toggle off.
	pub fn switch_sprint_off(&mut self) {
		self.force_sprint = false;
		self.double_tap_sprint = false;
	}
}

#[cfg(test)]
#[path = "toggle_state_tests.rs"]
mod tests;
