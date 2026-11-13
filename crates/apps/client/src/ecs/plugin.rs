//! The log plugins: one system each that notes the player after an update. Added only when the run asks (`--position-log`, `--bone-log` or
//! `--bone-dump`), so a run without them has neither the system nor the resource.

use pz_animation::ActorAnimationPlugin;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_player::PlayerPlugin;
use pz_stages::SimStage;

use crate::ecs::resources::bone_samples::{BoneSamples, WantedUpdates};
use crate::ecs::resources::position_samples::PositionSamples;
use crate::ecs::systems::sample_player_bones::sample_player_bones;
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

// pzr:ext D358 the player's bones are noted after each wanted update only when the run asks for a bone log or dump
/// Notes the local player's bones after the updates the request wants into [`BoneSamples`], at the end of the tick.
pub struct BoneLogPlugin {
	pub wanted: WantedUpdates,
	/// Whether each track keeps its own local matrices (a dump of a script does, the live log does not).
	pub keep_track_locals: bool,
}

impl Plugin for BoneLogPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ActorAnimationPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(BoneSamples::new(self.wanted.clone(), self.keep_track_locals));
		ctx.add_system(SimStage::Net, sample_player_bones);
	}
}
