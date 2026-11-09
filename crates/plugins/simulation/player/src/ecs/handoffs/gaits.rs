//! Made by `player_gait`: the gait each player moves in this tick, and whether a forced stop of a sprint tripped it.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use crate::logic::gait::GaitChoice;

/// Made by `player_gait`: the gait each player moves in this tick, and whether a forced stop of a sprint tripped it.
#[derive(Debug, Default)]
pub struct Gaits(pub Vec<(Entity, GaitChoice)>);

impl Handoff for Gaits {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
