//! Writes the engine side of the harnesses `ui_options` and `ui_events`.
//!
//!     cargo run -p pz-lua-api --release --example ui_options_probe -- --scripts A,B [options]
//!
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --probes DIR     the folder of the probe scripts (default `tests/oracle/ui/probes`)
//!     --scripts A,B    the script names to run, without the folder (default: the options scripts of `OPTIONS_SCRIPTS`)
//!     --cache DIR      a scratch cache folder; it gets the profile the stock's oracle starts from (`options.ini` as the stock harness writes it) and the scripts' files
//!     --out DIR        where the run's files go (default `ui_options` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!
//! Boots the client role of the Lua host to the main menu over a scratch cache folder, then runs the probe scripts of the oracle on it frame by frame with
//! the runner `tests/oracle/ui/engine_runner.lua`. Writes `mod_output.jsonl` (the rows, in the stock probe mod's format), `client.log` (the lines the client
//! logged) and `client_options.ini` (the options file at the end), the three files `tests/oracle/ui/check_C.py` reads from a run of the stock.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pz_lua::Value;
use pz_lua_api::{ClientStart, LuaHost};
use pz_options::{ClientOptionsStore, OptionFiles, load_options, parse_option_overrides};
use pz_probe_kit::config::{oracle_install, repo_root};

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FOLDER: &str = "ui_options";
const DEFAULT_PROBES: &str = "tests/oracle/ui/probes";
/// The runner of the scripts.
const RUNNER: &str = include_str!("../../../../../tests/oracle/ui/engine_runner.lua");
/// The options scripts that run at the menu (spec/ui/options.md, spec/ui/core-and-misc-api.md).
const OPTIONS_SCRIPTS: [&str; 6] = [
	"C_options_roundtrip.lua",
	"C_options_ranges.lua",
	"C_options_side_effects.lua",
	"C_menu_files.lua",
	"C_core_options.lua",
	"C_options_misc.lua",
];
/// The lines of the profile the stock's oracle starts from (`tools/oracle/ui_oracle.py`): the volumes off, the window size, the terms accepted.
const PROFILE_LINES: [&str; 11] = [
	"version=8",
	"soundVolume=0",
	"musicVolume=0",
	"ambientVolume=0",
	"vehicleEngineVolume=0",
	"jumpScareVolume=0",
	"voiceVolumePlayers=0",
	"voiceVolumeMic=0",
	"voiceEnable=false",
	"fullScreen=false",
	"showSurvivalGuide=false",
];
const FRAME_MS: f64 = 1000.0 / 60.0;
const MAX_FRAMES: u32 = 20_000;
const SETTLE_FRAMES: u32 = 30;
/// The window of the oracle's runs.
const WINDOW: (u32, u32) = (1280, 720);

struct Options {
	install: Option<PathBuf>,
	list: Option<PathBuf>,
	probes: PathBuf,
	scripts: Vec<String>,
	cache: Option<PathBuf>,
	out: Option<PathBuf>,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		list: None,
		probes: repo_root().join(DEFAULT_PROBES),
		scripts: OPTIONS_SCRIPTS.iter().map(|s| (*s).to_owned()).collect(),
		cache: None,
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
			"--cache" => options.cache = Some(PathBuf::from(value)),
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

/// A fresh cache folder with the profile of the stock's oracle in it: the starting `options.ini`.
fn prepare_cache(cache: &Path) -> Result<(), String> {
	let _ = std::fs::remove_dir_all(cache);
	std::fs::create_dir_all(cache.join("Lua")).map_err(|e| e.to_string())?;
	let profile =
		PROFILE_LINES.join("\n") + &format!("\nwidth={}\nheight={}\n", WINDOW.0, WINDOW.1);
	std::fs::write(cache.join("options.ini"), profile).map_err(|e| e.to_string())
}

/// The options of the cache folder as a start reads them, written back at once as the stock does (spec/ui/options.md O4).
fn start_options(cache: &Path) -> Result<ClientOptionsStore, String> {
	let files = OptionFiles::NONE.with_client_file(cache.join("options.ini"));
	let overrides = parse_option_overrides::<&str>(&[]).map_err(|e| e.to_string())?;
	let mut store = load_options(&files, &overrides).map_err(|e| e.to_string())?.client;
	store.write_at_start().map_err(|e| e.to_string())?;
	Ok(store)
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

fn output_of(host: &LuaHost) -> Result<String, String> {
	let rows =
		host.lua().eval("return PZR_OUTPUT()", "=ui-options-output").map_err(|e| e.to_string())?;
	rows.first().and_then(Value::as_text).ok_or_else(|| "the runner gave no output".to_owned())
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let out = options.out.clone().unwrap_or_else(default_out);
	std::fs::create_dir_all(&out).map_err(|e| format!("cannot make {}: {e}", out.display()))?;
	let cache = options.cache.clone().unwrap_or_else(|| out.join("cache"));
	prepare_cache(&cache)?;
	let mut start = ClientStart::default().with_options(start_options(&cache)?);
	start.cache_dir = Some(cache.clone());
	let host = LuaHost::boot_client(&install, options.list.as_deref(), &start)?;
	let mut frame = 0u32;
	for _ in 0..SETTLE_FRAMES {
		frame += 1;
		host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
	}
	hand_over_scripts(&host, options)?;
	host.lua().exec(RUNNER, "=ui-options-runner").map_err(|e| e.to_string())?;
	while !is_done(&host) && frame < MAX_FRAMES {
		frame += 1;
		let report = host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
		for error in &report.event_errors {
			eprintln!("event error: {} {}", error.message, error.stack);
		}
	}
	let rows = output_of(&host)?;
	std::fs::write(out.join("mod_output.jsonl"), format!("{rows}\n")).map_err(|e| e.to_string())?;
	std::fs::write(out.join("client.log"), host.log_lines().join("\n") + "\n")
		.map_err(|e| e.to_string())?;
	let written = std::fs::read_to_string(cache.join("options.ini")).map_err(|e| e.to_string())?;
	std::fs::write(out.join("client_options.ini"), written).map_err(|e| e.to_string())?;
	println!(
		"{} scripts, {} frames, {} callback errors; wrote {}",
		options.scripts.len(),
		frame,
		host.callback_errors().len(),
		out.display()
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
			eprintln!("ui_options_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
