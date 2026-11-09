//! Check: compares the held canvas with the exact picture of the camera in the window.

use pz_entities::{Out, Res, ResMut};

use crate::ecs::resources::late::Late;
use crate::ecs::scene::handoffs::CheckOutcome;
use crate::ecs::scene::resources::{CheckLaps, SceneFrames, SceneOutbox, SceneRequest, SceneWorld};

pub fn check_canvas(
	request: Res<Late<SceneRequest>>,
	world: Res<SceneWorld>,
	mut frames: ResMut<SceneFrames>,
	mut laps: ResMut<CheckLaps>,
	mut outbox: ResMut<SceneOutbox>,
	mut outcome: Out<CheckOutcome>,
) {
	match frames.0.check_canvas(&request.get().view, &world.shared) {
		Ok((exact, holds)) => {
			laps.0.absorb(exact.map.phases.clone());
			laps.0.lap("compare");
			outcome.0 = Some((exact, holds));
		}
		// pzr:dev D055 a check that fails leaves the request unanswered (the picture on the window stays as it is) and the client goes on
		Err(error) => {
			outbox.degrade("the check of the canvas", &error.to_string());
		}
	}
}
