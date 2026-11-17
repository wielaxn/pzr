//! What the client lists from its cache folder for the screens: the user's sandbox presets, the saved games and the mod folders.
//!
//! Spec: spec/ui/options.md O16 (the folders of the cache), spec/data/mods-layout.md D1 to D4 and V1 (which folders are mods), spec/ui/core-and-misc-api.md
//! N8 (the preset names). A client with no cache folder has nothing to list.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders of the cache folder (O16).
const PRESET_FOLDER: &str = "Sandbox Presets";
const PRESET_ENDING: &str = ".cfg";
const SAVES_FOLDER: &str = "Saves";
const MODS_FOLDER: &str = "mods";
/// A folder with this name, in any letter case, is never a mod (D1).
const EXAMPLE_MOD: &str = "examplemod";
/// The file that makes a folder a mod, and the folder that every game version reads (D1, D4).
const MOD_INFO_FILE: &str = "mod.info";
const COMMON_FOLDER: &str = "common";
/// The game version as a mod folder number reads it: 42.22 is 42 times 1000 plus 22, and the first version of this game is 42.0 (V1).
const GAME_VERSION: u32 = 42_022;
const FIRST_VERSION: u32 = 42_000;
const MOST_MINOR_VERSIONS: u32 = 999;
const VERSION_PART_WEIGHT: u32 = 1_000;

/// The names of the user's sandbox presets, without the ending, sorted by text.
pub fn sandbox_presets(cache: &Path) -> Vec<String> {
	let mut names: Vec<String> = read_names(&cache.join(PRESET_FOLDER))
		.into_iter()
		.filter_map(|name| name.strip_suffix(PRESET_ENDING).map(str::to_owned))
		.collect();
	names.sort();
	names
}

/// Every saved game as `<game mode>/<world>`, the way the load screen names it, in the order of their names.
pub fn saved_game_names(cache: &Path) -> Vec<String> {
	let saves = cache.join(SAVES_FOLDER);
	saved_games(cache)
		.iter()
		.filter_map(|path| path.strip_prefix(&saves).ok())
		.map(|relative| relative.to_string_lossy().replace('\\', "/"))
		.collect()
}

/// The full path of every saved game, `Saves/<game mode>/<world>`, in the order of their names.
fn saved_games(cache: &Path) -> Vec<PathBuf> {
	let saves = cache.join(SAVES_FOLDER);
	let mut worlds = Vec::new();
	for mode in read_names(&saves) {
		let mode_folder = saves.join(mode);
		if !mode_folder.is_dir() {
			continue;
		}
		for world in read_names(&mode_folder) {
			let path = mode_folder.join(world);
			if path.is_dir() {
				worlds.push(path);
			}
		}
	}
	worlds.sort();
	worlds
}

/// The mod folders of the cache folder's `mods` folder (D1, D2): a sub-folder with a `mod.info` in `common` or in the version folder, in the order
/// the file system lists them (D3), and never one named `examplemod`.
pub fn mod_folders(cache: &Path) -> Vec<PathBuf> {
	let mods = cache.join(MODS_FOLDER);
	read_names(&mods)
		.into_iter()
		.filter(|name| !name.eq_ignore_ascii_case(EXAMPLE_MOD))
		.map(|name| mods.join(name))
		.filter(|folder| folder.is_dir() && is_mod(folder))
		.collect()
}

fn is_mod(folder: &Path) -> bool {
	folder.join(COMMON_FOLDER).join(MOD_INFO_FILE).is_file()
		|| version_folder(folder).join(MOD_INFO_FILE).is_file()
}

/// The folder of the mod that holds the files of this game version (V1): the entry whose number is the largest one between 42.0 and the game's
/// version; when none qualifies, the (probably missing) `42.0`.
fn version_folder(mod_folder: &Path) -> PathBuf {
	let best = read_names(mod_folder)
		.into_iter()
		.map(|name| (folder_number(&name), name))
		.filter(|(number, _)| (FIRST_VERSION..=GAME_VERSION).contains(number))
		.max_by_key(|(number, _)| *number);
	mod_folder.join(best.map_or_else(|| "42.0".to_owned(), |(_, name)| name))
}

