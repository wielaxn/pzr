//! The key schedule of the owner's A and D spam (`adspam_owner` of the player-motion harness: its keys are read from the stock's own log in
//! `.local/golden/player_motion/adspam-a`) played through the animated player: the weights of the locomotion nodes at the updates where the
//! stock's node came back at 1/6 an update, or at the node's own times (animation-state AS30 to AS34; AS37). Skipped when the golden is
//! missing.

mod support;

use pz_animation::Animator;
use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use pz_player::logic::keys::MoveKeys;
use serde_json::Value;
use support::player_game::{Game, game_facing};

const SCENARIO_LOG: &str = ".local/golden/player_motion/adspam-a/adspam_owner.jsonl";

/// The updates the player stands before the key script starts, and the way it faces then (south-east).
const SETTLE_UPDATES: usize = 120;
const START_FACING_RADIANS: f64 = std::f64::consts::FRAC_PI_4;

/// How far a weight may be from the stock's (the rows are read from a log of six digits).
const WEIGHT_TOLERANCE: f32 = 0.02;

fn scripted_keys() -> Option<Vec<String>> {
	let text = std::fs::read_to_string(repo_root().join(SCENARIO_LOG)).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|row| row["kind"] == "update")
			.map(|row| row["keys"].as_str().unwrap_or_default().to_owned())
			.collect(),
	)
}

fn moves_of(keys: &str) -> MoveKeys {
	MoveKeys {
		forward: keys.contains('W'),
		backward: keys.contains('S'),
		left: keys.contains('A'),
		right: keys.contains('D'),
	}
}

/// The summed weight of the root layer's nodes of a name that are (`leaving` false) or are not (`leaving` true) chosen.
fn root_weight(
	game: &Game,
	name: &str,
	leaving: bool,
) -> f32 {
	let animator = game.runner.world.get::<&Animator>(game.player).expect("an animator");
	animator.layers[0]
		.nodes
		.iter()
		.filter(|live| live.name == name && live.leaving == leaving)
		.map(|live| live.weight())
		.sum()
}

/// What the stock shows from `first` on: the node that came up (`name`, not leaving) and the node of the other name that gives way.
struct Row {
	first: usize,
	coming: &'static str,
	coming_weights: &'static [f32],
	going: &'static str,
	going_weights: &'static [f32],
}

const ROWS: [Row; 4] = [
	// A new walk node made while the walk turn node is alive rises over its 0.1 s while the run node falls.
	Row {
		first: 61,
		coming: "defaultWalk",
		coming_weights: &[0.056, 0.222, 0.5, 0.778, 0.944, 1.0],
		going: "defaultRun",
		going_weights: &[0.837, 0.778, 0.710, 0.633, 0.547, 0.454],
	},
	// With no turn node of the walk alive (the idle turn nodes have no entry to it) the walk node rises over its own 0.2 s.
	Row {
		first: 91,
		coming: "defaultWalk",
		coming_weights: &[0.014, 0.056, 0.125, 0.222, 0.347],
		going: "defaultWalk",
		going_weights: &[],
	},
	Row {
		first: 118,
		coming: "defaultWalk",
		coming_weights: &[0.056, 0.222, 0.5, 0.778],
		going: "defaultRun",
		going_weights: &[],
	},
	// The run node made while the run turn node falls rises over the turn node's 0.1 s; the old run node falls over its own 0.35 s.
	Row {
		first: 310,
		coming: "defaultRun",
		coming_weights: &[0.056, 0.222, 0.5, 0.778, 0.944, 1.0],
		going: "defaultRun",
		going_weights: &[0.778, 0.710, 0.633, 0.546, 0.454, 0.367],
	},
];

#[test]
fn the_nodes_of_the_owners_spam_rise_and_fall_at_the_stocks_times() {
	let Some(keys) = scripted_keys() else {
		eprintln!("skipped: no stock log at {SCENARIO_LOG}");
		return;
	};
	let Some(mut game) = game_facing(PlayerSpeedSource::ClipTravel, START_FACING_RADIANS) else {
		return;
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	for (update, held) in keys.iter().enumerate() {
		game.set_keys(moves_of(held), held.contains('R'), held.contains('P'));
		game.tick();
		for row in &ROWS {
			let step = update.wrapping_sub(row.first);
			if let Some(want) = row.coming_weights.get(step) {
				let got = root_weight(&game, row.coming, false);
				assert!(
					(got - want).abs() < WEIGHT_TOLERANCE,
					"update {update}: the new {} is at {got}, the stock's is {want}",
					row.coming
				);
			}
			if let Some(want) = row.going_weights.get(step) {
				let got = root_weight(&game, row.going, true);
				assert!(
					(got - want).abs() < WEIGHT_TOLERANCE,
					"update {update}: the old {} is at {got}, the stock's is {want}",
					row.going
				);
			}
		}
	}
}
