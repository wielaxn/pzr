//! Writes the engine side of the harness `lua_audio_surface`.
//!
//!     cargo run -p pz-lua-api --release --example lua_audio_probe -- [options]
//!
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --out FILE       the output (default `lua_audio_surface.jsonl` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --no-boot        skip the boot of the shipped Lua (and so the sound bank loader)
//!
//! Installs the surface list with the sim API's classes over it, boots the install's shipped Lua over the silent recording
//! backend, runs the sound bank loader, and writes JSON lines: the surface lines of `lua_api_surface` (classes, class
//! tables, global functions, events), one `implemented` line per hand-written class with the overloads it has, and one
//! `loader` line with what the loader left in the bank. The play is silent: the backend is the recording one.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use pz_actors::headless::{CharacterHost, HostSetup};
use pz_audio::Recording;
use pz_lua::{ClassDef, Lua, LuaOptions, MethodDef};
use pz_lua_api::sim_api::{CellLayout, OptionBook, SharedBackend, SimApi, SimInputs};
use pz_lua_api::{BootReport, SurfaceList, boot_dedicated_server, probe};
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_probe_kit::dump;
use serde::Serialize;

const DEFAULT_LIST: &str = ".local/lua-api/surface.txt";
/// The folder the parity runner chose for this tree's engine files, when it runs the probe.
const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const DEFAULT_OUT: &str = "lua_audio_surface.jsonl";

struct Options {
	list: PathBuf,
	out: PathBuf,
	install: Option<PathBuf>,
	boot: bool,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		list: PathBuf::from(DEFAULT_LIST),
		out: PathBuf::from(
			std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned()),
		)
		.join(DEFAULT_OUT),
		install: None,
		boot: true,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		if flag == "--no-boot" {
			options.boot = false;
			continue;
		}
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--list" => options.list = PathBuf::from(value),
			"--out" => options.out = PathBuf::from(value),
			"--install" => options.install = Some(PathBuf::from(value)),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

#[derive(Serialize)]
struct Overload {
	name: String,
	params: Vec<String>,
	is_static: bool,
}

#[derive(Serialize)]
struct ImplementedLine<'a> {
	kind: &'static str,
	class: &'a str,
	overloads: Vec<Overload>,
}

#[derive(Serialize)]
struct LoaderLine {
	kind: &'static str,
	ran: bool,
	voices: usize,
	footsteps: usize,
	lua_error: Option<String>,
}

fn overloads(
	methods: &[MethodDef],
	is_static: bool,
) -> impl Iterator<Item = Overload> + '_ {
	methods.iter().flat_map(move |method| {
		method.overloads.iter().map(move |overload| Overload {
			name: method.name.clone(),
			params: overload.params.iter().map(|p| p.ty.display()).collect(),
			is_static,
		})
	})
}

fn implemented_line(class: &ClassDef) -> String {
	let mut all: Vec<Overload> = overloads(&class.methods, false).collect();
	all.extend(overloads(&class.statics, true));
	line(&ImplementedLine {
		kind: "implemented",
		class: &class.long_name,
		overloads: all,
	})
}

fn line(value: &impl Serialize) -> String {
	serde_json::to_string(value).expect("probe lines serialise")
}

fn sim_api() -> Result<SimApi, String> {
	let spec = |name: &str| {
		let path = repo_root().join("spec/data").join(name);
		std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
	};
	let options =
		OptionBook::from_tables(&spec("sandbox-options.tsv")?, &spec("server-options.tsv")?)?;
	let world = Rc::new(RefCell::new(CharacterHost::new(1, HostSetup::default())));
	let inputs = SimInputs {
		options,
		professions: Vec::new(),
		cell: CellLayout {
			room_from: (0, 0),
			room_to: (0, 0),
		},
	};
	Ok(SimApi::new(world, inputs))
}

fn run(options: &Options) -> Result<(), String> {
	let surface = SurfaceList::read_file_or_empty(&options.list).map_err(|e| e.to_string())?;
	if surface.classes.is_empty() {
		eprintln!("note: no surface list at {}; everything is missing", options.list.display());
	}
	let lua = Lua::new(LuaOptions::default()).map_err(|e| e.to_string())?;
	let api = sim_api()?;
	let backend: SharedBackend = Rc::new(RefCell::new(Recording::new()));
	api.sound().set_backend(backend);
	let installed = api.install(&lua, &surface).map_err(|e| e.to_string())?;
	let boot = if options.boot {
		boot_shipped_lua(&lua, options.install.as_deref())?
	} else {
		BootReport::default()
	};
	let mut lines =
		probe::surface_lines(&lua, &installed, &surface, &boot).map_err(|e| e.to_string())?;
	lines.extend(api.classes().iter().map(implemented_line));
	lines.push(loader_line(&api, &lua));
	dump::write_lines(&options.out, lines.iter().map(String::as_str))?;
	println!("wrote {} lines to {}", lines.len(), options.out.display());
	Ok(())
}

fn loader_line(
	api: &SimApi,
	lua: &Lua,
) -> String {
	let run = api.run_sound_bank_loader(lua);
	let (ran, voices, footsteps, lua_error) = match &run {
		Ok(run) => (run.ran, run.voices, run.footsteps, None),
		Err(error) => {
			(true, api.sound().voice_count(), api.sound().footstep_count(), Some(error.to_string()))
		}
	};
	line(&LoaderLine {
		kind: "loader",
		ran,
		voices,
		footsteps,
		lua_error,
	})
}

fn boot_shipped_lua(
	lua: &Lua,
	install: Option<&Path>,
) -> Result<BootReport, String> {
	let install = match install {
		Some(path) => path.to_path_buf(),
		None => oracle_install()?,
	};
	boot_dedicated_server(lua, &install).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("lua_audio_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
