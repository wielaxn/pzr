//! The machine-readable result of a case run, for the parity harness `sim_items` (tools/parity/sim_items).
//!
//! When the environment variable `PZR_SIM_REPORT` names a file, the run writes one JSON document there with a count
//! per case file, whether or not cases differ, and the test then leaves the verdict to the harness's compare script.
//! Without the variable the test asserts on its own, as a plain `cargo test` expects.

use std::path::Path;

use pz_probe_kit::files::write_json_pretty;
use serde_json::json;

/// The environment variable that names the report file.
pub const REPORT_VARIABLE: &str = "PZR_SIM_REPORT";
/// How many difference lines each group keeps in the report.
const DIFFERENCES_KEPT: usize = 10;

/// What happened to one case file.
pub struct Group {
	pub name: String,
	pub total: usize,
	pub differences: Vec<String>,
	/// Why the group was not compared (no golden run), or `None` when it was.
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

/// Writes the report if one was asked for. `skipped_everything` is set when the install was missing.
pub fn write_if_requested(
	groups: &[Group],
	skipped_everything: Option<&str>,
) {
	let Some(path) = std::env::var_os(REPORT_VARIABLE) else {
		return;
	};
	let groups: Vec<_> = groups
		.iter()
		.map(|group| {
			json!({
				"group": group.name,
				"total": group.total,
				"agree": group.agreeing(),
				"skipped": group.skipped,
				"differences": group.differences.iter().take(DIFFERENCES_KEPT).collect::<Vec<_>>(),
			})
		})
		.collect();
	let report = json!({
		"format": "pzr-sim-report/1",
		"harness": "sim_items",
		"skipped": skipped_everything,
		"groups": groups,
	});
	write_json_pretty(Path::new(&path), &report)
		.unwrap_or_else(|e| panic!("cannot write the report: {e}"));
}
