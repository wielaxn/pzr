//! World stage: lets go of chunks nothing needs.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::chunk_demand::ChunkDemand;
use crate::ecs::resources::terrain::Terrain;

/// Releases loaded chunks that no demanded area touches and that nothing holds (clean and without promoted objects), as far as the
/// world's limit on loaded chunks asks for it.
pub fn release_unneeded_chunks(
	demand: Res<ChunkDemand>,
	mut terrain: ResMut<Terrain>,
) {
	terrain.release_unreferenced(&demand.areas);
}
