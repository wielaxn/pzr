//! Engine-side harness probes of `pz-data-tiles`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-tiles --example data_tiles_probe -- <tiles|tile-companion> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `tiles` writes the dump of `tools/parity/data_tiles` and `tile-companion` the dump of `tools/parity/tiles_companion` (line formats
//! in the harness READMEs). Without `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod tile_companion;
mod tiles;

use std::process::ExitCode;

use pz_probe_kit::{dump, options};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("tiles") => tiles::run(&args[1..]),
		Some("tile-companion") => tile_companion::run(&args[1..]),
		_ => Err(
			"usage: data_tiles_probe <tiles|tile-companion> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]"
				.to_owned(),
		),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_tiles_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
