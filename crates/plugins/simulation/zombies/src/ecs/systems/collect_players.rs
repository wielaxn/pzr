//! Zombies stage: reads where the players stand, once, for the systems after it.

use pz_actors::placement::Position;
use pz_entities::hecs::{Entity, With};
use pz_entities::{Out, Query};

use crate::ecs::handoffs::Players;
use crate::logic::step::PlayerPoint;
use pz_actors::PlayerKind;

/// Hands on every player that has a place, in entity order.
pub fn collect_players(
	mut players: Query<With<(Entity, &Position), &PlayerKind>>,
	mut found: Out<Players>,
) {
	for (handle, position) in players.iter() {
		found.0.push(PlayerPoint {
			handle,
			position: *position,
		});
	}
}
