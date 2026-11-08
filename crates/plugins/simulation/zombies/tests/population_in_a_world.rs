//! The zombie population in a running world: the World stage gives it the players' loaded areas and the world age (spec
//! `sim/zombie-population.md` P8, P12, P20, P21).
//!
//! The rules themselves are tested in the plugin's `logic`; these tests check the wiring: players make the loaded set, the world age
//! comes from its resource, and the same seed gives the same world.

use std::collections::HashMap;

use pz_actors::placement::Position;
use pz_entities::hecs::{Entity, With};
use pz_stages::WorldAgeHours;
use pz_world::fake::{FlatWorld, flat_catalog};
use pz_world::view::ChunkPos;
use pz_world::zombie_map::ZombieIntensity;
use pz_zombies::headless::ZombieWorld;
use pz_zombies::logic::population::PopulationOptions;
use pz_zombies::{Population, ZombieStats};

/// Chunks of the town have this stored intensity, the rest of the map none.
const TOWN_INTENSITY: u8 = 2;
/// The town is the square of chunks round the origin that reaches this far each way.
const TOWN_HALF_WIDTH_CHUNKS: i32 = 40;
/// A player this far from the origin is far outside the town's loaded area, and its zombies are only records.
const FAR_AWAY: f64 = 4000.5;
/// World age in hours at night 3, noon (the day starts at seven in the morning), and at night 0, eight in the evening.
const NIGHT_THREE_NOON: f64 = 3.0 * 24.0 + 5.0;
const NIGHT_ZERO_EVENING: f64 = 13.0;
/// The old zombies come back on their squares within this distance.
const SAME_SQUARE_TOLERANCE: f64 = 0.2;

struct Town;

impl ZombieIntensity for Town {
	fn zombie_intensity(
		&self,
		chunk: ChunkPos,
	) -> u8 {
		let inside = (-TOWN_HALF_WIDTH_CHUNKS..TOWN_HALF_WIDTH_CHUNKS).contains(&chunk.0)
			&& (-TOWN_HALF_WIDTH_CHUNKS..TOWN_HALF_WIDTH_CHUNKS).contains(&chunk.1);
		u8::from(inside) * TOWN_INTENSITY
	}
}

fn world(seed: u64) -> ZombieWorld {
	let population = Population::new(seed, PopulationOptions::default(), Box::new(Town));
	ZombieWorld::with_population(FlatWorld::new(flat_catalog(&[])), seed, population)
}

fn player_at(
	world: &mut ZombieWorld,
	x: f64,
	y: f64,
) -> Entity {
	world.spawn_player(Position {
		x,
		y,
		level: 0,
	})
}

fn set_age(
	world: &ZombieWorld,
	hours: f64,
) {
	world.runner.resources.write::<WorldAgeHours>().expect("the world age").0 = hours;
}

fn zombie_places(world: &ZombieWorld) -> Vec<(f64, f64)> {
	let mut query = world.runner.world.query::<With<&Position, &ZombieStats>>();
	let mut places: Vec<(f64, f64)> = query.iter().map(|place| (place.x, place.y)).collect();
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
	set_age(&world, NIGHT_THREE_NOON);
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
	let place = |x, y| Position {
		x,
		y,
		level: 0,
	};
	world.set_position(player, place(FAR_AWAY, FAR_AWAY)).expect("the player exists");
	world.run_ticks(1);
	let at_home: Vec<_> = zombie_places(&world).into_iter().filter(|p| p.0 < 1000.0).collect();
	assert!(at_home.is_empty(), "the old area has only records");
	set_age(&world, NIGHT_ZERO_EVENING);
	world.set_position(player, place(0.5, 0.5)).expect("the player exists");
	world.run_ticks(1);
	let after: Vec<_> = zombie_places(&world).into_iter().filter(|p| p.0 < 1000.0).collect();
	let near = |a: &(f64, f64), b: &(f64, f64)| {
		(a.0 - b.0).abs() < SAME_SQUARE_TOLERANCE && (a.1 - b.1).abs() < SAME_SQUARE_TOLERANCE
	};
	let kept = before.iter().filter(|b| after.iter().any(|a| near(a, b))).count();
	assert!(kept as f64 > 0.8 * before.len() as f64, "{kept} of {}", before.len());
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
	let squares = |places: Vec<(f64, f64)>| -> HashMap<(i64, i64), ()> {
		places.into_iter().map(|p| ((p.0 as i64, p.1 as i64), ())).collect()
	};
	assert_eq!(squares(run(9)), squares(run(9)));
	assert_ne!(run(9), run(10));
}
