//! Reads which chunks of the world changed since the net layer last looked.

use pz_entities::Resources;
use pz_entities::{Res, ResMut};
use pz_world::Terrain;

use crate::ecs::handoffs::ChangedChunks;
use crate::ecs::resources::chunk_cursor::ChunkCursor;
use crate::logic::changes::changed_since;

/// Runs while a client is connected: with nobody to tell there is nothing to read, and the first client to connect sees every chunk as
/// changed, which is what it needs.
pub fn a_client_is_connected(resources: &Resources) -> bool {
	resources
		.read::<crate::ecs::resources::sessions::Sessions>()
		.is_some_and(|sessions| !sessions.0.is_empty())
}

/// The world plugin sets a chunk's revision on every edit; the chunks whose revision is not the one in the cursor are the changed ones,
/// and the cursor moves to what was read. Without the world plugin nothing is read.
pub fn collect_changed_chunks(
	terrain: Option<Res<Terrain>>,
	mut cursor: ResMut<ChunkCursor>,
) -> ChangedChunks {
	let Some(terrain) = terrain else {
		return ChangedChunks::default();
	};
	let view = terrain.view();
	let loaded = view.loaded_chunks().map(|chunk| (chunk.pos(), chunk.revision()));
	let changed = changed_since(&cursor.0, loaded);
	for (pos, revision) in &changed {
		cursor.0.insert(*pos, *revision);
	}
	ChangedChunks(changed.into_iter().map(|(pos, _)| pos).collect())
}
