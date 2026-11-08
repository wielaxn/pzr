//! World stage: the chunks the players load are the loaded set the population is kept in line with (population P1).

use pz_actors::placement::Position;
use pz_entities::hecs::With;
use pz_entities::{Out, Query, Res};

use crate::ecs::handoffs::LoadedChunks;
use crate::ecs::resources::population::Population;
use pz_actors::PlayerKind;

/// The union of the areas round each player.
pub fn read_loaded_chunks(
	population: Option<Res<Population>>,
	mut players: Query<With<&Position, &PlayerKind>>,
	mut loaded: Out<LoadedChunks>,
) {
	let Some(population) = population else {
		return;
	};
	let places: Vec<(f64, f64)> = players.iter().map(|position| (position.x, position.y)).collect();
	loaded.0 = population.shape.union_around(&places);
}
