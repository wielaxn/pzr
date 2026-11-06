//! Engine-side harness probe of `pz-data-options`: the option files of the game.
//!
//! ```text
//! cargo run -p pz-data-options --example data_options_probe -- options [--install DIR] [--out FILE] [--cases FILE]
//! ```
//!
//! `options` writes the dump of the harness `tools/parity/data_options` (line formats in its README). Without
//! `--install`, the install is the oracle copy named in `.local/config.toml`.

mod options;

use std::process::ExitCode;

use pz_probe_kit::{dump, options as probe_options, ordered::Json};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("options") => options::run(&args[1..]),
		_ => Err(
			"usage: data_options_probe options [--install DIR] [--out FILE] [--cases FILE]"
				.to_owned(),
		),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_options_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
