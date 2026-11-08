//! The machine-readable result of a case run, for the parity harnesses `sim_body_engine` and `sim_items_engine`
//! (tools/parity/sim_body_engine, tools/parity/sim_items_engine).
//!
//! When the environment variable `PZR_SIM_REPORT` names a folder, each case file writes one JSON document there with
//! its counts, whether or not cases differ, and the test then leaves the verdict to the harness's compare script.
//! Without the variable the tests assert on their own, as a plain `cargo test` expects.

use std::fs;
use std::path::PathBuf;

use pz_probe_kit::files::write_json_pretty;
use serde_json::json;

/// The environment variable that names the report folder.
pub const REPORT_VARIABLE: &str = "PZR_SIM_REPORT";
/// How many difference lines each group keeps in the report.
const DIFFERENCES_KEPT: usize = 10;

/// What happened to one case file.
pub struct Group {
	pub name: String,
	pub total: usize,
	pub differences: Vec<String>,
	/// Why the group was not compared (no golden run, no install), or `None` when it was.
	pub skipped: Option<String>,
}

impl Group {
	pub fn skipped(
		name: &str,
		reason: String,
	) -> Group {
		Group {
			name: name.to_owned(),
			total: 0,
			differences: Vec::new(),
			skipped: Some(reason),
		}
	}

	pub fn agreeing(&self) -> usize {
		self.total - self.differences.len()
	}
}

/// True when the harness asked for a report and wants the verdict left to its compare script.
pub fn report_requested() -> bool {
	std::env::var_os(REPORT_VARIABLE).is_some()
}

/// Writes the group's report file if a report was asked for.
pub fn write_group_if_requested(
	harness: &str,
	group: &Group,
) {
	let Some(folder) = std::env::var_os(REPORT_VARIABLE) else {
		return;
	};
	let folder = PathBuf::from(folder);
	fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("cannot create {folder:?}: {e}"));
	let report = json!({
		"format": "pzr-sim-report/1",
		"harness": harness,
		"group": group.name,
		"total": group.total,
		"agree": group.agreeing(),
		"skipped": group.skipped,
		"differences": group.differences.iter().take(DIFFERENCES_KEPT).collect::<Vec<_>>(),
	});
	let path = folder.join(format!("{}.json", group.name.replace('/', "_")));
	write_json_pretty(&path, &report).unwrap_or_else(|e| panic!("cannot write the report: {e}"));
}

/// Reports the group when the harness asked for a report, otherwise fails the test on any difference.
pub fn finish(
	harness: &str,
	group: &Group,
) {
	eprintln!("{}: {} of {} cases agree", group.name, group.agreeing(), group.total);
	for difference in group.differences.iter().take(15) {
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
