//! Repository tasks. Run through the cargo alias: `cargo xtask <task>`.

mod allowed;
mod deps;
mod layout;
mod silence;
mod tree;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The folder of the Cargo workspace of the engine, relative to the repository root.
const WORKSPACE_DIR: &str = "crates";

const USAGE: &str = "usage: cargo xtask <check-deps|check-tree|check-silence>
  check-deps reads the workspace crates/; check-tree (also: the package count in AGENTS.md) and check-silence scan the whole repository.";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let words: Vec<&str> = args.iter().map(String::as_str).collect();
	let result = match words.as_slice() {
		["check-deps"] => check_deps(),
		["check-tree"] => check_tree(),
		["check-silence"] => check_silence(),
		_ => {
			eprintln!("{USAGE}");
			return ExitCode::from(2);
		}
	};
	match result {
		Ok(violations) if violations.is_empty() => {
			println!("ok");
			ExitCode::SUCCESS
		}
		Ok(violations) => {
			for v in &violations {
				eprintln!("error: {v}");
			}
			eprintln!("{} violation(s)", violations.len());
			ExitCode::FAILURE
		}
		Err(e) => {
			eprintln!("error: {e}");
			ExitCode::FAILURE
		}
	}
}

fn repo_root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("xtask sits one level below the repo root")
		.to_owned()
}

fn run(cmd: &mut Command) -> Result<Vec<u8>, String> {
	let out = cmd
		.output()
		.map_err(|e| format!("cannot run {cmd:?}: {e}"))?;
	if !out.status.success() {
		return Err(format!(
			"{cmd:?} failed: {}",
			String::from_utf8_lossy(&out.stderr)
		));
	}
	Ok(out.stdout)
}

fn check_deps() -> Result<Vec<String>, String> {
	let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
	let json = run(Command::new(cargo)
		.args([
			"metadata",
			"--format-version",
			"1",
			"--no-deps",
			"--offline",
		])
		.current_dir(repo_root().join(WORKSPACE_DIR)))?;
	let json = String::from_utf8_lossy(&json);
	Ok(deps::check(&deps::parse_metadata(&json)?, allowed::ALLOWED))
}

fn check_tree() -> Result<Vec<String>, String> {
	let root = repo_root();
	let listing = run(Command::new("git")
		.args([
			"ls-files",
			"--cached",
			"--others",
			"--exclude-standard",
			"-z",
		])
		.current_dir(&root))?;
	let mut violations = check_package_count(&root)?;
	for path in listing.split(|&b| b == 0).filter(|p| !p.is_empty()) {
		let path = String::from_utf8_lossy(path);
		let full = root.join(&*path);
		// A path the git index still lists but that is no longer on disk (a moved file before the owner commits) is not in the tree.
		let Ok(meta) = std::fs::symlink_metadata(&full) else {
			continue;
		};
		if let Some(why) = tree::check_path(&path) {
			violations.push(format!("{path}: {why}"));
		}
		let is_engine_lua = tree::is_engine_lua_path(&path);
		if is_engine_lua && !meta.is_file() {
			violations.push(format!("{path}: engine script is not a regular file"));
			continue;
		}
		if !meta.is_file() || (meta.len() > tree::MAX_SCAN_BYTES && !is_engine_lua) {
			continue;
		}
		let bytes = std::fs::read(&full).map_err(|e| format!("cannot read {path}: {e}"))?;
		if is_engine_lua && let Some(why) = tree::check_engine_script(&bytes) {
			violations.push(format!("{path}: {why}"));
		}
		if let Some(why) = tree::check_content(&bytes) {
			violations.push(format!("{path}: {why}"));
		}
	}
	Ok(violations)
}

/// The package count in `AGENTS.md` equals the members of the engine workspace.
fn check_package_count(root: &Path) -> Result<Vec<String>, String> {
	let manifest = std::fs::read_to_string(root.join(WORKSPACE_DIR).join("Cargo.toml"))
		.map_err(|e| format!("cannot read the workspace manifest: {e}"))?;
	let agents = std::fs::read_to_string(root.join("AGENTS.md"))
		.map_err(|e| format!("cannot read AGENTS.md: {e}"))?;
	Ok(layout::check(&manifest, &agents))
}

/// Every launcher under `tools/` that starts a client carries the silencing for it (docs/design/audio.md, task A12).
fn check_silence() -> Result<Vec<String>, String> {
	let root = repo_root();
	let listing = run(Command::new("git")
		.args([
			"ls-files",
			"--cached",
			"--others",
			"--exclude-standard",
			"tools",
			"-z",
		])
		.current_dir(&root))?;
	let mut violations = Vec::new();
	for path in listing.split(|&b| b == 0).filter(|p| !p.is_empty()) {
		let path = String::from_utf8_lossy(path);
		if !silence::is_launcher_candidate(&path) {
			continue;
		}
		let Ok(text) = std::fs::read_to_string(root.join(&*path)) else {
			continue;
		};
		violations.extend(silence::check_launcher(&path, &text));
		violations.extend(silence::check_stream_watch(&path, &text));
	}
	Ok(violations)
}
