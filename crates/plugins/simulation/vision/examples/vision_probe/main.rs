//! Parity probe of `pz-vision`: the could-see and can-see squares of the golden scenes, as `<scene>.sight.json` files for
//! `tests/oracle/vision/check_vision.py --ours DIR`.
//!
//! ```text
//! vision_probe [--out DIR] [--runs RUN...] [--server] [--full-light]
//! ```
//!
//! For every scene the listing of a golden screenshot run (`.local/golden/screens/<run>/mod_output.jsonl`, rows of kind `vis`)
//! is turned into a flat world, the player of the scene looks at it, and the squares the crate reports on the player's level are
//! written as `{"could_see": [[x, y, z]...], "can_see": [...]}`. Scenes are named as the checker names them: the scene name, or
//! `scene__phase` when a run holds several phases of it. With `--server` the server's rule (could-see only, the diagonal step
//! tested from one side) is used and `can_see` is left empty. By default the player's cone is fed the listed light of the
//! player's square and of the square ahead and whether the square is in a room (the darkness term, V16); `--full-light` gives full light.

mod listing;
mod tiles;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pz_core::LocalPlayerId;
use pz_probe_kit::{config, files};
use pz_vision::ecs::components::view_radius::ViewRadius;
use pz_vision::headless::VisionHost;
use pz_vision::{LookDirection, ViewPoint, ViewerState};
use pz_world::SquarePos;
use serde_json::{Value, json};

const DEFAULT_OUTPUT: &str = ".local/engine/vision/sight";
/// The runs the checker reads when it is given none (36 scenes). A scene held by several runs is taken from the first one that
/// holds it, as the checker does, so runs that repeat scene names (`vis-g1`, `vis-g4`) are given one at a time.
const DEFAULT_RUNS: [&str; 4] = ["cut-g4", "cut-g5a", "cut-g5b", "rend-g3"];

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(count) => {
			println!("vision_probe: wrote {count} scene files");
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("vision_probe: {message}");
			ExitCode::from(2)
		}
	}
}

struct Options {
	out: PathBuf,
	runs: Vec<String>,
	server: bool,
	/// Feed the listed light of the player's square and the square ahead to the darkness term (else full light).
	listed_light: bool,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
	let mut options = Options {
		out: config::repo_root().join(DEFAULT_OUTPUT),
		runs: DEFAULT_RUNS.iter().map(|run| (*run).to_owned()).collect(),
		server: false,
		listed_light: true,
	};
	let mut explicit_runs = Vec::new();
	let mut rest = args.iter().peekable();
	while let Some(arg) = rest.next() {
		match arg.as_str() {
			"--out" => options.out = PathBuf::from(rest.next().ok_or("--out needs a folder")?),
			"--runs" => {
				while let Some(run) = rest.next_if(|next| !next.starts_with("--")) {
					explicit_runs.push(run.clone());
				}
			}
			"--server" => options.server = true,
			"--full-light" => options.listed_light = false,
			other => return Err(format!("unknown argument {other}")),
		}
	}
	if !explicit_runs.is_empty() {
		options.runs = explicit_runs;
	}
	Ok(options)
}

fn run(args: &[String]) -> Result<usize, String> {
	let options = parse_options(args)?;
	let repo = config::repo_root();
	let defs = tiles::load_sprite_defs(&tiles::newest_dump(&repo)?)?;
	let (catalog, kinds) = tiles::catalog_of(&defs);
	let setups = scene_setups(&repo);
	let mut done = HashSet::new();
	let mut written = 0;
	for run in &options.runs {
		let path = repo.join(".local/golden/screens").join(run).join("mod_output.jsonl");
		let rows = read_scene_rows(&path)?;
		for (name, row, setup) in scenes_of_run(&rows, &setups) {
			if !done.insert(name.clone()) {
				continue;
			}
			let Some(player) = player_of(&row) else {
				continue;
			};
			let squares = listing::listed_squares(&row);
			let world = listing::build_world(&catalog, &kinds, &squares);
			let facing = row["facing"].as_str().unwrap_or_default();
			let in_room = listing::square_is_in_room(&row, player.square());
			let lit = Lighting::new(&squares, &player, facing, in_room, options.listed_light);
			let sight = see(world, &squares, &player, facing, &setup, lit, options.server);
			files::write_json_pretty(&options.out.join(format!("{name}.sight.json")), &sight)?;
			written += 1;
		}
	}
	Ok(written)
}

/// What a scene file says about the player besides the place: the facing, the stats, the traits and the climate override.
#[derive(Debug, Clone, Default)]
struct SceneSetup {
	facing: String,
	stats: BTreeMap<String, f64>,
	traits: Vec<String>,
	climate: BTreeMap<String, f64>,
}

