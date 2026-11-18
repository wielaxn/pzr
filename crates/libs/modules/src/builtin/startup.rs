//! What a start does with the shipped files: reads the hash list, checks the files unless the run is a development run, and says whether the
//! files the client cannot draw its own menu without (`ui`, `menu`) are fine (spec/mods/pzr-layout.md PM1.9 (b), (d), (e)).

use std::path::Path;

use super::check::{BuiltinReport, CheckCache, assume_intact, check_builtin_files};
use super::hash_list::HashList;

/// The message of a client whose own files are missing or changed.
pub const OWN_FILES_MESSAGE: &str =
	"pzr's own files are missing or changed: run pzr repair or the installer again";

/// The modules a client needs to draw its own menu.
pub const MENU_MODULES: [&str; 2] = ["ui", "menu"];

/// The result of the start check.
#[derive(Clone, Debug)]
pub struct StartupCheck {
	pub report: BuiltinReport,
	/// True when the check was skipped (a development run).
	pub skipped: bool,
	/// How many files the check hashed (the others were known from the cache).
	pub hashed: usize,
}

impl StartupCheck {
	/// The message to show, with the files, when `ui` or `menu` is missing or damaged; `None` when the client can draw its menu.
	pub fn menu_problem(&self) -> Option<String> {
		let damaged: Vec<String> = MENU_MODULES
			.iter()
			.filter_map(|namespace| self.report.modules.get(*namespace).map(|i| (namespace, i)))
			.filter(|(_, integrity)| !integrity.missing.is_empty() || !integrity.changed.is_empty())
			.map(|(namespace, _)| (*namespace).to_owned())
			.collect();
		(!damaged.is_empty()).then(|| format!("{OWN_FILES_MESSAGE} ({})", damaged.join(", ")))
	}
}

/// Runs the start check of a data folder. A data folder with no hash list has no shipped modules: an empty check, nothing is built-in.
/// `dev_mode` (a debug build, `--dev-mode`) skips the check.
pub fn startup_check(data_folder: &Path, dev_mode: bool) -> Result<StartupCheck, String> {
	let list = match HashList::read(data_folder) {
		Ok(list) => list,
		Err(_) if !data_folder.join(super::HASH_LIST_PATH).exists() => HashList::new(),
		Err(why) => return Err(why),
	};
	if dev_mode {
		return Ok(StartupCheck {
			report: assume_intact(&list),
			skipped: true,
			hashed: 0,
		});
	}
	let mut cache = CheckCache::read(data_folder);
	let report = check_builtin_files(data_folder, &list, &mut cache);
	cache.write(data_folder);
	Ok(StartupCheck {
		hashed: cache.hashed_this_run(),
		report,
		skipped: false,
	})
}
