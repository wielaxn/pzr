//! The golden rows the climate tests read: the newest run of a probe under `.local/golden/sim`, and the start snapshots of the stock's solo runs
//! under `.local/ui`. A test skips (and says so) when the run is not on this machine.
#![allow(dead_code)] // each test file uses some of these

use std::path::PathBuf;

use serde_json::Value;

fn newest_folder(parent: PathBuf) -> Option<PathBuf> {
	let mut runs: Vec<PathBuf> =
		std::fs::read_dir(parent).ok()?.flatten().map(|e| e.path()).collect();
	runs.sort();
	runs.pop()
}

fn json_lines(path: PathBuf) -> Option<Vec<Value>> {
	let text = std::fs::read_to_string(path).ok()?;
	Some(text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect())
}

/// The rows of the newest run of a `.local/golden/sim` probe.
pub fn golden_rows(probe: &str) -> Option<Vec<Value>> {
	let mut folder =
		newest_folder(pz_core::local_config::repo_root().join(".local/golden/sim").join(probe))?;
	// A run stored as discarded keeps its files one folder further down.
	if !folder.join("out.jsonl").exists() {
		folder = newest_folder(folder)?;
	}
	json_lines(folder.join("out.jsonl"))
}

/// The climate values of the snapshots the stock's solo starts took at `OnGameStart`, one map per run.
pub fn start_snapshots() -> Vec<Value> {
	let root = pz_core::local_config::repo_root().join(".local/ui");
	let Ok(entries) = std::fs::read_dir(root) else {
		return Vec::new();
	};
	let mut runs: Vec<PathBuf> = entries
		.flatten()
		.map(|e| e.path())
		.filter(|p| p.to_string_lossy().contains("/s0-"))
		.collect();
	runs.sort();
	runs.iter()
		.filter_map(|run| json_lines(run.join("mod_output.jsonl")))
		.flat_map(|rows| rows.into_iter())
		.filter(|row| row["tag"] == "s0_snap" && row["d"]["tag"] == "OnGameStart")
		.map(|row| row["d"].clone())
		.collect()
}
