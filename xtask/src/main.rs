//! Repository tasks. Run through the cargo alias: `cargo xtask <task>`.

mod allowed;
mod cli_flags;
mod deps;
mod layout;
mod silence;
mod tree;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// The folder of the Cargo workspace of the engine, relative to the repository root.
const WORKSPACE_DIR: &str = "crates";

const USAGE: &str = "usage: cargo xtask <check-deps|check-tree|check-silence|check-cli|bundle [OUT_DIR]>
  check-deps reads the workspace crates/; check-tree (also: the package count in AGENTS.md) and check-silence scan the whole repository;
  bundle runs the release gate over every shipped module folder (`<crate>/lua/modules/<namespace>`: a refused module or any warning fails) and writes
  OUT_DIR/pzr/modules/... and OUT_DIR/pzr/settings/release-files.sha256 (default OUT_DIR: target/bundle); it builds `pz-modules`' bundle example.
  check-cli compares the commands and options the client's and the server's `pzr --help` and command helps list with spec/ui/command-line-ours.tsv (builds both programs) and fails on callers that still pass a replaced spelling.";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let words: Vec<&str> = args.iter().map(String::as_str).collect();
	let result = match words.as_slice() {
		["check-deps"] => check_deps(),
		["check-tree"] => check_tree(),
		["check-silence"] => check_silence(),
		["check-cli"] => check_cli(),
		["bundle"] => bundle(DEFAULT_BUNDLE_DIR),
		["bundle", out] => bundle(out),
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

/// Where `bundle` writes by default, relative to the repository root.
const DEFAULT_BUNDLE_DIR: &str = "target/bundle";

/// The module part of the release bundle: the gate over every shipped module folder, then the staged files and their hash list. The work is the
/// `bundle_modules` example of `pz-modules`, so this package needs no dependency on the engine's crates.
fn bundle(out: &str) -> Result<Vec<String>, String> {
	let root = repo_root();
	let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
	let out = root.join(out);
	let status = Command::new(cargo)
		.args(["run", "--offline", "--quiet", "-p", "pz-modules", "--example", "bundle_modules", "--"])
		.arg("--search")
		.arg(root.join(WORKSPACE_DIR))
		.arg("--out")
		.arg(&out)
		.current_dir(root.join(WORKSPACE_DIR))
		.status()
		.map_err(|e| format!("cannot run cargo: {e}"))?;
	if status.success() {
		Ok(Vec::new())
	} else {
		Ok(vec!["the release gate over the shipped modules failed (the errors are above)".to_owned()])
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

/// The programs whose commands the table lists: the table's `program` cell and the package that builds it.
const CLI_PROGRAMS: &[(&str, &str)] = &[("client", "pz-client"), ("server", "pz-server")];
/// The word that starts our commands on both programs' command lines.
const HOLDER_WORD: &str = "pzr";
/// The folders and files the old-spelling scan reads. The plans that tell the history of the change (`docs/plans/roadmap.md`, `cli.md`,
/// `agent-queue.md`), the spec (the spec writer's), this task's own tests and the tests that start the real binaries with an old spelling to
/// see it refused (`crates/apps/*/tests/command_line.rs`) are left out.
const SCANNED: &[&str] = &["tools", "tests", "crates", "docs", ".claude", "AGENTS.md", "CLAUDE.md"];
const NOT_SCANNED: &[&str] = &[
	"docs/plans/roadmap.md",
	"docs/plans/cli.md",
	"docs/plans/agent-queue.md",
	"docs/references/",
	"crates/apps/client/tests/command_line.rs",
	"crates/apps/server/tests/command_line.rs",
	"xtask/",
	"crates/target/",
];
/// The text files the scan reads.
const SCANNED_EXTENSIONS: &[&str] = &["rs", "py", "sh", "md", "toml", "tsv", "json", "txt"];

/// The commands and options each program's helps list and the table's rows are the same set (spec CL54), and no caller of the repository
/// still passes a spelling the table says was replaced (plan `docs/plans/cli.md`, rule 7).
fn check_cli() -> Result<Vec<String>, String> {
	let root = repo_root();
	let table = std::fs::read_to_string(root.join("spec/ui/command-line-ours.tsv"))
		.map_err(|e| format!("cannot read spec/ui/command-line-ours.tsv: {e}"))?;
	let rows = cli_flags::rows(&table);
	let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
	let mut violations = Vec::new();
	let mut everything = Vec::new();
	for (program, package) in CLI_PROGRAMS {
		let mut help_of = |path: &[String]| {
			let words: Vec<&str> = [HOLDER_WORD].into_iter().chain(path.iter().map(String::as_str)).chain(["--help"]).collect();
			let help = run(Command::new(&cargo)
				.args(["run", "--offline", "--quiet", "-p", package, "--"])
				.args(words)
				.current_dir(root.join(WORKSPACE_DIR)))?;
			Ok(String::from_utf8_lossy(&help).into_owned())
		};
		let accepted = cli_flags::explore(&mut help_of)?;
		violations.extend(cli_flags::check_program(program, &accepted, &rows));
		everything.push(accepted);
	}
	let spellings = cli_flags::old_spellings(&rows, &everything);
	violations.extend(stale_callers(&root, &spellings)?);
	Ok(violations)
}

/// The lines of the repository's callers, tools, tests and docs that still hold an old spelling.
fn stale_callers(root: &Path, spellings: &cli_flags::OldSpellings) -> Result<Vec<String>, String> {
	let listing = run(Command::new("git")
		.args(["ls-files", "--cached", "--others", "--exclude-standard", "-z", "--"])
		.args(SCANNED)
		.current_dir(root))?;
	let mut stale = Vec::new();
	for path in listing.split(|&b| b == 0).filter(|p| !p.is_empty()) {
		let path = String::from_utf8_lossy(path);
		let scanned = SCANNED_EXTENSIONS.iter().any(|extension| path.ends_with(&format!(".{extension}")))
			&& !NOT_SCANNED.iter().any(|skipped| path.starts_with(skipped) || *skipped == path);
		let Ok(text) = std::fs::read_to_string(root.join(&*path)) else {
			continue;
		};
		if scanned {
			stale.extend(cli_flags::stale_lines(&path, &text, spellings));
		}
	}
	Ok(stale)
}
