//! The current state of every action that has been touched.

use crate::types::action::Action;
use crate::types::action_data::ActionData;
use crate::types::device::DeviceId;

/// One action and its state on each device that has driven it.
#[derive(Debug)]
pub struct ActionStateEntry {
	pub action: Action,
	pub devices: Vec<(DeviceId, ActionData)>,
}

/// The state of all actions.
#[derive(Debug, Default)]
pub struct ResourceActionState {
	pub state: Vec<ActionStateEntry>,
}
