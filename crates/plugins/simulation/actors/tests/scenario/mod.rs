//! The Rust scenario runner of the engine path: it reads the committed case files (`tests/sim/cases/`, format
//! `spec/sim/scenario-format.md`), runs each case on a real [`CharacterHost`] and compares every read with the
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
	run_case_file_against(inputs, folder, file, &[&run_name], report_name)
}

/// Runs the cases of one file against the newest golden runs named in `run_names`; a case's answer is the one of the last run that has it,
/// and a case none of them answered is left out (the runs were made from cut-down copies of some files).
pub fn run_case_file_against(
	inputs: &Inputs,
	folder: &str,
	file: &str,
	run_names: &[&str],
	report_name: &str,
) -> Group {
	let mut results = std::collections::HashMap::new();
	for run_name in run_names {
		if let Some(run) = golden::latest_results(run_name) {
			results.extend(run);
		}
	}
	if results.is_empty() {
		let reason = format!("no golden oracle run {run_names:?} under .local/golden/sim");
		eprintln!("{reason}: {file} not compared");
		return Group::skipped(report_name, reason);
	}
	let cases: Vec<Scenario> = load_cases(folder, file)
		.into_iter()
		.filter(|case| run_names.len() == 1 || results.contains_key(&case.id))
		.filter(|case| !is_drawn_at_random(inputs, case))
		.collect();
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

/// Cases that cannot be compared read for read, because the oracle's answer came from a draw: a fish whose size is drawn when it is made, a
/// wild berry or mushroom whose poison is drawn once for the world, and a rotten food whose dose is drawn at each bite. The draws are tested
/// by their own tests (eating E7, E8).
fn is_drawn_at_random(inputs: &Inputs, case: &Scenario) -> bool {
	let item = case.steps.iter().find_map(|step| match step {
		parse::Step::Call { function, args, .. } if function == "instanceItem" => {
			match args.first() {
				Some(parse::Arg::Literal(value::Value::Text(full_type))) => Some(full_type.clone()),
				_ => None,
			}
		}
		_ => None,
	});
	let hook = item.and_then(|full_type| {
		let data = inputs.item_data.as_ref()?;
		let script = data.catalog.get(&full_type)?;
		Some(
			script.key_text("oncreate").unwrap_or_default().to_owned()
				+ script.key_text("oneat").unwrap_or_default(),
		)
	});
	let drawn_hook = hook.is_some_and(|hook| {
		hook.contains("Fishing.onCreateFish") || hook.contains("consumeWildFoodGeneric")
	});
	drawn_hook || case.id.contains("rotten")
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
