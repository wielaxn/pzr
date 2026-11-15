//! The sim scenario runner on the Lua API: the SAME runner Lua the stock server runs (`tests/oracle/sim/runner/`) and
//! the committed case files, run on a real `pz-sim` world through `pz-lua-api`, compared with the recorded oracle results.
//!
//! Inputs that are never committed: the golden results (`.local/golden/sim/<folder>_<file>/`), the professions' boosts
//! (`.local/golden/scripts_dump`) and, for the cases that make items, the install's item and fluid scripts (the oracle
//! copy named in `.local/config.toml`). When one is missing the group says so and is skipped (the harness reports
//! BLOCKED). The report format and the comparison rule are those of the Rust runners (`pz_probe_kit::sim_cases`).

// Each test binary uses only its half of the support code.
#![allow(dead_code)]

mod cases_lua;
mod inputs;
mod sprites;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_lua::{Lua, LuaOptions, Value};
use pz_lua_classes::SurfaceList;
use pz_lua_classes::sim_api::SimApi;
use pz_lua_classes::support::host::Host;
use pz_probe_kit::config::repo_root;
use pz_probe_kit::sim_cases::{Group, case_lines, latest_results, reads_agree, tolerance_of_read};
use serde_json::Value as Json;

pub use inputs::Inputs;

/// The Lua of the driver that gives the runner its `ctx` (`tests/oracle/sim/engine_driver.lua`).
fn driver_source() -> String {
	let path = repo_root().join("tests/oracle/sim/engine_driver.lua");
	fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}
/// The seed of the world's own random stream, as the old runner used.
const WORLD_SEED: u64 = 1;
/// Where the stock server's bot stands; the stub cell puts its room a few squares away.
const BOT_POSITION: (i32, i32) = (10776, 9764);

/// The runner Lua as `tools/oracle/sim.py` joins it: the core, the reset modules in name order, the end.
fn runner_source() -> String {
	let dir = repo_root().join("tests/oracle/sim/runner");
	let mut resets: Vec<_> = fs::read_dir(&dir)
		.expect("the runner folder exists")
		.filter_map(|entry| entry.ok().map(|e| e.path()))
		.filter(|path| {
			path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("reset_"))
		})
		.collect();
	resets.sort();
	let mut parts = vec![dir.join("sim_core.lua")];
	parts.extend(resets);
	parts.push(dir.join("run_main.lua"));
	parts
		.iter()
		.map(|path| fs::read_to_string(path).expect("the runner files are readable"))
		.collect::<Vec<_>>()
		.join("\n")
}

/// One result line the runner emitted.
struct Emitted {
	lines: Vec<Json>,
}

/// A VM with the sim API installed over a fresh world.
pub struct Engine {
	pub lua: Lua,
	/// The messages of the bridge's log (rejected calls and engine failures).
	pub log: Rc<RefCell<Vec<String>>>,
	pub world: Rc<RefCell<CharacterHost>>,
	/// The host the classes run against (the objects scripts made, the sprites).
	pub host: Rc<Host>,
}

/// A fresh world and a VM that runs against it, with the classes alone (no surface list).
pub fn engine(inputs: &Inputs) -> Result<Engine, String> {
	engine_over(inputs, &SurfaceList::default())
}

/// The prepared surface list of this checkout (`.local/lua-api/surface.txt`), when it exists.
pub fn surface_list() -> Option<SurfaceList> {
	let path = repo_root().join(".local/lua-api/surface.txt");
	path.exists().then(|| SurfaceList::read_file(&path).expect("the surface list reads"))
}

/// A fresh world and a VM that runs against it, with the classes installed over the placeholders of `surface`.
pub fn engine_over(
	inputs: &Inputs,
	surface: &SurfaceList,
) -> Result<Engine, String> {
	let world = Rc::new(RefCell::new(CharacterHost::new(
		WORLD_SEED,
		HostSetup {
			item_data: inputs.item_data.clone(),
			..HostSetup::default()
		},
	)));
	let lua = Lua::new(LuaOptions::default()).map_err(|e| e.to_string())?;
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push(entry.message.clone()));
	let api = SimApi::new(world.clone(), inputs.sim_inputs(BOT_POSITION));
	if let Some(definitions) = &inputs.sprites {
		api.host().client().sprites.borrow_mut().use_definitions(definitions.clone());
	}
	api.install(&lua, surface).map_err(|e| e.to_string())?;
	lua.exec(inputs::KEY_RING_ACCEPT_FUNCTION, "=accept").map_err(|e| e.to_string())?;
	Ok(Engine {
		lua,
		log,
		world,
		host: api.host().clone(),
	})
}

/// Runs the cases of `lines` on a fresh world and returns the result lines the runner emitted.
fn run_runner(
	engine: Engine,
	lines: &[String],
) -> Result<Emitted, String> {
	let Engine {
		lua,
		log,
		..
	} = engine;
	let emitted = Rc::new(RefCell::new(Vec::<String>::new()));
	let sink = emitted.clone();
	let emit = lua.create_function(move |_, args| {
		if let Some(text) = args.first().and_then(Value::as_text) {
			sink.borrow_mut().push(text);
		}
		Ok(Vec::new())
	});
	let driver = lua.load(&driver_source(), "=driver").map_err(|e| e.to_string())?;
	driver
		.call(&[
			Value::text(&runner_source()),
			Value::text(&cases_lua::cases_source(lines)),
			Value::Number(f64::from(BOT_POSITION.0)),
			Value::Number(f64::from(BOT_POSITION.1)),
			Value::Function(emit),
		])
		.map_err(|e| e.to_string())?;
	let lines = emitted
		.borrow()
		.iter()
		.map(|text| serde_json::from_str(text).map_err(|e| format!("{e}: {text}")))
		.collect::<Result<_, _>>()?;
	if !log.borrow().is_empty() {
		eprintln!("{} engine log lines, first: {}", log.borrow().len(), log.borrow()[0]);
	}
	Ok(Emitted {
		lines,
	})
}

