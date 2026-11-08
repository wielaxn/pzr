//! The client program. Takes the options of the old `pz-client`, and more to start a game; see `docs/dev/running-the-client.md`.

use std::process::ExitCode;

use clap::Parser;
use pz_audio::credit_lines;
use pz_client::args::Args;
use pz_client::play::start;
use pz_render_window::logic::summary::write_report;
use pz_render_window::run::run;

fn main() -> ExitCode {
	let args = Args::parse();
	if args.credits {
		credit_lines().iter().for_each(|line| println!("{line}"));
		return ExitCode::SUCCESS;
	}
	let client = match args.into_run() {
		Ok(client) => client,
		Err(message) => {
			eprintln!("pz-client: {message}");
			return ExitCode::from(2);
		}
	};
	if cfg!(debug_assertions) {
		eprintln!(
			"WARNING: this is a debug build (cargo run without --release): it is much slower than the release build"
		);
	}
	let result = run(&client.window, |at| start(&client, at))
		.and_then(|summary| write_report(&client.window, &summary));
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}
