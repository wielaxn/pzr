//! The save folders of the cache folder and the file that names the newest one (spec/ui/boot-and-flow.md B10, B13): `Saves/<game mode>/<world name>/` and
//! `latestSave.ini`, whose first line is the world name and whose second the game mode.

use std::fs;
use std::path::{Path, PathBuf};

/// The folder of the saves below the cache folder.
const SAVES_FOLDER: &str = "Saves";
/// The file that names the save played last.
const LATEST_SAVE_FILE: &str = "latestSave.ini";
/// A world name must not climb out of the saves folder.
const PARENT_PATH: &str = "..";

/// The folder of one world.
pub fn world_folder(
	cache: &Path,
	game_mode: &str,
	world_name: &str,
) -> Option<PathBuf> {
	let refused = |text: &str| text.is_empty() || text.contains(PARENT_PATH);
	(!refused(game_mode) && !refused(world_name))
		.then(|| cache.join(SAVES_FOLDER).join(game_mode).join(world_name))
}

/// Whether `Saves/<name>` exists in the cache folder (`checkSaveFolderExists`): the name holds the game mode folder, as in `Sandbox/demo`.
pub fn save_folder_exists(
	cache: &Path,
	name: &str,
) -> bool {
	!name.is_empty() && !name.contains(PARENT_PATH) && cache.join(SAVES_FOLDER).join(name).is_dir()
}

/// Makes the folder of a world (`createWorld`); an existing folder is left as it is.
pub fn create_world_folder(
	cache: &Path,
	game_mode: &str,
	world_name: &str,
) -> std::io::Result<()> {
	let folder = world_folder(cache, game_mode, world_name).ok_or_else(|| {
		std::io::Error::new(
			std::io::ErrorKind::InvalidInput,
			"the world name or game mode is refused",
		)
	})?;
	fs::create_dir_all(folder)
}

/// Removes a save folder given as a path below the saves folder (`deleteSave`); a name that climbs out of it or does not exist removes nothing.
pub fn delete_save_folder(
	cache: &Path,
	relative: &str,
) -> bool {
	if relative.is_empty() || relative.contains(PARENT_PATH) {
		return false;
	}
	let folder = cache.join(SAVES_FOLDER).join(relative.trim_start_matches(['/', '\\']));
	folder.is_dir() && fs::remove_dir_all(folder).is_ok()
}

/// Writes `latestSave.ini`: the world name, then the game mode.
pub fn write_latest_save(
	cache: &Path,
	world_name: &str,
	game_mode: &str,
) -> std::io::Result<()> {
	fs::create_dir_all(cache)?;
	fs::write(cache.join(LATEST_SAVE_FILE), format!("{world_name}\n{game_mode}\n"))
}

/// The lines of `latestSave.ini`; none when the file is missing.
pub fn read_latest_save(cache: &Path) -> Vec<String> {
	fs::read_to_string(cache.join(LATEST_SAVE_FILE))
		.map(|text| text.lines().map(str::to_owned).collect())
		.unwrap_or_default()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn scratch(name: &str) -> PathBuf {
		let folder =
			std::env::temp_dir().join(format!("pz-save-folders-{name}-{}", std::process::id()));
		let _ = fs::remove_dir_all(&folder);
		folder
	}

	#[test]
	fn a_world_folder_is_made_under_its_mode_and_removed_again() {
		let cache = scratch("make");
		create_world_folder(&cache, "Apocalypse", "world one").unwrap();
		assert!(cache.join("Saves/Apocalypse/world one").is_dir());
		assert!(delete_save_folder(&cache, "Apocalypse/world one"));
		assert!(!cache.join("Saves/Apocalypse/world one").exists());
		let _ = fs::remove_dir_all(cache);
	}

	#[test]
	fn names_that_climb_out_of_the_saves_folder_are_refused() {
		let cache = scratch("refuse");
		assert!(create_world_folder(&cache, "Apocalypse", "../escape").is_err());
		assert!(!delete_save_folder(&cache, "../escape"));
	}

	#[test]
	fn the_latest_save_file_holds_two_lines_and_a_missing_file_none() {
		let cache = scratch("latest");
		assert!(read_latest_save(&cache).is_empty());
		write_latest_save(&cache, "2026-11-07_23-17-46", "Apocalypse").unwrap();
		assert_eq!(read_latest_save(&cache), ["2026-11-07_23-17-46", "Apocalypse"]);
		let _ = fs::remove_dir_all(cache);
	}
}