/// The number a folder name has for the version choice (V1): split at `.`; one part is that integer times 1000, two or more are the first times 1000
/// plus the second (at most 999); a part that is not an integer counts as 0, so `common` and `v42` give 0.
fn folder_number(name: &str) -> u32 {
	let mut parts = name.split('.').map(|part| part.parse::<u32>().unwrap_or(0));
	let major = parts.next().unwrap_or(0).saturating_mul(VERSION_PART_WEIGHT);
	match parts.next() {
		Some(minor) => major.saturating_add(minor.min(MOST_MINOR_VERSIONS)),
		None => major,
	}
}

/// The names of the entries of a folder, empty when it cannot be read.
fn read_names(folder: &Path) -> Vec<String> {
	let Ok(entries) = fs::read_dir(folder) else {
		return Vec::new();
	};
	entries.filter_map(|entry| entry.ok()?.file_name().into_string().ok()).collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn scratch(name: &str) -> PathBuf {
		let folder =
			std::env::temp_dir().join(format!("pz-cache-listings-{}-{name}", std::process::id()));
		let _ = fs::remove_dir_all(&folder);
		fs::create_dir_all(&folder).expect("a scratch folder");
		folder
	}

	fn touch(path: &Path) {
		fs::create_dir_all(path.parent().expect("a parent")).expect("folders");
		fs::write(path, "").expect("a file");
	}

	#[test]
	fn a_mod_folder_has_a_mod_info_in_common_or_in_its_version_folder() {
		let cache = scratch("mods");
		touch(&cache.join("mods/with_common/common/mod.info"));
		touch(&cache.join("mods/with_version/42.13/mod.info"));
		touch(&cache.join("mods/with_version/42.23/other.txt"));
		touch(&cache.join("mods/only_other_version/42.23/mod.info"));
		touch(&cache.join("mods/root_info/mod.info"));
		touch(&cache.join("mods/ExampleMod/common/mod.info"));
		touch(&cache.join("mods/a file.txt"));
		let mut found: Vec<String> = mod_folders(&cache)
			.iter()
			.map(|path| path.file_name().expect("a name").to_string_lossy().into_owned())
			.collect();
		found.sort();
		assert_eq!(found, ["with_common", "with_version"]);
		fs::remove_dir_all(&cache).ok();
	}

	#[test]
	fn the_version_folder_is_the_largest_number_up_to_the_game_version() {
		for (name, number) in [
			("42", 42_000),
			("42.13", 42_013),
			("42.1.5", 42_001),
			("common", 0),
			("v42", 0),
			("43", 43_000),
		] {
			assert_eq!(folder_number(name), number, "{name}");
		}
		let cache = scratch("versions");
		for folder in ["41", "42", "42.13", "42.22", "42.23", "43", "common", "v42"] {
			touch(&cache.join("m").join(folder).join("x"));
		}
		assert_eq!(version_folder(&cache.join("m")), cache.join("m/42.22"));
		fs::remove_dir_all(&cache).ok();
	}

	#[test]
	fn presets_and_saves_are_listed_in_name_order() {
		let cache = scratch("lists");
		touch(&cache.join("Sandbox Presets/b.cfg"));
		touch(&cache.join("Sandbox Presets/a.cfg"));
		touch(&cache.join("Sandbox Presets/notes.txt"));
		touch(&cache.join("Saves/Sandbox/w2/map.bin"));
		touch(&cache.join("Saves/Apocalypse/w1/map.bin"));
		assert_eq!(sandbox_presets(&cache), ["a", "b"]);
		let saves: Vec<String> = saved_games(&cache)
			.iter()
			.map(|path| path.strip_prefix(&cache).expect("inside").to_string_lossy().into_owned())
			.collect();
		assert_eq!(saves, ["Saves/Apocalypse/w1", "Saves/Sandbox/w2"]);
		assert!(mod_folders(&cache).is_empty());
		fs::remove_dir_all(&cache).ok();
	}
}
