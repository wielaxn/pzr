//! The commands `pzr modules ...` and `pzr repair` (spec/mods/pzr-layout.md PM12.3, D243): defined once here, mounted by the client's and the
//! server's holders behind the word `pzr`.

use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};

use crate::builtin::{
	HashList, RepairAction, StartupCheck, release_data_folder, repair, startup_check,
};
use crate::loader::{
	Game, ModuleSettings, ModuleState, Session, SessionInputs, discover, load_module_folder,
};

/// The settings file of the modules inside the data folder.
const MODULES_SETTINGS_PATH: &str = "settings/modules.toml";
const MODULES_FOLDER: &str = "modules";

/// The data folder the command works on. The per-user folder and the portable folder are the data-folder task's (PZR-MODS-2); until it exists the
/// folder is named here or in the environment.
#[derive(Args, Debug, Clone)]
pub struct DataFolderArgs {
	/// The pzr data folder (the one that holds `modules/` and `settings/`)
	#[arg(long, value_name = "DIR", env = "PZR_DATA_DIR")]
	pub data_dir: Option<PathBuf>,
	/// A development run: skip the check of the shipped files (a debug build does too)
	#[arg(long, env = "PZR_DEV_MODE")]
	pub dev_mode: bool,
}

/// `pzr modules`.
#[derive(Args, Debug, Clone)]
pub struct ModulesArgs {
	#[command(subcommand)]
	pub action: ModulesAction,
	#[command(flatten)]
	pub data: DataFolderArgs,
}

/// What to do with the modules.
#[derive(Subcommand, Debug, Clone)]
pub enum ModulesAction {
	/// List the modules of the data folder with their state, version and the reason a module does not load
	List,
	/// Show one module: its manifest values, warnings and the Lua files it runs, per role
	Show {
		/// The module's namespace
		namespace: String,
	},
	/// Enable a module: it is added to the enabled list of `settings/modules.toml`
	Enable {
		/// The module's namespace
		namespace: String,
	},
	/// Disable a module: it leaves the enabled list (a shipped module is put on the disabled list)
	Disable {
		/// The module's namespace
		namespace: String,
	},
	/// Check the shipped modules against the release's hash list and say which files are missing or changed (needs no module to work)
	Verify,
	/// Read one module's folder from the disk again and show what it holds now (the check of the shipped files is skipped)
	Reload {
		/// The module's namespace
		namespace: String,
	},
}

/// `pzr repair`.
#[derive(Args, Debug, Clone)]
pub struct RepairArgs {
	/// The release folder to restore from (the unpacked download, with its `pzr` folder); without it the command only reports
	#[arg(long, value_name = "RELEASE_FOLDER")]
	pub from: Option<PathBuf>,
	#[command(flatten)]
	pub data: DataFolderArgs,
}

fn data_folder(data: &DataFolderArgs) -> Result<&Path, String> {
	data.data_dir.as_deref().ok_or_else(|| {
		"no data folder: pass --data-dir DIR or set PZR_DATA_DIR (the per-user folder is not built yet)".to_owned()
	})
}

fn dev_mode(data: &DataFolderArgs) -> bool {
	data.dev_mode || cfg!(debug_assertions)
}

/// One of the commands of this crate, as a holder holds it.
#[derive(Clone, Copy, Debug)]
pub enum ModuleCommand<'a> {
	Modules(&'a ModulesArgs),
	Repair(&'a RepairArgs),
}

/// Runs a command of this crate with the standard output as its output. Gives the exit status: the message of a failure goes to the error
/// output, prefixed with the program's name.
pub fn run_command(command: ModuleCommand<'_>, program: &str) -> std::process::ExitCode {
	let mut stdout = std::io::stdout().lock();
	let result = match command {
		ModuleCommand::Modules(args) => run_modules(args, &mut stdout),
		ModuleCommand::Repair(args) => run_repair(args, &mut stdout),
	};
	match result {
		Ok(()) => std::process::ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("{program}: {message}");
			std::process::ExitCode::FAILURE
		}
	}
}

