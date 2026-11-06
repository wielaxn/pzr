//! Probe `appearance`: runs the file-reading cases of `tools/parity/data_appearance/cases.tsv` through the engine's
//! appearance readers and writes one JSON line per case (format: `tools/parity/data_appearance/README.md`). The
//! dressing and hair draw cases are answered by `pz-actors` (`actors_probe looks`), which adds its lines to this dump.

#[path = "appearance/lines.rs"]
mod lines;
#[path = "appearance/world.rs"]
mod world;

use std::collections::HashMap;
use std::path::PathBuf;

use pz_probe_kit::cases::{Case, read_cases};

use crate::{Json, dump, options as probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_appearance.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_appearance/cases.tsv";
const CASES_FLAG: &str = "--cases";
const MODS_FLAG: &str = "--mods-dir";
/// Where `tests/oracle/appearance/build_mods.py` writes the invented mods.
const DEFAULT_MODS_DIR: &str = ".local/scratch/appearance_mods";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG, MODS_FLAG])?;
	let root = pz_probe_kit::config::repo_root();
	let cases_path = options
		.extra
		.get(CASES_FLAG)
		.map_or(DEFAULT_CASES, String::as_str);
	let mods_dir = root.join(
		options
			.extra
			.get(MODS_FLAG)
			.map_or(DEFAULT_MODS_DIR, String::as_str),
	);
	let cases = read_cases(&root.join(cases_path))?;
	let mut worlds: HashMap<String, world::World> = HashMap::new();
	let mut out = Vec::new();
	for case in cases.iter().filter(|c| is_reading_case(&c.kind)) {
		let key = case.mods.join(";");
		if !worlds.contains_key(&key) {
			let mods: Vec<(String, PathBuf)> = case
				.mods
				.iter()
				.map(|m| (m.clone(), mods_dir.join(m)))
				.collect();
			worlds.insert(key.clone(), world::World::load(&options.install, &mods)?);
		}
		out.push(
			run_case(case, &worlds[&key], &options.install)
				.unwrap_or_else(|e| error_line(case, &e)),
		);
	}
	let out: Vec<String> = out.iter().map(Json::line).collect();
	dump::write_lines_to(
		&options.output,
		options.append,
		out.iter().map(String::as_str),
	)?;
	eprintln!(
		"probe appearance: {} cases written to {}",
		out.len(),
		options.output.display()
	);
	Ok(())
}

/// The case kinds this probe answers; the dressing and hair draws belong to `pz-actors`' probe.
fn is_reading_case(kind: &str) -> bool {
	matches!(kind, "lines" | "decal_files")
}

fn run_case(case: &Case, world: &world::World, install: &std::path::Path) -> Result<Json, String> {
	match case.kind.as_str() {
		"lines" => {
			let texts = Json::texts(lines::dump_lines(world));
			Ok(Json::object([
				("case".to_owned(), Json::text(&case.id)),
				("kind".to_owned(), Json::text("lines")),
				("lines".to_owned(), texts),
			]))
		}
		"decal_files" => Ok(decal_files(&case.id, world, install)),
		other => Err(format!("unknown case kind {other}")),
	}
}

fn error_line(case: &Case, message: &str) -> Json {
	Json::object([
		("case".to_owned(), Json::text(&case.id)),
		("probe_error".to_owned(), Json::text(message)),
	])
}

/// D5: every decal file of the install, read: texture, rectangle and whether it is usable.
fn decal_files(case_id: &str, world: &world::World, install: &std::path::Path) -> Json {
	let folder = install.join(pz_data_appearance::decals::DECAL_FOLDER);
	let mut names: Vec<String> = std::fs::read_dir(&folder)
		.map(|entries| {
			entries
				.flatten()
				.filter_map(|entry| {
					entry
						.file_name()
						.to_str()?
						.strip_suffix(".xml")
						.map(str::to_owned)
				})
				.collect()
		})
		.unwrap_or_default();
	names.sort();
	let lines: Vec<Json> = names
		.iter()
		.map(
			|name| match pz_data_appearance::data::read_decal_file(&world.sources, name) {
				Some(file) => Json::text(format!(
					"{name}\t{}\t{}\t{}\t{}\t{}\t{}",
					file.texture,
					file.x,
					file.y,
					file.width,
					file.height,
					file.is_usable()
				)),
				None => Json::text(format!("{name}\tunreadable")),
			},
		)
		.collect();
	Json::object([
		("case".to_owned(), Json::text(case_id)),
		("kind".to_owned(), Json::text("decal_files")),
		("lines".to_owned(), Json::array(lines)),
	])
}
