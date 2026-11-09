//! World stage: the squares round each local player are asked for, so that they are loaded when the player is tested against them.

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::{Query, ResMut};
use pz_world::SquareArea;
use pz_world::ecs::resources::chunk_demand::ChunkDemand;

use crate::ecs::resources::player_demand::PlayerDemand;

/// How many squares each way from the player are kept loaded. The collision reads a few squares, the view of the player and what comes
/// next (zombies, the sound) read more.
const DEMAND_MARGIN_SQUARES: i32 = 20;

/// Asks for the squares round each local player, and takes back the areas it asked for when the player moved on.
pub fn demand_squares_around_players(
	mut demand: ResMut<ChunkDemand>,
	mut mine: ResMut<PlayerDemand>,
	mut players: Query<(&Position, &LocalPlayer)>,
) {
	let wanted: Vec<SquareArea> = players
		.iter()
		.map(|(position, _)| {
			let (x, y, _) = position.square();
			SquareArea::around(x, y, DEMAND_MARGIN_SQUARES)
		})
		.collect();
	// Whoever else sets the demand may have replaced the list since the last tick, so every wanted area is made sure of.
	demand.areas.retain(|area| wanted.contains(area) || !mine.areas.contains(area));
	for area in &wanted {
		if !demand.areas.contains(area) {
			demand.areas.push(*area);
		}
	}
	mine.areas = wanted;
}
