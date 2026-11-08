//! Last stage: takes what the scene thread has said: new canvases, confirmations and failures.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::timing::TimingLog;
use crate::scene_state::{SceneState, apply_scene_messages};
use crate::scene_thread::SceneThread;

pub fn take_scene_messages(
	scene: Res<Late<SceneThread>>,
	mut state: ResMut<SceneState>,
	mut timing: ResMut<Late<TimingLog>>,
	mut presentation: ResMut<Presentation>,
	mut laps: ResMut<FrameLaps>,
) {
	if let Err(message) = apply_scene_messages(scene.get(), &mut state, timing.0.as_mut()) {
		presentation.failure = Some(message);
	}
	laps.0.lap("scene messages");
}
