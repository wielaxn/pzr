//! Probe `map-extras`: the engine's zones, streets, spawn regions and basement files for harness `map_extras`
//! (format: `tools/parity/map_extras/README.md`; rules: spec `spec/data/map-extras.md`).
//!
//! ```text
//! probe map-extras [--install DIR] [--out FILE] [--folder NAME] [--saves DIR] [--spawn-regions FILE] [--server-file NAME=FILE ...]
//! ```

use std::collections::HashMap;
use std::path::PathBuf;

use crate::dump::write_lines;
use crate::extras_basements;
use crate::extras_chunkdata;
use crate::extras_spawn;
use crate::extras_worldmap;
use crate::extras_zones;
use crate::options;

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/map_extras.jsonl";
/// The folder the stock extras live in.
const DEFAULT_FOLDER: &str = "Muldraugh, KY";

pub fn run(args: &[String]) -> Result<(), String> {
	// `--server-file` may repeat, so it is split out before the shared option parser (one value per flag).
	let (server_files, rest) = split_repeated(args, "--server-file")?;
	let flags = ["--folder", "--spawn-regions", "--saves"];
	let options = options::parse(&rest, DEFAULT_OUTPUT, &flags)?;
	let folder = options
		.extra
		.get("--folder")
		.map_or(DEFAULT_FOLDER, String::as_str);
	let maps = options.install.join(pz_data::maps::MAPS_FOLDER);
	let mut lines = extras_zones::lines(folder, &maps.join(folder))?;
	let custom = options
		.extra
		.get("--spawn-regions")
		.map(|file| (PathBuf::from(file), server_files));
	lines.extend(extras_spawn::lines(
		&options.install,
		custom
			.as_ref()
			.map(|(file, files)| (file.as_path(), files.clone())),
	)?);
	lines.extend(extras_basements::lines(
		&options.install,
		folder,
		options.extra.get("--saves").map(PathBuf::from).as_deref(),
	)?);
	lines.extend(extras_worldmap::lines(&maps.join(folder))?);
	lines.extend(extras_chunkdata::lines(folder, &maps.join(folder))?);
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe map-extras: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

/// Takes every `flag NAME=FILE` pair out of the arguments.
fn split_repeated(
	args: &[String],
	flag: &str,
) -> Result<(HashMap<String, PathBuf>, Vec<String>), String> {
	let mut found = HashMap::new();
	let mut rest = Vec::new();
	let mut arguments = args.iter();
	while let Some(argument) = arguments.next() {
		if argument == flag {
			let value = arguments.next().ok_or(format!("{flag} needs a value"))?;
			let (name, file) = value
				.split_once('=')
				.ok_or(format!("{flag} takes NAME=FILE"))?;
			found.insert(name.to_owned(), PathBuf::from(file));
		} else {
			rest.push(argument.clone());
		}
	}
	Ok((found, rest))
}
