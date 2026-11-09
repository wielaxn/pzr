//! What the scene thread's app keeps.

use std::time::Instant;

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{CanvasBudget, WorldRect};
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::stopwatch::Stopwatch;
use pz_render_shared::view::{FrameMaker, ViewDescription};

use crate::client_world::ClientWorld;
use crate::scene_thread::SceneMessage;

/// The world the scene draws, and the handle the renderer reads it through.
pub struct SceneWorld {
	pub world: ClientWorld,
	pub shared: SharedWorld,
}

impl SceneWorld {
	/// Makes the chunks the picture of `view` in `area` needs.
	pub fn load_for(
		&mut self,
		view: &ViewDescription,
		area: WorldRect,
	) {
		for chunk in view.areas_needed_for(area) {
			self.world.ensure_area(chunk);
		}
	}
}

/// The renderer's app, with the GPU, the held canvas and the atlas.
pub struct SceneFrames(pub FrameMaker);

/// What the run asked of the scene thread.
pub struct SceneSettings {
	/// Never draw again the changed part of the held canvas.
	pub whole_canvases: bool,
	pub budget: CanvasBudget,
	/// The largest side of a texture the device makes (a test or a small GPU may have a low one): no canvas is asked for beyond it.
	pub texture_limit: u32,
	/// The device the canvases are drawn on, whose errors a canvas step collects.
	pub context: GpuContext,
}

/// The request in progress: the camera, its number and when the thread took it up.
pub struct SceneRequest {
	pub view: ViewDescription,
	pub number: u64,
	pub started: Instant,
}

/// The steps of the check, for the timing log.
pub struct CheckLaps(pub Stopwatch);

/// What the thread tells the main thread after the tick, and the reason of the canvas step that failed last.
#[derive(Default)]
pub struct SceneOutbox {
	pub messages: Vec<SceneMessage>,
	noted: Option<String>,
}

impl SceneOutbox {
	/// A canvas step failed and the request goes on without it (a larger canvas falls back to the window's, a window canvas that fails
	/// leaves the picture shown as it is until the next camera). Writes one line on standard error for a reason not given before;
	/// returns the line.
	pub fn degrade(
		&mut self,
		step: &str,
		reason: &str,
	) -> Option<String> {
		if self.noted.as_deref() == Some(reason) {
			return None;
		}
		self.noted = Some(reason.to_owned());
		let line = format!("scene: {step} failed ({reason}); going on without it");
		eprintln!("{line}");
		Some(line)
	}

	/// What the result of a canvas step means for the request: the canvas when one was made, nothing when the step declined (the larger
	/// canvas disagreed with the exact picture) or failed (told by [`SceneOutbox::degrade`]).
	pub fn settle<T>(
		&mut self,
		step: &str,
		result: Result<Option<T>, String>,
	) -> Option<T> {
		match result {
			Ok(Some(made)) => {
				self.recovered();
				Some(made)
			}
			Ok(None) => None,
			Err(reason) => {
				self.degrade(step, &reason);
				None
			}
		}
	}

	/// A canvas was made: the next failure is told again.
	pub fn recovered(&mut self) {
		self.noted = None;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_failed_step_is_told_once_for_the_same_reason() {
		let mut outbox = SceneOutbox::default();
		let first = outbox.degrade("the larger canvas", "texture too large");
		assert!(first.is_some_and(|line| line.contains("texture too large")));
		assert_eq!(outbox.degrade("the larger canvas", "texture too large"), None);
		assert!(outbox.degrade("the larger canvas", "out of memory").is_some());
	}

	#[test]
	fn a_canvas_made_again_lets_the_next_failure_be_told() {
		let mut outbox = SceneOutbox::default();
		assert_eq!(outbox.settle::<u8>("canvas", Err("broken".to_owned())), None);
		assert_eq!(outbox.settle("canvas", Ok(Some(7_u8))), Some(7));
		assert_eq!(outbox.noted, None);
		assert_eq!(outbox.settle::<u8>("canvas", Ok(None)), None);
	}
}
