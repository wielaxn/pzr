//! The state hash of the zombie scenes of the harness, after a fixed run, on the ways the scheduler can run the Zombies stage and with
//! the route searches of a tick spread over four workers.
//!
//! History of the constants: they were first recorded from the Zombies stage when it was one function that stepped each zombie
//! (`step_zombie`), with the zombie's mind hashed as the Debug text of its goal, phase, route, pending request and a field for an
//! answer that has since gone. The single-purpose chain of ecs.md 17.7 reproduced those first values bit for bit on the serial path,
//! on the pool with fusion off and on the pool with fusion on (crowd_round_a_wall 0x1332dce61daeb594, target_moves_away
//! 0x6092bf6d61420787, sounds_and_reactions 0xa15febc8b9c72589, sight_of_a_walking_player 0x0240cf2954b4409b, crossings
//! 0x3d88870c7297e3cd, no_route_asks_again 0xd7a5fa9f27598782, target_walks_away 0x4bf044286d799dfe). The hash then dropped the field
//! that no longer exists, and the constants below are the same states in the new form.
//!
//! Set `PRINT_STATE_HASHES=1` to print the values instead of checking them.

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;

use pz_actors::placement::Facing;
use pz_entities::Executor;
use pz_nav::{PathService, SearchPolicy};
use pz_world::ObjectKind;
use pz_world::fake::FlatObject;
use pz_zombies::SpeedOption;
use pz_zombies::headless::ZombieWorld as World;
use scenes::*;

/// Workers that answer the route requests of a tick side by side in [`Mode::ParallelSearches`].
const SEARCH_WORKERS: usize = 4;

/// How the scheduler runs the stage when a scene is hashed.
#[derive(Clone, Copy)]
enum Mode {
	Serial,
	PoolFused,
	PoolSplit,
	/// The serial executor, with every batch of route searches spread over four workers.
	ParallelSearches,
}

fn apply(
	world: &mut World,
	mode: Mode,
) {
	match mode {
		Mode::Serial => {}
		Mode::PoolFused => {
			world.runner.set_executor(Executor::Pool);
			world.runner.set_threads(4);
			world.runner.set_fusion(true);
		}
		Mode::PoolSplit => {
			world.runner.set_executor(Executor::Pool);
			world.runner.set_threads(4);
			world.runner.set_fusion(false);
		}
		Mode::ParallelSearches => {
			let mut service =
				world.runner.resources.write::<PathService>().expect("the path service");
			service.set_search_policy(SearchPolicy {
				workers: SEARCH_WORKERS,
				parallel_from: 1,
			});
		}
	}
}

/// A crowd that has to go round a wall, asking for routes and again at corners.
fn crowd_round_a_wall(mode: Mode) -> u64 {
	let mut world = world_over(arena(&wall_column(40, 10, 60)), 31);
	apply(&mut world, mode);
	let player = player_at(&mut world, 46.5, 36.5);
	for n in 0..40 {
		let x = 32.5 + f64::from(n % 8);
		let y = 28.5 + f64::from(n / 8) * 2.0;
		let zombie = zombie_at(&mut world, x, y, east(), 2, 2);
		chaser(&mut world, zombie, player);
	}
	run_seconds(&mut world, 12.0);
	world.state_hash()
}

/// The target moves to another square after the first route: the route is asked for again at the corner.
fn target_moves_away(mode: Mode) -> u64 {
	let mut world = world_over(arena(&wall_column(40, 30, 50)), 13);
	apply(&mut world, mode);
	let zombie = world.spawn_zombie(
		&lore(SpeedOption::FastShamblers, 2, 2),
		false,
		at(36.5, 40.5),
		Facing::along(1.0, 0.0),
	);
	let player = player_at(&mut world, 44.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 1.0);
	let _ = world.set_position(player, at(34.5, 46.5));
	run_seconds(&mut world, 4.0);
	world.state_hash()
}

/// Sounds at several places and times: reactions, spots and the walks to them.
fn sounds_and_reactions(mode: Mode) -> u64 {
	let mut world = open_world(41);
	apply(&mut world, mode);
	for n in 0..30 {
		let x = 20.5 + f64::from(n % 6) * 3.0;
		let y = 20.5 + f64::from(n / 6) * 3.0;
		zombie_at(&mut world, x, y, Facing::along(0.0, 1.0), 2, 2);
	}
	for round in 0..4 {
		world.post_sound(shout(26 + round * 3, 24 + round, 60, 80));
		run_seconds(&mut world, 3.0);
	}
	world.state_hash()
}

