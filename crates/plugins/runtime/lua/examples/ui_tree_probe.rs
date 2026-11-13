//! Writes the engine side of the harness `ui_tree`.
//!
//!     cargo run -p pz-lua-api --release --example ui_tree_probe -- [options]
//!
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --probes DIR     the folder of the probe scripts (default `tests/oracle/ui/probes`)
//!     --scripts A,B    the script names to run, without the folder (default: the element tree scripts of `TREE_SCRIPTS`)
//!     --out DIR        where `mod_output.jsonl` goes (default `ui_tree` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!
//! Boots the client role of the Lua host to the main menu, then runs the probe scripts of the oracle on it frame by frame with the runner
//! `tests/oracle/ui/engine_runner.lua`: a script waits for frames, builds elements, reads them and writes rows. The rows are written in the format of the
//! stock client's probe mod, so `tests/oracle/ui/check_A.py` reads the folder as it reads a run of the stock.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_lua::Value;
use pz_lua_api::{ClientStart, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FOLDER: &str = "ui_tree";
const OUT_FILE: &str = "mod_output.jsonl";
const DEFAULT_PROBES: &str = "tests/oracle/ui/probes";
/// The runner of the scripts.
const RUNNER: &str = include_str!("../../../../../tests/oracle/ui/engine_runner.lua");
/// The scripts of the element tree and the frame (spec/ui/element-tree.md): those that need no input and no picture.
const TREE_SCRIPTS: [&str; 13] = [
	"A_tree_defaults.lua",
	"A_tree_float.lua",
	"A_tree_scroll.lua",
	"A_tree_anchors.lua",
	"A_tree_visibility.lua",
	"A_tree_maxdraw.lua",
	"A_tree_add_remove.lua",
	"A_tree_zorder.lua",
	"A_tree_backmost_flip.lua",
	"A_tree_update_order.lua",
	"A_tree_callbacks.lua",
	"A_tree_render_order.lua",
	"A_tree_resize_marks.lua",
];
/// The time between two frames, in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The most frames a run may take; a probe that never ends stops here.
const MAX_FRAMES: u32 = 20_000;
/// The frames of the menu that run before the first script starts, so the menu is idle.
const SETTLE_FRAMES: u32 = 30;

struct Options {
	install: Option<PathBuf>,
	list: Option<PathBuf>,
	probes: PathBuf,
	scripts: Vec<String>,
	out: Option<PathBuf>,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		list: None,
		probes: repo_root().join(DEFAULT_PROBES),
		scripts: TREE_SCRIPTS.iter().map(|s| (*s).to_owned()).collect(),
		out: None,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--install" => options.install = Some(PathBuf::from(value)),
			"--list" => options.list = Some(PathBuf::from(value)),
			"--probes" => options.probes = PathBuf::from(value),
			"--scripts" => options.scripts = value.split(',').map(str::to_owned).collect(),
			"--out" => options.out = Some(PathBuf::from(value)),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

fn default_out() -> PathBuf {
	let folder =
		std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned());
	PathBuf::from(folder).join(OUT_FOLDER)
}

/// Gives the runner the scripts to run: `PZR_SCRIPTS = { {name = ..., text = ...}, ... }`.
fn hand_over_scripts(
	host: &LuaHost,
	options: &Options,
) -> Result<(), String> {
	let lua = host.lua();
	let list = lua.create_table();
	for (position, name) in options.scripts.iter().enumerate() {
		let path = options.probes.join(name);
		let text = std::fs::read_to_string(&path)
			.map_err(|why| format!("cannot read {}: {why}", path.display()))?;
		let entry = lua.create_table();
		entry.set_str("name", &Value::text(name)).map_err(|e| e.to_string())?;
		entry.set_str("text", &Value::text(&text)).map_err(|e| e.to_string())?;
		list.set(&Value::Number((position + 1) as f64), &Value::Table(entry))
			.map_err(|e| e.to_string())?;
	}
	lua.globals().set_str("PZR_SCRIPTS", &Value::Table(list)).map_err(|e| e.to_string())
}

fn is_done(host: &LuaHost) -> bool {
	host.lua().globals().get_str("PZR_DONE").ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The rows the runner wrote.
fn output_of(host: &LuaHost) -> Result<String, String> {
	let rows =
		host.lua().eval("return PZR_OUTPUT()", "=ui-tree-output").map_err(|e| e.to_string())?;
	rows.first().and_then(Value::as_text).ok_or_else(|| "the runner gave no output".to_owned())
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let host = LuaHost::boot_client(&install, options.list.as_deref(), &ClientStart::default())?;
	let mut frame = 0u32;
	for _ in 0..SETTLE_FRAMES {
		frame += 1;
		host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
	}
	hand_over_scripts(&host, options)?;
	host.lua().exec(RUNNER, "=ui-tree-runner").map_err(|e| e.to_string())?;
	while !is_done(&host) && frame < MAX_FRAMES {
		frame += 1;
		let report = host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
		for error in &report.event_errors {
			eprintln!("event error: {} {}", error.message, error.stack);
		}
	}
	let out = options.out.clone().unwrap_or_else(default_out);
	std::fs::create_dir_all(&out).map_err(|e| format!("cannot make {}: {e}", out.display()))?;
	let rows = output_of(&host)?;
	std::fs::write(out.join(OUT_FILE), format!("{rows}\n")).map_err(|e| e.to_string())?;
	println!(
		"{} scripts, {} frames, {} callback errors; wrote {}",
		options.scripts.len(),
		frame,
		host.callback_errors().len(),
		out.join(OUT_FILE).display()
	);
	for error in host.callback_errors().iter().take(3) {
		println!("callback error: {}", error.lines().next().unwrap_or_default());
	}
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("ui_tree_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