/// Runs a `pzr modules` command and writes its text to `out`. An error is the message to print and a failing exit status.
// pzr:ext D1383 the commands pzr modules and pzr repair list, change and check modules; the stock has none
pub fn run_modules(args: &ModulesArgs, out: &mut dyn Write) -> Result<(), String> {
	let data = data_folder(&args.data)?;
	match &args.action {
		ModulesAction::List => list(data, &args.data, out),
		ModulesAction::Show { namespace } => show(data, &args.data, namespace, out),
		ModulesAction::Enable { namespace } => change_enabled(data, namespace, true, out),
		ModulesAction::Disable { namespace } => change_enabled(data, namespace, false, out),
		ModulesAction::Verify => verify(data, out),
		ModulesAction::Reload { namespace } => reload(data, namespace, out),
	}
}

/// Runs `pzr repair` and writes its text to `out`; an error when a file is still wrong afterwards.
pub fn run_repair(args: &RepairArgs, out: &mut dyn Write) -> Result<(), String> {
	let data = data_folder(&args.data)?;
	let list = HashList::read(data).or_else(|why| match &args.from {
		Some(source) => HashList::read(&release_data_folder(source)).map_err(|_| why),
		None => Err(why),
	})?;
	let mut cache = crate::builtin::CheckCache::default();
	let report = crate::builtin::check_builtin_files(data, &list, &mut cache);
	if report.problems().is_empty() {
		return write(out, "every shipped file matches the release\n");
	}
	let done = repair(data, &list, &report, args.from.as_deref());
	for file in &done.files {
		let line = match &file.action {
			RepairAction::Restored => format!("restored {}", file.path),
			RepairAction::Replaced { kept_as } => format!(
				"restored {} (the changed file is kept as {kept_as})",
				file.path
			),
			RepairAction::NotRestored { why } => format!("not restored {}: {why}", file.path),
		};
		write(out, &format!("{line}\n"))?;
	}
	for problem in report
		.problems()
		.iter()
		.filter(|p| p.contains("not in the release"))
	{
		write(out, &format!("left alone: {problem}\n"))?;
	}
	if done.is_complete() {
		Ok(())
	} else {
		Err("some files could not be restored".to_owned())
	}
}

fn write(out: &mut dyn Write, text: &str) -> Result<(), String> {
	out.write_all(text.as_bytes())
		.map_err(|why| why.to_string())
}

/// The inputs of a session for a data folder: the player's settings and the start check of the shipped files.
fn session_inputs(
	data: &Path,
	args: &DataFolderArgs,
) -> Result<(SessionInputs, StartupCheck), String> {
	let settings = ModuleSettings::read(&data.join(MODULES_SETTINGS_PATH))?;
	let check = startup_check(data, dev_mode(args))?;
	let inputs = SessionInputs {
		settings,
		..SessionInputs::default()
	}
	.with_builtin_report(&check.report);
	Ok((inputs, check))
}

fn list(data: &Path, args: &DataFolderArgs, out: &mut dyn Write) -> Result<(), String> {
	let (inputs, check) = session_inputs(data, args)?;
	let discovery = discover(&data.join(MODULES_FOLDER));
	let session = Session::build(&discovery, &inputs);
	if session.entries().is_empty() {
		write(out, "no modules\n")?;
	}
	for entry in session.entries() {
		let mut line = format!(
			"{:<20} {:<10} {:<12} {}",
			entry.namespace,
			entry.version.as_deref().unwrap_or("-"),
			entry.state.word(),
			entry.name.as_deref().unwrap_or("")
		);
		if entry.builtin {
			line.push_str(" [built-in]");
		}
		if entry.changed_since_release {
			line.push_str(" [changed since release]");
		}
		write(out, &format!("{}\n", line.trim_end()))?;
		if let Some(reason) = entry.state.reason() {
			write(out, &format!("    {reason}\n"))?;
		}
		for warning in &entry.warnings {
			write(out, &format!("    warning: {warning}\n"))?;
		}
	}
	let order: Vec<String> = session.order().iter().map(|n| n.written()).collect();
	write(out, &format!("load order: {}\n", order.join(", ")))?;
	write(out, &format!("game: {}\n", game_word(session.game())))?;
	if check.skipped {
		write(
			out,
			"(the check of the shipped files was skipped: a development run)\n",
		)?;
	}
	Ok(())
}

