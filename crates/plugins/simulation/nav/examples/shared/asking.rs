//! A plugin that asks for routes the way a plugin of characters does: the routes put in `AskedRoutes` are handed to the path service in the
//! Zombies stage of the next tick.

use pz_entities::{Out, Plugin, PluginCtx, PluginKey, ResMut, deps};
use pz_nav::{NavPlugin, PathAsk, PathRequests};
use pz_stages::SimStage;

/// The routes to ask for in the next tick.
#[derive(Default)]
pub struct AskedRoutes(pub Vec<PathAsk>);

/// Hands the routes in [`AskedRoutes`] to the path service, once.
pub struct AskingPlugin;

impl Plugin for AskingPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![NavPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(AskedRoutes::default());
		ctx.add_system(SimStage::Zombies, hand_on_asked_routes);
	}
}

fn hand_on_asked_routes(
	mut asked: ResMut<AskedRoutes>,
	mut requests: Out<PathRequests>,
) {
	requests.0.append(&mut asked.0);
}
