//! The order in which Lua files of the game and of enabled mods run. spec: data.mods.layout.001 F1, F2, L2, L3.

use std::path::{Path, PathBuf};

use super::world::ModFolder;

/// The three passes' folders below `media/lua` (L1). The dedicated server runs shared, then server.
pub const SERVER_PASSES: [&str; 2] = ["shared", "server"];
const COMMON_FOLDER: &str = "common";

/// A Lua file that runs: the path key it is known by and the file that provides it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaRun {
	/// The lower-cased path below the folder it came from (`media/lua/shared/zzm.lua`).
	pub relative_path: String,
	pub file: PathBuf,
}

/// L2: sorts a mod's files by the whole lower-cased path, ASCII case-insensitive (a file `a.lua` before a folder `a/`, `10` before `9`, `_` before
/// letters). The module loader sorts a module's files with this function too (spec/mods/pzr-layout.md PM2.7).
pub fn sort_by_load_order<T>(files: &mut [(String, T)]) {
	files.sort_by_key(|(relative, _)| relative.to_ascii_lowercase());
}

/// L3: one run per path. `providers` are the file lists of the sources in load order (the install first, then each mod or module); each list
/// holds lower-cased relative paths with what runs for them. A path runs once, at the position where it first appears, with what the last
/// provider gave.
pub fn merge_providers<T>(
	providers: impl IntoIterator<Item = Vec<(String, T)>>,
) -> Vec<(String, T)> {
	let mut order: Vec<String> = Vec::new();
	let mut latest: std::collections::HashMap<String, T> = std::collections::HashMap::new();
	for provider in providers {
		for (relative, value) in provider {
			if latest.insert(relative.clone(), value).is_none() {
				order.push(relative);
			}
		}
	}
	order
		.into_iter()
		.filter_map(|relative| latest.remove(&relative).map(|value| (relative, value)))
		.collect()
}

/// The `.lua` files of one mod for one pass: the `common` folder and the version folder together, sorted (L2), each as the lower-cased path
/// below its `media/lua/<pass>` folder and the file.
pub fn mod_lua_files(folder: &ModFolder, pass: &str) -> Vec<(String, PathBuf)> {
	let mut files = Vec::new();
	for sub in [COMMON_FOLDER, folder.version_folder.as_str()] {
		collect_lua(
			&folder.path.join(sub),
			&folder.path.join(sub).join("media/lua").join(pass),
			&mut files,
		);
	}
	sort_by_load_order(&mut files);
	files
}

/// L2, L3: the files one pass runs, for the install's file list (already sorted, lower-cased relative paths with their
/// files) and the enabled mods in order. A relative path runs once, at the position where it first appears, with
/// the file the last provider gave.
pub fn lua_files_for_pass(
	install_files: &[(String, PathBuf)],
	enabled_mods: &[&ModFolder],
	pass: &str,
) -> Vec<LuaRun> {
	let providers = std::iter::once(install_files.to_vec()).chain(
		enabled_mods
			.iter()
			.map(|folder| mod_lua_files(folder, pass)),
	);
	merge_providers(providers)
		.into_iter()
		.map(|(relative_path, file)| LuaRun {
			relative_path,
			file,
		})
		.collect()
}

fn collect_lua(base: &Path, folder: &Path, found: &mut Vec<(String, PathBuf)>) {
	let Ok(entries) = std::fs::read_dir(folder) else {
		return;
	};
	for entry in entries.flatten() {
		let path = entry.path();
		if path.is_dir() {
			collect_lua(base, &path, found);
		} else if path
			.extension()
			.is_some_and(|e| e.eq_ignore_ascii_case("lua"))
		{
			let relative = path.strip_prefix(base).unwrap_or(&path);
			found.push((
				relative.to_string_lossy().replace('\\', "/").to_lowercase(),
				path,
			));
		}
	}
}
