//! A scripted run in the window (`pzr script` with `--capture` or `--frames`): every frame runs exactly one update with the keys the
//! script holds, whatever the real keys and the real time are; after `--step-to N` updates of the script the world stands still and the
//! window goes on drawing, so the picture it captures is the one of update N. The picture of update N is drawn at no blend: the update that
//! just ran is on screen, as the position log lists it.

use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_window::play::{CameraFacts, Play, PlayInput, PlayedPlace};
use std::time::Duration;

use crate::logic::input_script::{InputScript, ScriptKeys};
use crate::play::script_run::input_for;

/// A game that plays a script one update a frame and holds still after the update it was asked to stop at.
pub struct ScriptedPlay {
	inner: Box<dyn Play>,
	script: InputScript,
	/// Updates run so far, the settle included.
	done: u64,
	before: ScriptKeys,
	/// Where the character was after the last update: the scripted pointer keeps its place on the screen, so its world point follows.
	at: (f64, f64),
	/// The number of script updates to run (the last one is update `stop - 1`); `None`: the whole script.
	stop: Option<u64>,
}

impl ScriptedPlay {
	/// `step_to` is the script update to hold at: the world stands after that update ran (update 0 is the first after the settle).
	pub fn new(
		inner: Box<dyn Play>,
		script: InputScript,
		step_to: Option<u64>,
	) -> ScriptedPlay {
		let stop = step_to.map(|update| update + 1);
		let at = (script.start.0, script.start.1);
		ScriptedPlay {
			inner,
			script,
			done: 0,
			before: ScriptKeys::default(),
			at,
			stop,
		}
	}

	fn updates_wanted(&self) -> u64 {
		self.script.settle + self.stop.unwrap_or(self.script.updates).min(self.script.updates)
	}

	/// The keys of the next update: none during the settle, then the script's.
	fn next_keys(&self) -> ScriptKeys {
		self.script.keys_at(self.done as i64 - self.script.settle as i64)
	}
}

impl Play for ScriptedPlay {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace> {
		if self.done >= self.updates_wanted() {
			return self.inner.step(PlayInput {
				elapsed: Duration::ZERO,
				..input
			});
		}
		let now = self.next_keys();
		let scripted = input_for(now, self.before, self.at);
		self.before = now;
		self.done += 1;
		// the camera is the window's own; the aim is the script's (a window run has no real pointer)
		let placed = self.inner.step(PlayInput {
			camera: CameraFacts {
				aiming: scripted.camera.aiming,
				aim_point: scripted.camera.aim_point,
				attack_held: scripted.camera.attack_held,
				..input.camera
			},
			..scripted
		});
		if let Some(place) = placed {
			let shown = place.shown();
			self.at = (shown.x, shown.y);
		}
		placed
	}

	fn played_body(&self) -> Option<PlayedBody> {
		self.inner.played_body()
	}

	fn scripted_pointer(&self) -> Option<(f32, f32)> {
		self.before.screen.map(|(x, y)| (x as f32, y as f32))
	}

	fn summary(&self) -> serde_json::Value {
		self.inner.summary()
	}

	fn trace_note(&self) -> Option<String> {
		self.inner.trace_note()
	}

	fn finish(&mut self) {
		self.inner.finish();
	}
}
