//! Before the scene thread is asked: gives it the objects of the game that scripts hold highlighted and notes when the list changed, so a highlight set under
//! an unmoved camera is drawn at the next request.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_object_highlights::PlayedObjectHighlights;
use crate::scene_state::SceneState;
use crate::scene_thread::SceneThread;

pub fn note_object_highlights(
	highlights: Res<PlayedObjectHighlights>,
	scene: Res<Late<SceneThread>>,
	mut state: ResMut<SceneState>,
) {
	scene.get().set_object_highlights(highlights.highlights());
	state.note_object_highlights(highlights.revision());
}
