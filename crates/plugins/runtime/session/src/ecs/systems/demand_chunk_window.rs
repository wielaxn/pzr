//! World stage: the chunk window follows each player (spec/sim/live-start.md LS8): at every update the player's chunk is the centre of its window again.

use pz_actors::placement::Position;
use pz_entities::hecs::Entity;
use pz_entities::{Query, ResMut};
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::{ChunkWindow, SquareArea};

use crate::ecs::components::chunk_window_width::ChunkWindowWidth;
use crate::ecs::resources::chunk_window_demand::ChunkWindowDemand;

/// Asks for the squares of the window round each player that has a width, and takes back the areas of players that moved to another chunk or left. Two
/// players whose windows overlap keep the shared squares.
pub fn demand_chunk_window(
	mut demand: ResMut<ChunkDemand>,
	mut mine: ResMut<ChunkWindowDemand>,
	mut players: Query<(Entity, &Position, &ChunkWindowWidth)>,
) {
	let wanted: Vec<(Entity, SquareArea)> = players
		.iter()
		.map(|(player, position, width)| {
			let (x, y, _) = position.square();
			(player, ChunkWindow::around_square(x, y, width.0).tile_bounds())
		})
		.collect();
	let wanted_areas: Vec<SquareArea> = wanted.iter().map(|(_, area)| *area).collect();
	let taken: Vec<SquareArea> = mine.asked.iter().map(|(_, area)| *area).collect();
	demand.areas.retain(|area| wanted_areas.contains(area) || !taken.contains(area));
	for area in wanted_areas {
		if !demand.areas.contains(&area) {
			demand.areas.push(area);
		}
	}
	mine.asked = wanted;
}
