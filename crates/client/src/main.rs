//! The client program. See the crate documentation and `docs/dev/running-the-client.md`.

use std::process::ExitCode;

use pz_client::app::{RunSummary, run};
use pz_client::credits::credit_lines;
use pz_client::options::{Options, USAGE};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	if args.iter().any(|arg| arg == "--credits") {
		credit_lines().iter().for_each(|line| println!("{line}"));
		return ExitCode::SUCCESS;
	}
	let options = match Options::parse(&args) {
		Ok(Some(options)) => options,
		Ok(None) => {
			print!("{USAGE}");
			return ExitCode::SUCCESS;
		}
		Err(message) => {
			eprintln!("pz-client: {message}\n\n{USAGE}");
			return ExitCode::from(2);
		}
	};
	if cfg!(debug_assertions) {
		eprintln!(
			"WARNING: this is a debug build (cargo run without --release): it is much slower than the release build"
		);
	}
	match run(&options).and_then(|summary| write_report(&options, &summary)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

fn write_report(options: &Options, summary: &RunSummary) -> Result<(), String> {
	let Some(path) = &options.report else {
		return Ok(());
	};
	let text = serde_json::to_string_pretty(&summary.to_json()).map_err(|e| e.to_string())?;
	std::fs::write(path, text + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))
}
