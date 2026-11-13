//! Check: compares the held canvas with the exact picture of the camera in the window.

use pz_entities::{Out, Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::CheckOutcome;
use crate::ecs::scene::resources::{
	CheckLaps, SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};
use crate::logic::canvas_move::window_is_near_the_canvas_edge;
use crate::logic::texture_fit::larger_area;

pub fn check_canvas(
	request: Res<Late<SceneRequest>>,
	settings: Res<SceneSettings>,
	world: Res<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut laps: ResMut<CheckLaps>,
	mut outbox: ResMut<SceneOutbox>,
	mut outcome: Out<CheckOutcome>,
) {
	match frames.0.check_canvas(&request.get().view, &world.shared) {
		Ok((exact, holds)) => {
			// The window is shown from the held canvas moved to each pass's camera: a canvas it nears the edge of is replaced by one centred on the
			// camera before the passes run out of it.
			let window = request.get().view.picture_area();
			let larger = larger_area(&window, &settings.budget, settings.texture_limit);
			let near_the_edge = frames.0.held_canvas().is_some_and(|held| {
				window_is_near_the_canvas_edge(&held.canvas.area, &window, &larger)
			});
			// pzr:opt D222 a canvas whose edge the window nears is replaced by one centred on the camera, earlier than the plain check would; the pictures shown are the exact ones either way (moving_exact.py)
			let holds = holds && !near_the_edge;
			laps.0.absorb(exact.map.phases.clone());
			laps.0.lap("compare");
			outcome.0 = Some((exact, holds));
		}
		// pzr:dev D055 a check that fails leaves the request unanswered (the picture on the window stays as it is) and the client goes on
		Err(error) => {
			outbox.degrade("the check of the canvas", &error.to_string());
		}
	}
}
