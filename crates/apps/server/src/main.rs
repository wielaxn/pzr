//! The dedicated server program; see `docs/dev/running-the-server.md`.

use std::process::ExitCode;

use clap::Parser;
use pz_server::args::Args;
use pz_server::serve::serve;
use pz_time::Signals;

fn main() -> ExitCode {
	let options = match Args::parse().into_options() {
		Ok(options) => options,
		Err(message) => {
			eprintln!("pz-server: {message}");
			return ExitCode::from(2);
		}
	};
	if cfg!(debug_assertions) {
		eprintln!("WARNING: this is a debug build: much slower than the release build");
	}
	let signals = match Signals::install() {
		Ok(signals) => signals,
		Err(why) => {
			eprintln!("pz-server: cannot catch signals: {why}");
			return ExitCode::FAILURE;
		}
	};
	match serve(&options, &signals) {
		Ok(summary) => {
			eprintln!(
				"pz-server: stopped after {} ticks, {} saves, {} clients seen",
				summary.ticks, summary.saves, summary.clients_seen
			);
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-server: {message}");
			ExitCode::FAILURE
		}
	}
}
