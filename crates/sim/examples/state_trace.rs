//! The per-tick state trace: runs fixed scenes in a world and writes one line per tick with a hash of everything the world says
//! about its entities, so a later build (or the second tree of the ECS port, `docs/design/ecs.md` section 12) can be held to the same
//! trace. It reads the world only through its public accessors and changes no library code.
//!
//! ```text
//! state_trace [--scene NAME ...] [--out DIR]
//! ```
//!
//! Scenes: `zombies` (zombies of every speed and a sound), `nav` (a zombie walking a route round a wall), `doors` (a zombie at a
//! closed door and at a closed window), `population` (a player loads an area, walks away and back). Each writes `DIR/NAME.jsonl`
//! (`{"tick":N,"hash":"16 hex digits"}` per tick, FNV-1a of the canonical state text) and `DIR/summary.json` holds the SHA-256 of each
//! trace file, so one line proves a whole trace. Run twice, the files are byte-equal: the sim has no parallel step today.

#[path = "shared/zombie_scenes.rs"]
mod scenes;

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

use pz_actors::placement::Facing;
use pz_core::hash::sha256_hex;
use pz_entities::{Handle, PlayerKind, ZombieKind};
use pz_sim::{PopulationService, SimMode, World, WorldConfig, WorldSetup};
use pz_world::ObjectKind;
use pz_world::fake::FlatObject;
use pz_world::view::ChunkPos;
use pz_world::zombie_map::ZombieIntensity;
use pz_zombies::SpeedOption;
use pz_zombies::population::PopulationOptions;
use scenes::{
	TICKS_PER_SECOND, arena, at, chaser, crossing_arena, east, lore, open_world, player_at, shout,
	wall_column, world_over, zombie_at,
};

const DEFAULT_OUT: &str = ".local/baselines/ecs/l0/state_trace";
const SCENE_NAMES: [&str; 4] = ["zombies", "nav", "doors", "population"];
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const POPULATION_SEED: u64 = 21;
const TOWN_HALF_WIDTH_IN_CHUNKS: i32 = 40;
const TOWN_INTENSITY: u8 = 2;
const FAR_AWAY: f64 = 4000.5;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("state_trace: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let (names, out) = parse_options(args)?;
	std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
	let mut summary = Vec::new();
	for name in &names {
		let (trace, zombies) = trace_of(name)?;
		let file = out.join(format!("{name}.jsonl"));
		std::fs::write(&file, &trace).map_err(|e| format!("{}: {e}", file.display()))?;
		let ticks = trace.lines().count();
		println!(
			"state_trace: {name}: {ticks} ticks, written to {}",
			file.display()
		);
		summary.push(format!(
			"\"{name}\":{{\"ticks\":{ticks},\"zombies_at_end\":{zombies},\"sha256\":\"{}\"}}",
			sha256_hex(trace.as_bytes())
		));
	}
	let summary_file = out.join("summary.json");
	std::fs::write(&summary_file, format!("{{{}}}\n", summary.join(",")))
		.map_err(|e| format!("{}: {e}", summary_file.display()))
}

fn parse_options(args: &[String]) -> Result<(Vec<String>, PathBuf), String> {
	let mut names = Vec::new();
	let mut out = PathBuf::from(DEFAULT_OUT);
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--scene" if SCENE_NAMES.contains(&value.as_str()) => names.push(value.clone()),
			"--scene" => return Err(format!("unknown scene {value}; known: {SCENE_NAMES:?}")),
			"--out" => out = PathBuf::from(value),
			other => return Err(format!("unknown option {other}")),
		}
	}
	if names.is_empty() {
		names = SCENE_NAMES.map(str::to_owned).to_vec();
	}
	Ok((names, out))
}

/// The trace text and the number of zombies alive at the end (a trace of an empty world would prove nothing).
fn trace_of(name: &str) -> Result<(String, usize), String> {
	match name {
		"zombies" => Ok(zombies_trace()),
		"nav" => Ok(nav_trace()),
		"doors" => Ok(doors_trace()),
		"population" => Ok(population_trace()),
		other => Err(format!("unknown scene {other}")),
	}
}

// ---- the scenes ----

/// Six zombies, one of each speed kind in a row, a player far east, and a sound near the first: hearing, turning, walking.
fn zombies_trace() -> (String, usize) {
	let mut world = open_world(31);
	let speeds = [
		SpeedOption::Sprinters,
		SpeedOption::FastShamblers,
		SpeedOption::Shamblers,
	];
	for (index, speed) in speeds.iter().enumerate() {
		let y = 30.5 + 4.0 * index as f64;
		for column in 0..2 {
			let x = 20.5 + 3.0 * f64::from(column);
			world.spawn_zombie(&lore(*speed, 2, 2), false, at(x, y), east());
		}
	}
	let player = player_at(&mut world, 60.5, 36.5);
	let mut trace = String::new();
	for tick in 0..(20 * TICKS_PER_SECOND) {
		if tick == 2 * TICKS_PER_SECOND {
			world.post_sound(shout(21, 31, 30, 60));
		}
		if tick == 8 * TICKS_PER_SECOND {
			let first = *zombie_handles(&world).first().expect("zombies exist");
			chaser(&mut world, first, player);
		}
		world.step();
		trace += &line(&world);
	}
	(trace, zombie_handles(&world).len())
}

