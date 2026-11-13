//! A and D every 20 updates while running (`spam_run_20` of the player-motion harness: its keys, body angles and node lists are read from the
//! stock's own log in `.local/golden/player_motion/owner2-a`) played through the animated player (animation-state AS36): the turn node whose
//! condition comes true while the layer's state stays is made in that update beside the node that falls, and the body follows the stock's to
//! a thousandth of a radian, so the turn-around clip at update 41 is the right one. Skipped when the golden is missing.

mod support;

use pz_animation::Animator;
use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use pz_player::logic::keys::MoveKeys;
use serde_json::Value;
use support::player_game::{Game, game_facing};

const SCENARIO_LOG: &str = ".local/golden/player_motion/owner2-a/spam_run_20.jsonl";

const SETTLE_UPDATES: usize = 120;
const START_FACING_RADIANS: f64 = std::f64::consts::FRAC_PI_4;

/// The updates of the stock's log compared with the body angle, and how far the angles may part (radians).
const BODY_COMPARED_UPDATES: usize = 60;
const BODY_TOLERANCE: f64 = 1e-3;

/// The update at which the momentum reaches 1 and the node that needs it over 0.999 is made, with the weights its first four updates have.
const TURN_NODE_MADE_AT: usize = 32;
const TURN_NODE_WEIGHTS: [f32; 4] = [0.056, 0.222, 0.5, 0.778];
const WEIGHT_TOLERANCE: f32 = 0.02;

/// The update at which the stock plays the right turn-around clip.
const RIGHT_TURN_CLIP_AT: usize = 41;
const RIGHT_TURN_CLIP: &str = "Bob_RunToTurn180R";

struct StockUpdate {
	keys: String,
	body: f64,
}

fn stock_updates() -> Option<Vec<StockUpdate>> {
	let text = std::fs::read_to_string(repo_root().join(SCENARIO_LOG)).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|row| row["kind"] == "update")
			.map(|row| StockUpdate {
				keys: row["keys"].as_str().unwrap_or_default().to_owned(),
				body: row["body"].as_f64().unwrap_or_default(),
			})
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

fn turn_node_weight(
	game: &Game,
	name: &str,
) -> Option<f32> {
	let animator = game.runner.world.get::<&Animator>(game.player).expect("an animator");
	animator
		.layers
		.iter()
		.flat_map(|layer| &layer.nodes)
		.find(|live| live.name == name)
		.map(|live| live.weight())
}

fn plays_clip(
	game: &Game,
	clip: &str,
) -> bool {
	let animator = game.runner.world.get::<&Animator>(game.player).expect("an animator");
	animator
		.layers
		.iter()
		.flat_map(|layer| &layer.nodes)
		.flat_map(|live| &live.tracks)
		.any(|track| track.clip == clip)
}

#[test]
fn the_turn_node_is_made_when_its_condition_comes_true_and_the_body_follows_the_stock() {
	let Some(stock) = stock_updates() else {
		eprintln!("skipped: no stock log at {SCENARIO_LOG}");
		return;
	};
	let Some(mut game) = game_facing(PlayerSpeedSource::ClipTravel, START_FACING_RADIANS) else {
		return;
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	let mut worst_body_difference: f64 = 0.0;
	for (update, row) in stock.iter().enumerate().take(BODY_COMPARED_UPDATES + 1) {
		game.set_keys(moves_of(&row.keys), row.keys.contains('R'), row.keys.contains('P'));
		game.tick();
		let difference = (game.body_degrees().to_radians() - row.body).abs();
		worst_body_difference = worst_body_difference.max(difference);
		if let Some(step) = update.checked_sub(TURN_NODE_MADE_AT).filter(|step| *step < 4) {
			let weight = turn_node_weight(&game, "turn_run_180L");
			assert!(
				weight.is_some_and(|got| (got - TURN_NODE_WEIGHTS[step]).abs() < WEIGHT_TOLERANCE),
				"update {update}: the node turn_run_180L is at {weight:?}, the stock's is {}",
				TURN_NODE_WEIGHTS[step]
			);
		}
		if update == RIGHT_TURN_CLIP_AT {
			assert!(
				plays_clip(&game, RIGHT_TURN_CLIP),
				"update {update}: the right turn-around clip plays"
			);
		}
	}
	assert!(
		worst_body_difference < BODY_TOLERANCE,
		"the body angle parts from the stock's by {worst_body_difference} rad"
	);
}
