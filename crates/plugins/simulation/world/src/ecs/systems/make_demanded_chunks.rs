//! World stage: makes the chunks the tick needs.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::chunk_demand::ChunkDemand;
use crate::ecs::resources::terrain::Terrain;

/// Makes the chunks that cover each demanded area and are not loaded yet. Reading the world never loads, so this is the one place
/// chunks appear.
pub fn make_demanded_chunks(
	demand: Res<ChunkDemand>,
	mut terrain: ResMut<Terrain>,
) {
	for &area in &demand.areas {
		terrain.ensure_area(area);
	}
}

/// The system runs only when some area is demanded.
pub fn some_area_is_demanded(resources: &pz_entities::Resources) -> bool {
	resources.read::<ChunkDemand>().is_some_and(|demand| !demand.areas.is_empty())
}
