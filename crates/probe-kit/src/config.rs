//! Local paths for probes: the repository root and the oracle install named in `.local/config.toml`.

use std::path::{Path, PathBuf};

/// The repository root (two levels above this crate's manifest).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `oracle` path of the `[install]` table in `.local/config.toml`. Reads only the simple
/// `key = "value"` lines that file uses, so no TOML library is needed.
pub fn oracle_install() -> Result<PathBuf, String> {
    let path = repo_root().join(".local/config.toml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    table_value(&text, "install", "oracle")
        .map(PathBuf::from)
        .ok_or_else(|| format!("{} has no [install] oracle = \"...\"", path.display()))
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
