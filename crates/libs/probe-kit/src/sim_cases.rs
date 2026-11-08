//! What the sim case runners share: the committed case lines, the recorded oracle results, the rule that decides
//! whether a read agrees, and the report file the parity harnesses (`sim_*_lua`, `sim_*_engine`) read.
//!
//! The case format is `spec/sim/scenario-format.md`. Golden results are never committed: they sit under
//! `.local/golden/sim/<folder>_<file>/<run>/out.jsonl`. When the environment variable `PZR_SIM_REPORT` names a folder,
//! each case file writes one JSON document there and the harness's compare script gives the verdict; without it the
//! test asserts on its own, as a plain `cargo test` expects.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::config::repo_root;
use crate::files::{read_json_lines, write_json_pretty};

/// The environment variable that names the report folder.
pub const REPORT_VARIABLE: &str = "PZR_SIM_REPORT";
/// How many difference lines each group keeps in the report.
const DIFFERENCES_KEPT: usize = 10;
/// How many difference lines a failing run prints.
const DIFFERENCES_PRINTED: usize = 15;
/// The format key of a result line.
const RESULT_FORMAT: &str = "pzr-sim-result/1";

/// The newest run folder under `dir` (run folders start with their date, so the last name is the newest).
pub fn newest_run(dir: &Path) -> Option<PathBuf> {
	let mut runs: Vec<PathBuf> = fs::read_dir(dir)
		.ok()?
		.filter_map(|entry| entry.ok().map(|e| e.path()))
		.filter(|path| path.is_dir() && is_run_folder(path))
		.collect();
	runs.sort();
	runs.pop()
}

/// Run folders are named `<date>T<time>Z-<id>`; other folders (`discarded`) are not runs.
fn is_run_folder(path: &Path) -> bool {
	let name = path
		.file_name()
		.and_then(|n| n.to_str())
		.unwrap_or_default();
	name.starts_with("20") && name.contains('T')
}

/// The result lines of the newest golden run of this name (`.local/golden/sim/<run name>`), by case id.
pub fn latest_results(run_name: &str) -> Option<HashMap<String, Value>> {
	let dir = repo_root().join(".local/golden/sim").join(run_name);
	let lines = read_json_lines(&newest_run(&dir)?.join("out.jsonl"))?;
	let results = lines
		.into_iter()
		.filter(|line| line["format"] == RESULT_FORMAT)
		.filter_map(|line| Some((line["id"].as_str()?.to_owned(), line)))
		.collect();
	Some(results)
}

/// The case lines of `tests/sim/cases/<folder>/<file>.jsonl`, in order, as the file has them (blank lines and `#`
/// comments left out).
///
/// Most case files are generated and not committed. When one is missing the panic names its path and the command that
/// makes it.
pub fn case_lines(folder: &str, file: &str) -> Vec<String> {
	let path = repo_root().join(format!("tests/sim/cases/{folder}/{file}.jsonl"));
	let text = fs::read_to_string(&path)
		.unwrap_or_else(|error| panic!("{}", unreadable_cases_message(&path, &error)));
	text.lines()
		.filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
		.map(str::to_owned)
		.collect()
}

/// The command that writes the generated case files and tables that are not committed.
pub const REGENERATE_COMMAND: &str = "python3 tools/regen_tables.py";

/// What a test says when it cannot read a case file: the path, the reason, and how to make the file.
fn unreadable_cases_message(path: &Path, error: &std::io::Error) -> String {
	format!(
		"cannot read the cases at {}: {error}. The case files are generated and not committed; make them with `{REGENERATE_COMMAND}`",
		path.display()
	)
}

/// How close a number read must be (spec scenario-format "Reads": 32-bit floats unless the case gives a tolerance).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tolerance {
	/// Equal as 32-bit floats.
	Float32,
	/// Within an absolute amount (`tol`).
	Absolute(f64),
	/// Within a share of the larger magnitude (`rtol` of this read).
	Relative(f64),
}

