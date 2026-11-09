//! The combat configuration and critical chance cases (spec `spec/sim/movement-combat.md`: C1, C3, F3; 130 of the 179
//! combat cases) run through the Lua API: the stock runner Lua on the engine, compared with the recorded oracle
//! results. Harness: `sim_combat_lua`. The jam cases are statistical (4,000 draws each, checked at 5 sigma) and are
//! not run through Lua yet.
//!
//! Needs the install's item scripts (the weapons); without them every group is skipped and the harness reports BLOCKED.

mod sim_lua;

use pz_probe_kit::sim_cases::{Group, finish};
use sim_lua::{Inputs, run_case_file};

const HARNESS: &str = "sim_combat_lua";

fn run_file(file: &str) {
	let name = format!("combat/{file}");
	let group = match Inputs::with_items() {
		Ok(inputs) => run_case_file(&inputs, "combat", file, &name),
		Err(reason) => {
			let reason = format!("the install's scripts are not available ({reason})");
			eprintln!("skipped {name}: {reason}");
			Group::skipped(&name, reason)
		}
	};
	finish(HARNESS, &group);
}

#[test]
fn combat_config() {
	run_file("config");
}

#[test]
fn combat_crit() {
	run_file("crit");
}
