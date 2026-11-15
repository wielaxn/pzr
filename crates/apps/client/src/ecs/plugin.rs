//! The client's plugins on the vision rules and the logs: the one that keeps the played character's viewer in place, and one system each that notes the
//! player after an update. The logs are added only when the run asks (`--position-log`, `--bone-log`,
//! `--bone-dump` or `--flag-log`), so a run without them has neither the system nor the resource.

use pz_animation::ActorAnimationPlugin;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_player::PlayerPlugin;
use pz_stages::SimStage;
use pz_vision::VisionPlugin;
use pz_vision::ecs::systems::remember_view_moment::remember_view_moment;

use crate::ecs::resources::bone_samples::{BoneSamples, WantedUpdates};
use crate::ecs::resources::flag_samples::FlagSamples;
use crate::ecs::resources::position_samples::PositionSamples;
use crate::ecs::systems::place_played_viewer::place_played_viewer;
use crate::ecs::systems::sample_player_bones::sample_player_bones;
use crate::ecs::systems::sample_player_flags::sample_player_flags;
use crate::ecs::systems::sample_player_position::sample_player_position;
use crate::types::flag_sample::FlagBox;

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

/// Keeps the played character's viewer where the character stands, before the vision rules remember the view of the update.
pub struct PlayedViewerPlugin;

impl Plugin for PlayedViewerPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![VisionPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Vision, place_played_viewer).before(remember_view_moment);
	}
}

// pzr:ext D610 the flags of the played character's view are noted after each update only when the run asks for a flag log
/// Notes the flags of the played character's view over a box after each update into [`FlagSamples`], at the end of the tick.
pub struct FlagLogPlugin {
	pub area: FlagBox,
}

impl Plugin for FlagLogPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![VisionPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(FlagSamples::over(self.area));
		ctx.add_system(SimStage::Net, sample_player_flags);
	}
}
