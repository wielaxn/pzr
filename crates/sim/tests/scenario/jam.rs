//! The statistical check of the jam rule (spec movement-combat F1): every case draws 4,000 jam checks; the engine's
//! count of jams must lie within 5 standard deviations of the spec's probability, and within 5 of the oracle's own
//! count (a two-sample test). The three reads before the draws (script chance, maximum and current condition) must be
//! equal.

use serde_json::Value as Json;

use crate::scenario::golden::latest_results;
use crate::scenario::parse::Scenario;
use crate::scenario::report::Group;
use crate::scenario::run::run_scenario;
use crate::scenario::value::{Tolerance, Value, same_as_oracle};
use crate::scenario::{Inputs, load_cases};

/// The distance in standard deviations beyond which a count is a difference (spec: 5 sigma).
const SIGMA_LIMIT: f64 = 5.0;
/// The reads before the draws: `getJamGunChance`, `getConditionMax`, `getCondition`.
const SETUP_READS: usize = 3;
/// F1 constants, from the spec text (an independent copy of the rule, so the test does not use the code under test).
const SPEC_LIMP_BONUS: f64 = 0.5;
const SPEC_WEAR_DIVISOR: f64 = 8.0;

/// F1 as the spec states it, in probability: `(j + limp + (k - n) / (8 n / k)) / 100`.
fn spec_probability(case: &Scenario, setup: &[Json]) -> f64 {
	let desc = &case.desc;
	let script_chance = setup[0].as_f64().unwrap_or(0.0);
	let multiplier = desc["multiplier"].as_f64().unwrap_or(1.0);
	let base = script_chance * multiplier;
	if base == 0.0 {
		return 0.0;
	}
	let (condition_max, condition) = (
		setup[1].as_f64().unwrap_or(0.0),
		setup[2].as_f64().unwrap_or(0.0),
	);
	let aiming = desc["aiming"].as_i64().unwrap_or(0);
	let strength = desc["strength"].as_i64().unwrap_or(0);
	let racking = desc["racking"].as_bool().unwrap_or(false);
	let clumsy = !racking && ((aiming < 3 && strength < 5) || (aiming < 5 && strength < 3));
	let limp = if clumsy { SPEC_LIMP_BONUS } else { 0.0 };
	let wear = (condition_max - condition) / (SPEC_WEAR_DIVISOR * condition / condition_max);
	((base + limp + wear) / 100.0).clamp(0.0, 1.0)
}

fn count_jams_of_ours(reads: &[Value]) -> usize {
	reads
		.iter()
		.skip(SETUP_READS)
		.filter(|read| matches!(read, Value::Bool(true)))
		.count()
}

fn count_jams_of_oracle(reads: &[Json]) -> usize {
	reads
		.iter()
		.skip(SETUP_READS)
		.filter(|read| read.as_bool() == Some(true))
		.count()
}

/// How many standard deviations `count` is from `n * p` (99 when p is 0 or 1 and the count is not exact).
fn z_against(count: usize, draws: usize, p: f64) -> f64 {
	let mean = draws as f64 * p;
	let sd = (draws as f64 * p * (1.0 - p)).sqrt();
	if sd > 1e-4 {
		(count as f64 - mean) / sd
	} else if count as f64 == mean {
		0.0
	} else {
		99.0
	}
}

fn z_between(ours: usize, oracle: usize, draws: usize) -> f64 {
	let pooled = (ours + oracle) as f64 / (2.0 * draws as f64);
	let sd = (2.0 * draws as f64 * pooled * (1.0 - pooled)).sqrt();
	if sd > 1e-4 {
		(ours as f64 - oracle as f64) / sd
	} else {
		0.0
	}
}

/// Why the case differs, or `None`.
fn difference(inputs: &Inputs, case: &Scenario, oracle: Option<&Json>) -> Option<String> {
	let oracle = oracle?;
	let expected = oracle["reads"].as_array()?;
	let ours = match run_scenario(case, inputs.item_data.clone(), &inputs.professions) {
		Ok(reads) => reads,
		Err(error) => return Some(format!("our run failed: {error}")),
	};
	if ours.len() != expected.len() {
		return Some(format!(
			"read count: oracle {} ours {}",
			expected.len(),
			ours.len()
		));
	}
	for index in 0..SETUP_READS {
		if !same_as_oracle(&ours[index], &expected[index], Tolerance::Float32) {
			return Some(format!(
				"read {index}: oracle {} ours {:?}",
				expected[index], ours[index]
			));
		}
	}
	let draws = ours.len() - SETUP_READS;
	let (jams, oracle_jams) = (count_jams_of_ours(&ours), count_jams_of_oracle(expected));
	let p = spec_probability(case, &expected[..SETUP_READS]);
	let (z_spec, z_oracle) = (
		z_against(jams, draws, p),
		z_between(jams, oracle_jams, draws),
	);
	(z_spec.abs() > SIGMA_LIMIT || z_oracle.abs() > SIGMA_LIMIT).then(|| {
		format!(
			"{jams} of {draws} jams, spec p {p:.4} (z {z_spec:.1}), oracle {oracle_jams} (z {z_oracle:.1})"
		)
	})
}

/// Runs the jam cases against the spec's probability and the recorded oracle draws.
pub fn run_jam_file(inputs: &Inputs, folder: &str, file: &str, report_name: &str) -> Group {
	let run_name = format!("{folder}_{file}");
	let Some(results) = latest_results(&run_name) else {
		return Group::skipped(report_name, format!("no golden oracle run `{run_name}`"));
	};
	let cases = load_cases(folder, file);
	let differences = cases
		.iter()
		.filter_map(|case| {
			let oracle = results.get(&case.id);
			match oracle {
				None => Some(format!("{}: no recorded oracle result", case.id)),
				Some(_) => {
					difference(inputs, case, oracle).map(|why| format!("{}: {why}", case.id))
				}
			}
		})
		.collect();
	Group {
		name: report_name.to_owned(),
		total: cases.len(),
		differences,
		skipped: None,
	}
}
