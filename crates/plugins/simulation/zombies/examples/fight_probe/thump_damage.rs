//! F4: what one reported thump does to a door, gate, window, barricade or wall piece, by the zombie's strength, the number of thumpers
//! and the Strength option. The thumps are reported one at a time and the object's health is read after each.

use pz_entities::hecs::Entity;
use pz_world::ecs::resources::object_health::{
	DOOR_HEALTH, ObjectHealth, WALL_PIECE_HEALTH, WINDOW_HEALTH,
};
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::FlatObject;
use pz_world::{ObjectKind, SquarePos, StateChange, Terrain};
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{FightReports, FightTunables, SpeedOption, ThumpReport, ZombieStats};
use serde_json::{Value, json};

use super::scenes::{Extra, arena, at, east, lore};
use super::{SEED, row, whole};

const SQUARE: (i32, i32) = (40, 40);
const OBJECT: usize = 1;
const SUPERHUMAN: u64 = 1;
const PLANK_HEALTH: i32 = 1000;
const SHEET_HEALTH: i32 = 5000;
const PLANKS: usize = 4;
/// Ticks a thump needs to reach the object: the report is taken, the world takes the damage in the next tick, and a barricade's change one later.
const TICKS_PER_THUMP: u64 = 3;

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let target = scene["target"].as_str().ok_or("a thump scene has a target")?;
	let (strength, thumpers, option) =
		(whole(scene, "strength")?, whole(scene, "thumpers")? as u32, whole(scene, "option")?);
	let hits = whole(scene, "hits")?;
	let mut world = ZombieWorld::fighting(arena(&objects_of(target)?), SEED);
	let zombie =
		world.spawn_zombie(&lore(SpeedOption::Shamblers, 2, 2), false, at(40.5, 42.5), east());
	world.runner.world.get::<&mut ZombieStats>(zombie).map_err(|e| format!("{e:?}"))?.strength =
		strength as i32;
	world.runner.resources.write::<FightTunables>().ok_or("no tunables")?.thump.superhuman_option =
		option == SUPERHUMAN;
	barricade(&mut world, target);
	world.run_ticks(TICKS_PER_THUMP);
	let start = shown_health(&world, target);
	let (mut after, mut behind) = (Vec::new(), Vec::new());
	for _ in 0..hits {
		thump(&mut world, zombie, thumpers, target == "wall300");
		after.push(shown_health(&world, target));
		behind.push(health_behind(&world, target));
	}
	Ok(vec![row(
		"thump_damage",
		json!({"target": target, "strength": strength, "option": option, "thumpers": thumpers, "start": start, "health_after": after, "behind_after": behind}),
	)])
}

fn objects_of(target: &str) -> Result<Vec<Extra>, String> {
	let object = match target {
		"door" | "gate" | "door_metal" | "door_planks4" => {
			FlatObject::of_kind("door_n", ObjectKind::Door)
		}
		"window" | "window_planks4" => FlatObject::of_kind("window_n", ObjectKind::Window),
		"wall300" => FlatObject::plain("crate"),
		other => return Err(format!("no thump target {other}")),
	};
	Ok(vec![(SQUARE.0, SQUARE.1, vec![object])])
}

/// Puts four planks or a metal sheet across the object when the target has them.
fn barricade(
	world: &mut ZombieWorld,
	target: &str,
) {
	let changes: Vec<StateChange> = if target.ends_with("planks4") {
		std::iter::once(StateChange::StartBarricade)
			.chain((0..PLANKS).map(|_| StateChange::AddPlank {
				health: PLANK_HEALTH,
			}))
			.collect()
	} else if target == "door_metal" {
		vec![
			StateChange::StartBarricade,
			StateChange::AddMetalSheet {
				health: SHEET_HEALTH,
			},
		]
	} else {
		return;
	};
	let mut requests = world.runner.resources.write::<StateRequests>().expect("state requests");
	requests.0.extend(changes.into_iter().map(|change| StateRequest {
		pos: SquarePos::new(SQUARE.0, SQUARE.1, 0),
		index: OBJECT,
		change,
	}));
}

fn thump(
	world: &mut ZombieWorld,
	zombie: Entity,
	thumpers: u32,
	wall_piece: bool,
) {
	let report = ThumpReport {
		zombie,
		square: SquarePos::new(SQUARE.0, SQUARE.1, 0),
		index: OBJECT,
		thumpers,
		wall_piece,
	};
	world.runner.resources.write::<FightReports>().expect("report queue").post_thump(report);
	world.run_ticks(TICKS_PER_THUMP);
}

/// The health the target shows: the barricade's for a barricaded door or window, else the object's own.
fn shown_health(
	world: &ZombieWorld,
	target: &str,
) -> i32 {
	if target.ends_with("planks4") || target == "door_metal" {
		return barricade_health(world).unwrap_or(0);
	}
	own_health(world, target)
}

fn barricade_health(world: &ZombieWorld) -> Option<i32> {
	let terrain = world.runner.resources.read::<Terrain>()?;
	let view = terrain.view();
	let square = view.square(SquarePos::new(SQUARE.0, SQUARE.1, 0))?;
	let object = square.object(OBJECT)?;
	view.object_state(object).barricade().map(|barricade| barricade.health())
}

/// The health of the door or window behind a barricade.
fn health_behind(
	world: &ZombieWorld,
	target: &str,
) -> i32 {
	own_health(
		world,
		if target.starts_with("window") {
			"window"
		} else {
			"door"
		},
	)
}

fn own_health(
	world: &ZombieWorld,
	target: &str,
) -> i32 {
	let full = match target {
		"window" => WINDOW_HEALTH,
		"wall300" => WALL_PIECE_HEALTH,
		_ => DOOR_HEALTH,
	};
	let health = world.runner.resources.read::<ObjectHealth>().expect("object health");
	health.left((SquarePos::new(SQUARE.0, SQUARE.1, 0), OBJECT)).unwrap_or(full)
}
