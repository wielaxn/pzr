//! Where the repository is on this machine and which game install the harnesses read: the repository root and the
//! `[install]` table of `.local/config.toml`, and the stock cache folder (`[paths] cache_dir`, `PZR_CACHE_DIR`).
//!
//! The probes, the client and the offscreen renderer all start from these two lookups. The config file is read
//! as the simple `key = "value"` lines it holds, so no TOML library is needed here.

use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = ".local/config.toml";
const INSTALL_TABLE: &str = "install";
const ORACLE_KEY: &str = "oracle";
const PATHS_TABLE: &str = "paths";
const CACHE_DIR_KEY: &str = "cache_dir";

/// The repository root (three levels above this crate's manifest). A program built inside the repository finds the
/// committed scene folders, the research lock and `.local/` from here.
pub fn repo_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The `oracle` path of the `[install]` table in `.local/config.toml`: the stock game install the harnesses read.
///
/// The error says what is missing and ends without a hint; a caller with a flag for the install adds it.
pub fn oracle_install() -> Result<PathBuf, String> {
	let path = repo_root().join(CONFIG_FILE);
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	install_from_config(&text)
		.ok_or_else(|| format!("{} has no [install] oracle = \"...\"", path.display()))
}

/// The environment variable that names the stock cache folder for one run; it wins over the config file.
pub const CACHE_DIR_VARIABLE: &str = "PZR_CACHE_DIR";

/// The stock game's cache folder this machine uses for its runs: `PZR_CACHE_DIR`, else `cache_dir` of the `[paths]` table in
/// `.local/config.toml`. A relative path is taken from the repository root. There is no default: with neither set the answer is `None`
/// and the program runs on the stock's defaults, and the real `~/Zomboid` is never picked by itself. A program's own `--cache-dir`
/// flag wins over both (the caller asks this only when its flag is absent).
pub fn cache_dir() -> Option<PathBuf> {
	let variable = std::env::var(CACHE_DIR_VARIABLE).ok();
	let config = std::fs::read_to_string(repo_root().join(CONFIG_FILE)).ok();
	cache_dir_from(variable.as_deref(), config.as_deref(), &repo_root())
}

/// The cache folder the variable's text and the config file's text name, the variable first; an empty text names nothing.
pub fn cache_dir_from(
	variable: Option<&str>,
	config_text: Option<&str>,
	root: &Path,
) -> Option<PathBuf> {
	let named = variable
		.map(str::trim)
		.filter(|text| !text.is_empty())
		.map(str::to_owned)
		.or_else(|| config_text.and_then(|text| table_value(text, PATHS_TABLE, CACHE_DIR_KEY)))
		.filter(|text| !text.is_empty())?;
	let path = PathBuf::from(named);
	Some(if path.is_absolute() {
		path
	} else {
		root.join(path)
	})
}

fn install_from_config(text: &str) -> Option<PathBuf> {
	table_value(text, INSTALL_TABLE, ORACLE_KEY).map(PathBuf::from)
}

fn table_value(text: &str, table: &str, key: &str) -> Option<String> {
	let mut in_table = false;
	for line in text.lines().map(str::trim) {
		if line.starts_with('[') {
			in_table = line == format!("[{table}]");
			continue;
		}
		let Some((name, value)) = line.split_once('=') else {
			continue;
		};
		if in_table && name.trim() == key {
			return Some(value.trim().trim_matches('"').to_owned());
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_install_is_the_oracle_line_of_the_install_table() {
		let text =
			"# paths\n[scratch]\noracle = \"no\"\n\n[install]\nreal = \"/a\"\noracle = \"/b/c\"\n";
		assert_eq!(install_from_config(text), Some(PathBuf::from("/b/c")));
		assert_eq!(install_from_config("[install]\nreal = \"/a\"\n"), None);
	}

	#[test]
	fn the_cache_folder_is_the_variable_then_the_paths_table_and_never_a_default() {
		let root = Path::new("/repo");
		let config = "[install]\ncache_dir = \"/no\"\n[paths]\ncache_dir = \"/cfg/cache\"\n";
		assert_eq!(
			cache_dir_from(Some("/env/cache"), Some(config), root),
			Some("/env/cache".into())
		);
		assert_eq!(
			cache_dir_from(None, Some(config), root),
			Some("/cfg/cache".into())
		);
		assert_eq!(
			cache_dir_from(Some("  "), Some(config), root),
			Some("/cfg/cache".into())
		);
		assert_eq!(
			cache_dir_from(None, Some("[install]\noracle = \"/b\"\n"), root),
			None
		);
		assert_eq!(cache_dir_from(None, None, root), None);
		assert_eq!(
			cache_dir_from(None, Some("[paths]\ncache_dir = \"\"\n"), root),
			None
		);
	}

	#[test]
	fn a_relative_cache_folder_is_taken_from_the_repository_root() {
		let root = Path::new("/repo");
		let config = "[paths]\ncache_dir = \".local/scratch/cache\"\n";
		assert_eq!(
			cache_dir_from(None, Some(config), root),
			Some(PathBuf::from("/repo/.local/scratch/cache"))
		);
	}

	#[test]
	fn the_repository_root_holds_the_engine_workspace_and_the_research_lock() {
		assert!(repo_root().join("crates/Cargo.toml").is_file());
		assert!(repo_root().join("research-lock.json").is_file());
	}
}
