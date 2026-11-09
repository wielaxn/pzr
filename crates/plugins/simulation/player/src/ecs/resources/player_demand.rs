//! The squares the players have asked the world to load.

use pz_world::SquareArea;

/// The areas this plugin put into the world's chunk demand, so that it can replace them when a player moves.
#[derive(Debug, Default)]
pub struct PlayerDemand {
	pub areas: Vec<SquareArea>,
}
