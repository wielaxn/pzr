//! Canvas: draws the sprites of the frame into the canvas texture.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::ecs::handoffs::{CanvasDrawn, CanvasToDraw, DrawnFrame, PosedBodies};
use pz_render_shared::ecs::resources::gpu::Gpu;
use pz_render_shared::types::canvas::CanvasWork;

use crate::ecs::resources::canvas_depth_view::CanvasDepthView;
use crate::ecs::resources::world_gpu::WorldGpu;
use crate::model_pass::{ModelPass, draw_bodies};
use crate::world_pass::{WorldPass, WorldPipelines};

const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// The bodies of characters are drawn between the sprites (`WorldPipelines::record_between`). A whole canvas is cleared and drawn. A part drawn again starts as a copy of the held canvas, then the region is cleared and the sprites
/// that meet it are drawn.
pub fn world_pass(
	drawn: In<DrawnFrame>,
	job: In<CanvasToDraw>,
	depth: In<CanvasDepthView>,
	posed: In<PosedBodies>,
	gpu: Res<Gpu>,
	mut world: ResMut<WorldGpu>,
	mut result: Out<CanvasDrawn>,
) {
	if !job.is_made() {
		return;
	}
	let context = &gpu.device.as_ref().expect("the canvas systems run only with a GPU").context;
	let depth_view = match depth.0.as_ref().expect("the depth system has run") {
		Ok(view) => view,
		Err(error) => {
			result.0 = Some(Err(error.clone()));
			return;
		}
	};
	let WorldGpu {
		pipelines,
		atlas,
		models,
	} = &mut *world;
	let pipelines = pipelines.get_or_insert_with(|| WorldPipelines::new(context));
	job.with(|job| {
		drawn.with(|frame| {
			let colour_view = job.texture.create_view(&Default::default());
			let mut encoder = context.device.create_command_encoder(&Default::default());
			let pass = match &job.work {
				CanvasWork::Whole => WorldPass::Whole(BLACK),
				CanvasWork::Region {
					previous,
					region,
				} => {
					encoder.copy_texture_to_texture(
						previous.as_image_copy(),
						job.texture.as_image_copy(),
						wgpu::Extent3d {
							width: frame.width,
							height: frame.height,
							depth_or_array_layers: 1,
						},
					);
					WorldPass::Region(*region)
				}
			};
			let region = match pass {
				WorldPass::Whole(_) => None,
				WorldPass::Region(region) => Some(region),
			};
			let mut draw_between = |encoder: &mut wgpu::CommandEncoder| {
				let models = models.get_or_insert_with(|| ModelPass::new(context));
				draw_bodies(
					models,
					context,
					encoder,
					&posed.0,
					(&colour_view, depth_view),
					(frame.width, frame.height),
					(frame.smallest_key, body_tile_id(frame), region),
				);
			};
			pipelines.record_between(
				context,
				atlas,
				&mut encoder,
				frame,
				(&colour_view, depth_view),
				pass,
				&mut draw_between,
			);
			context.queue.submit([encoder.finish()]);
		})
	});
	result.0 = Some(Ok(()));
}

/// The tile number of the footprint the body stands for: the draw right before the cut.
fn body_tile_id(frame: &pz_render_shared::frame::Frame) -> u32 {
	frame
		.body_after_draw
		.and_then(|at| frame.draws.get(at.wrapping_sub(1)))
		.map_or(0, |draw| u32::from(draw.tile_id))
}
