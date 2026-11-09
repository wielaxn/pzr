//! The client program. Takes the options of the old `pz-client`, and more to start a game; see `docs/dev/running-the-client.md`.

use std::process::ExitCode;

use clap::Parser;
use pz_audio::credit_lines;
use pz_client::args::Args;
use pz_client::play::script_run::{read_script, run_script, start_scripted};
use pz_client::play::start;
use pz_engine_settings::list_settings_text;
use pz_render_window::logic::summary::write_report;
use pz_render_window::run::run;

fn main() -> ExitCode {
	let args = Args::parse();
	if args.credits {
		credit_lines().iter().for_each(|line| println!("{line}"));
		return ExitCode::SUCCESS;
	}
	if args.list_settings {
		return print_settings(&args);
	}
	let client = match args.into_run() {
		Ok(client) => client,
		Err(message) => {
			eprintln!("pz-client: {message}");
			return ExitCode::from(2);
		}
	};
	if let Some(path) = client.input_script.clone() {
		if client.window.capture.is_none() && client.window.frames == 0 {
			return play_script(&client, &path);
		}
		return show_script(&client, &path);
	}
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

/// `--list-settings`: the stock's options with the files they come from, then every setting of the engine, from the one registry.
fn print_settings(args: &Args) -> ExitCode {
	match args.stock_options().and_then(|stock| list_settings_text(&stock)) {
		Ok(text) => {
			print!("{text}");
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// `--input-script`: the single-player game plays the key script without a window and leaves.
fn play_script(
	client: &pz_client::args::ClientRun,
	path: &std::path::Path,
) -> ExitCode {
	let played = read_script(path).and_then(|script| run_script(client, &script));
	match played {
		Ok(updates) => {
			eprintln!("pz-client: the script ran {updates} updates");
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// `--input-script` with `--capture` or `--frames`: the script plays in the window, one update a frame, held at `--step-to`.
fn show_script(
	client: &pz_client::args::ClientRun,
	path: &std::path::Path,
) -> ExitCode {
	let result = read_script(path).and_then(|script| {
		let (x, y, level) = script.start;
		let start = move |_at| start_scripted(client, script, x, y, level);
		run(&client.window, start).and_then(|summary| write_report(&client.window, &summary))
	});
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}
