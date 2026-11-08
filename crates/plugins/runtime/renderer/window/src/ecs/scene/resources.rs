//! What the scene thread's app keeps.

use std::time::Instant;

use pz_render_shared::ecs::SharedWorld;
use pz_render_shared::frame::{CanvasBudget, WorldRect};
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
}

/// The request in progress: the camera, its number and when the thread took it up.
pub struct SceneRequest {
	pub view: ViewDescription,
	pub number: u64,
	pub started: Instant,
}

/// The steps of the check, for the timing log.
pub struct CheckLaps(pub Stopwatch);

/// What the thread tells the main thread after the tick, and why it cannot go on.
#[derive(Default)]
pub struct SceneOutbox {
	pub messages: Vec<SceneMessage>,
	pub failure: Option<String>,
}
