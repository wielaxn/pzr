//! The release bundle of the shipped modules (spec/mods/pzr-layout.md PM1.9, PM9.6; `cargo xtask bundle`): finds the module folders of the repository,
//! runs the release gate over them, stages them as `pzr/modules/<namespace>/...` and writes `pzr/settings/release-files.sha256`.
//!
//! The module folders of the repository sit in the crate that owns them, at `<crate>/lua/modules/<namespace>/` (`crates/DIRECTORIES.md`).

use std::path::{Path, PathBuf};

use crate::builtin::{HASH_LIST_PATH, HashList};
use crate::release_gate::check_shipped_modules;

/// The folder inside a crate that holds its shipped modules, below the crate's `lua/` folder.
const SHIPPED_MODULES_FOLDER: &str = "modules";
const CRATE_LUA_FOLDER: &str = "lua";
/// Folders the search never enters.
const SKIPPED_FOLDERS: [&str; 4] = ["target", ".git", ".local", "node_modules"];

/// The module folders below `search_root`: every folder `<x>/lua/modules/<namespace>` that holds a `module.toml`, sorted by path.
pub fn find_module_folders(search_root: &Path) -> Vec<PathBuf> {
	let mut found = Vec::new();
	search(search_root, &mut found);
	found.sort_by_key(|folder| folder.file_name().map(|n| n.to_owned()));
	found
}

fn search(folder: &Path, found: &mut Vec<PathBuf>) {
	let Ok(entries) = std::fs::read_dir(folder) else {
		return;
	};
	for entry in entries.flatten() {
		let path = entry.path();
		let name = entry.file_name().to_string_lossy().into_owned();
		if !entry.file_type().is_ok_and(|kind| kind.is_dir())
			|| SKIPPED_FOLDERS.contains(&name.as_str())
		{
			continue;
		}
		if name == SHIPPED_MODULES_FOLDER
			&& folder.file_name().is_some_and(|n| n == CRATE_LUA_FOLDER)
		{
			found.extend(modules_in(&path));
		} else {
			search(&path, found);
		}
	}
}

fn modules_in(modules_folder: &Path) -> Vec<PathBuf> {
	std::fs::read_dir(modules_folder)
		.into_iter()
		.flatten()
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| path.join(crate::loader::MANIFEST_FILE).is_file())
		.collect()
}

/// What a bundle holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bundle {
	pub namespaces: Vec<String>,
	pub files: usize,
}

/// Stages the module folders under `out/pzr/modules`, runs the release gate over the staged copy and writes `out/pzr/settings/release-files.sha256`.
/// An earlier `out/pzr` is replaced. A refused module, a warning and two folders with one namespace are errors, one line each.
// pzr:ext D1382 the release bundle stages the shipped modules and writes their hash list after the gate passes
pub fn build_bundle(module_folders: &[PathBuf], out: &Path) -> Result<Bundle, Vec<String>> {
	let staged_root = out.join("pzr");
	let modules_root = staged_root.join("modules");
	let _ = std::fs::remove_dir_all(&staged_root);
	std::fs::create_dir_all(&modules_root)
		.map_err(|why| vec![format!("{}: {why}", modules_root.display())])?;
	let mut namespaces: Vec<String> = Vec::new();
	for folder in module_folders {
		let namespace = folder
			.file_name()
			.and_then(|n| n.to_str())
			.unwrap_or_default()
			.to_owned();
		if namespaces.contains(&namespace) {
			return Err(vec![format!("two module folders named {namespace}")]);
		}
		copy_folder(folder, &modules_root.join(&namespace)).map_err(|why| vec![why])?;
		namespaces.push(namespace);
	}
	let problems = check_shipped_modules(&modules_root);
	if !problems.is_empty() {
		return Err(problems);
	}
	let staged: Vec<PathBuf> = namespaces.iter().map(|ns| modules_root.join(ns)).collect();
	let refs: Vec<&Path> = staged.iter().map(PathBuf::as_path).collect();
	let list = HashList::of_module_folders(&refs).map_err(|why| vec![why])?;
	let list_path = staged_root.join(HASH_LIST_PATH);
	std::fs::create_dir_all(list_path.parent().unwrap_or(Path::new(".")))
		.map_err(|why| vec![why.to_string()])?;
	std::fs::write(&list_path, list.to_text())
		.map_err(|why| vec![format!("{}: {why}", list_path.display())])?;
	Ok(Bundle {
		namespaces,
		files: list.files().len(),
	})
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
	std::fs::create_dir_all(to).map_err(|why| format!("{}: {why}", to.display()))?;
	for entry in std::fs::read_dir(from)
		.map_err(|why| format!("{}: {why}", from.display()))?
		.flatten()
	{
		let target = to.join(entry.file_name());
		let kind = entry.file_type().map_err(|why| why.to_string())?;
		if kind.is_dir() {
			copy_folder(&entry.path(), &target)?;
		} else {
			std::fs::copy(entry.path(), &target)
				.map_err(|why| format!("{}: {why}", target.display()))?;
		}
	}
	Ok(())
}
