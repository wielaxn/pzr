//! Update stage: the held pan keys move the camera for the real time this frame owes.

use pz_entities::{Res, ResMut};
use pz_input::ResourceActionState;
use pz_platform::ClientTicks;

use crate::logic::actions::held_directions;
use crate::logic::camera::Camera;

pub fn pan_camera(
	action_state: Res<ResourceActionState>,
	ticks: Res<ClientTicks>,
	mut camera: ResMut<Camera>,
) {
	camera.pan_held_for(held_directions(&action_state), ticks.due().elapsed.as_secs_f64());
}
