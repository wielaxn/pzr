//! Engine-side probes of `pz-data-maps`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data-maps --release --example data_maps_probe -- map-survey [--install DIR] [--map SETTING]
//! ```
//!
//! `map-survey` reads every cell of the folders a `Map` setting loads and prints the time of each step (a load-time
//! measurement, not a harness). The probes of the map dumps compared by harnesses (`maps`, `map-extras` and the others) are in
//! `pz-world`'s `world_map_probe`, because they build chunks and worlds with its rules.
//! Without `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod map_survey;

use std::process::ExitCode;

use pz_probe_kit::options;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("map-survey") => map_survey::run(&args[1..]),
		_ => Err("usage: data_maps_probe <map-survey> [--install DIR] [--map SETTING]".to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("data_maps_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
