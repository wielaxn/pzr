//! Parity probe of the doors, windows and barricades of the world: what the Rust rules say of an edge with a door or window in a given
//! state, of a barricade built piece by piece, and of the door sprites of the install, written in the shape of the stock game's case
//! results (`tests/sim/cases/doors_containers`, run `dc_cases`) so that `tools/parity/world_doors/compare.py` can hold them to the
//! research checker and to the golden.
//!
//! ```text
//! world_doors_probe --scenarios FILE [--out FILE]
//! ```
//!
//! `FILE` has one JSON line per case, written by the compare script from the case ids:
//!
//! - `edge`: a door or window on the north or west edge of a square, with the changes that bring it to its state (`ops`). The answers are
//!   the rules' own: can a character walk across the edge either way, what a line of sight across it sees either way and with doors
//!   ignored, whether it is open, barricaded, smashed, whether a character can climb through, and the piece the path finder sees.
//! - `barricade`: a barricade on a door built by `ops`: its health, most health, planks, sheet, bars, whether it stops sight, the
//!   light it lets through, whether another plank fits, whether it is there at all.
//! - `sprite`: a door sprite of the install: whether it is a garage door and whether it takes a barricade.

#[path = "../shared/world_edits.rs"]
mod world_edits;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_entities::{App, Runner};
use pz_nav::collision::{can_climb_through, can_step};
use pz_nav::{NavCache, NavView};
use pz_probe_kit::{config, dump, files};
use pz_stages::SimStage;
use pz_vision::{LineOptions, LineResult, line_clear};
use pz_world::edit::WorldEdit;
use pz_world::fake::FlatObject;
use pz_world::object_state::{Barricade, barricade_is_allowed, metal_health, plank_health};
use pz_world::view::SquarePos;
use pz_world::{
	ErosionSetup, FlatWorld, ObjectKind, ObjectState, StateChange, Terrain, TileCatalog,
	WorldBuilder, WorldMap, WorldPlugin, WorldRecipe, WorldView,
};
use serde_json::{Value, json};

const DEFAULT_SCENARIOS: &str = ".local/engine/world_doors/scenarios.jsonl";
const DEFAULT_OUTPUT: &str = ".local/engine/world_doors/rows.jsonl";
/// The square that holds the door or window, and the sprite of the floor under everything.
const HOLDER: (i32, i32, i32) = (5, 5, 0);
const FLOOR_SPRITE: &str = "probe_floor";
/// Where the tested object sits in its square's list, after the floor.
const TESTED: usize = 1;
/// The sprites the oracle's cases used for a door and a window on the north and on the west edge.
const NORTH_DOOR: &str = "fixtures_doors_01_1";
const WEST_DOOR: &str = "fixtures_doors_01_0";
const NORTH_WINDOW: &str = "fixtures_windows_01_1";
const WEST_WINDOW: &str = "fixtures_windows_01_0";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("world_doors_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let (scenarios, out) = parse_options(args)?;
	let cases = files::read_json_lines(&scenarios)
		.ok_or(format!("cannot read {}: run the compare script first", scenarios.display()))?;
	let tiles = install_tiles()?;
	let rows: Vec<String> = cases
		.iter()
		.map(|case| answer(&tiles, case).map(|row| row.to_string()))
		.collect::<Result<_, _>>()?;
	dump::write_lines(&out, rows.iter().map(String::as_str))?;
	println!("world_doors_probe: {} cases answered, written to {}", rows.len(), out.display());
	Ok(())
}

fn parse_options(args: &[String]) -> Result<(PathBuf, PathBuf), String> {
	let mut scenarios = config::repo_root().join(DEFAULT_SCENARIOS);
	let mut out = config::repo_root().join(DEFAULT_OUTPUT);
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--scenarios" => scenarios = PathBuf::from(value),
			"--out" => out = PathBuf::from(value),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok((scenarios, out))
}

/// The tile table of the install, from a world built without erosion (the cases need only the tiles).
fn install_tiles() -> Result<TileCatalog, String> {
	let install = config::oracle_install().map_err(|reason| format!("no install: {reason}"))?;
	let mut setup = ErosionSetup::default_in(&config::repo_root());
	setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	let world: WorldMap =
		WorldBuilder::build(WorldRecipe::new(&install, setup)).map_err(|error| error.message)?;
	Ok(world.tiles().clone())
}

