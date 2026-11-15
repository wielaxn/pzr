//! Animation stage: what the player's falls tell the variables (player-traversal TV24, TV37).

use pz_actors::LocalPlayer;
use pz_entities::{In, Query};
use pz_player::FallReports;

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::logic::traversal::fall::apply_fall_report;

/// For each fall report of the tick: `bFalling`, the severity and the landing's flag are set before the machine chooses the state.
pub fn apply_falls(
	reports: In<FallReports>,
	mut players: Query<(&mut AnimationVariables, &LocalPlayer)>,
) {
	for (actor, report) in &reports.0 {
		let mut view = players.view();
		if let Some((variables, _)) = view.get_mut(*actor) {
			apply_fall_report(*report, variables);
		}
	}
}
