//! The actors plugin: the resources the character rules read and the systems of the Characters and Movement stages.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_items::ItemsPlugin;
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::resources::options::SimOptions;
use crate::ecs::resources::tunables::SimTunables;
use crate::ecs::systems::decay_added_pain::decay_added_pain;
use crate::ecs::systems::raise_short_deep_wounds::raise_short_deep_wounds;
use crate::ecs::systems::refresh_moodles::refresh_moodles;
use crate::ecs::systems::remember_moodle_weight_reduction::remember_moodle_weight_reduction;
use crate::ecs::systems::set_carry_limit::set_carry_limit;
use crate::ecs::systems::set_heavy_load_level::set_heavy_load_level;
use crate::ecs::systems::set_speed_variables::set_speed_variables;
use crate::ecs::systems::update_body_stats::update_body_stats;
use crate::logic::combat::CombatConfig;
use crate::logic::movement::MovementQuirks;

/// Gives an app the character rules. The app supplies the `WorldClock` and the `UpdatePacing` (the climate and time plugins do) as
/// resources; the options, gameplay numbers, combat configuration and movement quirks are inserted with their stock values unless
/// the host inserted its own before the plugin is built.
pub struct ActorsPlugin;

impl Plugin for ActorsPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ItemsPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, SimOptions::default());
		insert_unless_present(ctx, SimTunables::default());
		insert_unless_present(ctx, CombatConfig::new());
		insert_unless_present(ctx, MovementQuirks::default());
		build_characters_stage(ctx);
		build_movement_stage(ctx);
	}
}

fn build_characters_stage(ctx: &mut PluginCtx<'_>) {
	let stage = SimStage::Characters;
	ctx.add_system(stage, set_carry_limit);
	ctx.add_system(stage, refresh_moodles).after(set_carry_limit);
	ctx.add_system(stage, set_heavy_load_level).after(refresh_moodles);
	ctx.add_system(stage, remember_moodle_weight_reduction).after(set_heavy_load_level);
	ctx.add_system(stage, update_body_stats).after(remember_moodle_weight_reduction);
}

fn build_movement_stage(ctx: &mut PluginCtx<'_>) {
	let stage = SimStage::Movement;
	ctx.add_system(stage, raise_short_deep_wounds);
	ctx.add_system(stage, set_speed_variables).after(raise_short_deep_wounds);
	ctx.add_system(stage, decay_added_pain).after(set_speed_variables);
}
