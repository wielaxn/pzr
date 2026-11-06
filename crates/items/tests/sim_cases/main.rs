//! Runs the 1,199 item and container sim cases (tests/sim/cases/items/, spec/sim/items-containers.md) against this
//! crate's rules, directly and without Lua, and compares each case's reads with the recorded oracle results.
//!
//! Inputs that are never committed: the install's item and fluid scripts (the oracle copy named in
//! `.local/config.toml`) and the golden results (`.local/golden/sim/items_<file>/`). When either is missing the test
//! says so and passes, so a clean checkout stays green; with both present every case must agree.

mod calls_container;
mod calls_fluid;
mod calls_item;
mod golden;
mod report;
mod scenario;
mod value;
mod world;

use std::path::Path;

use pz_data::script::script_sources;
use pz_data_items::item_world::load_item_world;
use pz_items::fluids::FluidBook;
use pz_probe_kit::config::{oracle_install, repo_root};
use pz_probe_kit::sim_cases::case_lines;

use report::Group;
use scenario::parse_scenario;
use value::same_as_oracle;
use world::{Env, World};

/// The folder of the case files under `tests/sim/cases/`.
const CASE_FOLDER: &str = "items";
/// The case files of `tests/sim/cases/items/`, each recorded under the golden run `items_<name>`.
const CASE_FILES: [&str; 11] = [
	"capacity",
	"weights",
	"room",
	"transfer",
	"food_state",
	"food_weight",
	"food_aging",
	"food_fridge",
	"fluids",
	"drainable",
	"condition",
];
/// How many cases the spec counts (spec/sim/items-containers.md "Cases and harness").
const EXPECTED_CASES: usize = 1_199;

fn load_env() -> Result<Env, String> {
	let install = oracle_install()?;
	let loaded = load_item_world(&script_sources(&install, &[])).map_err(|e| e.to_string())?;
	Ok(Env {
		catalog: loaded.items.catalog,
		fluids: FluidBook::from_catalog(&loaded.fluids),
	})
}

#[test]
fn every_item_case_agrees_with_the_recorded_oracle_results() {
	let env = match load_env() {
		Ok(env) => env,
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			let reason = format!("the install's scripts are not available ({reason})");
			return report::write_if_requested(&[], Some(&reason));
		}
	};
	let golden_root = repo_root().join(".local/golden/sim");
	let groups: Vec<Group> = CASE_FILES
		.iter()
		.map(|name| run_case_file(&env, &golden_root, name))
		.collect();
	report::write_if_requested(&groups, None);
	for group in &groups {
		eprintln!(
			"{}: {} of {} cases agree",
			group.name,
			group.agreeing(),
			group.total
		);
		for difference in group.differences.iter().take(40) {
			eprintln!("DIFFERS {difference}");
		}
	}
	if report::report_requested() {
		return;
	}
	let total: usize = groups.iter().map(|group| group.total).sum();
	let failed: usize = groups.iter().map(|group| group.differences.len()).sum();
	assert_eq!(failed, 0, "{failed} of {total} cases differ");
	if groups.iter().all(|group| group.skipped.is_none()) {
		assert_eq!(total, EXPECTED_CASES, "the case files changed size");
	}
	eprintln!("{total} cases agree with the oracle");
}

/// Runs the cases of one file against its golden run.
fn run_case_file(env: &Env, golden_root: &Path, name: &str) -> Group {
	let Some(results) = golden::latest_results(golden_root, &format!("items_{name}")) else {
		let reason = format!("no golden run under {}", golden_root.display());
		eprintln!("skipped {name}: {reason}");
		return Group::skipped(name, reason);
	};
	let lines = case_lines(CASE_FOLDER, name);
	let mut group = Group {
		name: name.to_owned(),
		total: 0,
		differences: Vec::new(),
		skipped: None,
	};
	for line in &lines {
		let scenario = parse_scenario(line).expect("case files parse");
		group.total += 1;
		if let Some(difference) = difference_from_oracle(env, &scenario, results.get(&scenario.id))
		{
			group
				.differences
				.push(format!("{}: {difference}", scenario.id));
		}
	}
	group
}

/// Why our reads differ from the oracle's for one case, or `None` when they agree.
fn difference_from_oracle(
	env: &Env,
	scenario: &scenario::Scenario,
	oracle: Option<&serde_json::Value>,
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
	let ours = match World::run_scenario(env, scenario) {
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
			(!same_as_oracle(ours, oracle))
				.then(|| format!("read {index}: oracle {oracle} ours {ours:?}"))
		})
}
