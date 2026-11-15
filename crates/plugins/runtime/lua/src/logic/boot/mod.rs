//! The boot sequence of the Lua side (roadmap step 6.3): the game's own library file and our library-surface shim
//! first, then the install's shared Lua, then its server Lua, in the order the game runs them. The Lua-visible API
//! (placeholders from [`crate::install_surface`]) must already be installed.
//!
//! Errors are never fatal. A file that does not compile or raises an error is logged in the original's style, recorded
//! in the [`BootReport`], and the pass goes on (spec/mods/load-rules.md, rule L5; docs/plans/spikes/lua-vm-probe.md,
//! "The two odd syntax cases and the missing modules"). `require` of a missing module logs a warning and returns
//! nothing; module names are found case-insensitively; a file runs once however it is reached.
//!
//! The shipped Lua is data here: it is read from the install the caller names and never copied.
//! Not done yet: mod folders. The server start (`start`) runs after the dedicated-server boot, the client start (`client`) after the
//! client boot.

mod client;
mod files;
mod report;
mod runner;
mod shim_source;
mod start;
mod start_kind;
use shim_source::{LIBRARY_SHIM, LIST_LUA_FUNCTIONS, TIME_LIBRARY_SHIM};

pub use client::{ClientStart, ResolutionChange, start_client};
pub use files::{LuaFile, Pass, collect_files};
pub use report::{BootReport, FileOutcome, FileReport, MissingModule, MissingName, TermsScreen};
pub use start::{StartOptions, spawn_regions_text, start_dedicated_server};
pub use start_kind::StartKind;

use std::path::Path;

use pz_lua::{ENGINE_CHUNK_NAME, Function, Lua, LuaError, Value};

use runner::Registration;
pub use runner::Runner;

/// The game's own library replacements, in the install folder.
const STDLIB_FILE: &str = "stdlib.lua";
/// The game's library file reads two iterator functions the original's table library provides; until the VM has
/// them, the plain iterators stand in so the file loads (docs/plans/spikes/lua-vm-probe.md, shim list item 1).
const STDLIB_STAND_INS: &str = "table.ipairs = ipairs table.pairs = pairs";

/// Why a boot could not start. File-level problems are not here: they go in the report.
#[derive(Debug)]
pub enum BootError {
	/// The install has no readable Lua folder or library file.
	Install(String),
	Lua(LuaError),
}

impl std::fmt::Display for BootError {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		match self {
			BootError::Install(text) => write!(f, "{text}"),
			BootError::Lua(error) => write!(f, "{error}"),
		}
	}
}

impl std::error::Error for BootError {}

impl From<LuaError> for BootError {
	fn from(error: LuaError) -> Self {
		BootError::Lua(error)
	}
}

/// Frees what a boot left behind: the tables and closures the Lua files made while they ran and let go of. It runs when the client or the server boot
/// ends and when the loading screen hands over to the game.
// pzr:opt D423 one full garbage collection runs when a Lua boot ends, so the game's first frame starts without the boot's garbage (all Lua probes equal before and after)
pub fn collect_boot_garbage(lua: &Lua) {
	lua.collect_garbage();
}

/// Boots the dedicated-server context: library, shared Lua, server Lua. The VM keeps a logger installed that counts
/// placeholder calls for the report.
pub fn boot_dedicated_server(
	lua: &Lua,
	install: &Path,
) -> Result<BootReport, BootError> {
	boot_dedicated_server_then(lua, install, |_, _| Ok(()))
}

/// Boots as [`boot_dedicated_server`] does, then runs `then` (the server start, [`start_dedicated_server`]) before the
/// Lua-defined functions are listed, so the functions it defines are listed too.
pub fn boot_dedicated_server_then(
	lua: &Lua,
	install: &Path,
	then: impl FnOnce(&Lua, &mut BootReport) -> Result<(), BootError>,
) -> Result<BootReport, BootError> {
	let folders = Folders {
		listed: &Pass::DEDICATED_SERVER,
		run_now: &Pass::DEDICATED_SERVER,
	};
	boot_passes(lua, install, folders, Registration::AllAtOnce, then).map(|(report, _)| report)
}

/// Boots as [`boot_dedicated_server_then`] does and lets a later `require` load the client's interface classes by name, without running them at
/// boot (the probe hosts: the stock's server answers `require("TimedActions/ISTimedActionQueue")`).
pub fn boot_dedicated_server_requirable_client_then(
	lua: &Lua,
	install: &Path,
	then: impl FnOnce(&Lua, &mut BootReport) -> Result<(), BootError>,
) -> Result<BootReport, BootError> {
	let folders = Folders {
		listed: &Pass::CLIENT_AND_SERVER,
		run_now: &Pass::DEDICATED_SERVER,
	};
	boot_passes(lua, install, folders, Registration::ClientFilesAfterBoot, then)
		.map(|(report, _)| report)
}

