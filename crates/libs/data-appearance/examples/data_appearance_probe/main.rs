//! Engine-side harness probe of `pz-data-appearance`: the file-reading lines of `tools/parity/data_appearance`.
//!
//! ```text
//! cargo run -p pz-data-appearance --example data_appearance_probe -- appearance [--install DIR] [--out FILE] [--cases FILE] [--mods-dir DIR]
//! ```
//!
//! `appearance` runs the reading cases (`lines`, `decal_files`) and writes `.local/engine/data_appearance.jsonl` (line formats
//! in the harness README); `pz-actors`' `actors_probe looks --append` adds the dressing and hair draw lines to the same
//! dump. The probe reads the appearance files with the item scripts and the translator, as the oracle's dump did. Without
//! `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod appearance;

use std::process::ExitCode;

use pz_probe_kit::{dump, options, ordered::Json};

const USAGE: &str = "usage: data_appearance_probe appearance [--install DIR] [--out FILE] [--cases FILE] [--mods-dir DIR]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("appearance") => appearance::run(&args[1..]),
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_appearance_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
