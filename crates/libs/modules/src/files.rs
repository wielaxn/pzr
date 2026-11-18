//! The files of one module folder, as relative paths: what the validator matches the manifest's patterns against.

use std::path::Path;

/// The extension of a Lua file (any letter case).
const LUA_EXTENSION: &str = "lua";

/// The files below a module folder, as paths relative to it with `/` as the separator. Only files; a folder is not listed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModuleFiles {
	paths: Vec<String>,
}

impl ModuleFiles {
	/// A listing from paths (tests, and callers that already have a listing).
	pub fn from_paths<I, S>(paths: I) -> ModuleFiles
	where
		I: IntoIterator<Item = S>,
		S: Into<String>,
	{
		let mut paths: Vec<String> = paths.into_iter().map(Into::into).collect();
		paths.sort();
		paths.dedup();
		ModuleFiles { paths }
	}

	/// Lists a folder from the disk, recursively. A folder that cannot be read lists nothing; a link to a folder is not followed.
	pub fn scan(folder: &Path) -> ModuleFiles {
		let mut paths = Vec::new();
		scan_into(folder, "", &mut paths);
		ModuleFiles::from_paths(paths)
	}

	/// Every file, sorted by path.
	pub fn paths(&self) -> &[String] {
		&self.paths
	}

	/// Every `.lua` file.
	pub fn lua_paths(&self) -> impl Iterator<Item = &str> {
		self.paths
			.iter()
			.map(String::as_str)
			.filter(|path| is_lua(path))
	}

	/// True when some file sits below the folder `prefix` (relative, no trailing `/`).
	pub fn has_folder(&self, prefix: &str) -> bool {
		let wanted = format!("{}/", prefix.to_ascii_lowercase());
		self.paths
			.iter()
			.any(|path| path.to_ascii_lowercase().starts_with(&wanted))
	}

	/// True when the file exists (ignoring letter case).
	pub fn contains(&self, path: &str) -> bool {
		self.paths.iter().any(|p| p.eq_ignore_ascii_case(path))
	}
}

/// True for a path that ends in `.lua` in any letter case.
pub fn is_lua(path: &str) -> bool {
	Path::new(path)
		.extension()
		.is_some_and(|extension| extension.eq_ignore_ascii_case(LUA_EXTENSION))
}

fn scan_into(folder: &Path, prefix: &str, found: &mut Vec<String>) {
	let Ok(entries) = std::fs::read_dir(folder) else {
		return;
	};
	for entry in entries.flatten() {
		let name = entry.file_name().to_string_lossy().into_owned();
		let relative = if prefix.is_empty() {
			name
		} else {
			format!("{prefix}/{name}")
		};
		let Ok(kind) = entry.file_type() else {
			continue;
		};
		if kind.is_dir() {
			scan_into(&entry.path(), &relative, found);
		} else if kind.is_file() || (kind.is_symlink() && entry.path().is_file()) {
			found.push(relative);
		}
	}
}
