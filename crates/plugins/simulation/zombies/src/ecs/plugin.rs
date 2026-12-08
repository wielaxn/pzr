//! The zombies plugin: the noise queue and the numbers of the rules as resources, and the systems of the Zombies stage.

use pz_actors::NoisesMade;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_nav::NavPlugin;
use pz_stages::{SimStage, WorldAgeHours, insert_unless_present};

use crate::ecs::resources::noise_queue::NoiseQueue;
use crate::ecs::systems::apply_goal_changes::apply_goal_changes;
use crate::ecs::systems::apply_moves::apply_moves;
use crate::ecs::systems::apply_population_changes::apply_population_changes;
use crate::ecs::systems::choose_actions::choose_actions;
use crate::ecs::systems::collect_players::collect_players;
use crate::ecs::systems::collect_route_answers::collect_route_answers;
use crate::ecs::systems::decide_goal::decide_goal;
use crate::ecs::systems::drop_lost_targets::drop_lost_targets;
use crate::ecs::systems::dress_zombies::{dress_zombies, dressing_is_present};
use crate::ecs::systems::follow_routes::follow_routes;
use crate::ecs::systems::give_population_wanders::give_population_wanders;
use crate::ecs::systems::perceive_hearing::perceive_hearing;
use crate::ecs::systems::perceive_sight::perceive_sight;
use crate::ecs::systems::plan_routes::plan_routes;
use crate::ecs::systems::post_zombie_sounds::post_zombie_sounds;
use crate::ecs::systems::read_loaded_chunks::read_loaded_chunks;
use crate::ecs::systems::read_zombies_outside::read_zombies_outside;
use crate::ecs::systems::receive_route_answers::receive_route_answers;
use crate::ecs::systems::start_wanders::start_wanders;
use crate::ecs::systems::store_route_tickets::store_route_tickets;
use crate::ecs::systems::submit_route_requests::submit_route_requests;
use crate::ecs::systems::take_sounds::take_sounds;
use crate::ecs::systems::update_population::update_population;
use crate::logic::tunables::ZombieTunables;

/// Gives an app the zombie rules. The app supplies a `Terrain` and a `WorldSeedNumber` as resources, and the nav
/// plugin supplies the path service.
pub struct ZombiesPlugin;

impl Plugin for ZombiesPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![NavPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<NoiseQueue>() {
			ctx.resources.insert(NoiseQueue::new());
		}
		insert_unless_present(ctx, NoisesMade::default());
		build_population(ctx);
		let stage = SimStage::Zombies;
		ctx.add_exclusive(stage, dress_zombies).run_if(dressing_is_present);
		ctx.add_exclusive(stage, give_population_wanders);
		ctx.add_system(stage, collect_players);
		ctx.add_system(stage, take_sounds);
		ctx.add_system(stage, collect_route_answers);
		ctx.add_system(stage, receive_route_answers);
		ctx.add_system(stage, drop_lost_targets);
		ctx.add_system(stage, perceive_sight);
		ctx.add_system(stage, perceive_hearing);
		ctx.add_system(stage, decide_goal);
		ctx.add_system(stage, apply_goal_changes);
		ctx.add_system(stage, start_wanders);
		ctx.add_system(stage, choose_actions);
		ctx.add_system(stage, plan_routes);
		ctx.add_system(stage, follow_routes);
		ctx.add_system(stage, apply_moves);
		ctx.add_system(stage, submit_route_requests);
		ctx.add_system(stage, store_route_tickets);
		ctx.add_system(stage, post_zombie_sounds);
	}
}

/// The population systems run in the World stage, so that the zombies they make are in place when the Zombies stage steps them (the
/// original updates the population first in the zombies' turn, with nothing between). They are always registered; each takes the
/// [`Population`](crate::ecs::resources::population::Population) resource as an optional parameter and does nothing in a world that has none.
pub(crate) fn build_population(ctx: &mut PluginCtx<'_>) {
	if !ctx.resources.contains::<WorldAgeHours>() {
		ctx.resources.insert(WorldAgeHours::default());
	}
	if !ctx.resources.contains::<ZombieTunables>() {
		ctx.resources.insert(ZombieTunables::default());
	}
	let stage = SimStage::World;
	ctx.add_system(stage, read_loaded_chunks);
	ctx.add_system(stage, read_zombies_outside);
	ctx.add_system(stage, update_population);
	ctx.add_system(stage, apply_population_changes);
}
