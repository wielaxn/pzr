//! Parity probe of `pz-nav` over the real map: the routes of the three navigation case files that need the stock map
//! (`map_openings`, `map_levels`, `map_distance`), asked of the path finder through a [`WorldNavView`] of the world `pz-world`
//! builds from the user's install, written in the oracle's golden format so that `tools/parity/nav_map_paths/compare.py` can
//! compare them with the goldens.
//!
//! ```text
//! nav_map_probe [--out DIR] [--erosion on|off] [--erosion-clock DAYS] [STEM...]
//! ```
//!
//! For every case the squares around its steps are loaded, the case's `things` are put into the world with the world editor
//! (and taken out after the case, so the next case starts from the map again), each `path` step is asked, and the answers are
//! written to `DIR/NAV2_<STEM>-rust/lines.jsonl`. The one `NavCache` lives through the whole run, so an edit between two cases is
//! only seen if the cache follows the chunk revisions. The case `mods` (open or lock a door, open or smash a window) are applied
//! with the world editor before the case and undone after it.

#[path = "../shared/case_rows.rs"]
mod case_rows;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_entities::Entities;
use pz_nav::{NavCache, PathFinder, Route};
use pz_probe_kit::ordered::Json;
use pz_probe_kit::sim_cases::case_lines;
use pz_probe_kit::{config, dump};
use pz_world::edit::ListPlace;
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::view::SquarePos;
use pz_world::{
	ErosionSetup, ObjectKind, ObjectState, SquareArea, StateChange, WorldBuilder, WorldLoad,
	WorldMap, WorldRecipe, WorldView,
};
use serde_json::Value;

const DEFAULT_OUTPUT: &str = ".local/engine/nav_map_paths";
const STEMS: [&str; 3] = ["map_openings", "map_levels", "map_distance"];
const RUN_SUFFIX: &str = "rust";
/// Squares loaded round the start and the goal of a request, and round the box that holds both when they are near each other.
const LOAD_MARGIN_SQUARES: i32 = 60;
/// Requests whose start and goal are farther apart than this load only the two ends; the ground between stays unloaded.
const LOAD_WHOLE_BOX_UP_TO_SQUARES: i32 = 400;
/// The sprite the oracle's builder uses for a "solid" thing: a solid container.
const SOLID_THING_SPRITE: &str = "trashcontainers_01_14";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("nav_map_probe: {message}");
			ExitCode::from(2)
		}
	}
}

struct Options {
	out: PathBuf,
	erosion: bool,
	erosion_clock: Option<i32>,
	stems: Vec<String>,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
	let mut options = Options {
		out: config::repo_root().join(DEFAULT_OUTPUT),
		erosion: true,
		erosion_clock: None,
		stems: Vec::new(),
	};
	let mut rest = args.iter();
	while let Some(argument) = rest.next() {
		match argument.as_str() {
			"--out" => options.out = PathBuf::from(rest.next().ok_or("--out needs a folder")?),
			"--erosion" => {
				options.erosion = match rest.next().map(String::as_str) {
					Some("on") => true,
					Some("off") => false,
					_ => return Err("--erosion needs on or off".to_owned()),
				}
			}
			"--erosion-clock" => {
				let days = rest.next().ok_or("--erosion-clock needs a number")?;
				options.erosion_clock =
					Some(days.parse().map_err(|_| "--erosion-clock needs a number")?);
			}
			stem => options.stems.push(stem.to_owned()),
		}
	}
	if options.stems.is_empty() {
		options.stems = STEMS.iter().map(|stem| (*stem).to_owned()).collect();
	}
	Ok(options)
}

fn build_world(erosion: bool, clock: Option<i32>) -> Result<WorldMap, String> {
	let install = config::oracle_install().map_err(|reason| format!("no install: {reason}"))?;
	let mut setup = ErosionSetup::default_in(&config::repo_root());
	if let Some(clock) = clock {
		setup.clock = clock;
	}
	if !erosion {
		setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	}
	WorldBuilder::build(WorldRecipe::new(&install, setup)).map_err(|error| error.message)
}

