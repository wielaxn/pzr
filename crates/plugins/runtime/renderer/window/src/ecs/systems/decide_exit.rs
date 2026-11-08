//! Last stage: decides whether the run ends after this pass: asked to quit or at the frame limit, and, when a picture or a report is
//! wanted, once the scene thread has answered the newest camera.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::summary::{RunSummary, gave_up_waiting, reaches_frame_limit};
use crate::scene_state::SceneState;

pub fn decide_exit(
	setup: Res<Late<ClientSetup>>,
	state: Res<SceneState>,
	summary: Res<RunSummary>,
	mut presentation: ResMut<Presentation>,
) {
	let options = &setup.get().options;
	let wants_exit =
		presentation.quit_requested || reaches_frame_limit(options, summary.frames_presented + 1);
	let must_settle = options.capture_or_report() || options.shows_every_pass();
	presentation.exit_now = wants_exit
		&& (!must_settle
			|| state.is_settled()
			|| gave_up_waiting(&mut presentation.exit_wait_started));
}
