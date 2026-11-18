//! The holder of the server's own commands: the command tree that stands behind the word `pzr` (`pz-server -port 17031 pzr run --ticks 30`).
//!
//! With no command the server runs as the stock's does, on the stock's arguments alone; `run` is the same start with options of ours.
//! The options of every command (the install, the settings) stand on the top level and are valid before and after the command; the ones
//! with an environment variable carry it as `PZR_<NAME>`. Plan `docs/plans/cli.md`, spec `spec/ui/command-line.md`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use pz_net::MissingChunk;

use crate::simulation::DEFAULT_RANDOM_SEED;

/// The name the program goes by in its usage text.
pub const PROGRAM_NAME: &str = "pz-server";

// pzr:ext D243 every command and option of ours stands behind the bare word pzr, in front of which only the stock's arguments are read
/// Our own commands and options (the stock's command line has no word for them); the stock's arguments stand in front of the word pzr
///
/// `pz-server -port 17031 pzr run --ticks 30`: the stock's arguments (`-servername`, `-ip`, `-port`, `-cachedir=`), the word `pzr`, a command,
/// its options. A dedicated server on the fixed 10 Hz tick. The server stops cleanly on SIGINT and SIGTERM and saves on SIGUSR1. Sound is silent: the
/// server has no sound device. The line `listening ADDRESS` is printed when the socket is open (default: all addresses, port 16261; the
/// stock words `-ip` and `-port` decide).
#[derive(Parser, Debug)]
#[command(name = "pz-server", bin_name = "pz-server pzr", version, arg_required_else_help = true)]
pub struct Holder {
	#[command(flatten)]
	pub shared: SharedOptions,
	#[command(subcommand)]
	pub command: Option<Command>,
}

/// The commands: one start each.
#[derive(Subcommand, Debug)]
pub enum Command {
	/// Run the server (what no command does, with the options of ours)
	Run(RunArgs),
	/// The settings of a run
	#[command(arg_required_else_help = true)]
	Settings(SettingsArgs),
	/// The modules of the data folder: list them, show one, enable or disable one, check the shipped files, read one from disk again
	#[command(arg_required_else_help = true)]
	Modules(pz_modules::cli::ModulesArgs),
	/// Restore the shipped module files that are missing or changed, from the release folder
	Repair(pz_modules::cli::RepairArgs),
}

/// The options of every command. Each can also be given as the environment variable `PZR_<NAME>`.
#[derive(Args, Debug)]
pub struct SharedOptions {
	/// The game install to read (default: the working folder when it holds the game's jar and `media`, else [install] oracle of
	/// .local/config.toml)
	#[arg(long, global = true, value_name = "DIR", env = "PZR_INSTALL")]
	pub install: Option<PathBuf>,
	/// Read this settings file (pzr-settings.toml)
	#[arg(long, global = true, value_name = "FILE")]
	pub settings: Option<PathBuf>,
	/// A setting for this run (a switch or audio.*, or a stock option as `option.server.NAME=VALUE` or `option.sandbox.NAME=VALUE`);
	/// repeatable (the environment variable holds one pair a line)
	#[arg(
		long = "set",
		global = true,
		value_name = "KEY=VALUE",
		env = "PZR_SET",
		value_delimiter = '\n'
	)]
	pub settings_pairs: Vec<String>,
}

/// Run the server.
#[derive(Parser, Debug)]
pub struct RunArgs {
	/// The world save folder: its chunk files are read, and saved back to
	#[arg(long, value_name = "DIR")]
	pub save: Option<PathBuf>,
	/// Also save by timer (default: on request only; SIGUSR1 asks for a save, shutdown saves)
	#[arg(long, value_name = "SECONDS")]
	pub save_every: Option<f64>,
	/// The recorded world the net plugin serves clients (default .local/golden/net_replay)
	#[arg(long, value_name = "DIR")]
	pub content: Option<PathBuf>,
	/// What a chunk request the content cannot answer gets: stand-in, not-required or ignore
	#[arg(long, value_name = "MODE", value_parser = parse_missing_chunk, default_value = "stand-in")]
	pub missing_chunk: MissingChunk,
	/// Players at once
	#[arg(long, value_name = "N")]
	pub max_players: Option<usize>,
	/// The seed of the world's random streams
	#[arg(long, value_name = "N", default_value_t = DEFAULT_RANDOM_SEED)]
	pub random_seed: u64,
	/// Boot the shipped Lua of the install (needs the install's Lua)
	#[arg(long)]
	pub lua: bool,
	/// The Lua surface list (default .local/lua-api/surface.txt)
	#[arg(long, value_name = "FILE")]
	pub lua_list: Option<PathBuf>,
	/// Headless: run N ticks back to back, no socket, no waiting, then stop
	#[arg(long, value_name = "N")]
	pub ticks: Option<u64>,
	/// Stop after N seconds of real time
	#[arg(long, value_name = "N")]
	pub seconds: Option<f64>,
	/// Write a JSON report every second and at the end
	#[arg(long, value_name = "FILE")]
	pub report: Option<PathBuf>,
	/// Write one JSON line per net event
	#[arg(long, value_name = "FILE")]
	pub events: Option<PathBuf>,
}

impl Default for RunArgs {
	/// The options a start with no command has: every default of `run`.
	fn default() -> RunArgs {
		RunArgs::parse_from(["run"])
	}
}

/// The settings commands.
#[derive(Args, Debug)]
pub struct SettingsArgs {
	#[command(subcommand)]
	pub action: SettingsAction,
}

/// What to do with the settings.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
	/// Print the stock's server options and sandbox variables with the files they come from and their values, and exit
	List,
}

fn parse_missing_chunk(text: &str) -> Result<MissingChunk, String> {
	match text {
		"stand-in" => Ok(MissingChunk::StandIn),
		"not-required" => Ok(MissingChunk::NotRequired),
		"ignore" => Ok(MissingChunk::Ignore),
		other => Err(format!("unknown mode {other} (stand-in, not-required or ignore)")),
	}
}
