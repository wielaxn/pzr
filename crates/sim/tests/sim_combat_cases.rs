//! The combat cases (spec `spec/sim/movement-combat.md`: configuration C1, critical chance C3 and F3, jam chance F1;
//! 179 cases) run through the engine. The harness is `sim_combat_engine`. The jam cases are statistical: 4,000 draws
//! each, checked at 5 sigma.
//!
//! Needs the install's item scripts (the weapons); without them every group is skipped and the harness reports
//! BLOCKED.

mod scenario;

use scenario::jam::run_jam_file;
use scenario::report::{Group, finish};
use scenario::{Inputs, install_inputs, run_case_file};

const HARNESS: &str = "sim_combat_engine";

fn run_file(file: &str, run: impl FnOnce(&Inputs, &str) -> Group) {
	let name = format!("combat/{file}");
	let group = match install_inputs() {
		Ok(inputs) => run(&inputs, &name),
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
	run_file("config", |inputs, name| {
		run_case_file(inputs, "combat", "config", name)
	});
}

#[test]
fn combat_crit() {
	run_file("crit", |inputs, name| {
		run_case_file(inputs, "combat", "crit", name)
	});
}

#[test]
fn combat_jam() {
	run_file("jam", |inputs, name| {
		run_jam_file(inputs, "combat", "jam", name)
	});
}
