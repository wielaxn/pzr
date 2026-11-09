//! The movement cases (spec `spec/sim/movement-combat.md`, V1 to V9: 374 cases) run through the Lua API: the stock
//! runner Lua on the engine, compared with the recorded oracle results. Harness: `sim_move_lua`.
//!
//! Needs the install's item scripts (shoes, bags, load items); without them every group is skipped and the harness
//! reports BLOCKED.

mod sim_lua;

use pz_probe_kit::sim_cases::{Group, finish};
use sim_lua::{Inputs, run_case_file};

const HARNESS: &str = "sim_move_lua";

fn run_file(file: &str) {
	let name = format!("move/{file}");
	let group = match Inputs::with_items() {
		Ok(inputs) => run_case_file(&inputs, "move", file, &name),
		Err(reason) => {
			let reason = format!("the install's scripts are not available ({reason})");
			eprintln!("skipped {name}: {reason}");
			Group::skipped(&name, reason)
		}
	};
	finish(HARNESS, &group);
}

macro_rules! move_case_file_tests {
	($($test:ident => $file:literal),* $(,)?) => {
		$(
			#[test]
			fn $test() {
				run_file($file);
			}
		)*
	};
}

move_case_file_tests! {
	move_endurance => "endurance",
	move_load => "load",
	move_sprint => "sprint",
	move_shoes => "shoes",
	move_bags => "bags",
	move_torso => "torso",
	move_legs => "legs",
	move_pain => "pain",
	move_adrenaline => "adrenaline",
	move_combined => "combined",
}
