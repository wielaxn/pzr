//! The start-up of the player's speed from the clips against the stock's rose runs (golden `clean-20261105T080005Z-f14431`, tags
//! `rose_<gait>_<direction>`, client-rates G4): the mean speed of each window of five updates after the first movement, within 0.45 tiles
//! a second (plus 2 percent of the stock's), and the distance of the first 70 updates within 3 percent. Skipped without the golden or the
//! install.

mod support;

use std::collections::BTreeMap;

use pz_animation::logic::player_variables::{PlayerFacts, apply_player_variables, player_defaults};
use pz_core::local_config::repo_root;
use pz_player::Gait;
use pz_player::logic::gait::{GaitInputs, choose_gait};
use serde_json::Value;
use support::{Rig, media};

const ROSE_RUN: &str = ".local/motion/clean-20261105T080005Z-f14431/mod_output.jsonl";
/// The first update that moves: the stock's places are f32 at about 10,000, a step of 0.0013 tile (0.08 tiles a second), so a smaller speed is
/// the quantisation of the place and not a movement.
const FIRST_MOVEMENT: f64 = 0.2;
const WINDOW: usize = 5;
const WINDOWS_COMPARED: usize = 14;
const WINDOW_TOLERANCE: f64 = 0.45;

type Place = (f64, f64, f64);

fn stretches() -> Option<BTreeMap<String, Vec<Place>>> {
	let text = std::fs::read_to_string(repo_root().join(ROSE_RUN)).ok()?;
	let mut stretches: BTreeMap<String, Vec<Place>> = BTreeMap::new();
	for line in text.lines().filter(|line| line.contains("\"kind\": \"row\"")) {
		let row: Value = serde_json::from_str(line).ok()?;
		stretches.entry(row["tag"].as_str()?.to_owned()).or_default().push((
			row["p"]["x"].as_f64()?,
			row["p"]["y"].as_f64()?,
			row["tf"].as_f64()?,
		));
	}
	Some(stretches)
}

fn stock_speeds(places: &[Place]) -> Vec<f64> {
	places
		.windows(2)
		.map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1) / (pair[1].2 / 30.0))
		.collect()
}

fn windows(speeds: &[f64]) -> Option<Vec<f64>> {
	let start = speeds.iter().position(|speed| *speed > FIRST_MOVEMENT)?;
	Some(
		(0..WINDOWS_COMPARED)
			.map(|k| {
				speeds[start + k * WINDOW..start + (k + 1) * WINDOW].iter().sum::<f64>()
					/ WINDOW as f64
			})
			.collect(),
	)
}

/// The gait the player's rules give for a key set held from rest: a sprint is a run for its first update.
fn gait_of_update(
	held: Gait,
	moved_last_update: bool,
) -> Gait {
	choose_gait(&GaitInputs {
		moving: true,
		moved_last_update,
		run_wanted: held == Gait::Run,
		sprint_wanted: held == Gait::Sprint,
		endurance_level: 0,
		hand_item_forbids_sprint: false,
		on_trees_or_collapsed_fence: false,
		walk_variable: 0.8,
		walk_injury: 0.0,
	})
	.gait
	.expect("a player with a direction moves")
}

/// The player's variables for one update of a gait, on the variables of the update before.
fn next_variables(
	previous: &pz_animation::AnimationVariables,
	gait: Gait,
) -> pz_animation::AnimationVariables {
	let mut variables = previous.clone();
	apply_player_variables(
		&mut variables,
		&PlayerFacts {
			gait: Some(gait),
			sneaking: false,
			walk_variable: 0.8,
			run_variable: 0.65,
			walk_injury: 0.0,
			turning_around: false,
			target_twist: 0.0,
			momentum: 1.0,
		},
	);
	variables
}

fn clip_windows(
	rig: &mut Rig,
	gait: Gait,
) -> Vec<f64> {
	let actor = rig.spawn("player", player_defaults());
	for _ in 0..60 {
		rig.tick();
	}
	let mut speeds = Vec::new();
	for update in 0..120 {
		let next = next_variables(&rig.variables(actor), gait_of_update(gait, update > 0));
		*rig.variables(actor) = next;
		rig.tick();
		speeds.push(f64::from(rig.motion(actor).speed()));
	}
	rig.runner.world.despawn(actor).unwrap();
	windows(&speeds).expect("the player moves")
}

#[test]
fn the_clips_start_up_like_the_stock() {
	let (Some(media), Some(stretches)) = (media(), stretches()) else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let mut failures = Vec::new();
	for (name, gait) in [("walk", Gait::Walk), ("run", Gait::Run), ("sprint", Gait::Sprint)] {
		let ours = clip_windows(&mut rig, gait);
		eprintln!(
			"{name} clips {:?}",
			ours.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>()
		);
		for direction in ["S", "NE", "SW", "SE"] {
			let tag = format!("rose_{name}_{direction}");
			let stock = windows(&stock_speeds(&stretches[&tag])).expect("the stretch moves");
			if direction == "S" {
				eprintln!(
					"{name} stock {:?}",
					stock.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>()
				);
			}
			let worst = ours
				.iter()
				.zip(&stock)
				.map(|(a, b)| ((a - b).abs() - 0.02 * b, a - b))
				.fold((f64::MIN, 0.0), |m, x| {
					if x.0 > m.0 {
						x
					} else {
						m
					}
				});
			let distance = |w: &[f64]| w.iter().sum::<f64>() * WINDOW as f64 / 60.0;
			let (d_ours, d_stock) = (distance(&ours), distance(&stock));
			eprintln!(
				"{tag}: worst window excess {:.2} (difference {:+.2}), distance {d_ours:.3} against {d_stock:.3} ({:+.1} %)",
				worst.0 - WINDOW_TOLERANCE,
				worst.1,
				(d_ours / d_stock - 1.0) * 100.0
			);
			if worst.0 > WINDOW_TOLERANCE || (d_ours / d_stock - 1.0).abs() > 0.03 {
				failures.push(tag);
			}
		}
	}
	assert!(failures.is_empty(), "{failures:?}");
}
