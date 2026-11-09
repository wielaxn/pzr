//! The step each local player wants to make this tick.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// The step a player wants to make this tick, before the squares are asked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WantedStep {
	/// East and south, in squares.
	pub step: (f64, f64),
	/// The speed of this tick in squares a second.
	pub speed: f64,
}

/// Made by `player_step`: the step each player wants.
#[derive(Debug, Default)]
pub struct WantedSteps(pub Vec<(Entity, WantedStep)>);

impl Handoff for WantedSteps {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
