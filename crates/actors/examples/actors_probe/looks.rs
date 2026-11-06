//! Probe `looks`: runs the dressing and hair cases of `tools/parity/data_appearance/cases.tsv` through the draws of
//! `pz_actors::looks` and writes one JSON line per case (format: `tools/parity/data_appearance/README.md`). The
//! `lines` and `decal_files` cases belong to the probe of `pz-data-appearance` and are skipped here.

mod dress;
mod hair;
mod tables;
mod world;

use std::collections::HashMap;
use std::path::PathBuf;

use pz_probe_kit::cases::{Case, read_cases};

use crate::{Json, dump, probe_options};

const DEFAULT_OUTPUT: &str = ".local/engine/data_appearance.jsonl";
const DEFAULT_CASES: &str = "tools/parity/data_appearance/cases.tsv";
const CASES_FLAG: &str = "--cases";
const MODS_FLAG: &str = "--mods-dir";
/// Changes every draw (a robustness check of the statistical comparisons); the default is fixed.
const SEED_FLAG: &str = "--seed";
/// Where `tests/oracle/appearance/build_mods.py` writes the invented mods.
const DEFAULT_MODS_DIR: &str = ".local/scratch/appearance_mods";
/// Where the golden explore runs are.
const GOLDEN_FOLDER: &str = ".local/golden/explore";
const TABLES_KIND: &str = "tables";

pub fn run(args: &[String]) -> Result<(), String> {
	let options = probe_options::parse(args, DEFAULT_OUTPUT, &[CASES_FLAG, MODS_FLAG, SEED_FLAG])?;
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
	let seed: u64 = match options.extra.get(SEED_FLAG) {
		Some(text) => text
			.parse()
			.map_err(|_| format!("{SEED_FLAG} needs a number"))?,
		None => 0,
	};
	let cases = read_cases(&root.join(cases_path))?;
	let tables_case = cases
		.iter()
		.find(|c| c.kind == TABLES_KIND)
		.ok_or("the cases file has no tables row")?;
	let tables = tables::read_tables(&root.join(GOLDEN_FOLDER).join(&tables_case.cells[0]))?;
	let mut worlds: HashMap<String, world::World> = HashMap::new();
	let mut out = Vec::new();
	for case in cases.iter().filter(|c| is_draw_case(&c.kind)) {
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
			run_case(case, &worlds[&key], &tables, seed).unwrap_or_else(|e| error_line(case, &e)),
		);
	}
	let out: Vec<String> = out.iter().map(Json::line).collect();
	dump::write_lines_to(
		&options.output,
		options.append,
		out.iter().map(String::as_str),
	)?;
	eprintln!(
		"probe looks: {} cases written to {}",
		out.len(),
		options.output.display()
	);
	Ok(())
}

/// The case kinds this probe answers; the others belong to the probe of `pz-data-appearance`.
fn is_draw_case(kind: &str) -> bool {
	matches!(kind, "dress" | "hair" | "colour")
}

fn run_case(
	case: &Case,
	world: &world::World,
	tables: &tables::Tables,
	seed: u64,
) -> Result<Json, String> {
	let cell = |index: usize| {
		case.cells
			.get(index)
			.map(String::as_str)
			.ok_or("missing cell".to_owned())
	};
	let count = |index: usize| -> Result<usize, String> {
		cell(index)?.parse().map_err(|_| "bad count".to_owned())
	};
	match case.kind.as_str() {
		"dress" => Ok(dress::run(
			world,
			tables,
			seed,
			&case.id,
			cell(0)?,
			cell(1)? == "female",
			count(2)?,
		)),
		"hair" => Ok(hair::draws(
			world,
			tables,
			seed,
			&case.id,
			cell(0)?,
			count(1)?,
		)),
		"colour" => Ok(hair::colours(
			world,
			tables,
			seed,
			&case.id,
			cell(0)?,
			count(1)?,
		)),
		other => Err(format!("unknown case kind {other}")),
	}
}

fn error_line(case: &Case, message: &str) -> Json {
	Json::object([
		("case".to_owned(), Json::text(&case.id)),
		("probe_error".to_owned(), Json::text(message)),
	])
}
