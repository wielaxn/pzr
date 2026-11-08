//! Check: makes the chunks of the world the window needs.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::scene::resources::{CheckLaps, SceneRequest, SceneWorld};

pub fn load_window_chunks(
	request: Res<Late<SceneRequest>>,
	mut world: ResMut<SceneWorld>,
	mut laps: ResMut<CheckLaps>,
) {
	world.load_for(&request.get().view, request.get().view.picture_area());
	laps.0.lap("load chunks");
}
