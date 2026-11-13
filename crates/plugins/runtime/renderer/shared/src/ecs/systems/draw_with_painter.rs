//! Canvas: draws the frame into the canvas texture through the view's [`WorldPainter`](crate::view::WorldPainter).

use pz_entities::{In, Out, Res};

use crate::ecs::handoffs::{CanvasDrawn, CanvasToDraw, DrawnFrame};
use crate::ecs::resources::gpu::Gpu;
use crate::types::canvas::CanvasWork;
use crate::types::canvas_textures::CanvasTextures;

/// The seam for a view that draws in one piece. A view whose passes are systems of their own replaces this system with them
/// (`replaces(draw_with_painter)`), and then needs no painter.
pub fn draw_with_painter(
	drawn: In<DrawnFrame>,
	job: In<CanvasToDraw>,
	gpu: Res<Gpu>,
	mut result: Out<CanvasDrawn>,
) {
	if !job.is_made() {
		return;
	}
	let device = gpu.device.as_ref().expect("the canvas systems run only with a GPU");
	let painter = device.painter();
	result.0 = Some(job.with(|job| {
		let canvas = CanvasTextures {
			colour: &job.texture,
			depth: &job.depth,
		};
		drawn.with(|frame| match &job.work {
			CanvasWork::Whole => painter.paint(frame, canvas),
			CanvasWork::Region {
				previous,
				previous_depth,
				region,
			} => painter.repaint(
				frame,
				CanvasTextures {
					colour: previous,
					depth: previous_depth,
				},
				canvas,
				*region,
			),
		})
	}));
}
