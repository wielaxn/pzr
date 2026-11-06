//! The body, moodle, experience and strength cases (spec `spec/sim/body-skills.md`, 670 cases) run through the Lua
//! API: the stock runner Lua on the engine, compared with the recorded oracle results. Harness: `sim_body_lua`.

mod sim_lua;

use pz_probe_kit::sim_cases::finish;
use sim_lua::{Inputs, run_case_file, run_case_file_over};

const HARNESS: &str = "sim_body_lua";

fn run(folder: &str, file: &str) {
	let group = run_case_file(
		&Inputs::without_items(),
		folder,
		file,
		&format!("{folder}/{file}"),
	);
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

/// The same cases with the classes alone, no surface list: the sim API works with and without it.
#[test]
fn body_rates_without_the_surface_list() {
	let group = run_case_file_over(
		&Inputs::without_items(),
		&Default::default(),
		"body",
		"rates",
		"body/rates",
	);
	eprintln!(
		"without the surface list: {} of {} agree",
		group.agreeing(),
		group.total
	);
	assert!(
		group.skipped.is_some() || group.differences.is_empty(),
		"{:?}",
		&group.differences[..group.differences.len().min(5)]
	);
}
