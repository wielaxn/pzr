//! Update stage: the ResetView action puts the camera back where it started.

use pz_entities::{Res, ResMut};
use pz_input::ResourceActionState;

use crate::logic::actions::was_pressed;
use crate::logic::camera::Camera;
use crate::types::client_action::ClientAction;

pub fn reset_camera(
	action_state: Res<ResourceActionState>,
	mut camera: ResMut<Camera>,
) {
	if was_pressed(&action_state, ClientAction::ResetView) {
		camera.reset();
	}
}
