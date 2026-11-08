//! Engine-side harness probes of `pz-data-items`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-items --example data_items_probe -- <fluids> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `fluids` writes the dump of `tools/parity/data_fluids` (line formats in the harness README); the dumps that need every script
//! kind read together (`scripts`, `recipes`, `legacy-kinds`) and the mod folder dump (`mods`) come from `pz-content`.
//! Without `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod fluids;

use std::process::ExitCode;

use pz_probe_kit::{dump, options};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("fluids") => fluids::run(&args[1..]),
		_ => Err(
			"usage: data_items_probe <fluids> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]"
				.to_owned(),
		),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_items_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
