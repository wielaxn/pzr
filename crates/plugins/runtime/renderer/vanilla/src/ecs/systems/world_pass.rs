//! Canvas: draws the sprites of the frame into the canvas texture.

use pz_entities::{In, Out, Res, ResMut};
use pz_render_shared::ecs::handoffs::{CanvasDrawn, CanvasToDraw, DrawnFrame, PosedBodies};
use pz_render_shared::ecs::resources::gpu::Gpu;
use pz_render_shared::types::canvas::CanvasWork;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{
	canvas_colour_view, canvas_floor_view, canvas_late_colour_view, canvas_late_depth_view,
	canvas_outline_view,
};

use crate::canvas_copy::copy_canvas;
use crate::ecs::resources::world_gpu::WorldGpu;
use crate::model_pass::{BodyPlace, ModelPass, PictureScale, draw_bodies};
use crate::world_pass::{LateViews, WorldPass, WorldPipelines, WorldViews};

const BLACK: wgpu::Color = wgpu::Color::BLACK;

/// The bodies of characters are drawn between the sprites (`WorldPipelines::record_between`). A whole canvas is cleared and drawn. A part drawn again starts as a copy of the held canvas, then the region is cleared and the sprites
/// that meet it are drawn.
pub fn world_pass(
	drawn: In<DrawnFrame>,
	job: In<CanvasToDraw>,
	posed: In<PosedBodies>,
	gpu: Res<Gpu>,
	mut world: ResMut<WorldGpu>,
	mut result: Out<CanvasDrawn>,
) {
	if !job.is_made() {
		return;
	}
	let context = &gpu.device.as_ref().expect("the canvas systems run only with a GPU").context;
	let WorldGpu {
		pipelines,
		atlas,
		models,
	} = &mut *world;
	let pipelines = pipelines.get_or_insert_with(|| WorldPipelines::new(context));
	job.with(|job| {
		drawn.with(|frame| {
			let colour_view = canvas_colour_view(&job.texture);
			let floor_view = canvas_floor_view(&job.texture);
			let depth_view = job.depth.create_view(&Default::default());
			let late_colour = canvas_late_colour_view(&job.texture);
			let late_depth = canvas_late_depth_view(&job.texture);
			let outline_view = canvas_outline_view(&job.texture);
			let views = WorldViews {
				colour: &colour_view,
				floor: &floor_view,
				depth: &depth_view,
				late: Some(LateViews {
					colour: &late_colour,
					depth: &late_depth,
				}),
				outline: Some(&outline_view),
			};
			let mut encoder = context.device.create_command_encoder(&Default::default());
			let pass = match &job.work {
				CanvasWork::Whole => WorldPass::Whole(BLACK),
				CanvasWork::Region {
					previous,
					previous_depth,
					region,
				} => {
					copy_canvas(
						&mut encoder,
						CanvasTextures {
							colour: previous,
							depth: previous_depth,
						},
						CanvasTextures {
							colour: &job.texture,
							depth: &job.depth,
						},
						(frame.width, frame.height),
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
					views,
					(frame.width, frame.height),
					BodyPlace {
						smallest_key: frame.smallest_key,
						tile_id: body_tile_id(frame),
						region,
						tiles: None,
						scale: PictureScale::NONE,
					},
				);
			};
			pipelines.record_between(
				context,
				atlas,
				&mut encoder,
				frame,
				views,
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
