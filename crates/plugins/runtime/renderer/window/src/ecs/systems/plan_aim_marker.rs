//! Last stage, before the picture is composed: plans the aim marker of the frame from the player's aim state, the camera's pointer pair and
//! zoom and the options, and loads the install pictures it needs.

use pz_camera::ecs::resources::aim_input::AimInput;
use pz_camera::ecs::resources::camera_frame::CameraFrame;
use pz_camera::ecs::resources::view_surface::ViewSurface;
use pz_camera::logic::pointer::game_pointer;
use pz_entities::{Res, ResMut};
use pz_render_shared::aim_marker::{MarkerDraw, MarkerPictures, MarkerSprite};

use crate::ecs::resources::aim_marker::AimMarker;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::aim_marker_frame::{FrameAim, marker_for_frame, situation_of};
use crate::logic::pointer_hiding::pointer_is_hidden;

/// The window does not lock the pointer inside itself, so a scripted pointer is cut to the window.
const CURSOR_LOCKED: bool = false;
/// No interface window exists yet that could take the pointer, so none is ever under it.
const INTERFACE_UNDER_POINTER: bool = false;

pub fn plan_aim_marker(
	aim: Res<AimInput>,
	camera: Res<CameraFrame>,
	surface: Res<ViewSurface>,
	body: Res<PlayedBodyState>,
	mut marker: ResMut<AimMarker>,
	mut presentation: ResMut<Presentation>,
) {
	let Some(window) = surface.0 else {
		return;
	};
	let marker = &mut *marker;
	let pointer = marker
		.scripted_pointer
		.map_or(aim.mouse, |scripted| game_pointer(scripted, window, CURSOR_LOCKED));
	let frame = FrameAim {
		body: &body.body,
		pointer,
		zoom: camera.zoom,
		window,
		options: &marker.options,
	};
	let sprites = marker_for_frame(&frame, &mut marker.arc_distance);
	marker.hides_pointer = pointer_is_hidden(
		situation_of(&body.body, &marker.options).aiming,
		&marker.options,
		INTERFACE_UNDER_POINTER,
	);
	presentation.marker = draws_of(sprites, marker.pictures.as_mut());
}

/// The sprites with their pictures. A sprite whose picture the install lacks is left out.
fn draws_of(
	sprites: Vec<MarkerSprite>,
	pictures: Option<&mut MarkerPictures>,
) -> Vec<MarkerDraw> {
	let Some(pictures) = pictures else {
		return Vec::new();
	};
	sprites
		.into_iter()
		.filter_map(|sprite| {
			let image = pictures.get(sprite.picture)?;
			Some(MarkerDraw {
				sprite,
				image,
			})
		})
		.collect()
}
