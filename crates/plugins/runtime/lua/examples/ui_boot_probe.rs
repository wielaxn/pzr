//! Writes the engine side of the harness `ui_boot_main_menu`.
//!
//!     cargo run -p pz-lua-api --release --example ui_boot_probe -- [options]
//!
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --out FILE       the output (default `ui_boot_main_menu.jsonl` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --cache DIR      the folder the client keeps its files in (default: none, so no file exists and none is written)
//!     --frames N       how many frames of the menu run before the tree is read (default 30: the stock's capture was taken when the menu was idle)
//!     --seed N         the random seed of the run (default: one whose first new description is a man, as the stock's tree sample was)
//!
//! Boots the client role of the Lua host against the install (the library file, the shared Lua, the client Lua, the boot events and the main
//! menu) and writes what can be seen without pixels as JSON lines: the files that ran and failed, the failed requires, the events fired in
//! order, the errors of their listeners, the Lua globals, the names answered by hand-written code and by not-yet answers, and the interface
//! tree the Lua built. Prints a short summary.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_lua::{Table, Value};
use pz_lua_api::{BootReport, ClientStart, FileOutcome, LuaHost, probe};
use pz_probe_kit::config::oracle_install;
use pz_probe_kit::dump;
use pz_ui::{ElementId, UiTree};
use serde_json::{Value as Json, json};

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FILE: &str = "ui_boot_main_menu.jsonl";
/// The field of an element's Lua table that names its kind (`ISPanel`, `MainScreen`).
const TYPE_FIELD: &str = "Type";
/// How deep the tree is listed: the stock probe's limit (`tests/oracle/ui/probes/U0_menu_tree.lua`); the elements below it are not counted.
const MAX_TREE_DEPTH: usize = 6;
/// How many frames of the menu run before the tree is read.
const MENU_IDLE_FRAMES: u32 = 30;
/// The time between two frames of the run, in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;
/// How many lines of a failing listener's stack the probe file keeps.
const WHERE_LINES: usize = 4;
/// The random seed of the run. A new description is a woman or a man by a coin toss, and the controls that only a man has (chest hair, beard) are
/// hidden for a woman; the stock's tree sample was taken with a man, so the run uses a seed whose first new description is a man.
const STOCK_SAMPLE_SEED: u64 = 1;

struct Options {
	install: Option<PathBuf>,
	list: Option<PathBuf>,
	out: Option<PathBuf>,
	cache: Option<PathBuf>,
	frames: u32,
	seed: u64,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		list: None,
		out: None,
		cache: None,
		frames: MENU_IDLE_FRAMES,
		seed: STOCK_SAMPLE_SEED,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = PathBuf::from(args.next().ok_or(format!("{flag} needs a value"))?);
		match flag.as_str() {
			"--install" => options.install = Some(value),
			"--list" => options.list = Some(value),
			"--out" => options.out = Some(value),
			"--cache" => options.cache = Some(value),
			"--frames" => {
				options.frames =
					value.to_string_lossy().parse().map_err(|_| "--frames needs a number")?;
			}
			"--seed" => {
				options.seed =
					value.to_string_lossy().parse().map_err(|_| "--seed needs a number")?;
			}
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

fn default_out() -> PathBuf {
	let folder =
		std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned());
	PathBuf::from(folder).join(OUT_FILE)
}

fn first_line(text: &str) -> &str {
	text.lines().next().unwrap_or_default()
}

fn file_lines(report: &BootReport) -> Vec<Json> {
	let mut lines = vec![json!({
		"kind": "boot",
		"files": report.files.len(),
		"loaded": report.loaded(),
		"failed": report.failed(),
		"terms_screen": format!("{:?}", report.terms_screen),
	})];
	for file in report.files.iter().filter(|f| f.outcome != FileOutcome::Loaded) {
		lines.push(json!({"kind": "file_error", "path": file.path, "cause": file.likely_cause()}));
	}
	for missing in &report.missing_modules {
		lines.push(
			json!({"kind": "missing_require", "requirer": missing.requirer, "module": missing.module}),
		);
	}
	lines
}

fn event_lines(report: &BootReport) -> Vec<Json> {
	let mut lines = vec![json!({"kind": "event_sequence", "names": report.fired_events})];
	for error in &report.event_errors {
		lines.push(json!({
			"kind": "event_error",
			"event": error.event,
			"message": first_line(&error.message),
			"where": error.stack.lines().skip(2).take(WHERE_LINES).map(str::trim).collect::<Vec<_>>().join(" <- "),
		}));
	}
	lines
}

fn name_lines(
	report: &BootReport,
	host: &LuaHost,
) -> Vec<Json> {
	let mut lines = Vec::new();
	for (name, calls) in &report.not_yet_calls {
		let context = report.not_yet_first_context.get(name).map_or("", String::as_str);
		lines.push(json!({"kind": "not_yet", "name": name, "calls": calls, "context": context}));
	}
	for (name, calls) in &report.placeholder_calls {
		lines.push(json!({"kind": "placeholder", "name": name, "calls": calls}));
	}
	for class in &host.implemented().classes {
		lines.push(json!({
			"kind": "implemented_class",
			"class": class.long_name,
			"methods": class.methods,
			"statics": class.statics,
		}));
	}
	lines
		.push(json!({"kind": "implemented_globals", "names": host.implemented().global_functions}));
	lines
}

/// The not-yet names the menu frames called (the draw calls), with the calls the frames made: what is left of the counts after the boot's.
fn frame_name_lines(
	report: &BootReport,
	host: &LuaHost,
) -> Vec<Json> {
	host.client()
		.not_yet
		.calls()
		.iter()
		.filter_map(|(name, total)| {
			let at_boot = report.not_yet_calls.get(name).copied().unwrap_or(0);
			(*total > at_boot)
				.then(|| json!({"kind": "not_yet_frames", "name": name, "calls": total - at_boot}))
		})
		.collect()
}

/// The name of an element: its table's `Type`, else the class it was made as.
fn element_name(
	host: &LuaHost,
	tree: &UiTree,
	id: ElementId,
) -> String {
	let Some(element) = tree.get(id) else {
		return String::new();
	};
	let table: Option<Table> = element
		.table_slot
		.and_then(|slot| host.client().element_tables.borrow().get(slot).cloned());
	let kind = table.and_then(|t| t.get_str(TYPE_FIELD).ok()).and_then(|v| v.as_text());
	kind.unwrap_or_else(|| element.class_name.clone())
}

fn element_lines(host: &LuaHost) -> Vec<Json> {
	let tree = host.client().tree.borrow();
	let mut lines = vec![json!({
		"kind": "tree",
		"elements": tree.element_count(),
		"roots": tree.roots().len(),
	})];
	let main_screen = host.lua().globals().get_str("MainScreen").ok();
	let has_instance = matches!(&main_screen, Some(Value::Table(t)) if !t.get_str("instance").map_or(true, |v| v.is_nil()));
	lines.push(json!({"kind": "main_screen", "instance": has_instance}));
	let screen = main_screen_element(host);
	let in_root_list = screen.is_some_and(|id| tree.roots().contains(&id));
	lines.push(
		json!({"kind": "main_screen_element", "found": screen.is_some(), "in_root_list": in_root_list}),
	);
	let mut start: Vec<ElementId> = tree.roots().to_vec();
	start.extend(screen.filter(|_| !in_root_list));
	let mut stack: Vec<(ElementId, usize)> = start.iter().rev().map(|&id| (id, 0)).collect();
	while let Some((id, depth)) = stack.pop() {
		let Some(element) = tree.get(id) else {
			continue;
		};
		lines.push(json!({
			"kind": "element",
			"depth": depth,
			"name": element_name(host, &tree, id),
			"class": element.class_name,
			"children": element.children.len(),
			"visible": element.visible,
		}));
		if depth < MAX_TREE_DEPTH {
			stack.extend(element.children.iter().rev().map(|&child| (child, depth + 1)));
		}
	}
	lines
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let start = ClientStart {
		cache_dir: options.cache.clone(),
		random_seed: options.seed,
		..ClientStart::default()
	};
	let host = LuaHost::boot_client(&install, options.list.as_deref(), &start)?;
	let frame_errors = run_frames(&host, options.frames)?;
	let report = host.report();
	let mut lines = file_lines(report);
	lines.extend(event_lines(report));
	let globals = probe::global_lines(host.lua(), host.installed()).map_err(|e| e.to_string())?;
	lines.extend(globals.iter().filter_map(|text| serde_json::from_str(text).ok()));
	let events_count = count_events(&host);
	lines.push(json!({"kind": "events_table", "names": events_count}));
	lines.extend(name_lines(report, &host));
	lines.extend(frame_name_lines(report, &host));
	lines.extend(element_lines(&host));
	lines.extend(frame_errors.iter().map(|text| json!({"kind": "frame_error", "message": text})));
	let out = options.out.clone().unwrap_or_else(default_out);
	let texts: Vec<String> = lines.iter().map(Json::to_string).collect();
	dump::write_lines(&out, texts.iter().map(String::as_str))?;
	print!("{}", report.summary());
	println!("wrote {} lines to {}", texts.len(), out.display());
	Ok(())
}

/// Runs the menu frames; the errors of the Lua callbacks and of the frame's events, as text.
fn run_frames(
	host: &LuaHost,
	frames: u32,
) -> Result<Vec<String>, String> {
	let mut errors = Vec::new();
	for frame in 1..=frames {
		let report = host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
		errors.extend(
			report.event_errors.iter().map(|e| format!("{}: {}", e.event, first_line(&e.message))),
		);
		if let Some(parented) = report.parented_root {
			errors.push(format!("a root element has a parent: {parented:?}"));
		}
	}
	errors.extend(host.callback_errors());
	errors.dedup();
	Ok(errors)
}

/// The element of `MainScreen.instance` (the Lua field `javaObject`), if the Lua made one.
fn main_screen_element(host: &LuaHost) -> Option<ElementId> {
	let chunk = "return MainScreen.instance.javaObject";
	let found = host.lua().eval(chunk, "=main-screen").ok()?;
	match found.first()? {
		Value::Object(object) => Some(ElementId(object.bits.raw as u32)),
		_ => None,
	}
}

/// How many names the `Events` table holds.
fn count_events(host: &LuaHost) -> usize {
	let chunk = "local n = 0 for _ in pairs(Events) do n = n + 1 end return n";
	host.lua()
		.eval(chunk, "=events-count")
		.ok()
		.and_then(|values| values.first().and_then(Value::as_number))
		.map_or(0, |n| n as usize)
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("ui_boot_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
