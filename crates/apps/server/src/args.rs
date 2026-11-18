//! The command line of the server and the plain options it is turned into.
//!
//! Two layers (spec `spec/ui/command-line.md` CL51, task CL1, plan `docs/plans/cli.md`). The words in front of the first bare word `pzr` are
//! the stock's arguments, read by `pz-cli` from its table (`-servername`, `-port`, `-ip`, `-cachedir=` and the stock words the server does not
//! build yet); a bad value of the stock's ends the start. The word `pzr` and everything after it is the holder, our own commands and options
//! ([`crate::holder`]), read with `clap` into [`Args`]. With no `pzr` the server runs on the stock's arguments alone.

use std::net::Ipv4Addr;
use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches};
use pz_cli::{DEFAULT_PORT, Program, Request, StockArgs};
use pz_install_finder::working_folder_install;
use pz_core::local_config::{cache_dir, oracle_install};
use pz_net::MissingChunk;
use pz_options::{
	DEFAULT_SERVER_NAME, LoadedOptions, OptionFiles, load_options, parse_option_overrides,
};

use crate::holder::{Command, Holder, PROGRAM_NAME, RunArgs, SettingsAction};
use crate::simulation::SimulationSetup;

/// What the command line asks the program to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
	/// Print the settings and exit.
	ListSettings,
	/// Run a module command (`pzr modules`, `pzr repair`) and exit.
	ModuleCommand,
	/// Run the server.
	Serve,
}

/// A command line read: the holder's commands and options, and what the stock layer found in front of the word `pzr`.
#[derive(Debug)]
pub struct Args {
	holder: Holder,
	stock: StockArgs,
	/// The lines the stock layer wants written: unknown words and words not built yet.
	notices: Vec<String>,
	/// A bad value of a stock argument: the line to write before the process ends (spec CL5).
	error: Option<String>,
	/// `--help` or `--version` in front of `pzr`.
	request: Option<Request>,
}

/// What the command line asked for, as plain data.
#[derive(Debug, Clone)]
pub struct Options {
	pub setup: SimulationSetup,
	pub bind: Ipv4Addr,
	pub port: u16,
	pub content: Option<PathBuf>,
	pub missing_chunk: MissingChunk,
	pub max_players: Option<usize>,
	pub ticks: Option<u64>,
	pub seconds: Option<f64>,
	pub report: Option<PathBuf>,
	pub events: Option<PathBuf>,
}

impl Args {
	/// Reads the process's command line: the stock layer first, then the holder. A bad holder word, `--help` and `--version` end the process
	/// here; the lines of the stock layer are written to the error output. A bad stock value comes back from [`Args::into_options`].
	pub fn parse() -> Args {
		let args = match Args::try_parse_from(std::env::args()) {
			Ok(args) => args,
			Err(why) => why.exit(),
		};
		pz_cli::write_notices(&args.notices);
		args.answer_request();
		args
	}

	/// Reads a command line whose first word is the program's name; the lines of the stock layer stay in the result.
	pub fn try_parse_from<I, T>(words: I) -> Result<Args, clap::Error>
	where
		I: IntoIterator<Item = T>,
		T: Into<String>,
	{
		let mut words = words.into_iter().map(Into::into);
		let _program = words.next();
		let words: Vec<String> = words.collect();
		let line = pz_cli::parse(Program::Server, &words);
		let holder_words = std::iter::once(PROGRAM_NAME.to_owned()).chain(line.holder_words);
		// the bare word `pzr` with nothing after it lists the commands; no word at all is the normal start
		let command = Holder::command().arg_required_else_help(line.has_holder);
		let mut matches = command.try_get_matches_from(holder_words)?;
		Ok(Args {
			holder: Holder::from_arg_matches_mut(&mut matches)?,
			stock: line.stock,
			notices: line.notices,
			error: line.error,
			request: line.request,
		})
	}

	/// `--help` prints the stock's table and then the holder's help; `--version` the version line. Both end the process.
	fn answer_request(&self) {
		match self.request {
			Some(Request::Help) => {
				println!("{}", pz_cli::help_text(Program::Server));
				println!("{}", Holder::command().render_long_help());
				std::process::exit(0);
			}
			Some(Request::Version) => {
				print!("{}", Holder::command().render_version());
				std::process::exit(0);
			}
			None => {}
		}
	}

	/// What the program does: print and exit, or run the server.
	pub fn job(&self) -> Job {
		match &self.holder.command {
			Some(Command::Settings(settings)) => match settings.action {
				SettingsAction::List => Job::ListSettings,
			},
			Some(Command::Modules(_) | Command::Repair(_)) => Job::ModuleCommand,
			Some(Command::Run(_)) | None => Job::Serve,
		}
	}

