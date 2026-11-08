//! Engine-side harness probes of `pz-actors`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-actors --example actors_probe -- looks [--install DIR] [--out FILE] [--append] [--cases FILE]
//! cargo run -p pz-actors --example actors_probe -- trait-exclusions [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `looks` writes the dressing and hair draw lines of harness `data_appearance` (`tools/parity/data_appearance`). The
//! lines for the appearance files themselves come from `pz-data-appearance` (`data_appearance_probe appearance`), which runs first and
//! writes the dump; this probe adds its lines to it with `--append`.
//! `trait-exclusions` writes the traits each trait excludes after the exclusion rule ran, for the `pz-content` probe
//! `scripts` (harness `data_scripts`, `tools/parity/data_scripts`), which runs after it.
//! Without `--install`, the install is the oracle copy named in `.local/config.toml`.

mod looks;
mod trait_exclusions;

use std::process::ExitCode;

use pz_probe_kit::{dump, options as probe_options, ordered::Json};

const USAGE: &str = "usage: actors_probe looks [--install DIR] [--out FILE] [--append] [--cases FILE] [--mods-dir DIR] [--seed N] | trait-exclusions [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("looks") => looks::run(&args[1..]),
		Some("trait-exclusions") => trait_exclusions::run(&args[1..]),
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("actors_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
