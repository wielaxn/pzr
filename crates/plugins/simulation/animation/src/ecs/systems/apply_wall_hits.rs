//! Animation stage: a sprint that ran into a wall is told to the action machine (player-collision PK8; player-traversal TF16, TV36).

use pz_actors::LocalPlayer;
use pz_entities::{In, Query};
use pz_player::WallHits;

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::logic::traversal::variables::{COLLIDE_TYPE, COLLIDE_WITH_WALL, WALL};

/// For each wall hit of the tick the collide type is `wall` and the event is reported before the machine runs, which enters the collision
/// state from the state the player is in.
pub fn apply_wall_hits(
	hits: In<WallHits>,
	mut players: Query<(&mut AnimationVariables, &mut ReportedEvents, &LocalPlayer)>,
) {
	for (actor, _) in &hits.0 {
		let mut view = players.view();
		if let Some((variables, events, _)) = view.get_mut(*actor) {
			variables.set_text(COLLIDE_TYPE, WALL);
			events.report(COLLIDE_WITH_WALL);
		}
	}
}
