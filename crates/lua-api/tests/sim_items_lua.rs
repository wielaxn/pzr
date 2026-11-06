//! The item and container cases (spec `spec/sim/items-containers.md`, 1,199 cases) run through the Lua API: the stock
//! runner Lua on the engine, compared with the recorded oracle results. Harness: `sim_items_lua`.
//!
//! Needs the install's item and fluid scripts (the oracle copy named in `.local/config.toml`); without them every group
//! is skipped and the harness reports BLOCKED.

mod sim_lua;

use pz_probe_kit::sim_cases::{Group, finish};
use sim_lua::{Inputs, run_case_file};

const HARNESS: &str = "sim_items_lua";

fn run_file(file: &str) {
	let group = match Inputs::with_items() {
		Ok(inputs) => run_case_file(&inputs, "items", file, file),
		Err(reason) => {
			let reason = format!("the install's scripts are not available ({reason})");
			eprintln!("skipped {file}: {reason}");
			Group::skipped(file, reason)
		}
	};
	finish(HARNESS, &group);
}

macro_rules! item_case_file_tests {
	($($test:ident => $file:literal),* $(,)?) => {
		$(
			#[test]
			fn $test() {
				run_file($file);
			}
		)*
	};
}

item_case_file_tests! {
	items_capacity => "capacity",
	items_weights => "weights",
	items_room => "room",
	items_transfer => "transfer",
	items_food_state => "food_state",
	items_food_weight => "food_weight",
	items_food_aging => "food_aging",
	items_food_fridge => "food_fridge",
	items_fluids => "fluids",
	items_drainable => "drainable",
	items_condition => "condition",
}
