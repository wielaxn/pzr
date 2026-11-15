//! Before the scene thread is asked: gives it the items lying on the squares of the game and notes when the list changed, so items put down or picked
//! up under an unmoved camera are drawn at the next request.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_floor_items::PlayedFloorItems;
use crate::scene_state::SceneState;
use crate::scene_thread::SceneThread;

pub fn note_floor_items(
	items: Res<PlayedFloorItems>,
	scene: Res<Late<SceneThread>>,
	mut state: ResMut<SceneState>,
) {
	scene.get().set_floor_items(items.items());
	state.note_floor_items(items.revision());
}
