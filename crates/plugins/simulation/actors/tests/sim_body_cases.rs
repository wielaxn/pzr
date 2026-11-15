//! The body, moodle, experience and strength cases (spec `spec/sim/body-skills.md`, 670 cases) run through the
//! engine: a real `World` with a character, the clock and the Characters phase's update, compared with the recorded
//! oracle results. The harness is `sim_body_engine`; the older `sim_body` runs the same files on the bare rules.

mod scenario;

use scenario::golden::profession_boosts;
use scenario::report::finish;
use scenario::{Inputs, run_case_file};

const HARNESS: &str = "sim_body_engine";

fn inputs() -> Inputs {
	Inputs {
		item_data: None,
		professions: profession_boosts(),
	}
}

fn run(
	folder: &str,
	file: &str,
) {
	let group = run_case_file(&inputs(), folder, file, &format!("{folder}/{file}"));
	finish(HARNESS, &group);
}

#[test]
fn body_rates() {
	run("body", "rates");
}

#[test]
fn body_moodles() {
	run("body", "moodles");
}

#[test]
fn skills_experience() {
	run("skills", "xp");
}

#[test]
fn skills_strength() {
	run("skills", "strength");
}

#[test]
fn skills_multiplier_entries() {
	run("skills", "mult");
}
