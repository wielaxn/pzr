//! The zombie population in a running world: the Zombies phase gives it the players' loaded areas and the world age (spec
//! `sim/zombie-population.md` P8, P12, P20, P21; design `zombies.md`, "Population").
//!
//! The rules themselves are tested in `pz-zombies`; these tests check the wrapper: players make the loaded set, the clock gives the age,
//! and the same seed gives the same world.

use std::collections::HashMap;

use pz_actors::placement::Position;
use pz_entities::{PlayerKind, ZombieKind};
use pz_sim::{PopulationService, World, WorldConfig, WorldSetup};
use pz_world::view::ChunkPos;
use pz_world::zombie_map::ZombieIntensity;
use pz_zombies::population::PopulationOptions;

/// Every chunk of a square of chunks round the origin has intensity 2.
struct Town;

impl ZombieIntensity for Town {
	fn zombie_intensity(&self, chunk: ChunkPos) -> u8 {
		u8::from((-40..40).contains(&chunk.0) && (-40..40).contains(&chunk.1)) * 2
	}
}

fn world(seed: u64) -> World {
	let mut world = World::with_setup(
		WorldConfig {
			mode: pz_sim::SimMode::Server,
			seed,
			start_time: pz_core::GameTime::default(),
		},
		WorldSetup::default(),
	);
	world.enable_population(PopulationService::new(
		seed,
		PopulationOptions::default(),
		Box::new(Town),
	));
	world
}

fn player_at(world: &mut World, x: f64, y: f64) -> pz_entities::Handle {
	let handle = world.entities_mut().spawn::<PlayerKind, _>(());
	world
		.place_character(handle, Position { x, y, level: 0 })
		.expect("the player exists");
	handle
}

fn zombie_places(world: &World) -> Vec<(f64, f64)> {
	let mut places: Vec<_> = world
		.entities()
		.ids_of_kind::<ZombieKind>()
		.into_iter()
		.filter_map(|id| {
			world
				.entities()
				.get::<Position>(id)
				.ok()
				.map(|p| (p.x, p.y))
		})
		.collect();
	places.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
	places
}

// spec: P2, P8. A player's loaded area is populated on the first update, about half a zombie per chunk of intensity 2 (0.47).
#[test]
fn a_player_loads_an_area_and_it_is_populated() {
	let mut world = world(1);
	player_at(&mut world, 0.5, 0.5);
	world.run_ticks(1);
	let count = zombie_places(&world).len() as f64;
	// 24 by 16 chunks of intensity 2: 384 x 0.47 = 180, five sigma 5 x 9.8.
	assert!((count - 180.0).abs() < 60.0, "{count}");
}

// spec: P20. The area a player stands in does not change while the clock runs.
#[test]
fn a_watched_area_stays_as_it_is_over_hours() {
	let mut world = world(2);
	player_at(&mut world, 0.5, 0.5);
	world.run_ticks(1);
	let before = zombie_places(&world);
	world.set_clock_time(3, 12.0);
	world.run_ticks(5);
	assert_eq!(zombie_places(&world), before);
}

// spec: P8, P12. A player who walks away leaves records and the zombies come back on their squares when the player returns.
#[test]
fn leaving_and_returning_gives_the_zombies_back_on_their_squares() {
	let mut world = world(3);
	let player = player_at(&mut world, 0.5, 0.5);
	world.run_ticks(1);
	let before = zombie_places(&world);
	world
		.set_position(
			player,
			Position {
				x: 4000.5,
				y: 4000.5,
				level: 0,
			},
		)
		.expect("the player exists");
	world.run_ticks(1);
	let at_home: Vec<_> = zombie_places(&world)
		.into_iter()
		.filter(|p| p.0 < 1000.0)
		.collect();
	assert!(at_home.is_empty(), "the old area has only records");
	world.set_clock_time(0, 20.0);
	world
		.set_position(
			player,
			Position {
				x: 0.5,
				y: 0.5,
				level: 0,
			},
		)
		.expect("the player exists");
	world.run_ticks(1);
	let after: Vec<_> = zombie_places(&world)
		.into_iter()
		.filter(|p| p.0 < 1000.0)
		.collect();
	let kept = before
		.iter()
		.filter(|b| {
			after
				.iter()
				.any(|a| (a.0 - b.0).abs() < 0.2 && (a.1 - b.1).abs() < 0.2)
		})
		.count();
	assert!(
		kept as f64 > 0.8 * before.len() as f64,
		"{kept} of {}",
		before.len()
	);
}

// spec: P21. A second player on the same square adds nothing.
#[test]
fn a_second_player_on_the_same_square_adds_no_zombie() {
	let mut world = world(4);
	player_at(&mut world, 0.5, 0.5);
	world.run_ticks(1);
	let before = zombie_places(&world);
	player_at(&mut world, 1.5, 0.5);
	world.run_ticks(3);
	assert_eq!(zombie_places(&world), before);
}

// time-and-determinism: the same seed gives the same zombies; another seed other ones.
#[test]
fn the_same_seed_gives_the_same_zombies() {
	let run = |seed: u64| {
		let mut world = world(seed);
		player_at(&mut world, 0.5, 0.5);
		world.run_ticks(2);
		zombie_places(&world)
	};
	let first: HashMap<_, _> = run(9)
		.into_iter()
		.map(|p| ((p.0 as i64, p.1 as i64), ()))
		.collect();
	let second: HashMap<_, _> = run(9)
		.into_iter()
		.map(|p| ((p.0 as i64, p.1 as i64), ()))
		.collect();
	assert_eq!(first, second);
	assert_ne!(run(9), run(10));
}