/// Runs the cases of one file against its golden run. `report_name` is the group name the compare script expects.
/// The classes go over the placeholders of the prepared surface list when this checkout has one (the way the game
/// runs them), and stand alone otherwise.
pub fn run_case_file(
	inputs: &Inputs,
	folder: &str,
	file: &str,
	report_name: &str,
) -> Group {
	let surface = surface_list().unwrap_or_default();
	run_case_file_over(inputs, &surface, folder, file, report_name)
}

/// As [`run_case_file`], with the classes installed over the placeholders of a surface list.
pub fn run_case_file_over(
	inputs: &Inputs,
	surface: &SurfaceList,
	folder: &str,
	file: &str,
	report_name: &str,
) -> Group {
	run_case_file_against(inputs, surface, folder, file, &format!("{folder}_{file}"), report_name)
}

/// As [`run_case_file_over`], against the golden run of another name (a case file that was run as part of a larger one).
pub fn run_case_file_against(
	inputs: &Inputs,
	surface: &SurfaceList,
	folder: &str,
	file: &str,
	run_name: &str,
	report_name: &str,
) -> Group {
	let Some(results) = latest_results(run_name) else {
		let reason = format!("no golden oracle run `{run_name}` under .local/golden/sim");
		eprintln!("{reason}: {file} not compared");
		return Group::skipped(report_name, reason);
	};
	let lines = case_lines(folder, file);
	let run_lines: Vec<String> =
		lines.iter().map(|line| with_recorded_multiplier(line, &results)).collect();
	let emitted =
		match engine_over(inputs, surface).and_then(|engine| run_runner(engine, &run_lines)) {
			Ok(emitted) => emitted,
			Err(error) => {
				return Group {
					name: report_name.to_owned(),
					total: lines.len(),
					differences: vec![format!("the runner did not finish: {error}")],
					skipped: None,
				};
			}
		};
	let ours: std::collections::HashMap<String, &Json> = emitted
		.lines
		.iter()
		.filter(|line| line["format"] == "pzr-sim-result/1")
		.filter_map(|line| Some((line["id"].as_str()?.to_owned(), line)))
		.collect();
	let differences = lines
		.iter()
		.filter_map(|line| {
			let case: Json = serde_json::from_str(line).expect("case files parse");
			let id = case["id"].as_str().unwrap_or_default().to_owned();
			difference(&case, ours.get(&id).copied(), results.get(&id))
				.map(|why| format!("{id}: {why}"))
		})
		.collect();
	Group {
		name: report_name.to_owned(),
		total: lines.len(),
		differences,
		skipped: None,
	}
}

/// The case with the raw multiplier the oracle had in force. A case asks for `setup.multiplier` and the stock server
/// gets within a float step of it, by the frame factor of that run (spec `scenario-format.md`, the result's `m`); a
/// long run of updates (a hundred days of hourly updates) reads that step in its hour, so the case is run with the
/// value the oracle recorded, as the spec's Python models do.
fn with_recorded_multiplier(
	line: &str,
	results: &HashMap<String, Json>,
) -> String {
	let mut case: Json = serde_json::from_str(line).expect("case files parse");
	let recorded = case["id"]
		.as_str()
		.and_then(|id| results.get(id))
		.map(|result| result["m"].clone())
		.filter(Json::is_number);
	match (case["setup"].get_mut("multiplier"), recorded) {
		(Some(asked), Some(recorded)) => *asked = recorded,
		_ => return line.to_owned(),
	}
	case.to_string()
}

/// Why our result differs from the oracle's for one case, or `None` when they agree.
fn difference(
	case: &Json,
	ours: Option<&Json>,
	oracle: Option<&Json>,
) -> Option<String> {
	let Some(oracle) = oracle else {
		return Some("no recorded oracle result".to_owned());
	};
	let Some(ours) = ours else {
		return Some("the runner wrote no result".to_owned());
	};
	if ours["ok"] != oracle["ok"] {
		return Some(format!(
			"ok: oracle {} ours {} ({})",
			oracle["ok"], ours["ok"], ours["error"]
		));
	}
	if oracle["ok"] != true {
		return None;
	}
	let (Some(expected), Some(got)) = (oracle["reads"].as_array(), ours["reads"].as_array()) else {
		return Some("a result without reads".to_owned());
	};
	if expected.len() != got.len() {
		return Some(format!("read count: oracle {} ours {}", expected.len(), got.len()));
	}
	got.iter().zip(expected).enumerate().find_map(|(index, (ours, oracle))| {
		(!reads_agree(ours, oracle, tolerance_of_read(case, index)))
			.then(|| format!("read {index}: oracle {oracle} ours {ours}"))
	})
}
