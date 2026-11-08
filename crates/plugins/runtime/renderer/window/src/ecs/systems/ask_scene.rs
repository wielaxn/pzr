//! Last stage: asks the scene thread for the picture of the camera, when the camera changed.

use pz_entities::{Res, ResMut};

use crate::display::Display;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;
use crate::scene_state::{SceneState, describe};
use crate::scene_thread::SceneThread;
use pz_camera::logic::camera::Camera;

pub fn ask_scene(
	camera: Res<Camera>,
	setup: Res<Late<ClientSetup>>,
	display: Res<Late<Display>>,
	scene: Res<Late<SceneThread>>,
	mut state: ResMut<SceneState>,
) {
	let description =
		describe(camera.position(), camera.zoom_factor(), &setup.get().start, display.get().size());
	state.request_if_changed(scene.get(), description);
}
