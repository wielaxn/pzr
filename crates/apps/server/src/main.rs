//! The dedicated server program; see `docs/dev/running-the-server.md`.

use std::process::ExitCode;

use pz_options::logic::listing::stock_options_text;
use pz_server::args::{Args, Job};
use pz_server::serve::serve;
use pz_time::Signals;

fn main() -> ExitCode {
	let args = Args::parse();
	match args.job() {
		Job::ListSettings => return print_settings(&args),
		Job::ModuleCommand => {
			return match args.module_command() {
				Some(command) => pz_modules::cli::run_command(command, "pz-server"),
				None => ExitCode::from(2),
			};
		}
		Job::Serve => {}
	}
	let options = match args.into_options() {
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

/// `pzr settings list`: the stock's options of this run with the files they come from.
fn print_settings(args: &Args) -> ExitCode {
	match args.stock_options() {
		Ok(stock) => {
			print!("{}", stock_options_text(&stock));
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-server: {message}");
			ExitCode::from(2)
		}
	}
}