/// The world, the cache the views share, the finder and the entity store the editor needs.
struct Session {
	world: WorldMap,
	cache: NavCache,
	finder: PathFinder,
	entities: Entities,
}

fn run(args: &[String]) -> Result<(), String> {
	let options = parse_options(args)?;
	let mut session = Session {
		world: build_world(options.erosion, options.erosion_clock)?,
		cache: NavCache::new(),
		finder: PathFinder::default(),
		entities: Entities::new(),
	};
	for stem in &options.stems {
		let rows = rows_of_file(&mut session, &case_lines("navigation", stem))?;
		let name = format!("NAV2_{stem}-{RUN_SUFFIX}");
		let path = options.out.join(name).join("lines.jsonl");
		dump::write_lines(&path, rows.iter().map(String::as_str))?;
		println!("{stem}: {} requests answered", rows.len() - 1);
	}
	Ok(())
}

fn rows_of_file(session: &mut Session, lines: &[String]) -> Result<Vec<String>, String> {
	let mut rows = vec![Json::object([("kind", Json::text("arena"))]).line()];
	for line in lines {
		let case: Value = serde_json::from_str(line).map_err(|e| format!("bad case line: {e}"))?;
		let placed = place_things(session, &case)?;
		let modded = apply_mods(session, &case)?;
		answer_case(session, &case, &mut rows)?;
		undo_mods(session, &modded)?;
		take_things_out(session, &placed)?;
	}
	Ok(rows)
}

fn answer_case(session: &mut Session, case: &Value, rows: &mut Vec<String>) -> Result<(), String> {
	let steps = case["steps"].as_array().ok_or("a case without steps")?;
	let mut route = Route::default();
	for (index, step) in steps.iter().enumerate() {
		let request = case_rows::request_of(step, (0, 0))?;
		load_around(&mut session.world, request.start, request.goal);
		let view = session.cache.view(&session.world);
		let status = session.finder.find_into(&view, &request, &mut route);
		rows.push(case_rows::row(
			case,
			index + 1,
			step,
			request.actor,
			status,
			&route,
		));
	}
	Ok(())
}

/// Makes the chunks a request reads: the whole box of start and goal when they are near, else the two ends.
fn load_around(world: &mut WorldMap, start: SquarePos, goal: SquarePos) {
	let reach = (start.x - goal.x).abs().max((start.y - goal.y).abs());
	if reach <= LOAD_WHOLE_BOX_UP_TO_SQUARES {
		let (low_x, high_x) = (start.x.min(goal.x), start.x.max(goal.x));
		let (low_y, high_y) = (start.y.min(goal.y), start.y.max(goal.y));
		world.ensure_area(SquareArea::new(
			(low_x - LOAD_MARGIN_SQUARES, low_y - LOAD_MARGIN_SQUARES),
			(
				high_x + LOAD_MARGIN_SQUARES + 1,
				high_y + LOAD_MARGIN_SQUARES + 1,
			),
		));
		return;
	}
	for end in [start, goal] {
		world.ensure_area(SquareArea::around(end.x, end.y, LOAD_MARGIN_SQUARES));
	}
}

/// A thing put into the world for one case: where it went and its place in the square's list.
struct Placed {
	pos: SquarePos,
	index: usize,
}

fn place_things(session: &mut Session, case: &Value) -> Result<Vec<Placed>, String> {
	let mut placed = Vec::new();
	for thing in case["setup"]["map"]["things"]
		.as_array()
		.into_iter()
		.flatten()
	{
		if thing["kind"] != "solid" {
			return Err(format!("unknown thing {thing}"));
		}
		let pos = SquarePos::new(number(&thing["x"])?, number(&thing["y"])?, 0);
		load_around(&mut session.world, pos, pos);
		let sprite = session
			.world
			.tiles()
			.id(SOLID_THING_SPRITE)
			.ok_or("the solid container sprite is not in the tile table")?;
		let object = ObjectData {
			sprite,
			kind: ObjectKind::Plain,
			flags: ObjectFlags::NONE,
			attached: Box::default(),
		};
		let index = session
			.world
			.editor(&mut session.entities)
			.place_object(pos, ListPlace::End, &object)
			.map_err(|error| format!("cannot place the thing at {pos}: {error:?}"))?;
		placed.push(Placed { pos, index });
	}
	Ok(placed)
}

