//! Asking the action state about the client's keyboard actions.
pub use crate::types::held_gait_keys::HeldGaitKeys;

use pz_input::logic::action_state::{action_state_just_pressed, action_state_pressed};
use pz_input::{DEVICE_ID_KEYBOARD, IntoAction, ResourceActionState};

use crate::logic::camera::HeldDirections;
use crate::types::client_action::ClientAction;

/// The pan keys held down.
pub fn held_directions(action_state: &ResourceActionState) -> HeldDirections {
	HeldDirections {
		up: is_held(action_state, ClientAction::PanUp),
		down: is_held(action_state, ClientAction::PanDown),
		left: is_held(action_state, ClientAction::PanLeft),
		right: is_held(action_state, ClientAction::PanRight),
	}
}

/// The run, sprint and sneak keys held, and which of them went down in this frame.
pub fn held_gait_keys(action_state: &ResourceActionState) -> HeldGaitKeys {
	HeldGaitKeys {
		run: is_held(action_state, ClientAction::Run),
		sprint: is_held(action_state, ClientAction::Sprint),
		run_pressed: was_pressed(action_state, ClientAction::Run),
		sprint_pressed: was_pressed(action_state, ClientAction::Sprint),
		sneak: is_held(action_state, ClientAction::Sneak),
		sneak_pressed: was_pressed(action_state, ClientAction::Sneak),
		interact: is_held(action_state, ClientAction::Interact),
		// pzr:dev D512 the shift key of the interact key is the run key (left shift by default), so a player who rebinds the run key moves the shift of the interact key with it
		interact_shift: is_held(action_state, ClientAction::Run),
		shove_pressed: was_pressed(action_state, ClientAction::Shove),
	}
}

/// Whether the key bound to the action is held down.
pub fn is_held(
	action_state: &ResourceActionState,
	action: ClientAction,
) -> bool {
	action_state_pressed(action_state, action.into_action(), DEVICE_ID_KEYBOARD)
}

/// Whether the key bound to the action went down in this frame.
pub fn was_pressed(
	action_state: &ResourceActionState,
	action: ClientAction,
) -> bool {
	action_state_just_pressed(action_state, action.into_action(), DEVICE_ID_KEYBOARD, true)
}
