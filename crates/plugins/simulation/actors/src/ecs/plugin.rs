//! The actors plugin: the resources the character rules read and the systems of the Characters and Movement stages.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_items::ItemsPlugin;
use pz_stages::{SimStage, WorldSeedNumber, insert_unless_present};

use crate::ecs::resources::bare_hands::BareHandsWeapon;
use crate::ecs::resources::bites_taken::BitesTaken;
use crate::ecs::resources::damage_events::DamageEvents;
use crate::ecs::resources::death_reports::DeathReports;
use crate::ecs::resources::melee_delay::MeleeDelay;
use crate::ecs::resources::noises_made::NoisesMade;
use crate::ecs::resources::options::SimOptions;
use crate::ecs::resources::player_bodies::PlayerBodies;
use crate::ecs::resources::tunables::SimTunables;
use crate::ecs::resources::weapon_hits::WeaponHits;
use crate::ecs::systems::count_hours_survived::count_hours_survived;
use crate::ecs::systems::decay_added_pain::decay_added_pain;
use crate::ecs::systems::kill_the_dying::kill_the_dying;
use crate::ecs::systems::raise_short_deep_wounds::raise_short_deep_wounds;
use crate::ecs::systems::refresh_moodles::refresh_moodles;
use crate::ecs::systems::remember_moodle_weight_reduction::remember_moodle_weight_reduction;
use crate::ecs::systems::set_carry_limit::set_carry_limit;
use crate::ecs::systems::set_heavy_load_level::set_heavy_load_level;
use crate::ecs::systems::set_speed_variables::set_speed_variables;
use crate::ecs::systems::update_body_health::update_body_health;
use crate::ecs::systems::update_body_stats::update_body_stats;
use crate::ecs::systems::update_pain_statistic::update_pain_statistic;
use crate::ecs::systems::update_zombie_infection::update_zombie_infection;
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
		insert_unless_present(ctx, WeaponHits::default());
		insert_unless_present(ctx, BareHandsWeapon::default());
		insert_unless_present(ctx, NoisesMade::default());
		insert_unless_present(ctx, MeleeDelay::default());
		insert_unless_present(ctx, DamageEvents::default());
		insert_unless_present(ctx, DeathReports::default());
		insert_unless_present(ctx, PlayerBodies::default());
		insert_unless_present(ctx, BitesTaken::default());
		insert_unless_present(ctx, WorldSeedNumber(0));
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
	ctx.add_system(stage, update_body_health).after(remember_moodle_weight_reduction);
	ctx.add_system(stage, count_hours_survived).after(update_body_health);
	ctx.add_system(stage, update_zombie_infection).after(count_hours_survived);
	ctx.add_system(stage, kill_the_dying).after(update_zombie_infection);
	ctx.add_system(stage, update_body_stats).after(kill_the_dying);
}

fn build_movement_stage(ctx: &mut PluginCtx<'_>) {
	let stage = SimStage::Movement;
	ctx.add_system(stage, raise_short_deep_wounds);
	ctx.add_system(stage, set_speed_variables).after(raise_short_deep_wounds);
	ctx.add_system(stage, decay_added_pain).after(set_speed_variables);
	ctx.add_system(stage, update_pain_statistic).after(decay_added_pain);
}
