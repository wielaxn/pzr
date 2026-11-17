//! The path follower of the player: the walks the Lua gives the player (`getPathFindBehavior2():pathToLocation`) are routed by the path service and
//! walked as if the keys gave the direction (spec player-locomotion PL-P1 to PL-P6).

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_nav::PathService;
use pz_nav::ecs::systems::deliver_path_answers::deliver_path_answers;
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::plugin::PlayerPlugin;
use crate::ecs::systems::ask_player_routes::ask_player_routes;
use crate::ecs::systems::follow_player_routes::follow_player_routes;
use crate::ecs::systems::player_input::player_input;

/// Gives the player a path follower. It asks the path service for its routes at once, as a caller outside the zombies' handoff does, so it has the
/// service and its delivery step of its own when no nav plugin is in the app (a game with no zombies that think); with the nav plugin the two
/// deliver the answers that are due between them.
pub struct PathFollowPlugin;

impl Plugin for PathFollowPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![PlayerPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, PathService::new());
		ctx.add_system(SimStage::Nav, deliver_path_answers);
		ctx.add_system(SimStage::Movement, ask_player_routes).before(player_input);
		ctx.add_system(SimStage::Movement, follow_player_routes)
			.after(ask_player_routes)
			.before(player_input);
	}
}
