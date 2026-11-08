//! World stage: the zombies the population removed are despawned and the ones it made are spawned, at the stage boundary, before the
//! Zombies stage steps them.

use pz_entities::{Commands, In};

use crate::ecs::handoffs::PopulationChanges;

/// Despawns, then spawns, what the population asked for.
pub fn apply_population_changes(
	changes: In<PopulationChanges>,
	mut commands: Commands,
) {
	// pzr:opt D004 the zombies of a returned area are made once at the stage boundary from its records (zombie_population)
	for entity in &changes.0.despawn {
		commands.despawn(*entity);
	}
	for zombie in &changes.0.spawn {
		commands.spawn(zombie.clone().into_components());
	}
}