/// How the read at `index` of a case line is compared: the line's `rtol` for that read, else its `tol`, else 32-bit
/// floats.
pub fn tolerance_of_read(case: &Value, index: usize) -> Tolerance {
	if let Some(share) = case["rtol"][index.to_string()].as_f64() {
		return Tolerance::Relative(share);
	}
	match case["tol"].as_f64() {
		Some(limit) if limit > 0.0 => Tolerance::Absolute(limit),
		_ => Tolerance::Float32,
	}
}

/// Whether a value we read equals the oracle's: booleans, text and nil exactly, numbers by the tolerance.
pub fn reads_agree(ours: &Value, oracle: &Value, tolerance: Tolerance) -> bool {
	match (ours, oracle) {
		(Value::Null, Value::Null) => true,
		(Value::Bool(a), Value::Bool(b)) => a == b,
		(Value::String(a), Value::String(b)) => a == b,
		(Value::Number(a), Value::Number(b)) => match (a.as_f64(), b.as_f64()) {
			(Some(a), Some(b)) => numbers_agree(a, b, tolerance),
			_ => false,
		},
		_ => false,
	}
}

fn numbers_agree(ours: f64, theirs: f64, tolerance: Tolerance) -> bool {
	match tolerance {
		Tolerance::Float32 => ours as f32 == theirs as f32,
		Tolerance::Absolute(limit) => (ours - theirs).abs() <= limit,
		Tolerance::Relative(share) => (ours - theirs).abs() <= share * ours.abs().max(theirs.abs()),
	}
}

/// What happened to one case file.
pub struct Group {
	pub name: String,
	pub total: usize,
	pub differences: Vec<String>,
	/// Why the group was not compared (no golden run, no install), or `None` when it was.
	pub skipped: Option<String>,
}

impl Group {
	/// A group that was not compared, with the reason.
	pub fn skipped(name: &str, reason: String) -> Group {
		Group {
			name: name.to_owned(),
			total: 0,
			differences: Vec::new(),
			skipped: Some(reason),
		}
	}

	/// How many cases agreed with the oracle.
	pub fn agreeing(&self) -> usize {
		self.total - self.differences.len()
	}
}

/// True when the harness asked for a report and wants the verdict left to its compare script.
pub fn report_requested() -> bool {
	std::env::var_os(REPORT_VARIABLE).is_some()
}

/// Writes the group's report file if a report was asked for.
pub fn write_group_if_requested(harness: &str, group: &Group) {
	let Some(folder) = std::env::var_os(REPORT_VARIABLE) else {
		return;
	};
	let report = json!({
		"format": "pzr-sim-report/1",
		"harness": harness,
		"group": group.name,
		"total": group.total,
		"agree": group.agreeing(),
		"skipped": group.skipped,
		"differences": group.differences.iter().take(DIFFERENCES_KEPT).collect::<Vec<_>>(),
	});
	let path = PathBuf::from(folder).join(format!("{}.json", group.name.replace('/', "_")));
	write_json_pretty(&path, &report).unwrap_or_else(|e| panic!("cannot write the report: {e}"));
}

/// Reports the group when the harness asked for a report, otherwise fails the test on any difference.
pub fn finish(harness: &str, group: &Group) {
	eprintln!(
		"{}: {} of {} cases agree",
		group.name,
		group.agreeing(),
		group.total
	);
	for difference in group.differences.iter().take(DIFFERENCES_PRINTED) {
		eprintln!("DIFFERS {difference}");
	}
	write_group_if_requested(harness, group);
	assert!(
		report_requested() || group.differences.is_empty(),
		"{} of {} cases differ",
		group.differences.len(),
		group.total
	);
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_missing_case_file_says_where_it_is_and_how_to_make_it() {
		let path = Path::new("tests/sim/cases/body/example.jsonl");
		let error = std::io::Error::from(std::io::ErrorKind::NotFound);
		let message = unreadable_cases_message(path, &error);
		assert!(message.contains("tests/sim/cases/body/example.jsonl"));
		assert!(message.contains("python3 tools/regen_tables.py"));
	}
}
