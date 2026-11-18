//! Canvas: holds the canvas that was drawn and answers with it.

use std::sync::Arc;

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::{CanvasDrawn, CanvasToDraw, DrawnFrame, SpriteMap, Stats};
use crate::ecs::resources::held::HeldSlot;
use crate::ecs::resources::output::PictureOutput;
use crate::types::canvas::{Canvas, CanvasWork, HeldCanvas};
use crate::types::canvas_depth::CanvasDepth;
use crate::types::picture_result::{PaintedCanvas, PictureResult};

const WHOLE_STEP: &str = "record and submit";
const REGION_STEP: &str = "redraw and submit";

/// The canvas replaces the held one, with the map of its sprites. The frame is dropped here: the canvas is its picture.
pub fn hold_canvas(
	job: In<CanvasToDraw>,
	result: In<CanvasDrawn>,
	drawn: In<DrawnFrame>,
	map: In<SpriteMap>,
	stats: In<Stats>,
	mut held: ResMut<HeldSlot>,
	mut output: ResMut<PictureOutput>,
) {
	if !job.is_made() {
		return;
	}
	let (mut job, frame, map) = (job.take(), drawn.take(), map.take());
	if let Err(error) = result.value() {
		output.put(PictureResult::Failed(error.to_string()));
		return;
	}
	let (whole, step) = match job.work {
		CanvasWork::Whole => (true, WHOLE_STEP),
		CanvasWork::Region {
			..
		} => (false, REGION_STEP),
	};
	job.watch.lap(step);
	held.drawn += 1;
	let kept_outlines = held.held.as_ref().filter(|_| !whole).map(|kept| kept.canvas.outlines);
	let canvas = Canvas {
		number: held.drawn,
		texture: job.texture,
		depth: Arc::new(CanvasDepth {
			texture: job.depth,
			smallest_key: map.references.smallest_key,
		}),
		area: job.area,
		whole,
		outlines: frame.outlines().or(kept_outlines.unwrap_or_default()),
		weather: frame.weather,
	};
	held.held = Some(HeldCanvas {
		canvas: canvas.clone(),
		map: Arc::new(map),
	});
	output.put(PictureResult::Painted(Box::new(PaintedCanvas {
		canvas,
		stats: stats.value().clone(),
		steps: job.watch.into_laps(),
	})));
}
