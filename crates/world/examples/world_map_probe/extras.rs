//! Probe `map-extras-basements`: the basement lines of harness `map_extras` (the stamp files, the definitions, the spawn
//! locations, the catalog, the saved placement files checked against the placement rules, and worlds the engine places).
//! The other lines of that harness (zones, streets, spawn regions, world map, collision summaries) come from the probe
//! `map-extras` of this crate; the compare script reads both files.
//!
//! ```text
//! probe map-extras-basements [--install DIR] [--out FILE] [--folder NAME] [--saves DIR]
//! ```

use std::path::PathBuf;

use crate::dump::write_lines;
use crate::extras_basements;
use crate::options;

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] outputs`).
const DEFAULT_OUTPUT: &str = ".local/engine/map_extras_basements.jsonl";
/// The folder the stock extras live in.
const DEFAULT_FOLDER: &str = "Muldraugh, KY";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &["--folder", "--saves"])?;
	let folder = options
		.extra
		.get("--folder")
		.map_or(DEFAULT_FOLDER, String::as_str);
	let saves = options.extra.get("--saves").map(PathBuf::from);
	let lines = extras_basements::lines(&options.install, folder, saves.as_deref())?;
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe map-extras-basements: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}
