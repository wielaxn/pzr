//! Moving the previous run's `Logs/` files out of the way at start (spec LG20).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::clock::Clock;

/// The folder the old files go into, `logs_<stamp>`.
const ROTATED_FOLDER_PREFIX: &str = "logs_";

/// Moves every file of `logs_dir` into `logs_dir/logs_<stamp>/`, where the stamp is the last-modified time of the first file (by name).
/// Sub-folders stay, nothing is deleted. Returns the folder made, or `None` when there was nothing to move.
pub fn rotate_logs(logs_dir: &Path, clock: &dyn Clock) -> io::Result<Option<PathBuf>> {
	let files = files_by_name(logs_dir)?;
	let Some(first) = files.first() else {
		return Ok(None);
	};
	let stamp = clock
		.local_of(fs::metadata(first)?.modified()?)
		.file_stamp();
	let target = logs_dir.join(format!("{ROTATED_FOLDER_PREFIX}{stamp}"));
	fs::create_dir_all(&target)?;
	for file in &files {
		let name = file.file_name().unwrap_or_default();
		fs::rename(file, free_name(&target, name))?;
	}
	Ok(Some(target))
}

fn files_by_name(dir: &Path) -> io::Result<Vec<PathBuf>> {
	let mut files = Vec::new();
	for entry in fs::read_dir(dir)? {
		let entry = entry?;
		if entry.file_type()?.is_file() {
			files.push(entry.path());
		}
	}
	files.sort();
	Ok(files)
}

/// `dir/name`, or `dir/name.1`, `dir/name.2` ... when that exists already (two runs in one minute): nothing is overwritten.
fn free_name(dir: &Path, name: &std::ffi::OsStr) -> PathBuf {
	let plain = dir.join(name);
	if !plain.exists() {
		return plain;
	}
	(1..)
		.map(|n| dir.join(format!("{}.{n}", name.to_string_lossy())))
		.find(|candidate| !candidate.exists())
		.expect("an unused name exists")
}