const FATIGUE_STAT: &str = "FATIGUE";
const INTOXICATION_STAT: &str = "INTOXICATION";
const PANIC_STAT: &str = "PANIC";
const EAGLE_EYED_TRAIT: &str = "EAGLE_EYED";
const NIGHT_VISION_TRAIT: &str = "NIGHT_VISION";
const DAYLIGHT_STRENGTH: &str = "FLOAT_DAYLIGHT_STRENGTH";
const NIGHT_STRENGTH: &str = "FLOAT_NIGHT_STRENGTH";
/// The daylight share of the oracle's clear noon, whatever the hour (spec V26).
const CLEAR_NOON_DAYLIGHT: f64 = 0.851;
/// The moodle level the scenes' stat values stand for. The stat-to-level step belongs to the actors crate; these are the
/// levels the measured scenes reach (V26: 40, 80 and 100 intoxication all narrow, panic 100 is the top level and 50 is not).
const DRUNK_LEVEL_FOR_ANY_INTOXICATION: u8 = 4;
const TOP_MOODLE_LEVEL: u8 = 4;
const PANIC_STAT_AT_TOP_LEVEL: f64 = 100.0;

impl SceneSetup {
	fn of_scene_file(path: &Path) -> Option<SceneSetup> {
		let scene: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
		let numbers = |key: &str| -> BTreeMap<String, f64> {
			scene[key]
				.as_object()
				.map(|map| map.iter().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect())
				.unwrap_or_default()
		};
		Some(SceneSetup {
			facing: scene["facing"].as_str().unwrap_or_default().to_owned(),
			stats: numbers("stats"),
			traits: scene["traits"]
				.as_array()
				.map(|items| items.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect())
				.unwrap_or_default(),
			climate: numbers("climate"),
		})
	}

	/// Puts the scene's stats, traits and climate into a viewer.
	fn apply(
		&self,
		viewer: &mut ViewerState,
	) {
		let stat = |name: &str| self.stats.get(name).copied().unwrap_or(0.0);
		viewer.tiredness = stat(FATIGUE_STAT);
		viewer.intoxication = stat(INTOXICATION_STAT);
		if viewer.intoxication > 0.0 {
			viewer.drunk_level = DRUNK_LEVEL_FOR_ANY_INTOXICATION;
		}
		if stat(PANIC_STAT) >= PANIC_STAT_AT_TOP_LEVEL {
			viewer.panic_level = TOP_MOODLE_LEVEL;
		}
		viewer.traits.eagle_eyed = self.traits.iter().any(|t| t == EAGLE_EYED_TRAIT);
		viewer.traits.night_vision = self.traits.iter().any(|t| t == NIGHT_VISION_TRAIT);
		viewer.daylight_share =
			self.climate.get(DAYLIGHT_STRENGTH).copied().unwrap_or(CLEAR_NOON_DAYLIGHT);
		viewer.night_share = self.climate.get(NIGHT_STRENGTH).copied().unwrap_or(0.0);
	}
}

/// The setup of each scene file of the scene folder (`r_*.json`), by scene name.
fn scene_setups(repo: &Path) -> BTreeMap<String, SceneSetup> {
	let mut setups = BTreeMap::new();
	let folder = repo.join("tools/oracle/screen_scenes");
	let Ok(entries) = std::fs::read_dir(folder) else {
		return setups;
	};
	for path in entries.filter_map(|e| e.ok()).map(|e| e.path()) {
		let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
		if !stem.starts_with("r_") || path.extension().is_none_or(|e| e != "json") {
			continue;
		}
		if let Some(setup) = SceneSetup::of_scene_file(&path) {
			setups.insert(stem.to_owned(), setup);
		}
	}
	setups
}

