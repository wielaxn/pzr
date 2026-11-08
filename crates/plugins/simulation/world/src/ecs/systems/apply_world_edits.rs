//! World stage: the boundary step that applies the recorded edits to the terrain.

use pz_entities::Resources;
use pz_entities::hecs::World as Entities;

use crate::ecs::resources::refused_edits::RefusedEdits;
use crate::ecs::resources::terrain::Terrain;
use crate::ecs::systems::record_state_changes::requests_are_waiting;
use crate::logic::edit::WorldCommands;

/// Applies every recorded edit in order and empties the list. An edit that is refused changes nothing and is kept in
/// [`RefusedEdits`]; the rest carry on. Promotion and removal reach into the entity store, so the system is exclusive.
pub fn apply_world_edits(
	entities: &mut Entities,
	resources: &Resources,
) {
	let (Some(mut terrain), Some(mut commands), Some(mut refused)) = (
		resources.write::<Terrain>(),
		resources.write::<WorldCommands>(),
		resources.write::<RefusedEdits>(),
	) else {
		return;
	};
	// pzr:dev D009 recorded world edits are applied once per tick in the World stage, not after every phase as the earlier engine did
	let applied = terrain.apply(&mut commands, entities);
	refused.0.extend(applied.refused);
}

// pzr:opt D005 the edit step runs only when an edit is recorded or a request is waiting (world_doors, map_files)
/// The system runs only when an edit is recorded, or a request is waiting to become one (a run condition is read once, at the start of
/// the stage, before the request has been recorded).
pub fn edits_are_pending(resources: &Resources) -> bool {
	let recorded = resources.read::<WorldCommands>().is_some_and(|commands| !commands.is_empty());
	recorded || requests_are_waiting(resources)
}
