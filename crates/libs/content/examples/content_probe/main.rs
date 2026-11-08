//! Engine-side harness probes of `pz-content`: the dumps that need every script kind read together, and the mod
//! folder rules. One binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-content --example content_probe -- <scripts|recipes|legacy-kinds> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! cargo run -p pz-content --example content_probe -- mods [--install DIR] [--out FILE] [--cases FILE]
//! ```
//!
//! `scripts` writes the dump of `tools/parity/data_scripts`, `recipes` the one of `tools/parity/data_recipes`,
//! `legacy-kinds` the one of `tools/parity/data_legacy_kinds` and `mods` the one of `tools/parity/data_mods` (line
//! formats in each harness README). Without `--install`, the install is the oracle copy named in `.local/config.toml`
//! (`[install] oracle`).

mod legacy_kinds;
mod mods;
mod recipes;
mod scripts;

use std::process::ExitCode;

use pz_probe_kit::{dump, options, ordered::Json};

const USAGE: &str = "usage: content_probe <scripts|recipes|legacy-kinds> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...] | mods [--install DIR] [--out FILE] [--cases FILE]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("scripts") => scripts::run(&args[1..]),
		Some("recipes") => recipes::run(&args[1..]),
		Some("legacy-kinds") => legacy_kinds::run(&args[1..]),
		Some("mods") => mods::run(&args[1..]),
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("content_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
