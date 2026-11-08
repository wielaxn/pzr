//! Engine-side harness probes of `pz-data-entity-scripts`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-entity-scripts --example data_entity_scripts_probe -- colors [--install DIR] [--out FILE]
//! ```
//!
//! `colors` writes the dump of `tools/parity/data_colors` (line format in the harness README).

mod colors;

use std::process::ExitCode;

use pz_probe_kit::{dump, options};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("colors") => colors::run(&args[1..]),
		_ => {
			Err("usage: data_entity_scripts_probe <colors> [--install DIR] [--out FILE]".to_owned())
		}
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_entity_scripts_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
