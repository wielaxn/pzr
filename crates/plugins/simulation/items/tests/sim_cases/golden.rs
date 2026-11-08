//! The recorded oracle results (class B, `.local/golden/sim/`, never committed).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use pz_probe_kit::files::read_json_lines;
use serde_json::Value as Json;

/// The newest valid run's result lines of one golden run name, by case id. `None` when there is no such run.
pub fn latest_results(
	golden_root: &Path,
	run_name: &str,
) -> Option<HashMap<String, Json>> {
	let mut runs: Vec<_> = fs::read_dir(golden_root.join(run_name))
		.ok()?
		.filter_map(Result::ok)
		.filter(|entry| entry.file_name().to_string_lossy().starts_with("2026"))
		.map(|entry| entry.path())
		.collect();
	runs.sort();
	let results = read_json_lines(&runs.last()?.join("out.jsonl"))?
		.into_iter()
		.filter(|line| line["format"] == "pzr-sim-result/1")
		.filter_map(|line| Some((line["id"].as_str()?.to_owned(), line)))
		.collect();
	Some(results)
}
