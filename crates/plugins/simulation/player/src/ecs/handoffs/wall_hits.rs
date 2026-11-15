//! Made by `player_wall_hit`: the sprints that run into a wall in this tick.

use pz_collision::Side;
use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// Made by `player_wall_hit`: one entry for each player whose sprint ran into a wall or a shut door it faces in this tick (player-collision
/// PK8), with the side it hit. The animation plugin starts the collision state from it. None survives the tick.
#[derive(Debug, Default)]
pub struct WallHits(pub Vec<(Entity, Side)>);

impl Handoff for WallHits {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