fn answer(
	tiles: &TileCatalog,
	case: &Value,
) -> Result<Value, String> {
	let id = case["id"].as_str().ok_or("a case has no id")?;
	let kind = case["kind"].as_str().ok_or("a case has no kind")?;
	let row = match kind {
		"edge" => edge_row(tiles, case)?,
		"barricade" => barricade_row(case)?,
		"sprite" => sprite_row(tiles, case)?,
		other => return Err(format!("unknown case kind {other}")),
	};
	Ok(json!({ "id": id, "ok": true, "engine": row }))
}

// ---------------------------------------------------------------- one door or window on an edge

/// The world of one edge case: the object on the holder square and a bare square across the edge, held by the world plugin of an app. The
/// object's changes are requests that the World stage's systems turn into edits and apply, one tick each.
struct EdgeScene {
	runner: Runner,
	holder: SquarePos,
	across: SquarePos,
}

fn edge_scene(
	tiles: &TileCatalog,
	case: &Value,
) -> Result<EdgeScene, String> {
	let north = case["north"].as_bool().ok_or("an edge case needs north")?;
	let object = case["object"].as_str().ok_or("an edge case needs an object")?;
	let (sprite, kind) = match (object, north) {
		("door", true) => (NORTH_DOOR, ObjectKind::Door),
		("door", false) => (WEST_DOOR, ObjectKind::Door),
		("window", true) => (NORTH_WINDOW, ObjectKind::Window),
		("window", false) => (WEST_WINDOW, ObjectKind::Window),
		(other, _) => return Err(format!("unknown object {other}")),
	};
	let holder = SquarePos::from(HOLDER);
	let across = if north {
		SquarePos::new(holder.x, holder.y - 1, 0)
	} else {
		SquarePos::new(holder.x - 1, holder.y, 0)
	};
	let world = FlatWorld::new(tiles.clone())
		.with_square(holder, &[FlatObject::plain(FLOOR_SPRITE), FlatObject::of_kind(sprite, kind)])
		.with_square(across, &[FlatObject::plain(FLOOR_SPRITE)]);
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	let mut scene = EdgeScene {
		runner: app.finish().map_err(|error| format!("{error:?}"))?,
		holder,
		across,
	};
	apply_ops(&mut scene, case)?;
	Ok(scene)
}

fn apply_ops(
	scene: &mut EdgeScene,
	case: &Value,
) -> Result<(), String> {
	for op in case["ops"].as_array().into_iter().flatten() {
		if op["op"] == "permanent_lock" {
			lock_permanently(scene)?;
		} else {
			world_edits::request_change(&scene.runner, scene.holder, TESTED, change_of(op)?);
		}
		world_edits::tick_and_check_accepted(&mut scene.runner)?;
	}
	Ok(())
}

/// A window of the map is locked for good; no character can do that, so it is set as a state, recorded as an edit.
fn lock_permanently(scene: &mut EdgeScene) -> Result<(), String> {
	let terrain = scene.runner.resources.read::<Terrain>().expect("the terrain");
	let ObjectState::Window(mut window) = state_of(&*terrain.view(), scene.holder)? else {
		return Err("a permanent lock on something that is not a window".to_owned());
	};
	window.permanently_locked = true;
	world_edits::record_edit(
		&scene.runner,
		WorldEdit::SetObjectState {
			pos: scene.holder,
			index: TESTED,
			state: ObjectState::Window(window),
		},
	);
	Ok(())
}

fn change_of(op: &Value) -> Result<StateChange, String> {
	let number = |key: &str| op[key].as_i64().unwrap_or_default();
	Ok(match op["op"].as_str().ok_or("an op has no name")? {
		"open" => StateChange::Open {
			keys: Vec::new(),
		},
		"lock" => StateChange::Lock,
		"lock_with_key" => StateChange::LockWithKey,
		"smash" => StateChange::SmashGlass,
		"remove_glass" => StateChange::RemoveGlass,
		"start_barricade" => StateChange::StartBarricade,
		"plank" => StateChange::AddPlank {
			health: plank_health(number("condition") as i32, number("carpentry") as u8),
		},
		"metal" => StateChange::AddMetalSheet {
			health: metal_health(number("carpentry") as u8, number("welding") as u8),
		},
		"bars" => StateChange::AddMetalBars {
			health: metal_health(number("carpentry") as u8, number("welding") as u8),
		},
		"remove_plank" => StateChange::RemovePlank,
		other => return Err(format!("unknown op {other}")),
	})
}

