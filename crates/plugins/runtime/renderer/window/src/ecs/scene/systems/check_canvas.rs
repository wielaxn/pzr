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
		Err(error) => outbox.failure = Some(error.to_string()),
	}
}
