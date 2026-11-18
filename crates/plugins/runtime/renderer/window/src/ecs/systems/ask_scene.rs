//! Last stage: asks the scene thread for the picture of the camera, when the camera changed, and tells it whether the window draws the
//! played character's body.

use std::time::Instant;

use pz_entities::{Res, ResMut};

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::played_place::PlayedCharacter;
use crate::ecs::resources::played_sky::PlayedSky;
use crate::logic::zoom_rules::bodies_at_the_windows_scale;
use crate::scene_state::{BODY_AT_SHOW_SERIAL, DrawnCharacter, SceneState, describe};
use crate::scene_thread::SceneThread;
use pz_camera::ecs::resources::frame::CameraFrame;

// The scheduler takes a system's inputs as parameters, so the count follows what the one job reads.
#[allow(clippy::too_many_arguments)]
pub fn ask_scene(
	camera: Res<CameraFrame>,
	setup: Res<Late<ClientSetup>>,
	display: Res<Late<Display>>,
	scene: Res<Late<SceneThread>>,
	character: Res<PlayedCharacter>,
	body: Res<PlayedBodyState>,
	sky: Res<PlayedSky>,
	mut state: ResMut<SceneState>,
) {
	let wanted = describe(
		camera.view_centre,
		f64::from(camera.zoom),
		&setup.get().start,
		display.get().size(),
		character.0.map(|place| DrawnCharacter {
			place: place.shown(),
			facing: place.shown_facing(),
			flagged: place.flagged,
		}),
	);
	let mut description = state.fit_to_texture_limit(wanted, display.get().texture_limit());
	let in_motion = state.begin_pass(&description, &body.body, Instant::now());
	// While the camera moves, and zoomed in where the stock draws the body at the window's scale, the window draws the 3D body itself, at its place in each pass; the pose then asks for no picture.
	let rules = &setup.get().rules;
	let body_left = (in_motion || bodies_at_the_windows_scale(rules, description.zoom))
		&& state.can_draw_the_body()
		&& rules.character_model_3d;
	description.pose_serial = if body_left {
		BODY_AT_SHOW_SERIAL
	} else {
		body.serial
	};
	scene.get().set_played_body(body.body.clone());
	scene.get().set_live_climate(sky.climate);
	state.note_live_climate(sky.climate);
	state.note_live_weather(sky.weather, Instant::now());
	state.request_if_changed(scene.get(), description, body_left);
}
