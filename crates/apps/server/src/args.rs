//! The command line of the server, read with `clap`, and the plain options it is turned into.

use std::net::Ipv4Addr;
use std::path::PathBuf;

use clap::Parser;
use pz_core::local_config::{cache_dir, oracle_install};
use pz_net::MissingChunk;
use pz_options::{DEFAULT_SERVER_NAME, OptionFiles, load_options, parse_option_overrides};

use crate::simulation::{DEFAULT_RANDOM_SEED, SimulationSetup};

/// The port a stock server listens on.
pub const DEFAULT_PORT: u16 = 16261;

/// A dedicated server on the fixed 10 Hz tick.
///
/// The server stops cleanly on SIGINT and SIGTERM and saves on SIGUSR1. Sound is silent: the server has no sound device. The line
/// `listening ADDRESS` is printed when the socket is open.
#[derive(Parser, Debug)]
#[command(name = "pz-server", version)]
pub struct Args {
	/// The game install to read (default: [install] oracle of .local/config.toml)
	#[arg(long, value_name = "DIR")]
	install: Option<PathBuf>,
	/// The address to listen on
	#[arg(long, value_name = "IP", default_value_t = Ipv4Addr::LOCALHOST)]
	bind: Ipv4Addr,
	/// The UDP port (0 picks a free one)
	#[arg(long, value_name = "P", default_value_t = DEFAULT_PORT)]
	port: u16,
	/// Read this settings file (pzr-settings.toml)
	#[arg(long, value_name = "FILE")]
	settings: Option<PathBuf>,
	/// The stock game's cache folder: the server options `Server/NAME.ini` and the sandbox variables `Server/NAME_SandboxVars.lua` in it
	/// (a file that is not there is the stock's defaults). Default: `PZR_CACHE_DIR`, else `cache_dir` of the `[paths]` table of
	/// `.local/config.toml`, else no folder and the stock's defaults (the real ~/Zomboid is never read by itself)
	#[arg(long, value_name = "DIR")]
	cache_dir: Option<PathBuf>,
	/// The server's name, which names its files in the cache folder
	#[arg(long, value_name = "NAME", default_value = DEFAULT_SERVER_NAME)]
	servername: String,
	/// A setting for this run (a switch or audio.*, or a stock option as `option.server.NAME=VALUE` or
	/// `option.sandbox.NAME=VALUE`); repeatable
	#[arg(long = "set", value_name = "KEY=VALUE")]
	settings_pairs: Vec<String>,
	/// The world save folder: its chunk files are read, and saved back to
	#[arg(long, value_name = "DIR")]
	save: Option<PathBuf>,
	/// Also save by timer (default: on request only; SIGUSR1 asks for a save, shutdown saves)
	#[arg(long, value_name = "SECONDS")]
	save_every: Option<f64>,
	/// The recorded world the net plugin serves clients (default .local/golden/net_replay)
	#[arg(long, value_name = "DIR")]
	content: Option<PathBuf>,
	/// What a chunk request the content cannot answer gets: stand-in, not-required or ignore
	#[arg(long, value_name = "MODE", value_parser = parse_missing_chunk, default_value = "stand-in")]
	missing_chunk: MissingChunk,
	/// Players at once
	#[arg(long, value_name = "N")]
	max_players: Option<usize>,
	/// The seed of the world's random streams
	#[arg(long, value_name = "N", default_value_t = DEFAULT_RANDOM_SEED)]
	random_seed: u64,
	/// Boot the shipped Lua of the install (needs the install's Lua)
	#[arg(long)]
	lua: bool,
	/// The Lua surface list (default .local/lua-api/surface.txt)
	#[arg(long, value_name = "FILE")]
	lua_list: Option<PathBuf>,
	/// Headless: run N ticks back to back, no socket, no waiting, then stop
	#[arg(long, value_name = "N")]
	ticks: Option<u64>,
	/// Stop after N seconds of real time
	#[arg(long, value_name = "N")]
	seconds: Option<f64>,
	/// Write a JSON report every second and at the end
	#[arg(long, value_name = "FILE")]
	report: Option<PathBuf>,
	/// Write one JSON line per net event
	#[arg(long, value_name = "FILE")]
	events: Option<PathBuf>,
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
	/// The plain options. Fails when no install can be found.
	pub fn into_options(self) -> Result<Options, String> {
		let install = match self.install {
			Some(path) => path,
			None => oracle_install().map_err(|why| format!("{why}; pass --install DIR"))?,
		};
		let files = self.cache_dir.or_else(cache_dir).map_or(OptionFiles::NONE, |folder| {
			OptionFiles::server_files(&folder, &self.servername)
		});
		let overrides =
			parse_option_overrides(&self.settings_pairs).map_err(|why| why.to_string())?;
		let stock = load_options(&files, &overrides).map_err(|why| why.to_string())?;
		let mut setup = SimulationSetup::server(install);
		setup.server_settings = stock.server;
		setup.sandbox = stock.sandbox;
		setup.settings_file = self.settings;
		setup.settings = self.settings_pairs;
		setup.save = self.save;
		setup.save_every_seconds = self.save_every;
		setup.random_seed = self.random_seed;
		setup.lua = self.lua;
		setup.lua_list = self.lua_list;
		Ok(Options {
			setup,
			bind: self.bind,
			port: self.port,
			content: self.content,
			missing_chunk: self.missing_chunk,
			max_players: self.max_players,
			ticks: self.ticks,
			seconds: self.seconds,
			report: self.report,
			events: self.events,
		})
	}
}

