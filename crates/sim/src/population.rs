//! The zombie population in a running world: the thin wrapper that turns players' places into a loaded set and lets the population
//! rules of `pz-zombies` make and remove zombies (spec `sim/zombie-population.md`).
//!
//! State is [`PopulationService`] (the population's own state, the intensity table and the loaded-area shape). The rules are in
//! `pz_zombies::population`. This module only reads the players and the clock, calls the rules, and the rules' changes are applied
//! to the entities there.

use std::collections::BTreeSet;

use pz_actors::placement::Position;
use pz_entities::{Entities, Entity, PlayerKind, With};
use pz_world::WorldView;
use pz_world::view::ChunkPos;
use pz_world::zombie_map::ZombieIntensity;
use pz_zombies::population::{
	ConsoleEvent, LoadedAreaShape, PopulationEnv, PopulationOptions, PopulationReport,
	PopulationSystem, PopulationTunables,
};
use pz_zombies::{ZombieLore, ZombieSystem};

/// The population of a world, with what it reads of the map.
pub struct PopulationService {
	system: PopulationSystem,
	intensity: Box<dyn ZombieIntensity + Send + Sync>,
	shape: LoadedAreaShape,
	lore: ZombieLore,
	last: PopulationReport,
}

impl PopulationService {
	/// A population with these options, reading the stored intensity of chunks from `intensity`.
	pub fn new(
		seed: u64,
		options: PopulationOptions,
		intensity: Box<dyn ZombieIntensity + Send + Sync>,
	) -> PopulationService {
		PopulationService {
			system: PopulationSystem::new(seed, options, PopulationTunables::default()),
			intensity,
			shape: LoadedAreaShape::default(),
			lore: ZombieLore::STOCK,
			last: PopulationReport::default(),
		}
	}

	/// The shape of the area a player loads.
	pub fn set_loaded_area_shape(&mut self, shape: LoadedAreaShape) {
		self.shape = shape;
	}

	/// What the last update did.
	pub fn last_report(&self) -> &PopulationReport {
		&self.last
	}

	/// The population itself, for reading its state.
	pub fn system(&self) -> &PopulationSystem {
		&self.system
	}

	/// A console event at the world age `now_hours`.
	pub fn console_event(&mut self, event: ConsoleEvent, now_hours: f64) {
		self.system.console_event(event, now_hours);
	}

	/// The wrapper of the Zombies phase: the players' areas are the loaded set; the rules do the rest.
	pub(crate) fn update(
		&mut self,
		entities: &mut Entities,
		world: &dyn WorldView,
		zombies: &ZombieSystem,
		now_hours: f64,
	) {
		let loaded = loaded_set(entities, &self.shape);
		let env = PopulationEnv {
			world,
			intensity: self.intensity.as_ref(),
			zombies,
			lore: &self.lore,
		};
		self.last = self.system.update(entities, &env, now_hours, &loaded);
	}
}

/// The chunks loaded for all players: the union of the areas round each of them.
fn loaded_set(entities: &Entities, shape: &LoadedAreaShape) -> BTreeSet<ChunkPos> {
	let mut query = entities.query::<With<(Entity, &Position), &PlayerKind>>();
	let places: Vec<(f64, f64)> = query
		.iter()
		.map(|(_, position)| (position.x, position.y))
		.collect();
	shape.union_around(&places)
}
