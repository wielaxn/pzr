//! Asking the action state about the client's keyboard actions.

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
