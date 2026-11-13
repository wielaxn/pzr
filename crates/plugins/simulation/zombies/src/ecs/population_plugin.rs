//! The population plugin: the zombie population of a world and nothing else of the zombies. An app that wants the zombies' behaviour too adds
//! [`ZombiesPlugin`](crate::ecs::plugin::ZombiesPlugin) instead, which holds the same systems; an app never has both.

use pz_entities::{Plugin, PluginCtx};

use crate::ecs::plugin::build_population;

/// Gives an app the population: the loaded area follows the players, and the zombies of its chunks are made and turned into records as it moves
/// (spec `sim/zombie-population.md`). The app supplies a `Terrain` and a `WorldSeedNumber` as resources and a
/// [`Population`](crate::ecs::resources::population::Population) when it has one.
pub struct PopulationPlugin;

impl Plugin for PopulationPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		build_population(ctx);
	}
}