fn take_things_out(session: &mut Session, placed: &[Placed]) -> Result<(), String> {
	for thing in placed.iter().rev() {
		session
			.world
			.editor(&mut session.entities)
			.remove_object(thing.pos, thing.index)
			.map_err(|error| format!("cannot take the thing out at {}: {error:?}", thing.pos))?;
	}
	Ok(())
}

/// A door or window whose state a case changed: where it stands and the state to give back.
struct Modded {
	pos: SquarePos,
	index: usize,
	original: ObjectState,
}

/// Opens, locks or smashes the doors and windows a case names (the oracle's `mods`).
fn apply_mods(session: &mut Session, case: &Value) -> Result<Vec<Modded>, String> {
	let mut modded = Vec::new();
	for modification in case["setup"]["map"]["mods"]
		.as_array()
		.into_iter()
		.flatten()
	{
		let pos = SquarePos::new(number(&modification["x"])?, number(&modification["y"])?, 0);
		load_around(&mut session.world, pos, pos);
		let north = modification["north"].as_bool().unwrap_or(false);
		let class = modification["cls"].as_str().unwrap_or_default();
		let index = find_opening(&session.world, pos, class, north)
			.ok_or_else(|| format!("no {class} on the {} edge at {pos}", edge_name(north)))?;
		let original = object_state_at(&session.world, pos, index)?;
		let change = change_of(modification["op"].as_str().unwrap_or_default())?;
		session
			.world
			.editor(&mut session.entities)
			.change_object(pos, index, &change)
			.map_err(|error| format!("cannot change the {class} at {pos}: {error:?}"))?;
		modded.push(Modded {
			pos,
			index,
			original,
		});
	}
	Ok(modded)
}

fn edge_name(north: bool) -> &'static str {
	if north { "north" } else { "west" }
}

fn change_of(operation: &str) -> Result<StateChange, String> {
	match operation {
		"open" => Ok(StateChange::Open { keys: Vec::new() }),
		"lock" => Ok(StateChange::Lock),
		"smash" => Ok(StateChange::SmashGlass),
		other => Err(format!("unknown mod {other}")),
	}
}

/// The place in the square's list of the door or window of this class on this edge.
fn find_opening(world: &WorldMap, pos: SquarePos, class: &str, north: bool) -> Option<usize> {
	let kind = match class {
		"IsoDoor" => ObjectKind::Door,
		"IsoWindow" => ObjectKind::Window,
		_ => return None,
	};
	let square = world.square(pos)?;
	(0..square.object_count()).find(|&index| {
		let Some(object) = square.object(index) else {
			return false;
		};
		let walk = world.tiles().walk_facts(object.sprite());
		let edge = if north { walk.north } else { walk.west };
		let on_edge = if kind == ObjectKind::Door {
			edge.door
		} else {
			edge.window
		};
		object.kind() == kind && on_edge
	})
}

fn object_state_at(world: &WorldMap, pos: SquarePos, index: usize) -> Result<ObjectState, String> {
	let object = world
		.square(pos)
		.and_then(|square| square.object(index))
		.ok_or_else(|| format!("no object {index} at {pos}"))?;
	Ok(world.object_state(object))
}

fn undo_mods(session: &mut Session, modded: &[Modded]) -> Result<(), String> {
	for modification in modded.iter().rev() {
		session
			.world
			.editor(&mut session.entities)
			.set_object_state(modification.pos, modification.index, modification.original)
			.map_err(|error| format!("cannot restore {}: {error:?}", modification.pos))?;
	}
	Ok(())
}

fn number(value: &Value) -> Result<i32, String> {
	value
		.as_i64()
		.map(|n| n as i32)
		.ok_or_else(|| format!("not a number: {value}"))
}
