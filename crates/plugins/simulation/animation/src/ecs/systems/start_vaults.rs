//! Animation stage: a vault the player starts is told to the action machine (player-traversal TV6, TV31).

use pz_actors::LocalPlayer;
use pz_entities::{In, Query};
use pz_player::{Locomotion, VaultStarts};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::logic::traversal::variables::CLIMB_FENCE_OUTCOME;
use crate::logic::traversal::vault::{CLIMB_FENCE_EVENT, outcome_text};

type StartParts<'a> =
	(&'a mut AnimationVariables, &'a mut ReportedEvents, &'a mut Locomotion, &'a LocalPlayer);

/// For each vault the player starts: the outcome is set before the machine sees the start event, the event is reported, and the player
/// moves by the vault from the next update on. It runs before the machine, which enters the climb state in this update when the group
/// allows it from the state the player is in (`end_vaults` takes the vault back when it does not).
pub fn start_vaults(
	starts: In<VaultStarts>,
	mut players: Query<StartParts<'_>>,
) {
	for (actor, start) in &starts.0 {
		let mut view = players.view();
		let Some((variables, events, locomotion, _)) = view.get_mut(*actor) else {
			continue;
		};
		variables.set_text(CLIMB_FENCE_OUTCOME, outcome_text(start.outcome));
		events.report(CLIMB_FENCE_EVENT);
		locomotion.vault = Some(start.travel);
	}
}
