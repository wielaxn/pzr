//! Made by `run_attack_events`: the players whose swing reached its collision moment this update.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// The players whose attack animation fired its collision check in this tick. `resolve_melee_swings` decides who each swing hits; none survives the tick.
#[derive(Debug, Default)]
pub struct SwingMoments(pub Vec<Entity>);

impl Handoff for SwingMoments {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