	/// The module command this command line holds, for `Job::ModuleCommand`.
	pub fn module_command(&self) -> Option<pz_modules::cli::ModuleCommand<'_>> {
		match &self.holder.command {
			Some(Command::Modules(modules)) => Some(pz_modules::cli::ModuleCommand::Modules(modules)),
			Some(Command::Repair(repair)) => Some(pz_modules::cli::ModuleCommand::Repair(repair)),
			_ => None,
		}
	}

	/// The cache folder of this run: `-cachedir=` (made if it is not there), else the machine's (`PZR_CACHE_DIR`, `[paths] cache_dir`),
	/// else none.
	fn cache_folder(&self) -> Result<Option<PathBuf>, String> {
		let Some(folder) = &self.stock.cache_folder else {
			return Ok(cache_dir());
		};
		std::fs::create_dir_all(folder)
			.map_err(|why| format!("cannot make the cache folder {}: {why}", folder.display()))?;
		Ok(Some(folder.clone()))
	}

	/// The stock's options of this run: the files of the named server in the cache folder, then the `option.` pairs. A bad stock value
	/// of the command line comes back here too.
	pub fn stock_options(&self) -> Result<LoadedOptions, String> {
		if let Some(message) = &self.error {
			return Err(message.clone());
		}
		let server_name = self.stock.server_name.as_deref().unwrap_or(DEFAULT_SERVER_NAME);
		let files = self
			.cache_folder()?
			.map_or(OptionFiles::NONE, |folder| OptionFiles::server_files(&folder, server_name));
		let overrides = parse_option_overrides(&self.holder.shared.settings_pairs)
			.map_err(|why| why.to_string())?;
		load_options(&files, &overrides).map_err(|why| why.to_string())
	}

	/// The plain options. Fails on a bad value of a stock argument, and when no install can be found.
	pub fn into_options(self) -> Result<Options, String> {
		let stock = self.stock_options()?;
		let install = match self.holder.shared.install.clone().or_else(working_folder_install) {
			Some(path) => path,
			None => oracle_install().map_err(|why| format!("{why}; pass pzr --install DIR"))?,
		};
		let Holder {
			shared,
			command,
		} = self.holder;
		let run = match command {
			Some(Command::Run(run)) => run,
			_ => RunArgs::default(),
		};
		let mut setup = SimulationSetup::server(install);
		setup.server_settings = stock.server;
		setup.sandbox = stock.sandbox;
		setup.settings_file = shared.settings;
		setup.settings = shared.settings_pairs;
		setup.save = run.save;
		setup.save_every_seconds = run.save_every;
		setup.random_seed = run.random_seed;
		setup.lua = run.lua;
		setup.lua_list = run.lua_list;
		Ok(Options {
			setup,
			bind: self.stock.bind_address.unwrap_or(Ipv4Addr::UNSPECIFIED),
			port: self.stock.port.unwrap_or(DEFAULT_PORT),
			content: run.content,
			missing_chunk: run.missing_chunk,
			max_players: run.max_players,
			ticks: run.ticks,
			seconds: run.seconds,
			report: run.report,
			events: run.events,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The options of a command line: the stock words, then `pzr`, our `--install` and the holder's words.
	fn options_of(
		stock: &[&str],
		holder: &[&str],
	) -> Result<Options, String> {
		let mut words = vec!["pz-server"];
		words.extend(stock);
		words.extend(["pzr", "--install", "/game"]);
		words.extend(holder);
		Args::try_parse_from(words).map_err(|why| why.to_string())?.into_options()
	}

	fn holder_options(holder: &[&str]) -> Result<Options, String> {
		options_of(&[], holder)
	}

	#[test]
	fn defaults_listen_on_the_stock_port_on_all_addresses() {
		let options = holder_options(&[]).unwrap();
		assert_eq!(options.port, DEFAULT_PORT);
		assert_eq!(options.bind, Ipv4Addr::UNSPECIFIED);
		assert_eq!(options.setup.random_seed, crate::simulation::DEFAULT_RANDOM_SEED);
		assert!(!options.setup.lua);
	}

	fn scratch(name: &str) -> PathBuf {
		let folder =
			std::env::temp_dir().join(format!("pz-server-args-{}-{name}", std::process::id()));
		let _ = std::fs::remove_dir_all(&folder);
		std::fs::create_dir_all(folder.join("Server")).expect("a scratch folder");
		folder
	}

	#[test]
	fn with_no_cache_folder_the_stock_defaults_stand() {
		let options = holder_options(&[]).unwrap();
		assert_eq!(options.setup.sandbox.value("DayLength").as_deref(), Some("4"));
		assert_eq!(options.setup.server_settings.value("PVP").as_deref(), Some("true"));
		assert!(options.setup.sandbox.path().is_none());
	}

	#[test]
	fn a_cache_folder_gives_the_server_files_of_the_named_server() {
		let folder = scratch("named");
		std::fs::write(folder.join("Server/mine.ini"), "PVP=false\n").unwrap();
		std::fs::write(
			folder.join("Server/mine_SandboxVars.lua"),
			"SandboxVars = {\n    VERSION = 6,\n    DayLength = 7,\n}\n",
		)
		.unwrap();
		let cachedir = format!("-cachedir={}", folder.to_str().unwrap());
		let options = options_of(&[&cachedir, "-servername", "mine"], &[]).unwrap();
		assert_eq!(options.setup.server_settings.value("PVP").as_deref(), Some("false"));
		assert_eq!(options.setup.sandbox.value("DayLength").as_deref(), Some("7"));
		let other = options_of(&[&cachedir], &[]).unwrap();
		assert_eq!(
			other.setup.sandbox.value("DayLength").as_deref(),
			Some("4"),
			"servertest has no file"
		);
		let _ = std::fs::remove_dir_all(&folder);
	}

	#[test]
	fn a_cache_folder_that_is_not_there_is_made() {
		let folder = scratch("made").join("below/the/cache");
		let cachedir = format!("-cachedir={}", folder.display());
		options_of(&[&cachedir], &[]).unwrap();
		assert!(folder.is_dir());
		let _ = std::fs::remove_dir_all(scratch("made"));
	}

	#[test]
	fn option_pairs_set_stock_options_for_the_run_and_a_bad_one_is_an_error() {
		let options = holder_options(&[
			"--set",
			"option.sandbox.DayLength=2",
			"--set",
			"option.server.PVP=false",
		])
		.unwrap();
		assert_eq!(options.setup.sandbox.value("DayLength").as_deref(), Some("2"));
		assert_eq!(options.setup.server_settings.value("PVP").as_deref(), Some("false"));
		assert!(holder_options(&["--set", "option.sandbox.NoSuchOption=1"]).is_err());
	}

	#[test]
	fn run_options_and_shared_options_are_read_in_any_order() {
		let options = holder_options(&["--set", "a=b", "run", "--ticks", "30", "--lua"]).unwrap();
		assert_eq!(options.ticks, Some(30));
		assert!(options.setup.lua);
		assert_eq!(options.setup.settings, vec!["a=b".to_owned()]);
	}

	#[test]
	fn the_stock_words_set_the_address_and_the_port() {
		let options = options_of(&["-ip", "127.0.0.1", "-port", " 17031 "], &[]).unwrap();
		assert_eq!(options.bind, Ipv4Addr::LOCALHOST);
		assert_eq!(options.port, 17031);
		assert_eq!(options_of(&["-port", "0"], &[]).unwrap().port, 0);
		assert_eq!(options_of(&["-port", "-5"], &[]).unwrap().port, DEFAULT_PORT);
		assert_eq!(options_of(&["-port", "70000"], &[]).unwrap().port, DEFAULT_PORT);
		assert_eq!(options_of(&["-port", "17011", "-port", "17013"], &[]).unwrap().port, 17013);
	}

	#[test]
	fn a_bad_value_of_a_stock_word_is_an_error_and_a_bad_holder_value_too() {
		assert!(options_of(&["-port", "many"], &[]).is_err());
		assert!(
			Args::try_parse_from(["pz-server", "-servername"]).unwrap().into_options().is_err()
		);
		assert!(
			options_of(&["-servername", "pzr"], &[]).is_ok(),
			"the first pzr is the name, the second the holder"
		);
		assert!(options_of(&["-ip", "300.1.1.1"], &[]).is_err());
		assert!(holder_options(&["run", "--missing-chunk", "later"]).is_err());
	}

	#[test]
	fn no_command_runs_with_the_defaults_and_a_command_without_words_lists_the_commands() {
		let plain = Args::try_parse_from(["pz-server", "--install", "/game"]).unwrap();
		assert_eq!(plain.job(), Job::Serve);
		assert_eq!(plain.notices, ["unknown option \"--install\"", "unknown option \"/game\""]);
		let why = Args::try_parse_from(["pz-server", "pzr"]).unwrap_err();
		assert_eq!(why.kind(), clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
		assert!(why.to_string().contains("run") && why.to_string().contains("settings"));
	}

	#[test]
	fn the_run_options_belong_to_run_and_an_unknown_word_is_an_error() {
		assert!(holder_options(&["--ticks", "30"]).is_err(), "--ticks belongs to run");
		assert!(holder_options(&["run", "--nonsense", "1"]).is_err());
		let why = holder_options(&["runn"]).unwrap_err();
		assert!(why.contains("run"), "{why}");
	}

	#[test]
	fn the_settings_command_lists_and_is_not_a_run() {
		let list = Args::try_parse_from(["pz-server", "pzr", "settings", "list"]).unwrap();
		assert_eq!(list.job(), Job::ListSettings);
		assert!(Args::try_parse_from(["pz-server", "pzr", "settings"]).is_err());
	}
}
