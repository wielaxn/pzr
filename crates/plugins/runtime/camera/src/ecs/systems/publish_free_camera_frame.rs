//! Update stage: with nobody played, the free viewer camera's place and zoom are published in the same frame, so the renderer asks one
//! resource whichever camera is in use.
//!
//! pzr:dev D058 the viewer's free camera (WASD pan, drag, step zoom) is this client's own tool for looking at the map; the original has no camera without a character

use pz_entities::{Res, ResMut};
use pz_render_shared::projection::FollowedPosition;

use crate::ecs::resources::frame::{CameraFrame, CameraMode};
use crate::ecs::resources::surface::ViewSurface;
use crate::logic::camera::Camera;
use crate::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use crate::logic::view_geometry::{offscreen_size, player_viewport};
use crate::logic::zoom::ZOOM_FACTORS;

/// The size the viewer assumes before the window has told its own.
const ASSUMED_WINDOW: (u32, u32) = (1280, 720);

pub fn publish_free_camera_frame(
	camera: Res<Camera>,
	surface: Res<ViewSurface>,
	mut frame: ResMut<CameraFrame>,
) {
	let position = camera.position();
	let zoom = camera.zoom_factor() as f32;
	let viewport = player_viewport(0, 1, surface.0.unwrap_or(ASSUMED_WINDOW));
	let offscreen = offscreen_size(viewport, zoom);
	let place = FollowedPlace {
		x: position.x as f32,
		y: position.y as f32,
		z: position.level as f32,
	};
	let offsets = shown_offsets(centred_offsets(place, place.z, 0.0, offscreen), (0, 0));
	*frame = CameraFrame {
		mode: CameraMode::FreeViewer,
		offsets,
		previous_offsets: frame.offsets,
		pan: (0, 0),
		zoom,
		shown_level: zoom,
		target_level: zoom,
		min_level: ZOOM_FACTORS[0] as f32,
		max_level: ZOOM_FACTORS[ZOOM_FACTORS.len() - 1] as f32,
		camera_level: place.z,
		viewport,
		offscreen,
		view_centre: FollowedPosition {
			x: position.x,
			y: position.y,
			level: position.level,
		},
		changing: camera.is_moving(),
		audio_zoom: 0.0,
	};
}
