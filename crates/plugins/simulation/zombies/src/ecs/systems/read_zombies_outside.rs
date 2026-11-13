//! World stage: the zombies standing outside the loaded chunks are the ones the population turns into records (population P8).

use pz_actors::placement::Position;
use pz_entities::hecs::{Entity, With};
use pz_entities::{In, Out, Query, Res};
use pz_world::{SquarePos, WorldView};

use crate::ecs::handoffs::{LoadedChunks, OutsideZombies};
use crate::ecs::resources::population::Population;
use crate::logic::population::{
	ZombieLook, ZombieRecord, ZombieSnapshot, chunk_of_position, unknown_look,
};
use crate::logic::stats::ZombieStats;
use pz_world::Terrain;

/// The zombies the population reads: where each stands and the look it was made with, if it has one.
type ZombiesToRead =
	With<(Entity, &'static Position, Option<&'static ZombieLook>), &'static ZombieStats>;

/// Hands on every zombie outside the loaded set, with what would be kept of it.
pub fn read_zombies_outside(
	population: Option<Res<Population>>,
	loaded: In<LoadedChunks>,
	terrain: Res<Terrain>,
	mut zombies: Query<ZombiesToRead>,
	mut outside: Out<OutsideZombies>,
) {
	if population.is_none() {
		return;
	}
	let world = terrain.view();
	for (entity, position, look) in zombies.iter() {
		if !loaded.0.contains(&chunk_of_position(position)) {
			outside.0.push(snapshot_of(entity, (position, look), &*world));
		}
	}
}

/// A zombie as the population rules see it when it stands outside the loaded set.
pub fn snapshot_of(
	entity: Entity,
	(position, look): (&Position, Option<&ZombieLook>),
	world: &dyn WorldView,
) -> ZombieSnapshot {
	let (x, y, level) = position.square();
	ZombieSnapshot {
		id: entity,
		record: ZombieRecord {
			position: *position,
			look: look.cloned().unwrap_or_else(unknown_look),
			indoor: world.room_at(SquarePos::new(x, y, level)).is_some(),
		},
	}
}
