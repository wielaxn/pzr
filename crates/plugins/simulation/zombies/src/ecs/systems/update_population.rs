//! World stage: the population rules run on the loaded set and the zombies outside it, and say which zombies to remove and which to
//! make (spec `sim/zombie-population.md` P1 to P22).

use pz_entities::{In, Out, Res, ResMut};
use pz_stages::WorldAgeHours;
use pz_world::Terrain;

use crate::ecs::handoffs::{LoadedChunks, OutsideZombies, PopulationChanges};
use crate::ecs::resources::population::Population;
use crate::logic::population::PopulationEnv;
use crate::logic::tunables::ZombieTunables;

/// Runs one step of the population at the world's age.
pub fn update_population(
	loaded: In<LoadedChunks>,
	outside: In<OutsideZombies>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	age: Res<WorldAgeHours>,
	population: Option<ResMut<Population>>,
	mut changes: Out<PopulationChanges>,
) {
	let Some(mut population) = population else {
		return;
	};
	let population = &mut *population;
	let world = terrain.view();
	let env = PopulationEnv {
		world: &*world,
		intensity: population.intensity.as_ref(),
		zombie_tunables: &tunables,
		lore: &population.lore,
	};
	// pzr:opt D004 records of unloaded chunks are decided when the area loads again, from the time away, not hour by hour (zombie_population)
	let made = population.system.update(&outside.0, &env, age.0, &loaded.0);
	population.last = made.report.clone();
	changes.0 = made;
}
