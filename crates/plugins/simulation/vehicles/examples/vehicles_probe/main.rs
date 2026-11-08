//! Engine-side harness probes of `pz-vehicles`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-vehicles --example vehicles_probe -- crawl-offsets [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `crawl-offsets` writes the crawl offsets of each vehicle for the `pz-content` probe `scripts` (harness
//! `data_scripts`, `tools/parity/data_scripts`), which runs after it. Without `--install`, the install is the oracle
//! copy named in `.local/config.toml`.

mod crawl_offsets;

use std::process::ExitCode;

use pz_probe_kit::options as probe_options;

const USAGE: &str =
	"usage: vehicles_probe crawl-offsets [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("crawl-offsets") => crawl_offsets::run(&args[1..]),
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("vehicles_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
