//! `settings_probe`: prints the resolved switches for a profile and a settings file.
//!
//! ```text
//! cargo run -p pz-settings --example settings_probe -- [options]
//!   --profile NAME        shorthand for --set profile=NAME
//!   --settings PATH       a pzr-settings.toml to read (default: none)
//!   --set KEY=VALUE       a command-line override (profile, include, exclude or a switch slug); repeatable
//!   --explain SLUG        print how one switch got its value
//!   --client              resolve as a client of a stock server (server-wide switches take the original's values)
//!   --server-values       also print the server-wide values a server would send
//! ```
//! The registry is the switches of crates that do not declare their own yet (`known_switches.rs`); `pz-render-shared` has its own example.

mod known_switches;

use std::process::ExitCode;

use pz_settings::{Registry, load_layers, resolve, resolve_as_client};

#[derive(Default)]
struct Options {
	settings_path: Option<String>,
	overrides: Vec<String>,
	explain: Option<String>,
	as_stock_server_client: bool,
	server_values: bool,
}

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("settings_probe: {message}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Result<(), String> {
	let options = read_options(std::env::args().skip(1))?;
	let registry = Registry::new(&[known_switches::KNOWN_SWITCHES]).map_err(|e| e.to_string())?;
	let file_text = match &options.settings_path {
		Some(path) => Some(std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?),
		None => None,
	};
	let (profiles, layers) =
		load_layers(file_text.as_deref(), &options.overrides).map_err(|e| e.to_string())?;
	let settings = if options.as_stock_server_client {
		resolve_as_client(&registry, &profiles, &layers, None)
	} else {
		resolve(&registry, &profiles, &layers)
	}
	.map_err(|e| e.to_string())?;

	println!("profile: {}", settings.profile().unwrap_or("(none)"));
	match &options.explain {
		Some(slug) => print!(
			"{}",
			settings
				.explain(slug)
				.ok_or(format!("no switch `{slug}`"))?
		),
		None => print!("{}", settings.list()),
	}
	if options.server_values {
		println!("server-wide values:");
		for (slug, value) in &settings.server_values().values {
			println!("  {slug} = {value}");
		}
	}
	Ok(())
}

fn read_options(args: impl Iterator<Item = String>) -> Result<Options, String> {
	let mut options = Options::default();
	let mut args = args;
	while let Some(arg) = args.next() {
		let mut value = || args.next().ok_or(format!("{arg} needs a value"));
		match arg.as_str() {
			"--profile" => options.overrides.push(format!("profile={}", value()?)),
			"--settings" => options.settings_path = Some(value()?),
			"--set" => options.overrides.push(value()?),
			"--explain" => options.explain = Some(value()?),
			"--client" => options.as_stock_server_client = true,
			"--server-values" => options.server_values = true,
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}
