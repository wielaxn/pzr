//! Engine-side harness probes of `pz-data`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-data --example data_probe -- <fluids|recipes|scripts|tiles|animsets|maps|map-extras|map-basements|map-noise|tile-companion|spawn-draw|xml-inherit|colors|legacy-kinds|map-survey|moveable-weights> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//! ```
//!
//! `fluids` writes the dump of `tools/parity/data_fluids`, `scripts` the one of `tools/parity/data_scripts` (line formats in
//! each harness README).
//! Without `--install`, the install is the oracle copy named in `.local/config.toml` (`[install] oracle`).

mod animsets;
mod colors;
mod extras_basements;
mod extras_chunkdata;
mod extras_spawn;
mod extras_worldmap;
mod extras_zones;
mod fluids;
mod legacy_kinds;
mod map_basements;
mod map_extras;
mod map_lines;
mod map_noise;
mod map_survey;
mod maps;
mod moveables;
mod recipes;
mod scripts;
mod spawn_draw;
mod tile_companion;
mod tiles;
mod xml_inherit;

use std::process::ExitCode;

use pz_probe_kit::{dump, json, options};

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let result = match args.first().map(String::as_str) {
        Some("fluids") => fluids::run(&args[1..]),
        Some("recipes") => recipes::run(&args[1..]),
        Some("scripts") => scripts::run(&args[1..]),
        Some("tiles") => tiles::run(&args[1..]),
        Some("animsets") => animsets::run(&args[1..]),
        Some("maps") => maps::run(&args[1..]),
        Some("map-extras") => map_extras::run(&args[1..]),
        Some("map-basements") => map_basements::run(&args[1..]),
        Some("map-noise") => map_noise::run(&args[1..]),
        Some("tile-companion") => tile_companion::run(&args[1..]),
        Some("spawn-draw") => spawn_draw::run(&args[1..]),
        Some("xml-inherit") => xml_inherit::run(&args[1..]),
        Some("colors") => colors::run(&args[1..]),
        Some("legacy-kinds") => legacy_kinds::run(&args[1..]),
        Some("map-survey") => map_survey::run(&args[1..]),
        Some("moveable-weights") => moveables::run(&args[1..]),
        _ => Err(
            "usage: probe <fluids|recipes|scripts|tiles|animsets|maps|map-extras|map-basements|map-noise|tile-companion|spawn-draw|xml-inherit|colors|legacy-kinds|map-survey|moveable-weights> [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]".to_owned(),
        ),
    };
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("probe: {message}");
			ExitCode::FAILURE
		}
	}
}
