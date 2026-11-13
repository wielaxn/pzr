//! Before the scene thread is asked: notes how many edits the game's world has had, so a world that changed under an unmoved camera is drawn again.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::game_world::GameWorld;
use crate::scene_state::SceneState;

pub fn note_world_revision(
	world: Res<GameWorld>,
	mut state: ResMut<SceneState>,
) {
	state.note_world_revision(world.revision());
}
