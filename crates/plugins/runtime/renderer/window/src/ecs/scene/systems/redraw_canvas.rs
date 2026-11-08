//! Redraw: makes the held canvas the picture of the camera by drawing the part that changed again (the cut of a wall, the fade of a
//! window), in a copy of the canvas. When that is not possible, or does not give the exact picture of the window, nothing is made.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::stopwatch::Stopwatch;

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, RedrawnCanvas};
use crate::ecs::scene::resources::{SceneFrames, SceneRequest, SceneWorld};

pub fn redraw_canvas(
	check: In<CheckOutcome>,
	request: Res<Late<SceneRequest>>,
	mut world: ResMut<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut redrawn: Out<RedrawnCanvas>,
) {
	let Some((exact, _)) = check.0.as_ref() else {
		return;
	};
	let Some(held) = frames.0.held_canvas() else {
		return;
	};
	let mut watch = Stopwatch::start();
	world.load_for(&request.get().view, held.canvas.area);
	watch.lap("load chunks");
	let Some(painted) = frames.0.repaint_canvas(&request.get().view, &world.shared, exact) else {
		return;
	};
	watch.absorb(painted.stats.phases.clone());
	watch.absorb(painted.steps.clone());
	redrawn.0 = Some((painted.canvas, watch.into_laps()));
}
