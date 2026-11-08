//! The nav plugin: the path service as a resource, the systems that accept and search the routes asked for in the Zombies stage, and the
//! delivery system in the Nav stage.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::SimStage;
use pz_world::WorldPlugin;

use crate::ecs::resources::path_service::PathService;
use crate::ecs::systems::accept_path_requests::accept_path_requests;
use crate::ecs::systems::deliver_path_answers::deliver_path_answers;
use crate::ecs::systems::run_path_searches::run_path_searches;

/// Gives an app a [`PathService`]: the routes asked for in a tick (the `PathRequests` handoff, made by one system of the asking plugin in
/// the Zombies stage or an earlier one) are given tickets and searched as a batch, and their answers are handed back in the Nav stage.
pub struct NavPlugin;

impl Plugin for NavPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![WorldPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<PathService>() {
			ctx.resources.insert(PathService::new());
		}
		ctx.add_system(SimStage::Zombies, accept_path_requests);
		ctx.add_system(SimStage::Zombies, run_path_searches).after(accept_path_requests);
		ctx.add_system(SimStage::Nav, deliver_path_answers);
	}
}
