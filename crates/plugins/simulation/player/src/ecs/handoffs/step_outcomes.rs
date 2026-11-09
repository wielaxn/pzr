//! Made by `player_collision`: how each step came out against the squares. The state machine of a later slice reads it for the

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use pz_collision::StepOutcome;

/// Made by `player_collision`: how each step came out against the squares. The state machine of a later slice reads it for the
/// fall at a wall and the bump.
#[derive(Debug, Default)]
pub struct StepOutcomes(pub Vec<(Entity, StepOutcome)>);

impl Handoff for StepOutcomes {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
