//! Repository tasks. Run through the cargo alias: `cargo xtask <task>`.

mod allowed;
mod allowed_new;
mod deps;
mod shared;
mod silence;
mod tree;
mod trees;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use trees::Tree;

const USAGE: &str = "usage: cargo xtask [--tree old|new] <check-deps|check-tree|check-silence|check-shared [--refresh]>
  --tree picks the source tree (old = crates/, new = crates1/; default old or $PZR_TREE); check-tree, check-silence and
  check-shared scan the whole repository, so the flag does not change them";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let env_tree = std::env::var(trees::TREE_ENV).ok();
	let (tree, words) = match trees::split_args(&args, env_tree.as_deref()) {
		Ok(parsed) => parsed,
		Err(e) => {
			eprintln!("error: {e}\n{USAGE}");
			return ExitCode::from(2);
		}
	};
	let result = match words
		.iter()
		.map(String::as_str)
		.collect::<Vec<_>>()
		.as_slice()
	{
		["check-deps"] => check_deps(tree),
		["check-tree"] => check_tree(),
		["check-silence"] => check_silence(),
		["check-shared"] => check_shared(false),
		["check-shared", "--refresh"] => check_shared(true),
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

fn check_deps(tree: Tree) -> Result<Vec<String>, String> {
	let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
	let json = run(Command::new(cargo)
		.args([
			"metadata",
			"--format-version",
			"1",
			"--no-deps",
			"--offline",
		])
		.current_dir(repo_root().join(tree.workspace_dir())))?;
	let json = String::from_utf8_lossy(&json);
	match tree {
		Tree::Old => Ok(deps::check(
			&deps::parse_metadata(&json, deps::Edges::Members)?,
			allowed::ALLOWED,
		)),
		Tree::New => Ok(deps::check(
			&deps::parse_metadata(&json, deps::Edges::MembersAndPathDependencies)?,
			allowed_new::ALLOWED,
		)),
	}
}

/// The path of the table of files taken over from the old tree, relative to the repository root.
const TAKEN_OVER_FILE: &str = "crates1/TAKEN_OVER.tsv";

/// The git blob ids of the files as they are in the working tree (`git hash-object`), keyed by path; a missing file is left out.
fn blob_ids(root: &Path, paths: &[&str]) -> Result<BTreeMap<String, String>, String> {
	let existing: Vec<&str> = paths
		.iter()
		.copied()
		.filter(|p| root.join(p).is_file())
		.collect();
	if existing.is_empty() {
		return Ok(BTreeMap::new());
	}
	let out = run(Command::new("git")
		.args(["hash-object", "--"])
		.args(&existing)
		.current_dir(root))?;
	let ids = String::from_utf8_lossy(&out);
	Ok(existing
		.iter()
		.map(|p| p.to_string())
		.zip(ids.lines().map(str::to_owned))
		.collect())
}

/// The sync guard: every file listed in `crates1/TAKEN_OVER.tsv` is still as the row says (docs/design/ecs.md 12.3a).
/// With `refresh`, rows whose copy equals the old file again get the new blob id written first.
fn check_shared(refresh: bool) -> Result<Vec<String>, String> {
	let root = repo_root();
	let file = root.join(TAKEN_OVER_FILE);
	let text = std::fs::read_to_string(&file)
		.map_err(|e| format!("cannot read {TAKEN_OVER_FILE}: {e}"))?;
	let mut rows = shared::parse(&text)?;
	let paths: Vec<&str> = rows
		.iter()
		.flat_map(|r| [r.old_path.as_str(), r.new_path.as_str()])
		.collect();
	let blobs = blob_ids(&root, &paths)?;
	if refresh {
		rows = shared::refreshed(&rows, &blobs);
		std::fs::write(&file, shared::render(&text, &rows))
			.map_err(|e| format!("cannot write {TAKEN_OVER_FILE}: {e}"))?;
	}
	Ok(shared::check(&rows, &blobs))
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
	let mut violations = Vec::new();
	for path in listing.split(|&b| b == 0).filter(|p| !p.is_empty()) {
		let path = String::from_utf8_lossy(path);
		if let Some(why) = tree::check_path(&path) {
			violations.push(format!("{path}: {why}"));
		}
		let full = root.join(&*path);
		let Ok(meta) = std::fs::symlink_metadata(&full) else {
			continue;
		};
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
