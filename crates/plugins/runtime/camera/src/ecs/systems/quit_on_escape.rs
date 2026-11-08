//! Update stage: the Quit action ends the run.

use pz_entities::{Res, ResMut};
use pz_input::ResourceActionState;
use pz_platform::LoopControl;

use crate::logic::actions::was_pressed;
use crate::types::client_action::ClientAction;

pub fn quit_on_escape(
	action_state: Res<ResourceActionState>,
	mut control: ResMut<LoopControl>,
) {
	control.stop_requested |= was_pressed(&action_state, ClientAction::Quit);
}
