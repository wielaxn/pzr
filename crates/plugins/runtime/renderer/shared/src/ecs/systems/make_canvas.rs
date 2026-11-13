//! Canvas: makes the texture of the canvas the picture is drawn into.

use pz_entities::{In, Out, Res, ResMut};

use crate::ecs::handoffs::{CanvasToDraw, CanvasVerdict, DrawnFrame, SpriteMap, Verdict};
use crate::ecs::resources::gpu::Gpu;
use crate::ecs::resources::held::HeldSlot;
use crate::ecs::resources::output::PictureOutput;
use crate::frame::region_in_canvas;
use crate::stopwatch::Stopwatch;
use crate::types::canvas::{CanvasJob, CanvasWork};
use crate::types::picture_result::PictureResult;
use crate::view::{canvas_depth_description, canvas_description};

/// A whole canvas is as large as its picture. A canvas made from the held one by drawing a part again is as large as the held one: it
/// keeps the held canvas's pixels and depth outside the region, which the world pass copies, and so needs the region in pixels. Every canvas has
/// a depth buffer of its own, which stays with it for as long as a window may show it.
pub fn make_canvas(
	drawn: In<DrawnFrame>,
	map: In<SpriteMap>,
	verdict: In<CanvasVerdict>,
	gpu: Res<Gpu>,
	held: Res<HeldSlot>,
	mut output: ResMut<PictureOutput>,
	job: Out<CanvasToDraw>,
) {
	if !drawn.is_made() {
		return;
	}
	let device = gpu.device.as_ref().expect("the canvas systems run only with a GPU");
	let watch = Stopwatch::start();
	let (area, work) = match &verdict.0 {
		Verdict::Redraw(region) => {
			let Some(previous) = held.held.as_ref() else {
				output.put(PictureResult::Failed("no canvas is held to draw again".to_owned()));
				return;
			};
			let area = previous.canvas.area;
			let Some(pixels) = region_in_canvas(region, &area) else {
				output.put(PictureResult::Failed(
					"the changed part lies outside the canvas".to_owned(),
				));
				return;
			};
			(
				area,
				CanvasWork::Region {
					previous: previous.canvas.texture.clone(),
					previous_depth: previous.canvas.depth.texture.clone(),
					region: pixels,
				},
			)
		}
		_ => (map.with(|map| map.area), CanvasWork::Whole),
	};
	let size = (area.width as u32, area.height as u32);
	let texture = device.context.device.create_texture(&canvas_description(size));
	let depth = device.context.device.create_texture(&canvas_depth_description(size));
	job.put(CanvasJob {
		texture,
		depth,
		area,
		work,
		watch,
	});
}
