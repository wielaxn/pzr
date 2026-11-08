//! Engine-side harness probes of the map rules in `pz-world`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-world --example world_map_probe -- <maps|map-basements|map-extras|map-extras-basements|map-noise|spawn-draw> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `maps` writes the dump of harness `map_files` (meta grid and newly created chunks), `map-basements` the dumps of harness
//! `map_basements` (placement, the buildings and the stamped chunks), `map-extras` the zone, street, spawn region, world map
//! and collision summary lines of harness `map_extras` and `map-extras-basements` its basement lines, `map-noise` the zombie-free mask of harness `map_noise`, `spawn-draw` the spawn draws of harness `spawn_draw`.
//! The probe of the map readers alone (`map-survey`) is `data_maps_probe` of `pz-data-maps`; `map-extras` is here because the
//! default spawn region text comes from `pz-data-options` and its point source also serves `spawn-draw`.
//! Without `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod extras;
mod extras_basements;
mod extras_chunkdata;
mod extras_spawn;
mod extras_worldmap;
mod extras_zones;
mod map_basements;
mod map_extras;
mod map_lines;
mod map_noise;
mod maps;
mod spawn_draw;

use std::process::ExitCode;

use pz_probe_kit::{dump, options};

const USAGE: &str = "usage: world_map_probe <maps|map-basements|map-extras|map-extras-basements|map-noise|spawn-draw> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
		Some("maps") => maps::run(&args[1..]),
		Some("map-basements") => map_basements::run(&args[1..]),
		Some("map-extras") => map_extras::run(&args[1..]),
		Some("map-extras-basements") => extras::run(&args[1..]),
		Some("map-noise") => map_noise::run(&args[1..]),
		Some("spawn-draw") => spawn_draw::run(&args[1..]),
		_ => Err(USAGE.to_owned()),
	};
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("world_map_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
