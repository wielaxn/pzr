//! `pzr repair [--from RELEASE_FOLDER]` (spec/mods/pzr-layout.md PM1.9 (c)): verifies every shipped file against the hash list and restores a missing
//! or changed file from the release folder, keeping a changed file as `<name>.mine` first. It touches no other module and needs no network.

use std::path::{Path, PathBuf};

use pz_core::hash::sha256_hex;

use super::check::{BACKUP_MARK, BuiltinReport};
use super::hash_list::HashList;

/// What happened to one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RepairAction {
	/// A missing file was copied from the release folder.
	Restored,
	/// A changed file was kept as `<name>.mine` (the path is given) and the release's file copied in its place.
	Replaced { kept_as: String },
	/// The file is wrong and there is no release folder (or it does not hold a good copy): nothing was done.
	NotRestored { why: String },
}

/// One file of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepairedFile {
	pub path: String,
	pub action: RepairAction,
}

/// What `repair` did or would have done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepairReport {
	pub files: Vec<RepairedFile>,
}

impl RepairReport {
	/// True when every file that was wrong is right now.
	pub fn is_complete(&self) -> bool {
		self.files
			.iter()
			.all(|f| !matches!(f.action, RepairAction::NotRestored { .. }))
	}
}

/// The folder that holds the release's module files: the release folder (with `pzr/modules`) or the `pzr` folder itself (with `modules`).
pub fn release_data_folder(source: &Path) -> PathBuf {
	if source.join("pzr/modules").is_dir() {
		source.join("pzr")
	} else {
		source.to_owned()
	}
}

/// Repairs the files `report` found wrong, copying from `source` when one is given. Extra files (`added`) are left alone.
// pzr:ext D1382 a missing or changed shipped file is restored from the release folder, a changed one kept as .mine
pub fn repair(
	data_folder: &Path,
	list: &HashList,
	report: &BuiltinReport,
	source: Option<&Path>,
) -> RepairReport {
	let source = source.map(release_data_folder);
	let mut repaired = RepairReport::default();
	for integrity in report.modules.values() {
		for path in &integrity.missing {
			repaired.files.push(RepairedFile {
				path: path.clone(),
				action: restore(data_folder, list, source.as_deref(), path, false),
			});
		}
		for path in &integrity.changed {
			repaired.files.push(RepairedFile {
				path: path.clone(),
				action: restore(data_folder, list, source.as_deref(), path, true),
			});
		}
	}
	repaired
}

fn restore(
	data_folder: &Path,
	list: &HashList,
	source: Option<&Path>,
	path: &str,
	keep_old: bool,
) -> RepairAction {
	let not_restored = |why: &str| RepairAction::NotRestored {
		why: why.to_owned(),
	};
	let Some(source) = source else {
		return not_restored("no release folder given: pass --from RELEASE_FOLDER");
	};
	let Some(expected) = list.files().get(path) else {
		return not_restored("not in the hash list");
	};
	let Ok(good) = std::fs::read(source.join(path)) else {
		return not_restored("the release folder has no copy");
	};
	if sha256_hex(&good) != *expected {
		return not_restored("the release folder's copy is not the listed one");
	}
	let target = data_folder.join(path);
	let kept_as = if keep_old {
		match keep_as_mine(&target) {
			Ok(kept) => Some(kept),
			Err(why) => return not_restored(&format!("cannot keep the changed file: {why}")),
		}
	} else {
		None
	};
	if let Some(parent) = target.parent()
		&& let Err(why) = std::fs::create_dir_all(parent)
	{
		return not_restored(&format!("{}: {why}", parent.display()));
	}
	if let Err(why) = std::fs::write(&target, good) {
		return not_restored(&format!("{}: {why}", target.display()));
	}
	match kept_as {
		Some(kept_as) => RepairAction::Replaced { kept_as },
		None => RepairAction::Restored,
	}
}

/// Renames a changed file to `<name>.mine`, or `<name>.mine.2` and so on when that name is taken; gives the new path inside the data folder.
fn keep_as_mine(target: &Path) -> std::io::Result<String> {
	let name = target
		.file_name()
		.and_then(|n| n.to_str())
		.unwrap_or("file");
	let mut attempt = 1;
	loop {
		let suffix = if attempt == 1 {
			BACKUP_MARK.to_owned()
		} else {
			format!("{BACKUP_MARK}.{attempt}")
		};
		let backup = target.with_file_name(format!("{name}{suffix}"));
		if !backup.exists() {
			std::fs::rename(target, &backup)?;
			return Ok(backup
				.file_name()
				.and_then(|n| n.to_str())
				.unwrap_or_default()
				.to_owned());
		}
		attempt += 1;
	}
}
