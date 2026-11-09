//! Made by `player_aim`: the players that aim in this tick and the direction each aims in.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

/// The aim of a player that aims.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
	/// The facing the aim gives (radians, east 0, south a quarter turn); `None` when the mouse point is on the player, which keeps the facing.
	pub facing: Option<f64>,
}

/// Made by `player_aim`: one entry for each local player that aims in this tick; a player that does not aim has none. None survives the tick.
#[derive(Debug, Default)]
pub struct Aims(pub Vec<(Entity, Aim)>);

impl Aims {
	/// The aim of `player`, when it aims.
	pub fn of(
		&self,
		player: Entity,
	) -> Option<Aim> {
		self.0.iter().find(|(asked, _)| *asked == player).map(|(_, aim)| *aim)
	}
}

impl Handoff for Aims {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