fn parse_missing_chunk(text: &str) -> Result<MissingChunk, String> {
	match text {
		"stand-in" => Ok(MissingChunk::StandIn),
		"not-required" => Ok(MissingChunk::NotRequired),
		"ignore" => Ok(MissingChunk::Ignore),
		other => Err(format!("unknown mode {other} (stand-in, not-required or ignore)")),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn options(words: &[&str]) -> Result<Options, String> {
		let mut args = vec!["pz-server", "--install", "/game"];
		args.extend(words);
		Args::try_parse_from(args).map_err(|why| why.to_string())?.into_options()
	}

	#[test]
	fn defaults_listen_on_the_stock_port_of_the_loopback_address() {
		let options = options(&[]).unwrap();
		assert_eq!(options.port, DEFAULT_PORT);
		assert_eq!(options.bind, Ipv4Addr::LOCALHOST);
		assert_eq!(options.setup.random_seed, DEFAULT_RANDOM_SEED);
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
		let options = options(&[]).unwrap();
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
		let dir = folder.to_str().unwrap();
		let options = options(&["--cache-dir", dir, "--servername", "mine"]).unwrap();
		assert_eq!(options.setup.server_settings.value("PVP").as_deref(), Some("false"));
		assert_eq!(options.setup.sandbox.value("DayLength").as_deref(), Some("7"));
		let other = self::options(&["--cache-dir", dir]).unwrap();
		assert_eq!(
			other.setup.sandbox.value("DayLength").as_deref(),
			Some("4"),
			"servertest has no file"
		);
		let _ = std::fs::remove_dir_all(&folder);
	}

	#[test]
	fn option_pairs_set_stock_options_for_the_run_and_a_bad_one_is_an_error() {
		let options =
			options(&["--set", "option.sandbox.DayLength=2", "--set", "option.server.PVP=false"])
				.unwrap();
		assert_eq!(options.setup.sandbox.value("DayLength").as_deref(), Some("2"));
		assert_eq!(options.setup.server_settings.value("PVP").as_deref(), Some("false"));
		assert!(self::options(&["--set", "option.sandbox.NoSuchOption=1"]).is_err());
	}

	#[test]
	fn flags_are_read_in_any_order() {
		let options = options(&["--ticks", "30", "--lua", "--port", "0", "--set", "a=b"]).unwrap();
		assert_eq!(options.ticks, Some(30));
		assert_eq!(options.port, 0);
		assert!(options.setup.lua);
		assert_eq!(options.setup.settings, vec!["a=b".to_owned()]);
	}

	#[test]
	fn a_bad_value_and_an_unknown_flag_are_errors() {
		assert!(options(&["--port", "many"]).is_err());
		assert!(options(&["--nonsense", "1"]).is_err());
		assert!(options(&["--missing-chunk", "later"]).is_err());
	}
}
