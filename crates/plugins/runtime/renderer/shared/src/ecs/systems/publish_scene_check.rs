//! Canvas: the answer of a question whether the held canvas is exact.

use std::mem;
use std::sync::Arc;

use pz_entities::{In, Res, ResMut};

use crate::ecs::handoffs::{SceneVerdict, SpriteMap};
use crate::ecs::resources::output::PictureOutput;
use crate::ecs::resources::phase_times::PhaseTimes;
use crate::ecs::resources::request::RenderRequest;
use crate::stopwatch::Stopwatch;
use crate::types::canvas::ExactPicture;
use crate::types::picture_request::PictureKind;
use crate::types::picture_result::PictureResult;

/// The exact picture of the window's camera goes with the verdict: a canvas that does not hold it is made to agree with it.
pub fn publish_scene_check(
	map: In<SpriteMap>,
	verdict: In<SceneVerdict>,
	request: Res<RenderRequest>,
	mut times: ResMut<PhaseTimes>,
	mut output: ResMut<PictureOutput>,
) {
	let PictureKind::Scene {
		window,
	} = &request.current().kind
	else {
		return;
	};
	let mut map = map.take();
	map.phases = mem::replace(&mut times.0, Stopwatch::start()).into_laps();
	output.put(PictureResult::Scene {
		exact: Arc::new(ExactPicture {
			window: *window,
			map,
		}),
		holds: verdict.0,
	});
}
