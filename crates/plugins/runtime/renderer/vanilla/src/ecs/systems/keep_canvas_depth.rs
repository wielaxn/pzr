//! Canvas: finds the depth and stencil buffer the canvas is drawn with.

use pz_entities::{In, Out, ResMut};
use pz_render_shared::ecs::handoffs::{CanvasToDraw, DrawnFrame};
use pz_render_shared::ecs::resources::gpu::Gpu;
use pz_render_shared::types::canvas::CanvasWork;

use crate::ecs::resources::canvas_depth_view::{CanvasDepthSlot, CanvasDepthView};

use pz_entities::Res;

/// A whole canvas gets a buffer of its size, made when the last canvas was of another size. A part drawn again must find the buffer the
/// held canvas was drawn with, which is the last one kept; when it is not of this size the part cannot be drawn.
pub fn keep_canvas_depth(
	drawn: In<DrawnFrame>,
	job: In<CanvasToDraw>,
	gpu: Res<Gpu>,
	mut slot: ResMut<CanvasDepthSlot>,
	mut view: Out<CanvasDepthView>,
) {
	if !job.is_made() {
		return;
	}
	let device = gpu.device.as_ref().expect("the canvas systems run only with a GPU");
	let size = drawn.with(|frame| (frame.width, frame.height));
	view.0 = Some(job.with(|job| match job.work {
		CanvasWork::Whole => Ok(slot.kept.view_for_new_canvas(&device.context, size)),
		CanvasWork::Region {
			..
		} => slot.kept.view_of_kept_canvas(size),
	}));
}