fn game_word(game: &Game) -> String {
	match game {
		Game::Vanilla => "vanilla".to_owned(),
		Game::Module(namespace) => namespace.clone(),
		Game::None => "none".to_owned(),
	}
}

fn show(
	data: &Path,
	args: &DataFolderArgs,
	namespace: &str,
	out: &mut dyn Write,
) -> Result<(), String> {
	let (inputs, _) = session_inputs(data, args)?;
	let discovery = discover(&data.join(MODULES_FOLDER));
	let found = discovery.get(namespace).ok_or_else(|| {
		format!(
			"no module `{namespace}` in {}",
			data.join(MODULES_FOLDER).display()
		)
	})?;
	let session = Session::build(&discovery, &inputs);
	let state = session.entry(namespace).map(|e| e.state.clone());
	show_module(&found.module, state.as_ref(), out)
}

fn show_module(
	module: &Result<crate::loader::Module, crate::refusal::Refusal>,
	state: Option<&ModuleState>,
	out: &mut dyn Write,
) -> Result<(), String> {
	let module = match module {
		Ok(module) => module,
		Err(refusal) => return write(out, &format!("refused: {refusal}\n")),
	};
	let manifest = &module.manifest;
	write(
		out,
		&format!(
			"{} {} ({})\n",
			manifest.namespace, manifest.version, manifest.name
		),
	)?;
	if let Some(state) = state {
		write(
			out,
			&format!(
				"state: {}{}\n",
				state.word(),
				state.reason().map(|r| format!(": {r}")).unwrap_or_default()
			),
		)?;
	}
	if let Some(description) = &manifest.description {
		write(out, &format!("{description}\n"))?;
	}
	for warning in &module.warnings {
		write(out, &format!("warning: {warning}\n"))?;
	}
	for role in crate::role::Role::ALL {
		let runs: Vec<&str> = module.lua.run_list(role).map(|f| f.file.as_str()).collect();
		let waits: Vec<&str> = module
			.lua
			.demand_list(role)
			.map(|f| f.file.as_str())
			.collect();
		if !runs.is_empty() {
			write(
				out,
				&format!("lua {}: {}\n", role.folder(), runs.join(", ")),
			)?;
		}
		if !waits.is_empty() {
			write(
				out,
				&format!("lua {} on demand: {}\n", role.folder(), waits.join(", ")),
			)?;
		}
	}
	Ok(())
}

fn change_enabled(
	data: &Path,
	namespace: &str,
	enable: bool,
	out: &mut dyn Write,
) -> Result<(), String> {
	let discovery = discover(&data.join(MODULES_FOLDER));
	if discovery.get(namespace).is_none() {
		return Err(format!(
			"no module `{namespace}` in {}",
			data.join(MODULES_FOLDER).display()
		));
	}
	let path = data.join(MODULES_SETTINGS_PATH);
	let mut settings = ModuleSettings::read(&path)?;
	if enable {
		settings.enable(namespace);
	} else {
		settings.disable(namespace);
	}
	settings.write(&path)?;
	write(
		out,
		&format!(
			"{namespace}: {}\n",
			if enable { "enabled" } else { "disabled" }
		),
	)
}

fn verify(data: &Path, out: &mut dyn Write) -> Result<(), String> {
	let list = HashList::read(data)?;
	let mut cache = crate::builtin::CheckCache::read(data);
	let report = crate::builtin::check_builtin_files(data, &list, &mut cache);
	cache.write(data);
	let problems = report.problems();
	for problem in &problems {
		write(out, &format!("{problem}\n"))?;
	}
	if problems.is_empty() {
		return write(
			out,
			&format!(
				"{} shipped files in {} modules match the release ({} hashed)\n",
				list.files().len(),
				report.modules.len(),
				cache.hashed_this_run()
			),
		);
	}
	Err(crate::builtin::OWN_FILES_MESSAGE.to_owned())
}

fn reload(data: &Path, namespace: &str, out: &mut dyn Write) -> Result<(), String> {
	let folder = data.join(MODULES_FOLDER).join(namespace);
	if !folder.is_dir() {
		return Err(format!(
			"no module `{namespace}` in {}",
			data.join(MODULES_FOLDER).display()
		));
	}
	let module = load_module_folder(&folder, namespace);
	show_module(&module, None, out)?;
	Ok(())
}
