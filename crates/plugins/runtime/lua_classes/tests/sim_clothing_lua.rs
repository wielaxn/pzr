//! The clothing defense cases (spec `spec/sim/clothing.md` D1, D2, D4: the defense of worn items at each part and the condition) run
//! through the Lua API: the stock runner Lua on the engine, compared with the recorded oracle results. Harness: `sim_clothing_lua`.
//!
//! Not run: the holes and patches cases (D5 to D7: items keep neither, registry D480) and the layers cases (D3): 101 of its 117 agree, and the 16 that
//! differ differ in the worn count only, because this world has no body location exclusions (W2: the shipped Lua defines them; the live game has them). Needs the install's item scripts and the golden run
//! `clo_cases`; without them every group is skipped and the harness reports BLOCKED.

mod sim_lua;

use pz_lua_classes::SurfaceList;
use pz_probe_kit::sim_cases::{Group, finish};
use sim_lua::{Inputs, run_case_file_against};

const HARNESS: &str = "sim_clothing_lua";
/// The one golden run the five clothing case files were run as.
const GOLDEN_RUN: &str = "clo_cases";

fn run_file(file: &str) {
	let group = match Inputs::with_items() {
		Ok(inputs) => run_case_file_against(
			&inputs,
			&SurfaceList::default(),
			"clothing",
			file,
			GOLDEN_RUN,
			file,
		),
		Err(reason) => {
			let reason = format!("the install's scripts are not available ({reason})");
			eprintln!("skipped {file}: {reason}");
			Group::skipped(file, reason)
		}
	};
	finish(HARNESS, &group);
}

// ledger: sim.clothing.protection.001
#[test]
fn clothing_defense() {
	run_file("defense");
}

#[test]
fn clothing_condition() {
	run_file("condition");
}
