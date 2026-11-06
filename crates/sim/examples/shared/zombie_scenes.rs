//! Hand-built scenes for the zombie harness and tests: an arena of floor squares, zombies and players put in it, and small readers.
//! Shared by `tests/zombies.rs` and the example `zombie_probe`, which include it with `#[path]`, so the scenes of the tests and of the
//! harness are one piece of code.
#![allow(dead_code)] // each includer uses some of the helpers

use pz_actors::placement::{Facing, Position};
use pz_core::GameTime;
use pz_entities::{Handle, PlayerKind};
use pz_sim::{SimMode, World, WorldConfig, WorldSetup};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_zombies::{AcuityOption, Sound, SoundSource, SpeedOption, ZombieLore, ZombieState};

type Tile = (
	&'static str,
	Option<&'static str>,
	&'static [&'static str],
	&'static [&'static str],
);

pub const TILES: [Tile; 8] = [
	("floor", None, &["solidfloor"], &[]),
	("wall_n", None, &["collideN", "cutN"], &["WallN"]),
	("low_fence_n", None, &["collideN", "HoppableN"], &[]),
	("door_n", Some("doorN"), &["collideN", "doorN"], &[]),
	("hole_n", None, &["collideN", "WindowN"], &[]),
	(
		"window_wall_n",
		None,
		&["collideN", "windowN", "WindowN"],
		&[],
	),
	("window_n", None, &["windowN", "WindowN"], &[]),
	("crate", None, &["solid"], &[]),
];

pub const SIDE: i32 = 80;
pub const TICKS_PER_SECOND: u64 = 60;

/// Squares to put on top of the floor: `(x, y, objects)`.
pub type Extra = (i32, i32, Vec<FlatObject>);

pub fn arena(extra: &[Extra]) -> FlatWorld {
	let mut flat = FlatWorld::new(flat_catalog_with_types(&TILES));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor")];
			for (ex, ey, more) in extra {
				if (*ex, *ey) == (x, y) {
					objects.extend(more.iter().cloned());
				}
			}
			flat = flat.with_square((x, y, 0), &objects);
		}
	}
	flat
}

pub fn world_over(flat: FlatWorld, seed: u64) -> World {
	World::with_setup(
		WorldConfig {
			mode: SimMode::Client,
			seed,
			start_time: GameTime::default(),
		},
		WorldSetup {
			terrain: Some(Box::new(flat)),
			..WorldSetup::default()
		},
	)
}

pub fn open_world(seed: u64) -> World {
	world_over(arena(&[]), seed)
}

pub fn at(x: f64, y: f64) -> Position {
	Position { x, y, level: 0 }
}

pub fn east() -> Facing {
	Facing::along(1.0, 0.0)
}

pub fn lore(speed: SpeedOption, sight: u8, hearing: u8) -> ZombieLore {
	ZombieLore {
		speed,
		sight: AcuityOption::Fixed(sight),
		hearing: AcuityOption::Fixed(hearing),
		..ZombieLore::STOCK
	}
}

pub fn zombie_at(
	world: &mut World,
	x: f64,
	y: f64,
	facing: Facing,
	sight: u8,
	hearing: u8,
) -> Handle {
	world.spawn_zombie(
		&lore(SpeedOption::Shamblers, sight, hearing),
		false,
		at(x, y),
		facing,
	)
}

pub fn player_at(world: &mut World, x: f64, y: f64) -> Handle {
	let handle = world.entities_mut().spawn::<PlayerKind, _>(());
	world
		.place_character(handle, at(x, y))
		.expect("the player exists");
	handle
}

/// A zombie that has been made to notice the player, as the oracle's scripts did.
pub fn chaser(world: &mut World, zombie: Handle, player: Handle) -> Handle {
	world
		.make_zombie_notice(zombie, player)
		.expect("both exist");
	zombie
}

pub fn shout(x: i32, y: i32, radius: u32, volume: u32) -> Sound {
	Sound {
		x,
		y,
		level: 0,
		radius,
		volume,
		source: SoundSource::Player,
	}
}

pub fn run_seconds(world: &mut World, seconds: f64) {
	world
		.run_seconds(seconds)
		.expect("a positive number of seconds");
}

pub fn seconds_of(ticks: u64) -> f64 {
	ticks as f64 / TICKS_PER_SECOND as f64
}

pub fn state(world: &World, zombie: Handle) -> ZombieState {
	world.zombie_state(zombie).expect("the zombie exists")
}

pub fn position(world: &World, who: Handle) -> Position {
	world.position(who).expect("it has a place")
}

/// Runs until `done` or `limit_s` seconds, returning the seconds it took, or `None` when it never was.
pub fn seconds_until(
	world: &mut World,
	limit_s: f64,
	mut done: impl FnMut(&World) -> bool,
) -> Option<f64> {
	let limit = (limit_s * TICKS_PER_SECOND as f64) as u64;
	for ticks in 0..limit {
		if done(world) {
			return Some(seconds_of(ticks));
		}
		world.step();
	}
	None
}

pub fn wall_column(x: i32, from: i32, to: i32) -> Vec<Extra> {
	(from..=to)
		.map(|y| (x, y, vec![FlatObject::plain("crate")]))
		.collect()
}

pub fn crossing_arena(object_below: Vec<FlatObject>) -> World {
	// a wall across the arena at row 40 except one square, 40, 40, where the north edge has the given objects
	let mut extra: Vec<Extra> = (0..SIDE)
		.map(|x| (x, 40, vec![FlatObject::plain("wall_n")]))
		.collect();
	extra.retain(|(x, _, _)| *x != 40);
	extra.push((40, 40, object_below));
	world_over(arena(&extra), 16)
}

/// Seconds the zombie spends in each state while it follows the player, in the order the states come.
pub fn state_durations(world: &mut World, zombie: Handle, seconds: f64) -> Vec<(ZombieState, f64)> {
	let mut spans: Vec<(ZombieState, f64)> = Vec::new();
	for _ in 0..(seconds * TICKS_PER_SECOND as f64) as u64 {
		let now = state(world, zombie);
		match spans.last_mut() {
			Some((last, length)) if *last == now => *length += 1.0 / TICKS_PER_SECOND as f64,
			_ => spans.push((now, 1.0 / TICKS_PER_SECOND as f64)),
		}
		world.step();
	}
	spans
}

pub fn span(spans: &[(ZombieState, f64)], wanted: ZombieState) -> Option<f64> {
	spans
		.iter()
		.find(|(s, _)| *s == wanted)
		.map(|(_, length)| *length)
}
