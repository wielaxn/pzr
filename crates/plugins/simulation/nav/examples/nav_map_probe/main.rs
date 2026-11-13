//! Parity probe of `pz-nav` over the real map: the routes of the three navigation case files that need the stock map
//! (`map_openings`, `map_levels`, `map_distance`), asked of the path finder through a [`WorldNavView`] of the world `pz-world`
//! builds from the user's install, written in the oracle's golden format so that `tools/parity/nav_map_paths/compare.py` can
//! compare them with the goldens.
//!
//! ```text
//! nav_map_probe [--out DIR] [--erosion on|off] [--erosion-clock DAYS] [STEM...]
//! ```
//!
//! The world is held by an app with the world and nav plugins, and everything goes through its systems: the chunks around the steps of a
//! case are made by the World stage from a demand, the case's `things` are put into the world as edits that the World stage applies (and
//! taken out after the case, so the next case starts from the map again), each `path` step is asked of the path service and answered after
//! the service's delay, and the answers are written to `DIR/NAV2_<STEM>-rust/lines.jsonl`; the `ticks` column is the number of ticks the
//! answer took. The path service's searcher lives through the whole run, so an edit between two cases is only seen if its cache follows the
//! chunk revisions. The case `mods` (open or lock a door, open or smash a window) are requests to change the object's state before the
//! case, and are undone after it.

#[path = "../shared/asking.rs"]
mod asking;
#[path = "../shared/case_rows.rs"]
mod case_rows;
#[path = "../shared/world_edits.rs"]
mod world_edits;

use std::path::PathBuf;
use std::process::ExitCode;

