//! Where the repository is on this machine and which game install the harnesses read: the repository root and the
//! `[install]` table of `.local/config.toml`.
//!
//! The probes, the client and the offscreen renderer all start from these two lookups. The config file is read
//! as the simple `key = "value"` lines it holds, so no TOML library is needed here.

use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = ".local/config.toml";
const INSTALL_TABLE: &str = "install";
const ORACLE_KEY: &str = "oracle";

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
	fn the_repository_root_holds_the_engine_workspace_and_the_research_lock() {
		assert!(repo_root().join("crates/Cargo.toml").is_file());
		assert!(repo_root().join("research-lock.json").is_file());
	}
}
