//! The Zombies stage on the scheduler: the chain of single-purpose systems moves zombies the way one pass does
//! (spec `sim/noise-hearing.md` N1 to N9, `sim/navigation.md` N16 to N22), and the population systems of the World stage fill the
//! loaded area.

use pz_actors::placement::{Facing, Position};
use pz_entities::Executor;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::view::ChunkPos;
use pz_world::zombie_map::ZombieIntensity;
use pz_zombies::headless::ZombieWorld;
use pz_zombies::logic::population::PopulationOptions;
use pz_zombies::{
	AcuityOption, Population, Sound, SoundSource, SpeedOption, ZombieLore, ZombieState,
};

const SIDE: i32 = 40;
const SECONDS: f64 = 1.0;
const FULL_INTENSITY: u8 = 10;

fn open_ground() -> FlatWorld {
	let mut flat =
		FlatWorld::new(flat_catalog_with_types(&[("floor", None, &["solidfloor"], &[])]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			flat = flat.with_square((x, y, 0), &[FlatObject::plain("floor")]);
		}
	}
	flat
}

fn at(
	x: f64,
	y: f64,
) -> Position {
	Position {
		x,
		y,
		level: 0,
	}
}

fn lore() -> ZombieLore {
	ZombieLore {
		speed: SpeedOption::Shamblers,
		sight: AcuityOption::Fixed(2),
		hearing: AcuityOption::Fixed(2),
		..ZombieLore::STOCK
	}
}

#[test]
fn a_zombie_that_noticed_a_player_walks_to_them_by_a_route() {
	let mut world = ZombieWorld::new(open_ground(), 7);
	let player = world.spawn_player(at(30.5, 20.5));
	let zombie = world.spawn_zombie(&lore(), false, at(20.5, 20.5), Facing::along(1.0, 0.0));
	world.make_zombie_notice(zombie, player).expect("both exist");
	world.run_seconds(8.0 * SECONDS).expect("a positive time");
	let here = world.position(zombie).expect("it has a place");
	assert!(here.x > 22.0, "it walked east: {here:?}");
	assert_ne!(world.zombie_state(zombie).expect("exists"), ZombieState::Idle);
}

#[test]
fn a_free_zombie_in_hearing_range_responds_to_a_sound() {
	let mut world = ZombieWorld::new(open_ground(), 11);
	let zombie = world.spawn_zombie(&lore(), false, at(20.5, 20.5), Facing::along(1.0, 0.0));
	world.post_sound(Sound {
		x: 24,
		y: 20,
		level: 0,
		radius: 30,
		volume: 30,
		source: SoundSource::Player,
	});
	assert_eq!(world.sounds_waiting(), 1);
	world.run_seconds(6.0 * SECONDS).expect("a positive time");
	assert_eq!(world.sounds_waiting(), 0, "the zombies took the sound");
	let mind = world.zombie_mind(zombie).expect("it has a mind");
	assert!(!mind.is_free(), "it responded: {mind:?}");
}

struct Everywhere;

impl ZombieIntensity for Everywhere {
	fn zombie_intensity(
		&self,
		_chunk: ChunkPos,
	) -> u8 {
		FULL_INTENSITY
	}
}

#[test]
fn the_population_fills_the_area_round_a_player() {
	let options = PopulationOptions {
		toughness: 2,
		..PopulationOptions::default()
	};
	let population = Population::new(5, options, Box::new(Everywhere));
	let mut world = ZombieWorld::with_population(open_ground(), 3, population);
	world.spawn_player(at(20.5, 20.5));
	world.run_ticks(1);
	let zombies = world.zombie_count();
	assert!(zombies > 0, "the loaded area was populated");
	let report = world.runner.resources.read::<Population>().expect("population").last.clone();
	assert_eq!(report.made_outdoor + report.made_indoor, zombies);
}

#[test]
fn the_zombies_stage_runs_its_systems_in_the_documented_order() {
	let world = ZombieWorld::new(open_ground(), 1);
	let order = world.runner.order(pz_stages::SimStage::Zombies);
	let expected = [
		"zombies::collect_players",
		"zombies::take_sounds",
		"zombies::collect_route_answers",
		"zombies::receive_route_answers",
		"zombies::drop_lost_targets",
		"zombies::perceive_sight",
		"zombies::perceive_hearing",
		"zombies::decide_goal",
		"zombies::apply_goal_changes",
		"zombies::choose_actions",
		"zombies::plan_routes",
		"zombies::follow_routes",
		"zombies::apply_moves",
		"zombies::submit_route_requests",
		"nav::accept_path_requests",
		"nav::run_path_searches",
		"zombies::store_route_tickets",
		"zombies::post_zombie_sounds",
	];
	let position = |name: &str| order.iter().position(|n| *n == name).expect(name);
	for pair in expected.windows(2) {
		assert!(position(pair[0]) < position(pair[1]), "{pair:?} in {order:?}");
	}
}

/// Where every zombie stands after a run, in the order they were spawned.
fn crowd_positions(executor: Option<(Executor, usize, bool)>) -> Vec<(f64, f64)> {
	const CROWD: usize = 40;
	const TICKS: u64 = 400;
	let mut world = ZombieWorld::new(open_ground(), 21);
	if let Some((executor, threads, fusion)) = executor {
		world.runner.set_executor(executor);
		world.runner.set_threads(threads);
		world.runner.set_fusion(fusion);
	}
	let player = world.spawn_player(at(30.5, 20.5));
	let zombies: Vec<_> = (0..CROWD)
		.map(|n| {
			let place = at(10.5 + (n % 8) as f64, 12.5 + (n / 8) as f64);
			world.spawn_zombie(&lore(), false, place, Facing::along(1.0, 0.0))
		})
		.collect();
	for zombie in &zombies {
		world.make_zombie_notice(*zombie, player).expect("exist");
	}
	world.run_ticks(TICKS);
	zombies
		.iter()
		.map(|z| {
			let here = world.position(*z).expect("place");
			(here.x, here.y)
		})
		.collect()
}

#[test]
fn every_executor_gives_the_same_crowd() {
	let serial = crowd_positions(None);
	assert_eq!(serial, crowd_positions(Some((Executor::Pool, 4, true))));
	assert_eq!(serial, crowd_positions(Some((Executor::Pool, 4, false))));
	assert_eq!(serial, crowd_positions(Some((Executor::Auto, 2, true))));
}