/// Players walking about in front of zombies that look different ways: noticing by sight.
fn sight_of_a_walking_player(mode: Mode) -> u64 {
	let mut world = open_world(51);
	apply(&mut world, mode);
	let player = player_at(&mut world, 30.5, 30.5);
	for n in 0..24 {
		let x = 24.5 + f64::from(n % 6) * 2.0;
		let y = 24.5 + f64::from(n / 6) * 2.0;
		let facing = Facing::along(f64::from(n % 3) - 1.0, f64::from(n % 4) - 1.5);
		world.spawn_zombie(&lore(SpeedOption::Shamblers, 3, 3), false, at(x, y), facing);
	}
	for step in 0..600 {
		let p = position(&world, player);
		let _ = world.set_position(player, at(p.x + 0.01, p.y + 0.004 * f64::from(step % 3 - 1)));
		world.step();
	}
	world.state_hash()
}

/// A closed window, a low fence, a closed door and a wall piece in the way (N17 to N20).
fn crossings(mode: Mode) -> u64 {
	let pieces = [
		vec![FlatObject::plain("window_wall_n")],
		vec![FlatObject::plain("low_fence_n")],
		vec![FlatObject::of_kind("door_n", ObjectKind::Door)],
		vec![FlatObject::plain("window_n")],
	];
	let mut hash = 0u64;
	for piece in pieces {
		let mut world = crossing_arena(piece);
		apply(&mut world, mode);
		let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
		let player = player_at(&mut world, 40.5, 42.5);
		chaser(&mut world, zombie, player);
		run_seconds(&mut world, 40.0);
		hash = hash.rotate_left(7) ^ world.state_hash();
	}
	hash
}

/// No way to the player: the zombie stands and asks again every period.
fn no_route_asks_again(mode: Mode) -> u64 {
	let ring: Vec<_> = (44..=48)
		.flat_map(|i| {
			[(44, i), (48, i), (i, 44), (i, 48)]
				.into_iter()
				.map(|(x, y)| (x, y, vec![FlatObject::plain("crate")]))
		})
		.collect();
	let mut world = world_over(arena(&ring), 14);
	apply(&mut world, mode);
	let zombie = zombie_at(&mut world, 40.5, 46.5, east(), 2, 2);
	let player = player_at(&mut world, 46.5, 46.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 30.0);
	world.state_hash()
}

/// A target walking away is dropped at about 17 squares; the zombie keeps walking to the end of its route.
fn target_walks_away(mode: Mode) -> u64 {
	let mut world = open_world(15);
	apply(&mut world, mode);
	let zombie = zombie_at(&mut world, 20.5, 40.5, east(), 2, 2);
	let player = player_at(&mut world, 28.5, 40.5);
	chaser(&mut world, zombie, player);
	for _ in 0..(30 * TICKS_PER_SECOND) {
		let p = position(&world, player);
		let _ = world.set_position(player, at(p.x + 1.2 / TICKS_PER_SECOND as f64, p.y));
		world.step();
	}
	world.state_hash()
}

type Scene = fn(Mode) -> u64;

const SCENES: [(&str, Scene, u64); 7] = [
	("crowd_round_a_wall", crowd_round_a_wall, 0x5819f27d59247c94),
	("target_moves_away", target_moves_away, 0xbbc047eda62c5d03),
	("sounds_and_reactions", sounds_and_reactions, 0xa9f07ae8fa67c709),
	("sight_of_a_walking_player", sight_of_a_walking_player, 0x4710b87992aff597),
	("crossings", crossings, 0x441366df2e3f6f44),
	("no_route_asks_again", no_route_asks_again, 0x713664f1e630e6ca),
	("target_walks_away", target_walks_away, 0x1384afadeb3fec26),
];

fn check_all(mode: Mode) {
	let printing = std::env::var_os("PRINT_STATE_HASHES").is_some();
	for (name, scene, recorded) in SCENES {
		let hash = scene(mode);
		if printing {
			println!("{name}: {hash:#018x}");
		} else {
			assert_eq!(hash, recorded, "{name}");
		}
	}
}

#[test]
fn the_serial_path_reproduces_the_recorded_hashes() {
	check_all(Mode::Serial);
}

#[test]
fn the_pool_with_fusion_reproduces_the_recorded_hashes() {
	check_all(Mode::PoolFused);
}

#[test]
fn the_pool_without_fusion_reproduces_the_recorded_hashes() {
	check_all(Mode::PoolSplit);
}

#[test]
fn route_searches_spread_over_four_workers_reproduce_the_recorded_hashes() {
	check_all(Mode::ParallelSearches);
}
