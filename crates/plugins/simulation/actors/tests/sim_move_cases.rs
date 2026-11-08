//! The movement cases (spec `spec/sim/movement-combat.md`, V1 to V9: 374 cases) run through the engine: a real
//! `World` with the scenario player, its injuries, shoes and bags, the Characters and Movement updates, compared with
//! the recorded oracle results. The harness is `sim_move_engine`.
//!
//! Needs the install's item scripts (shoes, bags, load items); without them every group is skipped and the harness
//! reports BLOCKED.

mod scenario;

use scenario::report::{Group, finish};
use scenario::{install_inputs, run_case_file};

const HARNESS: &str = "sim_move_engine";

fn run_file(file: &str) {
	let name = format!("move/{file}");
	let group = match install_inputs() {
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
