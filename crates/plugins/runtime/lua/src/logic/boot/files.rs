//! Finding the Lua files of an install and putting them in the order the game runs them (spec/mods/load-rules.md,
//! rules L1 and L2; docs/design/lua.md, "Load order").
//!
//! A pass is one folder of `media/lua`. Inside it the whole relative path is compared as one string, ASCII
//! case-insensitively, so `a.lua` comes before the folder `a/` and `10` before `9`.

use std::path::{Path, PathBuf};

/// The folder of the install that holds the Lua files.
const LUA_FOLDER: &str = "media/lua";
const LUA_EXTENSION: &str = "lua";

/// One folder of Lua files. A dedicated server runs `Shared`, then `Server` (rule L1); a client runs `Shared`, then `Client` at
/// start-up (spec/ui/boot-and-flow.md B2) and `Server` only when a game is loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pass {
	Shared,
	Client,
	Server,
}

impl Pass {
	/// The passes of a dedicated server, in run order.
	pub const DEDICATED_SERVER: [Pass; 2] = [Pass::Shared, Pass::Server];
	/// The passes of a client at start-up, in run order.
	pub const CLIENT: [Pass; 2] = [Pass::Shared, Pass::Client];
	/// The folders a client lists at start-up: the server folder runs later, when a game is loaded.
	pub const CLIENT_AND_SERVER: [Pass; 3] = [Pass::Shared, Pass::Client, Pass::Server];

	/// The folder name under `media/lua`.
	pub fn folder(self) -> &'static str {
		match self {
			Pass::Shared => "shared",
			Pass::Client => "client",
			Pass::Server => "server",
		}
	}
}

/// A Lua file of an install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuaFile {
	pub pass: Pass,
	/// The path below the pass folder, with `/` separators (`ISUI/ISButton.lua`).
	pub relative: String,
	pub path: PathBuf,
}

impl LuaFile {
	/// The path below `media/lua`, as the logs name a file (`shared/ISUI/ISButton.lua`).
	pub fn display_path(&self) -> String {
		format!("{}/{}", self.pass.folder(), self.relative)
	}

	/// The name `require` uses: the relative path without its extension.
	pub fn module_name(&self) -> &str {
		self.relative.strip_suffix(".lua").unwrap_or(&self.relative)
	}
}

/// The Lua files of the given passes of `install`, each pass in load order, passes in the order given. A pass whose
/// folder does not exist has no files.
pub fn collect_files(
	install: &Path,
	passes: &[Pass],
) -> std::io::Result<Vec<LuaFile>> {
	let mut files = Vec::new();
	for &pass in passes {
		let root = install.join(LUA_FOLDER).join(pass.folder());
		if !root.is_dir() {
			continue;
		}
		let mut found = Vec::new();
		walk(&root, "", &mut found)?;
		sort_in_load_order(&mut found);
		files.extend(found.into_iter().map(|(relative, path)| LuaFile {
			pass,
			relative,
			path,
		}));
	}
	Ok(files)
}

fn walk(
	folder: &Path,
	prefix: &str,
	out: &mut Vec<(String, PathBuf)>,
) -> std::io::Result<()> {
	for entry in std::fs::read_dir(folder)? {
		let entry = entry?;
		let name = entry.file_name().to_string_lossy().into_owned();
		let relative = format!("{prefix}{name}");
		let path = entry.path();
		if path.is_dir() {
			walk(&path, &format!("{relative}/"), out)?;
		} else if path.extension().is_some_and(|e| e == LUA_EXTENSION) {
			out.push((relative, path));
		}
	}
	Ok(())
}

/// Sorts by the whole relative path, ASCII case-insensitively, ties broken bytewise (rule L2).
fn sort_in_load_order(files: &mut [(String, PathBuf)]) {
	files.sort_by(|a, b| load_order_key(&a.0).cmp(&load_order_key(&b.0)));
}

fn load_order_key(relative: &str) -> (String, &str) {
	(relative.to_ascii_lowercase(), relative)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sorted(names: &[&str]) -> Vec<String> {
		let mut files: Vec<(String, PathBuf)> =
			names.iter().map(|n| (n.to_string(), PathBuf::new())).collect();
		sort_in_load_order(&mut files);
		files.into_iter().map(|f| f.0).collect()
	}

	#[test]
	fn a_file_comes_before_the_folder_of_the_same_name() {
		assert_eq!(
			sorted(&["dm/inner.lua", "dmx.lua", "dm.lua"]),
			["dm.lua", "dm/inner.lua", "dmx.lua"]
		);
	}

	#[test]
	fn letter_case_is_ignored_and_the_whole_path_is_compared() {
		assert_eq!(
			sorted(&["b.lua", "A/z.lua", "a.lua", "10.lua", "9.lua", "_x.lua"]),
			["10.lua", "9.lua", "_x.lua", "a.lua", "A/z.lua", "b.lua"]
		);
	}
}