fn state_of(
	world: &dyn WorldView,
	pos: SquarePos,
) -> Result<ObjectState, String> {
	let object = world
		.square(pos)
		.and_then(|square| square.object(TESTED))
		.ok_or("the tested object is missing")?;
	Ok(world.object_state(object))
}

fn edge_row(
	tiles: &TileCatalog,
	case: &Value,
) -> Result<Value, String> {
	let scene = edge_scene(tiles, case)?;
	let terrain = scene.runner.resources.read::<Terrain>().expect("the terrain");
	let guard = terrain.view();
	let (world, holder, across) = (&*guard, scene.holder, scene.across);
	let sight = |from: SquarePos, to: SquarePos, ignore_doors: bool| {
		let options = LineOptions {
			ignore_doors,
			..LineOptions::default()
		};
		line_name(line_clear(world, (from.x, from.y), (to.x, to.y), 0, options))
	};
	let state = state_of(world, holder)?;
	let (open, smashed) = match state {
		ObjectState::Door(door) => (door.open, false),
		ObjectState::Window(window) => (window.open, window.smashed),
		_ => return Err("the tested object is neither a door nor a window".to_owned()),
	};
	Ok(json!({
		"blocked_ab": !can_step(world, holder, across),
		"blocked_ba": !can_step(world, across, holder),
		"sight_ab": sight(holder, across, false),
		"sight_ba": sight(across, holder, false),
		"sight_ab_ignoring_doors": sight(holder, across, true),
		"open": open,
		"barricaded": state.barricade().is_some(),
		"smashed": smashed,
		"climb": can_climb_through(world, holder, across),
		"nav_piece": nav_piece_name(world, holder, case["north"].as_bool().unwrap_or(true)),
	}))
}

fn line_name(result: LineResult) -> String {
	format!("{result:?}")
}

/// The piece the path finder sees on the edge, by its name.
fn nav_piece_name(
	world: &dyn WorldView,
	holder: SquarePos,
	north: bool,
) -> String {
	let mut cache = NavCache::new();
	let view = cache.view(world);
	let Some(square) = view.nav_square(holder) else {
		return "no square".to_owned();
	};
	format!(
		"{:?}",
		if north {
			square.north
		} else {
			square.west
		}
	)
}

// ---------------------------------------------------------------- a barricade built piece by piece

fn barricade_row(case: &Value) -> Result<Value, String> {
	let mut barricade: Option<Barricade> = None;
	for op in case["ops"].as_array().into_iter().flatten() {
		let state = ObjectState::Door(pz_world::DoorState {
			barricade,
			..pz_world::DoorState::default()
		});
		let next = state.after(&change_of(op)?, true).map_err(|reason| format!("{reason:?}"))?;
		barricade = next.barricade().copied();
	}
	let present = barricade.is_some();
	let barricade = barricade.unwrap_or_else(Barricade::empty);
	Ok(json!({
		"health": barricade.health(),
		"max_health": barricade.max_health(),
		"planks": barricade.planks(),
		"metal": barricade.has_metal_sheet(),
		"bars": barricade.has_metal_bars(),
		"blocks_sight": barricade.blocks_sight(),
		"light": f64::from(barricade.light_passed()),
		"can_add_plank": barricade.can_add_plank(),
		"present": present,
	}))
}

// ---------------------------------------------------------------- a door sprite of the install

fn sprite_row(
	tiles: &TileCatalog,
	case: &Value,
) -> Result<Value, String> {
	let name = case["sprite"].as_str().ok_or("a sprite case needs a sprite")?;
	let id = tiles.id(name).ok_or(format!("no sprite {name}"))?;
	Ok(json!({
		"garage_door": tiles.walk_facts(id).garage_door,
		"barricade_allowed": barricade_is_allowed(tiles, id),
	}))
}
