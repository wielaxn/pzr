//! Larger: draws a canvas around the window, larger than it, when it agrees with the exact picture there.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::stopwatch::Stopwatch;

use crate::canvas_guard::guarded;
use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, LargerCanvas};
use crate::ecs::scene::resources::{
	SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};
use crate::logic::texture_fit::larger_area;

const STEP: &str = "the larger canvas";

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
	let window = request.get().view.picture_area();
	let area = larger_area(&window, &settings.budget, settings.texture_limit);
	let mut watch = Stopwatch::start();
	world.load_for(&request.get().view, area);
	watch.lap("load chunks");
	let painted = guarded(&settings.context, || {
		frames.0.paint_canvas(&request.get().view, area, &world.shared, exact)
	});
	// pzr:dev D055 a larger canvas that cannot be made leaves the stage empty, so the window's own canvas is drawn instead
	if let Some(painted) = outbox.settle(STEP, painted) {
		watch.absorb(painted.stats.phases.clone());
		watch.absorb(painted.steps.clone());
		larger.0 = Some((painted.canvas, watch.into_laps()));
	}
}
