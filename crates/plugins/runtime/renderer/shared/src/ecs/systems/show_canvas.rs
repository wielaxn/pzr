//! Compose: puts the window's part of a canvas through the final pass into the texture that is shown.

use pz_entities::Res;

use crate::ecs::resources::gpu::{Gpu, ShowRequest};

/// Does what the show request says, once, through the view's painter. The window client runs it on the thread that owns the swapchain.
/// A view whose final pass is a system of its own replaces this one (`replaces(show_canvas)`).
pub fn show_canvas(
	request: Res<ShowRequest>,
	gpu: Res<Gpu>,
) {
	let Some(show) = request.take() else {
		return;
	};
	let device = gpu.device.as_ref().expect("a canvas is shown only with a GPU");
	show.draw_with(device.painter());
}
