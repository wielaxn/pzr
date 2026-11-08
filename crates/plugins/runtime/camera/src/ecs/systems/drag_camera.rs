//! Update stage: dragging with the left mouse button moves the world with the mouse.

use pz_entities::{Local, Res, ResMut};
use pz_input::{PhysicalKey, ResourceMouseState};

use crate::logic::camera::Camera;

/// The pointer position the last drag step ended at.
#[derive(Default)]
pub struct DragAnchor(Option<(f32, f32)>);

pub fn drag_camera(
	mouse: Res<ResourceMouseState>,
	mut camera: ResMut<Camera>,
	mut anchor: Local<DragAnchor>,
) {
	let button = PhysicalKey::MouseButtonLeft;
	if !mouse.is_down(button) {
		anchor.0 = None;
		return;
	}
	let from = anchor.0.or_else(|| mouse.pressed_at(button)).unwrap_or((mouse.x, mouse.y));
	camera.drag_by(f64::from(mouse.x - from.0), f64::from(mouse.y - from.1));
	anchor.0 = Some((mouse.x, mouse.y));
}
