//! The chunk windows a session keeps loaded round its players.

use pz_entities::hecs::Entity;
use pz_world::SquareArea;

/// The area each player's window asked the chunk systems for last tick, so the next tick takes back what a player that moved on or left no longer needs.
#[derive(Debug, Default)]
pub struct ChunkWindowDemand {
	pub asked: Vec<(Entity, SquareArea)>,
}
