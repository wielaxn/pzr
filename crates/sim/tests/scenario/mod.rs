//! The Rust scenario runner of the engine path: it reads the committed case files (`tests/sim/cases/`, format
//! `spec/sim/scenario-format.md`), runs each case on a real [`pz_sim::World`] and compares every read with the
//! recorded oracle result.
//!
//! Inputs that are never committed: the golden results (`.local/golden/sim/<folder>_<file>/`), the professions'
//! boosts (`.local/golden/scripts_dump`) and, for the item cases, the install's item and fluid scripts (the oracle
//! copy named in `.local/config.toml`). When one is missing the group says so and is skipped (the harness reports
//! BLOCKED), so a fresh checkout stays green; with them present every case must agree.

// Each test binary (body or items) uses only its half of the runner, so the other half looks unused to it.
#![allow(dead_code)]

pub mod calls_container;
pub mod calls_fluid;
pub mod calls_item;
pub mod calls_movement;
pub mod calls_player;
pub mod calls_weapon;
pub mod golden;
pub mod jam;
pub mod names;
pub mod parse;
pub mod report;
pub mod run;
pub mod setup;
pub mod value;

use std::sync::Arc;

use pz_items::environment::ItemEnvironment;
use pz_probe_kit::sim_cases::case_lines;
use serde_json::Value as Json;

use golden::ProfessionTable;
use parse::{Scenario, parse_scenario};
use report::Group;
use run::run_scenario;
use value::same_as_oracle;

/// What a case file needs besides the case lines.
pub struct Inputs {
	pub item_data: Option<Arc<ItemEnvironment>>,
	pub professions: ProfessionTable,
}

/// The inputs of the cases that need the install's item scripts (weapons, shoes, bags, loads): the scripts of the oracle
/// copy named in `.local/config.toml`. The error says why they are not available.
pub fn install_inputs() -> Result<Inputs, String> {
	let install = pz_probe_kit::config::oracle_install()?;
	let data = ItemEnvironment::load_install(&install)?;
	Ok(Inputs {
		item_data: Some(Arc::new(data)),
		professions: golden::ProfessionTable::new(),
	})
}

/// The case file `tests/sim/cases/<folder>/<file>.jsonl`, in order.
pub fn load_cases(folder: &str, file: &str) -> Vec<Scenario> {
	case_lines(folder, file)
		.iter()
		.map(|line| parse_scenario(line).expect("case files parse"))
		.collect()
}

/// Runs the cases of one file against its golden run. `report_name` is the group name the compare script expects.
pub fn run_case_file(inputs: &Inputs, folder: &str, file: &str, report_name: &str) -> Group {
	let run_name = format!("{folder}_{file}");
	let Some(results) = golden::latest_results(&run_name) else {
		let reason = format!("no golden oracle run `{run_name}` under .local/golden/sim");
		eprintln!("{reason}: {file} not compared");
		return Group::skipped(report_name, reason);
	};
	let cases = load_cases(folder, file);
	let differences = cases
		.iter()
		.filter_map(|case| {
			difference_from_oracle(inputs, case, results.get(&case.id))
				.map(|why| format!("{}: {why}", case.id))
		})
		.collect();
	Group {
		name: report_name.to_owned(),
		total: cases.len(),
		differences,
		skipped: None,
	}
}

/// Why our reads differ from the oracle's for one case, or `None` when they agree.
fn difference_from_oracle(
	inputs: &Inputs,
	case: &Scenario,
	oracle: Option<&Json>,
) -> Option<String> {
	let Some(oracle) = oracle else {
		return Some("no recorded oracle result".to_owned());
	};
	if oracle["ok"] != true {
		return Some(format!(
			"the oracle run of this case failed: {}",
			oracle["error"]
		));
	}
	let ours = match run_scenario(case, inputs.item_data.clone(), &inputs.professions) {
		Ok(reads) => reads,
		Err(error) => return Some(format!("our run failed: {error}")),
	};
	let Some(expected) = oracle["reads"].as_array() else {
		return Some("the oracle result has no reads".to_owned());
	};
	if expected.len() != ours.len() {
		return Some(format!(
			"read count: oracle {} ours {}",
			expected.len(),
			ours.len()
		));
	}
	ours.iter()
		.zip(expected)
		.enumerate()
		.find_map(|(index, (ours, oracle))| {
			(!same_as_oracle(ours, oracle, case.tolerance_of_read(index)))
				.then(|| format!("read {index}: oracle {oracle} ours {ours:?}"))
		})
}
