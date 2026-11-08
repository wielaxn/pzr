//! Writes the engine side of the harnesses `lua_api_surface` and `lua_boot_globals`.
//!
//!     cargo run -p pz-lua-api --release --example lua_api_probe -- surface [options]
//!     cargo run -p pz-lua-api --release --example lua_api_probe -- boot-globals [options]
//!
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --out FILE       the output (default `lua_api_surface.jsonl` or `lua_boot_globals.jsonl` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --no-boot        skip the boot of the shipped Lua (the API alone)
//!     --report FILE    where the boot report goes (default `.local/engine/lua_boot_report.jsonl`)
//!
//! Loads the surface list (without the file the list is empty and the output shows an engine with no API), installs it
//! into a fresh VM, boots the shipped Lua of the install as a dedicated server would (library file, shim, shared Lua,
//! server Lua; errors are counted, never fatal), and writes what the VM holds as JSON lines. Prints a count summary and
//! the boot summary.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pz_lua::{Lua, LuaOptions};
use pz_lua_api::{
	BootReport, HostApi, HostRole, StartOptions, SurfaceList, boot_dedicated_server_then,
	install_surface_with, probe, start_dedicated_server,
};
use pz_probe_kit::config::oracle_install;
use pz_probe_kit::dump;

const DEFAULT_LIST: &str = ".local/lua-api/surface.txt";
/// The folder the parity runner chose for this tree's engine files, when it runs the probe.
const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const SURFACE_OUT: &str = "lua_api_surface.jsonl";
const BOOT_OUT: &str = "lua_boot_globals.jsonl";
const BOOT_REPORT: &str = "lua_boot_report.jsonl";
const BOOT_LOG: &str = "lua_boot.log";

/// Where an engine file of this probe goes by default: in the runner's folder for this tree, else `.local/engine`.
fn engine_file(name: &str) -> PathBuf {
	let folder =
		std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned());
	PathBuf::from(folder).join(name)
}

struct Options {
	command: String,
	list: PathBuf,
	out: Option<PathBuf>,
	install: Option<PathBuf>,
	report: PathBuf,
	boot: bool,
}

fn parse_options() -> Result<Options, String> {
	let mut args = std::env::args().skip(1);
	let command = args
		.next()
		.ok_or("usage: lua_api_probe surface|boot-globals [--list FILE] [--out FILE]")?;
	let mut options = Options {
		command,
		list: PathBuf::from(DEFAULT_LIST),
		out: None,
		install: None,
		report: engine_file(BOOT_REPORT),
		boot: true,
	};
	while let Some(flag) = args.next() {
		if flag == "--no-boot" {
			options.boot = false;
			continue;
		}
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--list" => options.list = PathBuf::from(value),
			"--out" => options.out = Some(PathBuf::from(value)),
			"--install" => options.install = Some(PathBuf::from(value)),
			"--report" => options.report = PathBuf::from(value),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

fn run(options: &Options) -> Result<(), String> {
	let surface = SurfaceList::read_file_or_empty(&options.list).map_err(|e| e.to_string())?;
	if surface.classes.is_empty() {
		eprintln!(
			"note: no surface list at {} (run tools/gen_lua_api/gen_lua_api.py); the VM gets no API",
			options.list.display()
		);
	}
	let lua = Lua::new(LuaOptions::default()).map_err(|e| e.to_string())?;
	let host = HostApi::new(HostRole::DedicatedServer);
	let installed =
		install_surface_with(&lua, &surface, &host.classes()).map_err(|e| e.to_string())?;
	host.install_globals(&lua).map_err(|e| e.to_string())?;
	let boot = if options.boot {
		boot_shipped_lua(&lua, options, &surface, &host)?
	} else {
		BootReport::default()
	};
	let (lines, default_out) = match options.command.as_str() {
		"surface" => (probe::surface_lines(&lua, &installed, &surface, &boot), SURFACE_OUT),
		"boot-globals" => (probe::boot_global_lines(&lua, &installed, &surface), BOOT_OUT),
		other => return Err(format!("unknown command {other}")),
	};
	let lines = lines.map_err(|e| e.to_string())?;
	let out = options.out.clone().unwrap_or_else(|| engine_file(default_out));
	write_lines(&out, &lines)?;
	println!(
		"wrote {} lines to {} ({} classes installed, {} nested tables unplaced)",
		lines.len(),
		out.display(),
		installed.classes.len(),
		installed.unplaced_nested_tables
	);
	Ok(())
}

fn write_lines(
	path: &Path,
	lines: &[String],
) -> Result<(), String> {
	dump::write_lines(path, lines.iter().map(String::as_str))
}

/// Boots the install's shipped Lua, writes the report and the log, prints the summary.
fn boot_shipped_lua(
	lua: &Lua,
	options: &Options,
	surface: &SurfaceList,
	host: &HostApi,
) -> Result<BootReport, String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let events = host.event_registry().ok_or("the host API is not installed")?;
	let report = boot_dedicated_server_then(lua, &install, |lua, report| {
		start_dedicated_server(lua, &install, surface, &events, &StartOptions::default(), report)
	})
	.map_err(|e| e.to_string())?;
	write_lines(&options.report, &report.to_json_lines())?;
	write_lines(&engine_file(BOOT_LOG), &report.log)?;
	print!("{}", report.summary());
	Ok(report)
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("lua_api_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
