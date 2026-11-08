//! Window: draws exactly the window, when the larger canvas was not drawn.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::stopwatch::Stopwatch;

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, WindowCanvas};
use crate::ecs::scene::resources::{SceneFrames, SceneOutbox, SceneRequest, SceneWorld};

const NO_CANVAS: &str = "no canvas could be drawn";

pub fn draw_window_canvas(
	check: In<CheckOutcome>,
	request: Res<Late<SceneRequest>>,
	mut world: ResMut<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut outbox: ResMut<SceneOutbox>,
	mut window_canvas: Out<WindowCanvas>,
) {
	let Some((exact, _)) = check.0.as_ref() else {
		return;
	};
	let window = request.get().view.picture_area();
	let mut watch = Stopwatch::start();
	world.load_for(&request.get().view, window);
	watch.lap("load chunks");
	match frames.0.paint_canvas(&request.get().view, window, &world.shared, exact) {
		Ok(Some(painted)) => {
			watch.absorb(painted.stats.phases.clone());
			watch.absorb(painted.steps.clone());
			window_canvas.0 = Some((painted.canvas, watch.into_laps()));
		}
		Ok(None) => outbox.failure = Some(NO_CANVAS.to_owned()),
		Err(error) => outbox.failure = Some(error.to_string()),
	}
}
