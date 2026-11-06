//! The recorded oracle results (class B, `.local/golden/`, never committed).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use pz_actors::experience::ProfessionBoosts;
use pz_probe_kit::config::repo_root;
use pz_probe_kit::files::read_json_lines;
use serde_json::Value as Json;

/// Boost lists of the professions, by identifier (`base:chef`).
pub type ProfessionTable = HashMap<String, ProfessionBoosts>;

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
	let name = path
		.file_name()
		.and_then(|n| n.to_str())
		.unwrap_or_default();
	name.starts_with("20") && name.contains('T')
}

/// The result lines of the newest golden run of this name (`.local/golden/sim/<run name>`), by case id.
pub fn latest_results(run_name: &str) -> Option<HashMap<String, Json>> {
	let dir = repo_root().join(".local/golden/sim").join(run_name);
	let lines = read_json_lines(&newest_run(&dir)?.join("out.jsonl"))?;
	let results = lines
		.into_iter()
		.filter(|line| line["format"] == "pzr-sim-result/1")
		.filter_map(|line| Some((line["id"].as_str()?.to_owned(), line)))
		.collect();
	Some(results)
}

/// The experience boosts of every profession, from the newest script dump of the install (empty when absent).
pub fn profession_boosts() -> ProfessionTable {
	let dir = repo_root().join(".local/golden/scripts_dump");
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

/// The `Perk=level` pieces of a profession line.
fn boosts_of(line: &Json) -> ProfessionBoosts {
	let pieces = line["extra"]["xpBoosts"]
		.as_array()
		.cloned()
		.unwrap_or_default();
	let pairs: Vec<(String, i32)> = pieces
		.iter()
		.filter_map(|piece| piece.as_str()?.split_once('='))
		.filter_map(|(perk, level)| Some((perk.to_owned(), level.parse().ok()?)))
		.collect();
	ProfessionBoosts::from_levels(pairs.iter().map(|(perk, level)| (perk.as_str(), *level)))
}
