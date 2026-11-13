//! The zombie population of a world as a resource: the rules and what they remember, the stored intensity of chunks, the shape of the
//! area a player loads, and the options zombies are made from (spec `sim/zombie-population.md`).

use pz_core::seed::GOLDEN_SEED_TEXT;
use pz_options::SandboxVariables;
use pz_world::WorldMap;
use pz_world::ZombieFreePlace;
use pz_world::zombie_map::{
	CHUNK_SQUARES, IntensityMask, IntensityTable, MapIntensity, ZombieIntensity,
};

use crate::logic::population::sandbox_source::voronoi_noise_is_on;
use crate::logic::population::{
	ConsoleEvent, LoadedAreaShape, PopulationOptions, PopulationReport, PopulationSystem,
	PopulationTunables,
};
use crate::logic::stats::ZombieLore;

/// The population of a world, with what it reads of the map.
pub struct Population {
	/// The rules and the state.
	pub system: PopulationSystem,
	/// The stored zombie intensity of chunks.
	pub intensity: Box<dyn ZombieIntensity + Send + Sync>,
	/// The shape of the area a player loads.
	pub shape: LoadedAreaShape,
	/// The `ZombieLore` options a new zombie's stats are drawn from.
	pub lore: ZombieLore,
	/// What the last update did.
	pub last: PopulationReport,
}

impl Population {
	/// A population with the stock options over the stored zombie intensity of the chunks within `reach_chunks` of the chunk that holds
	/// `centre` (x, y in squares), read from `world` for the golden seed's mask.
	pub fn around(
		world: &WorldMap,
		seed: u64,
		centre: (i32, i32),
		reach_chunks: i32,
	) -> Population {
		Population::around_with(
			world,
			seed,
			centre,
			reach_chunks,
			PopulationOptions::default(),
			ZombieLore::STOCK,
			true,
		)
	}

	/// The same population with the options and lore a game's sandbox variables give; `voronoi_noise` is the sandbox option
	/// `ZombieVoronoiNoise` (the stock: on), which decides whether the seeded noise mask thins the stored intensity.
	pub fn around_with(
		world: &WorldMap,
		seed: u64,
		centre: (i32, i32),
		reach_chunks: i32,
		options: PopulationOptions,
		lore: ZombieLore,
		voronoi_noise: bool,
	) -> Population {
		let mask = IntensityMask::new(GOLDEN_SEED_TEXT, voronoi_noise);
		let reader = MapIntensity::new(world, &mask);
		let (chunk_x, chunk_y) =
			(centre.0.div_euclid(CHUNK_SQUARES), centre.1.div_euclid(CHUNK_SQUARES));
		let chunks = (chunk_y - reach_chunks..=chunk_y + reach_chunks).flat_map(|cy| {
			(chunk_x - reach_chunks..=chunk_x + reach_chunks).map(move |cx| (cx, cy))
		});
		let table = IntensityTable::read(&reader, chunks);
		let mut population = Population::new(seed, options, Box::new(table));
		population.lore = lore;
		population
	}

	/// The population the sandbox variables ask for (the `Zombies`, `Distribution` and `ZombieConfig.*` options, the `ZombieLore.*` options a new
	/// zombie's stats are drawn from and `ZombieVoronoiNoise`), over the stored intensity of the chunks within `reach_chunks` of the chunk that holds
	/// `centre`, with the loaded area of `shape`.
	pub fn from_sandbox(
		world: &WorldMap,
		seed: u64,
		(centre, reach_chunks): ((i32, i32), i32),
		shape: LoadedAreaShape,
		variables: &SandboxVariables,
	) -> Population {
		let mut population = Population::around_with(
			world,
			seed,
			centre,
			reach_chunks,
			PopulationOptions::from_lookup(variables),
			ZombieLore::from_lookup(variables),
			voronoi_noise_is_on(variables),
		);
		population.shape = shape;
		population
	}

	/// A population with these options, reading the stored intensity of chunks from `intensity`.
	pub fn new(
		seed: u64,
		options: PopulationOptions,
		intensity: Box<dyn ZombieIntensity + Send + Sync>,
	) -> Population {
		Population {
			system: PopulationSystem::new(seed, options, PopulationTunables::default()),
			intensity,
			shape: LoadedAreaShape::default(),
			lore: ZombieLore::STOCK,
			last: PopulationReport::default(),
		}
	}

	/// Keeps `place` free of new zombies for the next `updates` updates: the start of a new character (live-start LS11).
	pub fn register_zombie_free(
		&mut self,
		place: ZombieFreePlace,
		updates: u32,
	) {
		self.system.register_zombie_free(place, updates);
	}

	/// A console event at the world age `now_hours`.
	pub fn console_event(
		&mut self,
		event: ConsoleEvent,
		now_hours: f64,
	) {
		self.system.console_event(event, now_hours);
	}
}
