//! Canvas: the finished picture, in the form the request asked for.

use std::mem;

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::{CanvasVerdict, DrawnFrame, SpriteMap, Stats, Verdict};
use crate::ecs::resources::output::PictureOutput;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::frame::{CanvasChange, CanvasRedraw, MappedFrame};
use crate::stopwatch::Stopwatch;
use crate::types::picture_request::PictureKind;
use crate::types::picture_result::PictureResult;

/// Puts the result of the kind of picture asked for into the output: the frame, the map alone, the frame with its map, or how the
/// canvas changes.
pub fn publish_picture(
	map: In<SpriteMap>,
	drawn: In<DrawnFrame>,
	stats: In<Stats>,
	verdict: In<CanvasVerdict>,
	request: Res<RenderRequest>,
	mut times: ResMut<PhaseTimes>,
	mut output: ResMut<PictureOutput>,
) {
	let result = match &request.current().kind {
		PictureKind::Map => {
			let mut map = map.take();
			map.phases = mem::replace(&mut times.0, Stopwatch::start()).into_laps();
			Some(PictureResult::Map(map))
		}
		PictureKind::Frame if drawn.is_made() => {
			Some(PictureResult::Frame(Box::new((drawn.take(), stats.value().clone()))))
		}
		PictureKind::Canvas {
			..
		} if verdict.0 == Verdict::Disagrees => Some(PictureResult::Disagrees),
		PictureKind::Canvas {
			..
		} if drawn.is_made() => Some(PictureResult::Canvas(Box::new(MappedFrame {
			frame: drawn.take(),
			stats: stats.value().clone(),
			map: map.take(),
		}))),
		PictureKind::Change {
			..
		} => match &verdict.0 {
			Verdict::Unchanged => Some(PictureResult::Change(CanvasChange::Unchanged(map.take()))),
			Verdict::DrawWhole | Verdict::Disagrees => {
				Some(PictureResult::Change(CanvasChange::DrawWhole))
			}
			Verdict::Redraw(region) if drawn.is_made() => {
				Some(PictureResult::Change(CanvasChange::Redraw(Box::new(CanvasRedraw {
					frame: drawn.take(),
					region: *region,
					map: map.take(),
					stats: stats.value().clone(),
				}))))
			}
			Verdict::Redraw(_) | Verdict::DrawEverything => None,
		},
		PictureKind::Frame
		| PictureKind::Plan
		| PictureKind::Scene {
			..
		}
		| PictureKind::Canvas {
			..
		} => None,
	};
	if let Some(result) = result {
		output.put(result);
	}
}