use asking::{AskedRoutes, AskingPlugin};
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner};
use pz_nav::{NavPlugin, PathAnswer, PathAsk, PathRequest, PathService, Route};
use pz_probe_kit::ordered::Json;
use pz_probe_kit::sim_cases::case_lines;
use pz_probe_kit::{config, dump};
use pz_stages::SimStage;
use pz_world::ecs::resources::chunk_demand::ChunkDemand;
use pz_world::edit::{ListPlace, WorldEdit};
use pz_world::terrain::{ObjectData, ObjectFlags};
use pz_world::view::SquarePos;
use pz_world::{
	ErosionSetup, ObjectKind, ObjectState, SquareArea, StateChange, Terrain, WorldBuilder,
	WorldMap, WorldPlugin, WorldRecipe, WorldView,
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

fn build_world(
	erosion: bool,
	clock: Option<i32>,
) -> Result<WorldMap, String> {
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

/// The app that holds the world, and the character that asks for the routes.
struct Session {
	runner: Runner,
	character: Entity,
}

/// More ticks than any answer takes (the longest delay of the queue is a few ticks).
const MOST_TICKS_TO_WAIT: u64 = 100;

fn run(args: &[String]) -> Result<(), String> {
	let options = parse_options(args)?;
	let world = build_world(options.erosion, options.erosion_clock)?;
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(NavPlugin);
	app.add_plugin(AskingPlugin);
	let mut runner = app.finish().map_err(|error| format!("{error:?}"))?;
	let character = runner.world.spawn(());
	let mut session = Session {
		runner,
		character,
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

fn rows_of_file(
	session: &mut Session,
	lines: &[String],
) -> Result<Vec<String>, String> {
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

fn answer_case(
	session: &mut Session,
	case: &Value,
	rows: &mut Vec<String>,
) -> Result<(), String> {
	let steps = case["steps"].as_array().ok_or("a case without steps")?;
	for (index, step) in steps.iter().enumerate() {
		let request = case_rows::request_of(step, (0, 0))?;
		load_around(session, request.start, request.goal)?;
		let (answer, ticks) = ask_for_route(session, request)?;
		let status = answer.status();
		let route = match answer {
			PathAnswer::Found(route) => route,
			PathAnswer::Failed | PathAnswer::Arrived => Route::default(),
		};
		rows.push(case_rows::row(case, index + 1, step, request.actor, status, ticks, &route));
	}
	Ok(())
}

/// Asks the path service for a route and ticks until its answer is handed back; returns the answer and the number of ticks it took.
fn ask_for_route(
	session: &mut Session,
	request: PathRequest,
) -> Result<(PathAnswer, u64), String> {
	let runner = &mut session.runner;
	let asked_in_tick = runner.ticks();
	runner.resources.write::<AskedRoutes>().expect("the asked routes").0.push(PathAsk {
		character: session.character,
		actor: request.actor,
		start: request.start,
		goal: request.goal,
	});
	for _ in 0..MOST_TICKS_TO_WAIT {
		runner.tick();
		let answered_in_tick = runner.ticks() - 1;
		let mut service = runner.resources.write::<PathService>().expect("the path service");
		if let Some(answered) = service.take_answered().first() {
			let answer = service.take_answer(answered.ticket).ok_or("the answer was taken")?;
			return Ok((answer, answered_in_tick - asked_in_tick));
		}
	}
	Err(format!("no answer within {MOST_TICKS_TO_WAIT} ticks"))
}

/// Makes the chunks a request reads, in the World stage: the whole box of start and goal when they are near, else the two ends.
fn load_around(
	session: &mut Session,
	start: SquarePos,
	goal: SquarePos,
) -> Result<(), String> {
	let reach = (start.x - goal.x).abs().max((start.y - goal.y).abs());
	let areas = if reach <= LOAD_WHOLE_BOX_UP_TO_SQUARES {
		let (low_x, high_x) = (start.x.min(goal.x), start.x.max(goal.x));
		let (low_y, high_y) = (start.y.min(goal.y), start.y.max(goal.y));
		vec![SquareArea::new(
			(low_x - LOAD_MARGIN_SQUARES, low_y - LOAD_MARGIN_SQUARES),
			(high_x + LOAD_MARGIN_SQUARES + 1, high_y + LOAD_MARGIN_SQUARES + 1),
		)]
	} else {
		[start, goal].map(|end| SquareArea::around(end.x, end.y, LOAD_MARGIN_SQUARES)).to_vec()
	};
	let runner = &mut session.runner;
	runner.resources.write::<ChunkDemand>().expect("the chunk demand").areas = areas;
	let ticked = world_edits::tick_and_check_accepted(runner);
	runner.resources.write::<ChunkDemand>().expect("the chunk demand").areas.clear();
	ticked
}

/// A thing put into the world for one case: where it went and its place in the square's list.
struct Placed {
	pos: SquarePos,
	index: usize,
}

fn place_things(
	session: &mut Session,
	case: &Value,
) -> Result<Vec<Placed>, String> {
	let mut placed = Vec::new();
	for thing in case["setup"]["map"]["things"].as_array().into_iter().flatten() {
		if thing["kind"] != "solid" {
			return Err(format!("unknown thing {thing}"));
		}
		let pos = SquarePos::new(number(&thing["x"])?, number(&thing["y"])?, 0);
		load_around(session, pos, pos)?;
		let object = solid_thing(session)?;
		let index = objects_on(session, pos)?;
		world_edits::record_edit(
			&session.runner,
			WorldEdit::PlaceObject {
				pos,
				at: ListPlace::End,
				object,
			},
		);
		world_edits::tick_and_check_accepted(&mut session.runner)
			.map_err(|error| format!("cannot place the thing at {pos}: {error}"))?;
		placed.push(Placed {
			pos,
			index,
		});
	}
	Ok(placed)
}

/// What the oracle's builder puts for a "solid" thing.
fn solid_thing(session: &Session) -> Result<ObjectData, String> {
	let terrain = session.runner.resources.read::<Terrain>().expect("the terrain");
	let sprite = terrain
		.view()
		.tiles()
		.id(SOLID_THING_SPRITE)
		.ok_or("the solid container sprite is not in the tile table")?;
	Ok(ObjectData {
		sprite,
		kind: ObjectKind::Plain,
		flags: ObjectFlags::NONE,
		attached: Box::default(),
	})
}

/// How many objects the square holds, which is the place of an object put at the end of its list.
fn objects_on(
	session: &Session,
	pos: SquarePos,
) -> Result<usize, String> {
	let terrain = session.runner.resources.read::<Terrain>().expect("the terrain");
	let view = terrain.view();
	let square = view.square(pos).ok_or_else(|| format!("no square at {pos}"))?;
	Ok(square.object_count())
}

fn take_things_out(
	session: &mut Session,
	placed: &[Placed],
) -> Result<(), String> {
	for thing in placed.iter().rev() {
		world_edits::record_edit(
			&session.runner,
			WorldEdit::RemoveObject {
				pos: thing.pos,
				index: thing.index,
			},
		);
		world_edits::tick_and_check_accepted(&mut session.runner)
			.map_err(|error| format!("cannot take the thing out at {}: {error}", thing.pos))?;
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
fn apply_mods(
	session: &mut Session,
	case: &Value,
) -> Result<Vec<Modded>, String> {
	let mut modded = Vec::new();
	for modification in case["setup"]["map"]["mods"].as_array().into_iter().flatten() {
		let pos = SquarePos::new(number(&modification["x"])?, number(&modification["y"])?, 0);
		load_around(session, pos, pos)?;
		let north = modification["north"].as_bool().unwrap_or(false);
		let class = modification["cls"].as_str().unwrap_or_default();
		let (index, original) = {
			let terrain = session.runner.resources.read::<Terrain>().expect("the terrain");
			let view = terrain.view();
			let index = find_opening(&*view, pos, class, north)
				.ok_or_else(|| format!("no {class} on the {} edge at {pos}", edge_name(north)))?;
			(index, object_state_at(&*view, pos, index)?)
		};
		let change = change_of(modification["op"].as_str().unwrap_or_default())?;
		world_edits::request_change(&session.runner, pos, index, change);
		world_edits::tick_and_check_accepted(&mut session.runner)
			.map_err(|error| format!("cannot change the {class} at {pos}: {error}"))?;
		modded.push(Modded {
			pos,
			index,
			original,
		});
	}
	Ok(modded)
}

fn edge_name(north: bool) -> &'static str {
	if north {
		"north"
	} else {
		"west"
	}
}

fn change_of(operation: &str) -> Result<StateChange, String> {
	match operation {
		"open" => Ok(StateChange::Open {
			keys: Vec::new(),
		}),
		"lock" => Ok(StateChange::Lock),
		"smash" => Ok(StateChange::SmashGlass),
		other => Err(format!("unknown mod {other}")),
	}
}

/// The place in the square's list of the door or window of this class on this edge.
fn find_opening(
	world: &dyn WorldView,
	pos: SquarePos,
	class: &str,
	north: bool,
) -> Option<usize> {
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
		let edge = if north {
			walk.north
		} else {
			walk.west
		};
		let on_edge = if kind == ObjectKind::Door {
			edge.door
		} else {
			edge.window
		};
		object.kind() == kind && on_edge
	})
}

fn object_state_at(
	world: &dyn WorldView,
	pos: SquarePos,
	index: usize,
) -> Result<ObjectState, String> {
	let object = world
		.square(pos)
		.and_then(|square| square.object(index))
		.ok_or_else(|| format!("no object {index} at {pos}"))?;
	Ok(world.object_state(object))
}

fn undo_mods(
	session: &mut Session,
	modded: &[Modded],
) -> Result<(), String> {
	for modification in modded.iter().rev() {
		world_edits::record_edit(
			&session.runner,
			WorldEdit::SetObjectState {
				pos: modification.pos,
				index: modification.index,
				state: modification.original,
			},
		);
		world_edits::tick_and_check_accepted(&mut session.runner)
			.map_err(|error| format!("cannot restore {}: {error}", modification.pos))?;
	}
	Ok(())
}

fn number(value: &Value) -> Result<i32, String> {
	value.as_i64().map(|n| n as i32).ok_or_else(|| format!("not a number: {value}"))
}
