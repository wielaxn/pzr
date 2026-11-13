//! The session plugin: the chunk windows that follow the players.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::SimStage;
use pz_world::WorldPlugin;
use pz_world::ecs::systems::make_demanded_chunks::make_demanded_chunks;

use crate::ecs::resources::chunk_window_demand::ChunkWindowDemand;
use crate::ecs::systems::demand_chunk_window::demand_chunk_window;

/// Keeps a window of chunks loaded round every player that has a [`ChunkWindowWidth`](crate::ecs::components::chunk_window_width::ChunkWindowWidth),
/// before the chunk systems of the World stage run.
pub struct SessionPlugin;

impl Plugin for SessionPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(ChunkWindowDemand::default());
		ctx.add_system(SimStage::World, demand_chunk_window).before(make_demanded_chunks);
	}
}
