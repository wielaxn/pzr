//! Runs the oracle cases of the body and skill rules (spec `spec/sim/body-skills.md`) directly on the Rust rules, with
//! no Lua, and compares every read with the recorded oracle result.
//!
//! The cases are committed (`tests/sim/cases/`); the oracle results are golden output under `.local/golden/` and are
//! never committed. Without them every test says so and passes, so a fresh checkout still builds and tests; with them,
//! each case must run and agree (spec scenario-format "Comparison").

mod golden;
mod names;
mod player;
mod report;
mod scenario;

use golden::{GoldenRuns, ResultLine};
use report::Group;
use scenario::{Read, Scenario};
use serde_json::Value;

/// One case file: its folder and name under `tests/sim/cases/`, and the golden run name `<folder>_<name>`.
fn run_case_file(folder: &str, name: &str) -> Group {
	let group_name = format!("{folder}/{name}");
	let cases = scenario::load_cases(folder, name);
	let run_name = format!("{folder}_{name}");
	let Some(results) = GoldenRuns::latest_results(&run_name) else {
		let reason = format!("no golden oracle run `{run_name}` under .local/golden/sim");
		eprintln!("{reason}: {name} not compared");
		return Group::skipped(&group_name, reason);
	};
	let professions = GoldenRuns::profession_boosts();
	let mut differences = Vec::new();
	for case in &cases {
		let oracle = results.get(case.id.as_str());
		if let Some(message) = compare_case(case, oracle, &professions) {
			differences.push(format!("{}: {message}", case.id));
		}
	}
	let group = Group {
		name: group_name,
		total: cases.len(),
		differences,
		skipped: None,
	};
	eprintln!(
		"{}: {} of {} cases agree",
		group.name,
		group.agreeing(),
		group.total
	);
	group
}

/// Reports the group when the harness asked for a report, otherwise fails the test on any difference.
fn finish(group: Group) {
	report::write_group_if_requested(&group);
	assert!(
		report::report_requested() || group.differences.is_empty(),
		"{} of {} cases differ:\n{}",
		group.differences.len(),
		group.total,
		group
			.differences
			.iter()
			.take(15)
			.cloned()
			.collect::<Vec<_>>()
			.join("\n")
	);
}

/// Runs one case and compares it with the oracle line; `None` when they agree.
fn compare_case(
	case: &Scenario,
	oracle: Option<&ResultLine>,
	professions: &golden::ProfessionTable,
) -> Option<String> {
	let Some(oracle) = oracle else {
		return Some("no oracle result".to_owned());
	};
	if !oracle.ok {
		return Some(format!("oracle error: {:?}", oracle.error));
	}
	let reads = match case.run(professions) {
		Ok(reads) => reads,
		Err(reason) => return Some(format!("cannot run: {reason}")),
	};
	if reads.len() != oracle.reads.len() {
		return Some(format!(
			"{} reads, oracle {}",
			reads.len(),
			oracle.reads.len()
		));
	}
	reads
		.iter()
		.zip(&oracle.reads)
		.enumerate()
		.find(|(index, (read, recorded))| !read_agrees(case, *index, **read, recorded))
		.map(|(index, (read, recorded))| format!("read {index}: oracle {recorded}, ours {read:?}"))
}

/// Numbers compare as 32-bit floats unless the case gives a tolerance (spec scenario-format "Reads").
fn read_agrees(case: &Scenario, index: usize, read: Read, recorded: &Value) -> bool {
	let Some(theirs) = recorded.as_f64() else {
		return false;
	};
	let ours = read.0;
	if let Some(relative) = case.relative_tolerance.get(&index) {
		return (ours - theirs).abs() <= relative * ours.abs().max(theirs.abs());
	}
	if case.tolerance > 0.0 {
		return (ours - theirs).abs() <= case.tolerance;
	}
	ours as f32 == theirs as f32
}

#[test]
fn body_rates() {
	finish(run_case_file("body", "rates"));
}

#[test]
fn body_moodles() {
	finish(run_case_file("body", "moodles"));
}

#[test]
fn skills_experience() {
	finish(run_case_file("skills", "xp"));
}

#[test]
fn skills_strength() {
	finish(run_case_file("skills", "strength"));
}