/// A zombie that has noticed the player walks round a wall column; the player steps aside once so the route is asked for again.
fn nav_trace() -> (String, usize) {
	let mut world = world_over(arena(&wall_column(40, 30, 50)), 33);
	let zombie = world.spawn_zombie(
		&lore(SpeedOption::FastShamblers, 2, 2),
		false,
		at(36.5, 40.5),
		Facing::along(1.0, 0.0),
	);
	let player = player_at(&mut world, 44.5, 40.5);
	chaser(&mut world, zombie, player);
	let mut trace = String::new();
	for tick in 0..(30 * TICKS_PER_SECOND) {
		if tick == 4 * TICKS_PER_SECOND {
			let _ = world.set_position(player, at(34.5, 46.5));
		}
		world.step();
		trace += &line(&world);
	}
	(trace, zombie_handles(&world).len())
}

/// One zombie at a closed door and one at a closed window with the player behind each; the terrain is hashed too.
fn doors_trace() -> (String, usize) {
	let mut trace = String::new();
	let mut zombies = 0;
	for pieces in [
		vec![FlatObject::of_kind("door_n", ObjectKind::Door)],
		vec![
			FlatObject::plain("hole_n"),
			FlatObject::of_kind("window_wall_n", ObjectKind::Window),
		],
	] {
		let mut world = crossing_arena(pieces);
		let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
		let player = player_at(&mut world, 40.5, 42.5);
		chaser(&mut world, zombie, player);
		for _ in 0..(20 * TICKS_PER_SECOND) {
			world.step();
			trace += &line(&world);
		}
		zombies += zombie_handles(&world).len();
	}
	(trace, zombies)
}

/// Every chunk of a square of chunks round the origin has intensity 2 (the same invented map as `tests/population.rs`).
struct Town;

impl ZombieIntensity for Town {
	fn zombie_intensity(&self, chunk: ChunkPos) -> u8 {
		let inside = |n: i32| (-TOWN_HALF_WIDTH_IN_CHUNKS..TOWN_HALF_WIDTH_IN_CHUNKS).contains(&n);
		u8::from(inside(chunk.0) && inside(chunk.1)) * TOWN_INTENSITY
	}
}

/// A player loads an area, stays while the clock moves, walks far away and returns.
fn population_trace() -> (String, usize) {
	let mut world = World::with_setup(
		WorldConfig {
			mode: SimMode::Server,
			seed: POPULATION_SEED,
			start_time: pz_core::GameTime::default(),
		},
		WorldSetup::default(),
	);
	world.enable_population(PopulationService::new(
		POPULATION_SEED,
		PopulationOptions::default(),
		Box::new(Town),
	));
	let player = world.entities_mut().spawn::<PlayerKind, _>(());
	world
		.place_character(player, at(0.5, 0.5))
		.expect("the player exists");
	let mut trace = String::new();
	for tick in 0..(10 * TICKS_PER_SECOND) {
		if tick == 3 * TICKS_PER_SECOND {
			world.set_clock_time(3, 12.0);
		}
		if tick == 5 * TICKS_PER_SECOND {
			let _ = world.set_position(player, at(FAR_AWAY, FAR_AWAY));
		}
		if tick == 7 * TICKS_PER_SECOND {
			world.set_clock_time(4, 8.0);
			let _ = world.set_position(player, at(0.5, 0.5));
		}
		world.step();
		trace += &line(&world);
	}
	(trace, zombie_handles(&world).len())
}

// ---- the state hash ----

fn zombie_handles(world: &World) -> Vec<Handle> {
	let entities = world.entities();
	let mut handles: Vec<Handle> = entities
		.ids_of_kind::<ZombieKind>()
		.into_iter()
		.filter_map(|id| entities.handle_of(id).ok())
		.collect();
	handles.sort_by_key(|handle| handle.to_raw());
	handles
}

fn player_handles(world: &World) -> Vec<Handle> {
	let entities = world.entities();
	let mut handles: Vec<Handle> = entities
		.ids_of_kind::<PlayerKind>()
		.into_iter()
		.filter_map(|id| entities.handle_of(id).ok())
		.collect();
	handles.sort_by_key(|handle| handle.to_raw());
	handles
}

/// What the world says about itself after a tick, as text in a fixed order: tick, clock, terrain revision, the sounds waiting, then
/// every player and zombie sorted by handle with place, stats, mind and state.
fn state_text(world: &World) -> String {
	let mut text = String::new();
	let _ = writeln!(
		text,
		"tick {} time {:?} revision {} sounds {} entities {}",
		world.tick().0,
		world.game_time().hours(),
		world.terrain().revision().0,
		world.sounds_waiting(),
		world.entities().len()
	);
	for handle in player_handles(world) {
		let _ = writeln!(
			text,
			"player {:?} {:?}",
			handle.to_raw(),
			world.position(handle)
		);
	}
	for handle in zombie_handles(world) {
		let _ = writeln!(
			text,
			"zombie {:?} {:?} {:?} {:?} {:?}",
			handle.to_raw(),
			world.position(handle),
			world.zombie_stats(handle),
			world.zombie_mind(handle),
			world.zombie_state(handle)
		);
	}
	text
}

fn fnv1a(bytes: &[u8]) -> u64 {
	bytes.iter().fold(FNV_OFFSET, |hash, byte| {
		(hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
	})
}

fn line(world: &World) -> String {
	format!(
		"{{\"tick\":{},\"hash\":\"{:016x}\"}}\n",
		world.tick().0,
		fnv1a(state_text(world).as_bytes())
	)
}
