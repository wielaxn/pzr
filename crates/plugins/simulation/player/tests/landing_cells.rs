//! The health a landing asks for against the stock's measured cells (player-traversal TF3, "Measured": runs `pf1_doland` and `pf45_rest`:
//! heights by carried loads, floors, traits, Fitness and Nimble; the check is the one of `tests/oracle/player/states_check.py --fall`): the mean loss of the model, clipped at 100 as the
//! body's health is, is inside four standard errors (and 3 percent) of the measured mean in every cell, where the mean is not saturated.
//! Skipped with a message without the golden copy.

use pz_core::WorldRng;
use pz_core::local_config::repo_root;
use pz_player::logic::landing_loss::{LandingInputs, landing_loss_request, weight_trait_factor};

const DRAWS: usize = 6000;
/// The model's mean is not compared above this loss: the health's floor of 0 makes the measured mean lower than the unclipped one.
const SATURATED_MEAN: f64 = 55.0;
const LEAST_STANDARD_ERROR: f64 = 0.3;

struct Cell {
	label: String,
	speed: f64,
	load: f64,
	floor: String,
	traits: String,
	samples: f64,
	mean: f64,
}

/// The files of the cells: the first run, and the second run's traits, skills and injured limbs (the newest folder of the golden copy).
fn cell_files() -> Vec<std::path::PathBuf> {
	let root = repo_root().join(".local/golden");
	let mut files = vec![root.join("player/pf1_doland_out.jsonl")];
	let rest = std::fs::read_dir(root.join("sim/pf45_rest")).into_iter().flatten().flatten();
	files.extend(rest.map(|run| run.path().join("out.jsonl")));
	files.into_iter().filter(|file| file.is_file()).collect()
}

fn cells() -> Option<Vec<Cell>> {
	let files = cell_files();
	if files.is_empty() {
		return None;
	}
	let text: String = files
		.iter()
		.filter_map(|file| std::fs::read_to_string(file).ok())
		.collect::<Vec<_>>()
		.join("\n");
	let mut cells = Vec::new();
	for line in text.lines() {
		let Ok(row) = serde_json::from_str::<serde_json::Value>(line) else {
			continue;
		};
		if row["kind"] != "cell" || row.get("err").is_some_and(|err| !err.is_null()) {
			continue;
		}
		let (Some(speed), Some(load), Some(samples), Some(mean)) = (
			row["speed"].as_f64(),
			row["loadfrac"].as_f64(),
			row["n"].as_f64(),
			row["mean"].as_f64(),
		) else {
			continue;
		};
		cells.push(Cell {
			label: row["label"].as_str().unwrap_or_default().to_owned(),
			speed,
			load,
			floor: row["floor"].as_str().unwrap_or_default().to_owned(),
			traits: row["traits"].as_str().unwrap_or_default().to_owned(),
			samples,
			mean,
		});
	}
	Some(cells)
}

/// The level a label names after `prefix` (`fitness8_h2.0`: 8), 0 when it names none.
fn level_after(
	label: &str,
	prefix: &str,
) -> u8 {
	label
		.strip_prefix(prefix)
		.and_then(|rest| rest.split('_').next())
		.and_then(|digits| digits.parse().ok())
		.unwrap_or(0)
}

fn inputs_of(cell: &Cell) -> LandingInputs {
	let has = |name: &str| cell.traits.split('+').any(|held| held == name);
	let both_ten = cell.label.starts_with("fit10_nimble10");
	LandingInputs {
		load_fraction: cell.load,
		natural_floor: cell.floor.starts_with("blends_natural"),
		nimble_level: if both_ten {
			10
		} else {
			level_after(&cell.label, "nimble")
		},
		fitness_level: if both_ten {
			10
		} else {
			level_after(&cell.label, "fitness")
		},
		weight_trait_factor: weight_trait_factor(
			has("OBESE") || has("EMACIATED"),
			has("OVERWEIGHT") || has("VERY_UNDERWEIGHT"),
		),
	}
}

#[test]
fn the_mean_loss_is_inside_four_standard_errors_in_every_measured_cell() {
	let Some(cells) = cells() else {
		println!("SKIP: no golden copy of pf1_doland on this machine");
		return;
	};
	// The cells with injured limbs are compared where the limbs are whole: the injured-limb factors are the body's.
	let plain: Vec<&Cell> = cells
		.iter()
		.filter(|cell| !cell.label.starts_with("inj_") || cell.label.contains("none"))
		.collect();
	assert!(plain.len() >= 90, "{} cells", plain.len());
	let mut rng = WorldRng::from_seed(7);
	let mut outside = Vec::new();
	for cell in &plain {
		let inputs = inputs_of(cell);
		let losses: Vec<f64> = (0..DRAWS)
			.map(|_| landing_loss_request(cell.speed, &inputs, &mut rng).min(100.0))
			.collect();
		let mean = losses.iter().sum::<f64>() / DRAWS as f64;
		let spread =
			(losses.iter().map(|loss| (loss - mean).powi(2)).sum::<f64>() / DRAWS as f64).sqrt();
		let standard_error = (spread / cell.samples.sqrt()).max(LEAST_STANDARD_ERROR);
		let saturated =
			mean > SATURATED_MEAN && cell.speed < pz_player::logic::fall::lethal_speed();
		if !saturated && (cell.mean - mean).abs() > 4.0 * standard_error + 0.03 * mean {
			outside.push(format!(
				"{}: measured {:.2}, model {:.2} (4 se {:.2})",
				cell.label,
				cell.mean,
				mean,
				4.0 * standard_error
			));
		}
	}
	println!("{} cells compared", plain.len());
	assert!(outside.is_empty(), "cells outside four standard errors: {outside:?}");
}
