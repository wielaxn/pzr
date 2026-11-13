//! Zombies stage: the routes accepted in this tick are searched as one batch.

use pz_entities::{Res, ResMut};
use pz_world::Terrain;

use crate::ecs::resources::path_service::PathService;

/// Answers every request accepted in this tick over the terrain as it is now, side by side when the batch is big enough (the search
/// policy of the service). The answers are the ones a search per request in turn would give.
pub fn run_path_searches(
	mut service: ResMut<PathService>,
	terrain: Res<Terrain>,
) {
	// pzr:opt D001 the routes asked in one tick are searched as one batch, side by side from two requests; answers equal one by one (nav_paths, path_batches)
	service.search_accepted(&*terrain.view());
}
