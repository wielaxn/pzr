//! The rows of the oracle's light probe (`tests/oracle/render/lighting/light_probe.lua`, runs `.local/motion/lgprobe-*`, not committed), read for
//! the golden tests. Tests that need a run that is not on this machine skip with a note.

use std::path::PathBuf;

use serde_json::Value;

/// The rows of a kind `lg` section of the newest `lgprobe-*` run, `None` when the machine has no such run.
pub fn probe_rows(section: &str) -> Option<Vec<Value>> {
	let motion = pz_core::local_config::repo_root().join(".local/motion");
	let mut runs: Vec<PathBuf> = std::fs::read_dir(motion)
		.ok()?
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| {
			path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("lgprobe-"))
		})
		.collect();
	runs.sort();
	let text = std::fs::read_to_string(runs.last()?.join("mod_output.jsonl")).ok()?;
	let rows = text
		.lines()
		.filter(|line| line.starts_with('{'))
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|row| row["kind"] == "lg" && row["sec"] == section)
		.collect();
	Some(rows)
}