/// Boots the client context: library, shared Lua, client Lua. The server folder is listed but runs when a game is loaded
/// ([`run_server_folder`]). A folder is known to `require` only once its own loading has started (spec/ui/boot-and-flow.md B2), so shared files that
/// require client files get the warning. The runner is kept for the server folder.
pub fn boot_client_then(
	lua: &Lua,
	install: &Path,
	then: impl FnOnce(&Lua, &mut BootReport) -> Result<(), BootError>,
) -> Result<(BootReport, Runner), BootError> {
	let folders = Folders {
		listed: &Pass::CLIENT_AND_SERVER,
		run_now: &Pass::CLIENT,
	};
	boot_passes(lua, install, folders, Registration::FolderByFolder, then)
}

/// Runs the files of the server folder in the client's VM, as the loading screen's entry does (spec/ui/boot-and-flow.md B2, B13). The failures
/// are counted in the returned report.
pub fn run_server_folder(
	lua: &Lua,
	runner: &Runner,
) -> Result<BootReport, BootError> {
	runner.run_passes(lua, &[Pass::Server])?;
	let mut report = BootReport::default();
	runner.collect_into(&mut report);
	Ok(report)
}

/// The folders of a boot: the ones whose files are listed (so `require` can find them once they open) and the ones that run now.
struct Folders<'a> {
	listed: &'a [Pass],
	run_now: &'a [Pass],
}

fn boot_passes(
	lua: &Lua,
	install: &Path,
	folders: Folders<'_>,
	registration: Registration,
	then: impl FnOnce(&Lua, &mut BootReport) -> Result<(), BootError>,
) -> Result<(BootReport, Runner), BootError> {
	let files = collect_files(install, folders.listed).map_err(|e| {
		BootError::Install(format!("cannot list the Lua files of {}: {e}", install.display()))
	})?;
	let runner = Runner::new(lua, files, registration);
	let mut report = BootReport::default();
	let lister = load_library(lua, install, &mut report)?;
	runner.run_passes(lua, folders.run_now)?;
	runner.collect_into(&mut report);
	then(lua, &mut report)?;
	runner.open_client_files();
	runner.add_late_placeholders_to(&mut report);
	report.lua_defined_functions = lua_defined_functions(&lister)?;
	Ok((report, runner))
}

/// Runs the game's library file, then the shim. Returns a Lua function that lists the global functions written in Lua
/// (the shim removes the `debug` library it needs for that, so the function is made before).
fn load_library(
	lua: &Lua,
	install: &Path,
	report: &mut BootReport,
) -> Result<Function, BootError> {
	lua.exec(STDLIB_STAND_INS, "=stdlib-stand-ins")?;
	let path = install.join(STDLIB_FILE);
	let code = std::fs::read(&path)
		.map_err(|e| BootError::Install(format!("cannot read {}: {e}", path.display())))?;
	if let Err(error) = lua.load_file_bytes(&code, "=stdlib").and_then(|f| f.call(&[])) {
		report.log.push(format!("SEVERE: Error found in LUA file: {STDLIB_FILE}\n{error}"));
	}
	let lister_source = LIST_LUA_FUNCTIONS.replace("ENGINE_CHUNK_NAME", ENGINE_CHUNK_NAME);
	let lister = match lua.eval(&lister_source, "=lua-function-lister")?.into_iter().next() {
		Some(Value::Function(lister)) => lister,
		_ => {
			return Err(BootError::Install("the function lister did not compile".into()));
		}
	};
	lua.exec(LIBRARY_SHIM, "=library-shim")?;
	lua.exec(TIME_LIBRARY_SHIM, "=time-library-shim")?;
	Ok(lister)
}

/// `require` is a Lua function here (it keeps the module results), but it is an engine function in the original.
const OWN_LOADER_NAME: &str = "require";

fn lua_defined_functions(lister: &Function) -> Result<Vec<String>, LuaError> {
	let Some(Value::Table(list)) = lister.call(&[])?.into_iter().next() else {
		return Ok(Vec::new());
	};
	let mut names = Vec::new();
	for position in 1.. {
		match list.get(&Value::Number(f64::from(position)))?.as_text() {
			Some(name) => names.push(name),
			None => break,
		}
	}
	names.retain(|name| name != OWN_LOADER_NAME);
	names.sort();
	Ok(names)
}
