//! Made by `player_collision`: the players whose step a low fence stopped.

use pz_collision::FenceBlock;
use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// Made by `player_collision`: for each player whose step was stopped by a low fence on one axis alone, the fence and what lies beyond it.
/// None survives the tick.
#[derive(Debug, Default)]
pub struct FenceBlocks(pub Vec<(Entity, FenceBlock)>);

impl Handoff for FenceBlocks {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
