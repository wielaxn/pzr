//! Update stage: the zoom keys and the wheel step the zoom. The wheel away from the user zooms in, toward the user zooms out.

use pz_entities::{Res, ResMut};
use pz_input::{ResourceActionState, ResourceMouseState};

use crate::ecs::resources::interface_wheel::InterfaceWheel;
use crate::logic::actions::was_pressed;
use crate::logic::camera::Camera;
use crate::types::client_action::ClientAction;

pub fn zoom_camera(
	action_state: Res<ResourceActionState>,
	mouse: Res<ResourceMouseState>,
	interface_wheel: Res<InterfaceWheel>,
	mut camera: ResMut<Camera>,
) {
	// pzr:dev D011 two zoom presses in one frame count as one; the action state keeps only the newest state of a key
	if was_pressed(&action_state, ClientAction::ZoomIn) {
		camera.zoom_in();
	}
	if was_pressed(&action_state, ClientAction::ZoomOut) {
		camera.zoom_out();
	}
	for step in interface_wheel.steps_for(&mouse.wheel_steps) {
		if *step > 0.0 {
			camera.zoom_in();
		} else if *step < 0.0 {
			camera.zoom_out();
		}
	}
}
