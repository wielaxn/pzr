//! The zombie testbed plugin: zombies are placed on request, and each one's animation follows its fight.

use pz_animation::ActorAnimationPlugin;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, insert_unless_present};
use pz_zombies::{ZombieFightPlugin, ZombiesPlugin};

use crate::ecs::resources::zombie_placements::ZombiePlacements;
use crate::ecs::systems::adopt_population_zombies::adopt_population_zombies;
use crate::ecs::systems::announce_player_steps::announce_player_steps;
use crate::ecs::systems::mark_held_down_players::mark_held_down_players;
use crate::ecs::systems::place_zombies::place_zombies;
use crate::ecs::systems::set_zombie_animation_variables::set_zombie_animation_variables;
use crate::ecs::systems::set_zombie_solidity::set_zombie_solidity;

/// Gives an app the zombie as a target for the weapon work. It builds on the zombies plugin with the fight and on the generic animation
/// plugin; the host supplies the animation library with the `zombie` kind and the clips (without them the zombies have no animation and the
/// rest works).
pub struct ZombieTestbedPlugin;

impl Plugin for ZombieTestbedPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ZombiesPlugin, ZombieFightPlugin, ActorAnimationPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, ZombiePlacements::default());
		ctx.add_exclusive(SimStage::Zombies, place_zombies);
		ctx.add_exclusive(SimStage::Zombies, adopt_population_zombies);
		ctx.add_system(SimStage::Animation, set_zombie_animation_variables);
		ctx.add_system(SimStage::Movement, set_zombie_solidity);
		ctx.add_system(SimStage::Vision, announce_player_steps);
		ctx.add_exclusive(SimStage::Vision, mark_held_down_players);
	}
}
