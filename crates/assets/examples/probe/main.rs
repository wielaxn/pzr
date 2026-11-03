//! Engine-side harness probes of `pz-assets`: one binary, one module per probe.
//!
//! ```text
//! cargo run -p pz-assets --release --example assets_probe -- texturepacks [--install DIR] [--out FILE]
//! ```
//!
//! `texturepacks` writes one line per sub-texture of every pack in the install's `media/texturepacks`, compared by
//! `tools/parity/data_texturepacks/compare.py` (line format in that harness's README).

mod texturepacks;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("texturepacks") => texturepacks::run(&args[1..]),
        _ => Err("usage: probe texturepacks [--install DIR] [--out FILE]".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("probe: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The repository root (two levels above this crate's manifest).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The `oracle` path of the `[install]` table in `.local/config.toml` (simple `key = "value"` lines only).
fn oracle_install() -> Result<PathBuf, String> {
    let path = repo_root().join(".local/config.toml");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut in_install = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_install = line == "[install]";
        } else if let Some((key, value)) = line.split_once('=')
            && in_install
            && key.trim() == "oracle"
        {
            return Ok(PathBuf::from(value.trim().trim_matches('"')));
        }
    }
    Err(format!("{} has no [install] oracle", path.display()))
}
