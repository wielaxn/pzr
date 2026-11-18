//! Before the scene thread is asked: gives it the doors of the game that are swinging and notes when the list changed, so a door swinging under an unmoved
//! camera is drawn at the next request.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_object_swings::PlayedObjectSwings;
use crate::scene_state::SceneState;
use crate::scene_thread::SceneThread;

pub fn note_object_swings(
	swings: Res<PlayedObjectSwings>,
	scene: Res<Late<SceneThread>>,
	mut state: ResMut<SceneState>,
) {
	scene.get().set_object_swings(swings.swings());
	state.note_object_swings(swings.revision());
}
