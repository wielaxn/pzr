//! The position log's plugin: one system that notes the player after each update. Added only when the run has `--position-log`, so a run
//! without it has neither the system nor the resource.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_player::PlayerPlugin;
use pz_stages::SimStage;

use crate::ecs::resources::position_samples::PositionSamples;
use crate::ecs::systems::sample_player_position::sample_player_position;

/// Notes every Nth update of the local player into [`PositionSamples`], at the end of the tick.
pub struct PositionLogPlugin {
	pub every: u32,
}

impl Plugin for PositionLogPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![PlayerPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(PositionSamples::every(self.every));
		ctx.add_system(SimStage::Net, sample_player_position);
	}
}
