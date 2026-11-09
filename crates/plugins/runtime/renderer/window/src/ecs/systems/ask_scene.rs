//! Last stage: asks the scene thread for the picture of the camera, when the camera changed.

use pz_entities::{Res, ResMut};

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::played_place::PlayedCharacter;
use crate::scene_state::{DrawnCharacter, SceneState, describe};
use crate::scene_thread::SceneThread;
use pz_camera::ecs::resources::frame::CameraFrame;

pub fn ask_scene(
	camera: Res<CameraFrame>,
	setup: Res<Late<ClientSetup>>,
	display: Res<Late<Display>>,
	scene: Res<Late<SceneThread>>,
	character: Res<PlayedCharacter>,
	body: Res<PlayedBodyState>,
	mut state: ResMut<SceneState>,
) {
	let mut wanted = describe(
		camera.view_centre,
		f64::from(camera.zoom),
		&setup.get().start,
		display.get().size(),
		character.0.map(|place| DrawnCharacter {
			place: place.shown(),
			facing: place.shown_facing(),
		}),
	);
	wanted.pose_serial = body.serial;
	scene.get().set_played_body(body.body.clone());
	let description = state.fit_to_texture_limit(wanted, display.get().texture_limit());
	state.request_if_changed(scene.get(), description);
}
