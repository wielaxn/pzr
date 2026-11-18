//! Compose: puts the window's part of a canvas through the final pass into the texture that is shown.

use pz_entities::{Res, ResMut};
use pz_render_shared::ecs::resources::gpu::{Gpu, ShowRequest};

use crate::ecs::resources::final_gpu::FinalGpu;
use crate::window_part::PartToShow;

/// Does what the show request says, once: the part of the canvas is copied out, scaled to the window, blended with its neighbours and put
/// through the colour curve of the screen.
pub fn final_pass(
	request: Res<ShowRequest>,
	gpu: Res<Gpu>,
	mut final_gpu: ResMut<FinalGpu>,
) {
	let Some(show) = request.take() else {
		return;
	};
	let context = &gpu.device.as_ref().expect("a canvas is shown only with a GPU").context;
	let kit = final_gpu.kit(context);
	kit.part.show(
		context,
		&kit.final_pass,
		kit.timer.as_ref(),
		PartToShow {
			canvas: &show.canvas,
			depth: &show.depth,
			origin: show.origin,
			picture: show.picture,
			window: show.window,
			phase: show.phase,
			rules: &show.rules,
			target: &show.target,
			polygon: show.polygon.as_deref(),
			marker: &show.marker,
			bodies: &show.bodies,
			weather: show.weather.as_deref(),
			season_tint: show.season_tint,
			outlines: show.outlines,
			zoom: show.zoom,
		},
	);
}
