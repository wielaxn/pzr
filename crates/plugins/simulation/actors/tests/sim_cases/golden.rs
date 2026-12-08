//! The oracle's recorded results: golden output under `.local/golden/`, never committed (spec scenario-format).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use pz_actors::experience::ProfessionBoosts;
use pz_probe_kit::files::read_json_lines;
use serde_json::Value;

/// One `pzr-sim-result/1` line.
pub struct ResultLine {
	pub ok: bool,
	pub reads: Vec<Value>,
	pub error: Option<String>,
}

/// Boost lists of the professions, by identifier (`base:chef`).
pub type ProfessionTable = HashMap<String, ProfessionBoosts>;

pub use pz_probe_kit::config::repo_root as repository_root;

/// The newest run folder under `dir` (run folders start with their date, so the last name is the newest).
fn newest_run(dir: &Path) -> Option<PathBuf> {
	let mut runs: Vec<PathBuf> = fs::read_dir(dir)
		.ok()?
		.filter_map(|entry| entry.ok().map(|e| e.path()))
		.filter(|path| path.is_dir() && is_run_folder(path))
		.collect();
	runs.sort();
	runs.pop()
}

/// Run folders are named `<date>T<time>Z-<id>`; other folders (`discarded`) are not runs.
fn is_run_folder(path: &Path) -> bool {
	let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
	name.starts_with("20") && name.contains('T')
}

pub struct GoldenRuns;

impl GoldenRuns {
	/// The result lines of the newest golden run of this name, by case id.
	pub fn latest_results(run_name: &str) -> Option<HashMap<String, ResultLine>> {
		let dir = repository_root().join(".local/golden/sim").join(run_name);
		let lines = read_json_lines(&newest_run(&dir)?.join("out.jsonl"))?;
		let results = lines
			.iter()
			.filter(|line| line["format"] == "pzr-sim-result/1")
			.filter_map(|line| Some((line["id"].as_str()?.to_owned(), result_line(line))))
			.collect();
		Some(results)
	}

	/// Every line of the newest golden run of this name (the rows of a probe), or none when the run is absent.
	pub fn latest_rows(run_name: &str) -> Vec<Value> {
		let dir = repository_root().join(".local/golden/sim").join(run_name);
		newest_run(&dir)
			.and_then(|run| read_json_lines(&run.join("out.jsonl")))
			.unwrap_or_default()
	}

	/// The experience boosts of every profession, from the newest script dump of the install (empty when absent).
	pub fn profession_boosts() -> ProfessionTable {
		let dir = repository_root().join(".local/golden/scripts_dump");
		let Some(lines) =
			newest_run(&dir).and_then(|run| read_json_lines(&run.join("snapshots.jsonl")))
		else {
			return ProfessionTable::new();
		};
		lines
			.iter()
			.filter(|line| line["kind"] == "profession")
			.filter_map(|line| Some((line["name"].as_str()?.to_owned(), boosts_of(line))))
			.collect()
	}
}

fn result_line(line: &Value) -> ResultLine {
	ResultLine {
		ok: line["ok"].as_bool().unwrap_or(false),
		reads: line["reads"].as_array().cloned().unwrap_or_default(),
		error: line["error"].as_str().map(str::to_owned),
	}
}

/// The `Perk=level` pieces of a profession line.
fn boosts_of(line: &Value) -> ProfessionBoosts {
	let pieces = line["extra"]["xpBoosts"].as_array().cloned().unwrap_or_default();
	let pairs: Vec<(String, i32)> = pieces
		.iter()
		.filter_map(|piece| piece.as_str()?.split_once('='))
		.filter_map(|(perk, level)| Some((perk.to_owned(), level.parse().ok()?)))
		.collect();
	ProfessionBoosts::from_levels(pairs.iter().map(|(perk, level)| (perk.as_str(), *level)))
}
