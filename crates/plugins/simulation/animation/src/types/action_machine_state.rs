//! Where an actor is in its action group.

use pz_data_characters::animsets::ActionGroup;

/// The most previous states a "transition out" can return through (spec player-states PS6).
pub const HISTORY_DEPTH: usize = 6;

/// The action state of an actor, its child states and the states it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionMachineState {
	pub current: String,
	pub children: Vec<String>,
	pub history: Vec<String>,
}

impl ActionMachineState {
	/// The machine of a character that has just been made: in the group's initial state, no children.
	pub fn starting_in(group: &ActionGroup) -> ActionMachineState {
		ActionMachineState {
			current: group.initial.clone(),
			children: Vec::new(),
			history: Vec::new(),
		}
	}

	pub(crate) fn remember(
		&mut self,
		state: String,
	) {
		self.history.push(state);
		if self.history.len() > HISTORY_DEPTH {
			self.history.remove(0);
		}
	}
}
