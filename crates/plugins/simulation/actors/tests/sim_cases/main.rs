//! Runs the oracle cases of the body and skill rules (spec `spec/sim/body-skills.md`) directly on the Rust rules, with
//! no Lua, and compares every read with the recorded oracle result.
//!
//! The cases are committed (`tests/sim/cases/`); the oracle results are golden output under `.local/golden/` and are
//! never committed. Without them every test says so and passes, so a fresh checkout still builds and tests; with them,
//! each case must run and agree (spec scenario-format "Comparison").

mod golden;
mod injury_calls;
mod names;
mod player;
mod probe_rows;
mod report;
mod scenario;

use golden::{GoldenRuns, ResultLine};
use report::Group;
use scenario::{Read, Scenario};
use serde_json::Value;

/// One case file: its folder and name under `tests/sim/cases/`, and the golden run name `<folder>_<name>`.
fn run_case_file(
	folder: &str,
	name: &str,
) -> Group {
	run_case_file_against(folder, name, &format!("{folder}_{name}"), &[])
}

/// The same, against the golden run of this name.
fn run_case_file_against(
	folder: &str,
	name: &str,
	run_name: &str,
	set_aside: &[(&str, &str)],
) -> Group {
	let group_name = format!("{folder}/{name}");
	let cases = scenario::load_cases(folder, name);
	let Some(results) = GoldenRuns::latest_results(run_name) else {
		let reason = format!("no golden oracle run `{run_name}` under .local/golden/sim");
		eprintln!("{reason}: {name} not compared");
		return Group::skipped(&group_name, reason);
	};
	let professions = GoldenRuns::profession_boosts();
	let mut differences = Vec::new();
	let mut set_aside_here = Vec::new();
	for case in &cases {
		if let Some((_, reason)) = set_aside.iter().find(|(id, _)| *id == case.id) {
			set_aside_here.push(format!("{}: {reason}", case.id));
			continue;
		}
		let oracle = results.get(case.id.as_str());
		if let Some(message) = compare_case(case, oracle, &professions) {
			differences.push(format!("{}: {message}", case.id));
		}
	}
	let group = Group {
		name: group_name,
		total: cases.len() - set_aside_here.len(),
		differences,
		set_aside: set_aside_here,
		skipped: None,
	};
	eprintln!(
		"{}: {} of {} cases agree ({} set aside: {})",
		group.name,
		group.agreeing(),
		group.total,
		group.set_aside.len(),
		group.set_aside.join("; ")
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
		group.differences.iter().take(15).cloned().collect::<Vec<_>>().join("\n")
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
		return Some(format!("{} reads, oracle {}", reads.len(), oracle.reads.len()));
	}
	reads
		.iter()
		.zip(&oracle.reads)
		.enumerate()
		.find(|(index, (read, recorded))| !read_agrees(case, *index, **read, recorded))
		.map(|(index, (read, recorded))| format!("read {index}: oracle {recorded}, ours {read:?}"))
}

/// Numbers compare as 32-bit floats unless the case gives a tolerance (spec scenario-format "Reads").
fn read_agrees(
	case: &Scenario,
	index: usize,
	read: Read,
	recorded: &Value,
) -> bool {
	let Some(theirs) = recorded.as_f64().or_else(|| recorded.as_bool().map(|flag| f64::from(u8::from(flag)))) else {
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

/// The stock server run that answered the 537 injury cases (spec injury-medicine "Harness").
const INJURY_GOLDEN_RUN: &str = "inj_cases4";

/// injury-medicine "Counts", note (1): the stock met a random infection onset inside this case (chance 2.4 percent), which no run of ours
/// repeats; the bandage's life reads 0.06 less there. The Python model sets it aside in the same way.
const INJURY_SET_ASIDE: [(&str, &str); 1] =
	[("injury.bandlife.cut.b5", "the stock run met a random wound infection onset inside the case (injury-medicine D14)")];

// ledger: sim.injury.parts.001, sim.injury.update.001, sim.injury.regen.001, sim.injury.moodles.001, sim.injury.bandagelife.001, sim.injury.woundinfection.001, sim.injury.bleeding.001 the 537 injury cases against the stock run
#[test]
fn injury_cases() {
	finish(run_case_file_against("injury", "all", INJURY_GOLDEN_RUN, &INJURY_SET_ASIDE));
}

/// Runs one probe-row check: the rows must exist in the golden runs (otherwise it says so and passes) and every row must agree.
fn finish_rows(
	name: &str,
	(checked, wrong): (usize, Vec<String>),
	expected_at_least: usize,
) {
	eprintln!("{name}: {} of {checked} rows agree", checked - wrong.len());
	if checked == 0 {
		eprintln!("no golden probe rows for {name}: not compared");
		return;
	}
	assert!(checked >= expected_at_least, "{name}: only {checked} rows found, expected {expected_at_least}");
	assert!(wrong.is_empty(), "{name}: {} of {checked} rows differ:\n{}", wrong.len(), wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}

// ledger: sim.injury.update.001
#[test]
fn probe_rows_neck_and_other_parts_with_bleeding_times() {
	finish_rows("neck rows", probe_rows::neck_rows(), 96);
}

// ledger: sim.injury.bleeding.001
#[test]
fn probe_rows_two_bleeding_wounds() {
	finish_rows("two-wound rows", probe_rows::two_rows(), 24);
}

// ledger: sim.injury.bleeding.001
#[test]
fn probe_rows_bleeding_beside_wounds() {
	finish_rows("bleeding rows", probe_rows::bleed_rows(), 72);
}

// ledger: sim.injury.regen.001
#[test]
fn probe_rows_regeneration_beside_wounds() {
	finish_rows("regeneration rows", probe_rows::regeneration_rows(), 50);
}
