//! What the keys ask for this tick, for each local player.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// What the keys ask for this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoveIntent {
	/// The direction of travel in the world's axes, a vector of length 1; `None` when no key gives one.
	pub direction: Option<(f64, f64)>,
	/// The angle the keys turn the body to, radians, single precision (animation-state AS25a); `None` when no key gives one.
	pub wanted_angle: Option<f32>,
	pub run_down: bool,
	pub sprint_down: bool,
	/// How many times the key went down since the last tick (the toggle options and the double tap act on the presses).
	pub run_presses: u32,
	pub sprint_presses: u32,
}

/// Made by `player_input`: the move direction and the gait keys of each player. One entry for each local player; none survives the tick.
#[derive(Debug, Default)]
pub struct MoveIntents(pub Vec<(Entity, MoveIntent)>);

impl Handoff for MoveIntents {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
