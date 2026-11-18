//! Before the scene thread is asked: hands the bodies of the game besides the played one to the scene state, which makes what each is drawn from and draws them
//! over every picture it shows.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_other_bodies::PlayedOtherBodies;
use crate::scene_state::SceneState;

pub fn note_other_bodies(
	bodies: Res<PlayedOtherBodies>,
	setup: Res<Late<ClientSetup>>,
	mut state: ResMut<SceneState>,
) {
	state.note_other_bodies(&setup.get().options.install, &bodies.bodies);
}
