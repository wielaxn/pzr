//! Window: draws exactly the window, when the larger canvas was not drawn.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::stopwatch::Stopwatch;

use crate::canvas_guard::guarded;
use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, WindowCanvas};
use crate::ecs::scene::resources::{
	SceneFrames, SceneOutbox, SceneRequest, SceneSettings, SceneWorld,
};
use crate::logic::texture_fit::fits_texture;

const STEP: &str = "the window's canvas";
const NO_CANVAS: &str = "no canvas could be drawn";
const TOO_LARGE: &str = "the window's picture is larger than the device's texture limit";

pub fn draw_window_canvas(
	check: In<CheckOutcome>,
	request: Res<Late<SceneRequest>>,
	settings: Res<SceneSettings>,
	mut world: ResMut<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut outbox: ResMut<SceneOutbox>,
	mut window_canvas: Out<WindowCanvas>,
) {
	let Some((exact, _)) = check.0.as_ref() else {
		return;
	};
	let window = request.get().view.picture_area();
	// pzr:dev D055 a window canvas that cannot be made (too large for the device, or an error) leaves the picture on the window as it is
	// and the next camera tries again; the client does not end
	if !fits_texture(&window, settings.texture_limit) {
		outbox.degrade(STEP, TOO_LARGE);
		return;
	}
	let mut watch = Stopwatch::start();
	world.load_for(&request.get().view, window);
	watch.lap("load chunks");
	let painted = guarded(&settings.context, || {
		frames.0.paint_canvas(&request.get().view, window, &world.shared, exact)
	});
	let painted = match painted {
		Ok(None) => Err(NO_CANVAS.to_owned()),
		other => other,
	};
	if let Some(painted) = outbox.settle(STEP, painted) {
		watch.absorb(painted.stats.phases.clone());
		watch.absorb(painted.steps.clone());
		window_canvas.0 = Some((painted.canvas, watch.into_laps()));
	}
}
