//! Extract: the window, the world picture's camera and the player, worked out of the request.

use pz_entities::{Out, Res, ResMut};

use crate::ecs::handoffs::Setup;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{player_of, viewpoint_of};
use crate::scene::PlayerMode;
use crate::stopwatch::Stopwatch;
use crate::types::picture_request::PictureRequest;
use crate::types::picture_setup::PictureSetup;

/// Starts the picture's stopwatch and works out what most stages read of the request.
pub fn read_request(
	request: Res<RenderRequest>,
	mut times: ResMut<PhaseTimes>,
	mut setup: Out<Setup>,
) {
	let request = request.current();
	times.0 = Stopwatch::start();
	setup.0 = Some(PictureSetup {
		window: (request.camera.width, request.camera.height),
		world_camera: request.camera.world_picture(),
		player: player_of(&request.shot),
		viewpoint: viewpoint_of(&request.shot),
		has_character: request.shot.settings.player != PlayerMode::Absent,
		view_centre: request.shot.view_centre,
		character_height: request.shot.character_height,
		zoom: request.camera.zoom as f32,
		window_units: window_units_of(request),
	});
}

/// The window's size in the units of the world picture: for a canvas that must match the exact picture of a window, that window's; otherwise the
/// picture's own (the window's size times the zoom).
fn window_units_of(request: &PictureRequest) -> (f32, f32) {
	match request.kind.window_of_a_larger_picture() {
		Some(window) => (window.width as f32, window.height as f32),
		None => (
			request.camera.width as f32 * request.camera.zoom as f32,
			request.camera.height as f32 * request.camera.zoom as f32,
		),
	}
}
