//! Answer: tells the main thread that the canvas it shows is exact for the camera, or hands it the canvas that was drawn.

use pz_entities::{In, Res, ResMut};
use pz_render_shared::stopwatch::Stopwatch;

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::{CheckOutcome, LargerCanvas, RedrawnCanvas, WindowCanvas};
use crate::ecs::scene::resources::{CheckLaps, SceneOutbox, SceneRequest};
use crate::logic::answer_timing::AnswerTiming;
use crate::scene_thread::SceneMessage;

pub fn answer_request(
	check: In<CheckOutcome>,
	redrawn: In<RedrawnCanvas>,
	larger: In<LargerCanvas>,
	window_canvas: In<WindowCanvas>,
	request: Res<Late<SceneRequest>>,
	mut laps: ResMut<CheckLaps>,
	mut outbox: ResMut<SceneOutbox>,
) {
	let Some((_, holds)) = check.0.as_ref() else {
		return;
	};
	let steps = std::mem::replace(&mut laps.0, Stopwatch::start()).into_laps();
	let answer = request.get().started.elapsed();
	if *holds {
		outbox.messages.push(SceneMessage::Verified {
			request: request.get().number,
			check: answer,
			steps,
			timing: AnswerTiming::default(),
		});
		return;
	}
	let drawn = redrawn.0.as_ref().or(larger.0.as_ref()).or(window_canvas.0.as_ref());
	if let Some((canvas, canvas_steps)) = drawn {
		outbox.messages.push(SceneMessage::Canvas {
			canvas: canvas.clone(),
			request: request.get().number,
			steps: canvas_steps.clone(),
			answer,
			check_steps: steps,
			timing: AnswerTiming::default(),
		});
	}
}
