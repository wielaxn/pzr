//! Reading and writing the JSON files of the harnesses: one value per file, or one value per line.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

/// The lines of a `.jsonl` file that parse as JSON, in order; lines that do not parse are left out. `None` when the
/// file cannot be read.
pub fn read_json_lines(path: &Path) -> Option<Vec<Value>> {
	let text = std::fs::read_to_string(path).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str(line).ok())
			.collect(),
	)
}

/// Writes `value` as indented JSON with a final newline, creating the folder and replacing the file.
pub fn write_json_pretty(path: &Path, value: &impl Serialize) -> Result<(), String> {
	let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
	create_parent_folder(path)?;
	std::fs::write(path, text + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Creates the folder that holds `path`, when it has one.
pub fn create_parent_folder(path: &Path) -> Result<(), String> {
	match path.parent() {
		Some(folder) => std::fs::create_dir_all(folder)
			.map_err(|e| format!("cannot create {}: {e}", folder.display())),
		None => Ok(()),
	}
}
