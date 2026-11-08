//! Larger: draws a canvas around the window, larger than it, when it agrees with the exact picture there.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::frame::canvas_area;
use pz_render_shared::stopwatch::Stopwatch;

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, LargerCanvas};
use crate::ecs::scene::resources::{
	SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};

pub fn draw_larger_canvas(
	check: In<CheckOutcome>,
	request: Res<Late<SceneRequest>>,
	settings: Res<SceneSettings>,
	mut world: ResMut<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut outbox: ResMut<SceneOutbox>,
	mut larger: Out<LargerCanvas>,
) {
	let Some((exact, _)) = check.0.as_ref() else {
		return;
	};
	let area = canvas_area(&request.get().view.picture_area(), &settings.budget);
	let mut watch = Stopwatch::start();
	world.load_for(&request.get().view, area);
	watch.lap("load chunks");
	match frames.0.paint_canvas(&request.get().view, area, &world.shared, exact) {
		Ok(Some(painted)) => {
			watch.absorb(painted.stats.phases.clone());
			watch.absorb(painted.steps.clone());
			larger.0 = Some((painted.canvas, watch.into_laps()));
		}
		Ok(None) => {}
		Err(error) => outbox.failure = Some(error.to_string()),
	}
}
