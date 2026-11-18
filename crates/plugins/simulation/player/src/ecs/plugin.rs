//! The player plugin: the keys resource and the systems of the player's movement.

use pz_actors::ActorsPlugin;
use pz_actors::ecs::systems::set_speed_variables::set_speed_variables;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_options::ControlOptions;
use pz_stages::{SimStage, WorldSeedNumber, insert_unless_present};
use pz_world::WorldPlugin;
use pz_world::ecs::systems::apply_world_edits::apply_world_edits;
use pz_world::ecs::systems::make_demanded_chunks::make_demanded_chunks;

use crate::ecs::resources::aim_rules::AimRules;
use crate::ecs::resources::context_requests::ContextRequests;
use crate::ecs::resources::hand_requests::HandRequests;
use crate::ecs::resources::interact_key::InteractKey;
use crate::ecs::resources::keys::PlayerKeys;
use crate::ecs::resources::player_aim::PlayerAim;
use crate::ecs::resources::player_demand::PlayerDemand;
use crate::ecs::resources::player_speed_source::PlayerSpeedSource;
use crate::ecs::resources::smooth_stop::SmoothStop;
use crate::ecs::resources::strafe_by_clips::StrafeByClips;
use crate::ecs::resources::wall_clearance::WallClearance;
use crate::ecs::systems::add_roof_floors_over_players::add_roof_floors_over_players;
use crate::ecs::systems::character_separation::character_separation;
use crate::ecs::systems::demand_squares_around_players::demand_squares_around_players;
use crate::ecs::systems::player_aim::player_aim;
use crate::ecs::systems::player_collision::player_collision;
use crate::ecs::systems::player_gait::player_gait;
use crate::ecs::systems::player_ground::player_ground;
use crate::ecs::systems::player_height::player_height;
use crate::ecs::systems::release_broken_weapon::release_broken_weapon;
use crate::ecs::systems::player_interact::player_interact;
use crate::ecs::systems::player_input::player_input;
use crate::ecs::systems::player_speed_variables::player_speed_variables;
use crate::ecs::systems::player_step::player_step;
use crate::ecs::systems::player_strafe_variables::player_strafe_variables;
use crate::ecs::systems::player_turning::player_turning;
use crate::ecs::systems::player_vault_start::player_vault_start;
use crate::ecs::systems::player_wall_hit::player_wall_hit;
use crate::ecs::systems::publish_character_state::publish_character_state;
use crate::types::PlayerControls;

/// Gives an app the local player's movement: the [`PlayerKeys`] and [`PlayerAim`] the host sets, the systems of the World and Movement stages, and the
/// handoffs between them.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ActorsPlugin, WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, PlayerKeys::default());
		insert_unless_present(ctx, PlayerAim::default());
		insert_unless_present(ctx, AimRules::default());
		insert_unless_present(ctx, StrafeByClips::default());
		insert_unless_present(ctx, PlayerDemand::default());
		insert_unless_present(ctx, PlayerSpeedSource::default());
		insert_unless_present(ctx, WallClearance::default());
		insert_unless_present(ctx, SmoothStop::default());
		insert_unless_present(ctx, PlayerControls::default());
		insert_unless_present(ctx, InteractKey::default());
		insert_unless_present(ctx, ContextRequests::default());
		insert_unless_present(ctx, HandRequests::default());
		// The vault's stumble draws from the world seed, like every stage's random streams.
		insert_unless_present(ctx, WorldSeedNumber(0));
		insert_unless_present(ctx, ControlOptions::default());
		ctx.add_system(SimStage::World, demand_squares_around_players).before(make_demanded_chunks);
		ctx.add_system(SimStage::World, add_roof_floors_over_players)
			.after(make_demanded_chunks)
			.before(apply_world_edits);
		build_movement_stage(ctx);
	}
}

fn build_movement_stage(ctx: &mut PluginCtx<'_>) {
	let stage = SimStage::Movement;
	ctx.add_system(stage, player_input);
	ctx.add_system(stage, player_aim).after(player_input);
	ctx.add_system(stage, player_ground).before(set_speed_variables);
	ctx.add_system(stage, player_speed_variables).after(set_speed_variables);
	ctx.add_system(stage, release_broken_weapon).after(player_aim);
	ctx.add_system(stage, player_gait).after(player_speed_variables).after(player_aim);
	ctx.add_system(stage, player_turning).after(player_gait);
	ctx.add_system(stage, player_strafe_variables).after(player_turning);
	ctx.add_system(stage, player_step).after(player_strafe_variables);
	ctx.add_system(stage, player_collision).after(player_step);
	ctx.add_system(stage, player_vault_start).after(player_collision);
	ctx.add_system(stage, player_wall_hit).after(player_collision);
	ctx.add_system(stage, player_height).after(player_vault_start);
	ctx.add_system(stage, player_interact).after(player_collision).after(player_turning);
	ctx.add_system(stage, character_separation).after(player_collision);
	ctx.add_system(stage, publish_character_state).after(player_gait);
}