/// The `vis` and `ready` rows of a run (the only rows the probe needs, found without parsing the large ones).
fn read_scene_rows(path: &Path) -> Result<Vec<Value>, String> {
	let text = std::fs::read_to_string(path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	Ok(text
		.lines()
		.filter(|line| {
			["vis", "ready"].iter().any(|kind| {
				line.contains(&format!("\"kind\": \"{kind}\""))
					|| line.contains(&format!("\"kind\":\"{kind}\""))
			})
		})
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.collect())
}

/// The scenes of a run with the checker's names, each with its `vis` row and the facing put in.
fn scenes_of_run(
	rows: &[Value],
	setups: &BTreeMap<String, SceneSetup>,
) -> Vec<(String, Value, SceneSetup)> {
	let phase_names: BTreeMap<(String, i64), String> = rows
		.iter()
		.filter(|row| row["kind"] == "ready")
		.map(|row| {
			let key = (
				row["scene"].as_str().unwrap_or_default().to_owned(),
				row["phase"].as_i64().unwrap_or(1),
			);
			(key, row["phase_name"].as_str().unwrap_or_default().to_owned())
		})
		.collect();
	let vis: Vec<&Value> = rows.iter().filter(|row| row["kind"] == "vis").collect();
	let mut per_scene: BTreeMap<&str, usize> = BTreeMap::new();
	for row in &vis {
		*per_scene.entry(row["scene"].as_str().unwrap_or_default()).or_default() += 1;
	}
	vis.iter()
		.map(|row| {
			let base = row["scene"].as_str().unwrap_or_default();
			let phase = row["phase"].as_i64().unwrap_or(1);
			let name = if per_scene[base] == 1 {
				base.to_owned()
			} else {
				match phase_names.get(&(base.to_owned(), phase)).filter(|n| !n.is_empty()) {
					Some(phase_name) => format!("{base}__{phase_name}"),
					None => format!("{base}__{phase}"),
				}
			};
			let mut row = (*row).clone();
			let setup = setups.get(base).cloned().unwrap_or_default();
			let facing = row["player_dir"].as_str().unwrap_or(&setup.facing).to_owned();
			row["facing"] = Value::String(facing);
			(name, row, setup)
		})
		.collect()
}

/// The player of a listing: exact position and level.
struct Player {
	x: f64,
	y: f64,
	z: i32,
}

impl Player {
	fn square(&self) -> SquarePos {
		SquarePos::new(self.x.floor() as i32, self.y.floor() as i32, self.z)
	}
}

/// The light the viewer passes to the darkness term: its own square, the square ahead, and whether it stands in a room.
#[derive(Clone, Copy)]
struct Lighting {
	here: f64,
	ahead: f64,
	in_room: bool,
}

impl Lighting {
	const FULL: Lighting = Lighting {
		here: 1.0,
		ahead: 1.0,
		in_room: false,
	};

	fn new(
		squares: &[listing::ListedSquare],
		player: &Player,
		facing: &str,
		in_room: bool,
		listed: bool,
	) -> Lighting {
		let Some(look) = look_of(facing).filter(|_| listed) else {
			return Lighting::FULL;
		};
		let own = player.square();
		let light_at = |x: i32, y: i32| {
			squares.iter().find(|s| s.pos == SquarePos::new(x, y, own.z)).map(|s| s.brightness)
		};
		let ahead = light_at(own.x + look.x as i32, own.y + look.y as i32);
		match light_at(own.x, own.y) {
			Some(here) => Lighting {
				here,
				ahead: ahead.unwrap_or(here),
				in_room,
			},
			None => Lighting::FULL,
		}
	}
}

fn player_of(row: &Value) -> Option<Player> {
	let character = row["characters"].as_array()?.iter().find(|c| c[0] == "player")?;
	Some(Player {
		x: character[1].as_f64()?,
		y: character[2].as_f64()?,
		z: character[3].as_f64()? as i32,
	})
}

fn look_of(facing: &str) -> Option<LookDirection> {
	match facing {
		"N" => Some(LookDirection::NORTH),
		"E" => Some(LookDirection::EAST),
		"S" => Some(LookDirection::SOUTH),
		"W" => Some(LookDirection::WEST),
		_ => None,
	}
}

/// The squares of the player's level that the crate reports, in the checker's file form.
/// The squares of `area` the dedicated server's block marks could-see for a player on `square`, row by row: the player is a
/// connected player of a vision host, the Vision stage runs once, and the server's own block (larger than the scene) is asked.
fn server_could_see(
	world: pz_world::FlatWorld,
	area: pz_world::SquareArea,
	square: SquarePos,
) -> Vec<SquarePos> {
	let mut host = VisionHost::new(world);
	let player = host.add_server_player(LocalPlayerId::FIRST, square);
	host.step();
	let rows = area.low.1..area.high.1;
	let columns = area.low.0..area.high.0;
	rows.flat_map(|y| columns.clone().map(move |x| SquarePos::new(x, y, square.z)))
		.filter(|&pos| host.server_sees(player, pos))
		.collect()
}

fn see(
	world: pz_world::FlatWorld,
	squares: &[listing::ListedSquare],
	player: &Player,
	facing: &str,
	setup: &SceneSetup,
	lighting: Lighting,
	server: bool,
) -> Value {
	let area = listing::area_of(squares);
	let square = SquarePos::new(player.x.floor() as i32, player.y.floor() as i32, player.z);
	let mut viewer = ViewerState::on_foot(LocalPlayerId::FIRST, square);
	viewer.position = ViewPoint {
		x: player.x,
		y: player.y,
	};
	viewer.look = look_of(facing).unwrap_or(LookDirection::NORTH);
	setup.apply(&mut viewer);
	viewer.brightness_here = lighting.here;
	viewer.brightness_ahead = lighting.ahead;
	viewer.in_room = lighting.in_room;
	let to_json = |positions: Vec<SquarePos>| -> Vec<Value> {
		positions.iter().map(|p| json!([p.x, p.y, p.z])).collect()
	};
	if server {
		return json!({"could_see": to_json(server_could_see(world, area, square)), "can_see": []});
	}
	let mut host = VisionHost::new(world);
	let radius = ViewRadius((area.high.0 - area.low.0) / 2);
	let viewer = host.add_viewer(viewer, radius);
	host.settle_cone(viewer);
	host.step();
	let field = host.field_of(viewer);
	json!({
		"could_see": to_json(field.could_see_squares().collect()),
		"can_see": to_json(field.can_see_squares().collect()),
	})
}
