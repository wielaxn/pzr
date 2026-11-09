//! The twist angles of a walking player (animation-clips AC19, AC19a): a walk turned a quarter way round has the shoulder twist climb to the
//! 15 degree clamp and fall back as the body catches up, with the switch on while the turn lasts. The values are the stock's
//! (`pose_turn_e_s`, `.local/golden/player_motion/pose-a`: the key changes at update 60, the dumps are at updates 62 to 80 and the log has the
//! body angle of every update); the tests skip with a message when the golden folder is missing.

mod support;

use std::path::PathBuf;

use pz_animation::logic::torso_twist::step_torso_twist;
use pz_animation::{TorsoTwist, TwistSwitch};
use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use pz_player::logic::turning::shortest_turn;
use serde_json::Value;
use support::player_game::{Game, game};

/// The screen keys of the stock's scenario: D (east on the screen) for 60 updates, then S.
const FIRST_KEYS: &str = "NE";
const SECOND_KEYS: &str = "SE";
const HOLD_UPDATES: usize = 60;
/// The updates of the stock's dumps and the shoulder twist each holds, in degrees (the `player` object of the dump).
const STOCK_DUMPS: [(u64, f32); 8] = [
	(62, 9.59),
	(64, 15.0),
	(66, 15.0),
	(68, 15.0),
	(70, 15.0),
	(72, 15.0),
	(75, 13.75),
	(80, 0.0),
];
const TOLERANCE_DEGREES: f32 = 0.5;
/// The clamp of the walking nodes.
const MAXIMUM_TWIST_DEGREES: f32 = 15.0;
const UPDATE_SECONDS: f32 = 1.0 / 60.0;

/// One logged update of the stock: its tick number, its update, the body angle and the facing it had (radians).
struct StockRow {
	tick: u64,
	update: u64,
	body: f64,
	facing: f64,
}

fn stock_rows() -> Option<Vec<StockRow>> {
	let path: PathBuf = repo_root().join(".local/golden/player_motion/pose-a/pose_turn_e_s.jsonl");
	let Ok(text) = std::fs::read_to_string(&path) else {
		eprintln!("skipped: no golden log at {}", path.display());
		return None;
	};
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|row| row["kind"] == "update" && row["su"].is_u64())
			.map(|row| StockRow {
				tick: row["n"].as_u64().expect("a tick"),
				update: row["su"].as_u64().expect("an update"),
				body: row["body"].as_f64().expect("a body angle"),
				facing: row["facing"].as_f64().expect("a facing"),
			})
			.collect(),
	)
}

/// The body angle at a tick the log skipped: the log lists an update after two ticks when the stock's frame held two, and the body went
/// round by equal steps in them.
fn body_at(
	rows: &[StockRow],
	tick: u64,
) -> f64 {
	let after = rows.iter().position(|row| row.tick >= tick).expect("inside the log");
	let (next, before) = (&rows[after], &rows[after.saturating_sub(1)]);
	if next.tick == before.tick || next.tick == tick {
		return next.body;
	}
	let share = (tick - before.tick) as f64 / (next.tick - before.tick) as f64;
	before.body + (next.body - before.body) * share
}

/// The log's update 59 holds the walk steady, 0.6 degrees behind the facing; from update 60 the new key turns the body round. The twist
/// rule steps once per tick from the body angle and facing of the log, and must give the shoulder twist of every dump.
#[test]
fn the_shoulder_twist_of_the_stocks_walking_turn_follows_its_log() {
	let Some(rows) = stock_rows() else {
		return;
	};
	let start = rows.iter().find(|row| row.update == 59).expect("update 59");
	let first_new = rows.iter().find(|row| row.update == 60).expect("update 60");
	let target_at = |tick: u64, facing: f64| shortest_turn(body_at(&rows, tick), facing) as f32;
	let steady = target_at(start.tick, start.facing);
	let mut angles = TorsoTwist {
		target: steady,
		twist: steady,
		shoulder: steady,
	};
	let maximum = MAXIMUM_TWIST_DEGREES.to_radians();
	let mut compared = 0;
	for tick in first_new.tick..=rows.last().expect("rows").tick {
		let row = rows.iter().find(|row| row.tick >= tick).expect("a row");
		angles = step_torso_twist(angles, target_at(tick, row.facing), maximum, UPDATE_SECONDS);
		for (update, want) in STOCK_DUMPS {
			if row.tick == tick && row.update == update {
				let shoulder = angles.shoulder.to_degrees();
				assert!(
					(shoulder - want).abs() <= TOLERANCE_DEGREES,
					"update {update}: {shoulder:.2} against {want}"
				);
				compared += 1;
			}
		}
	}
	assert_eq!(compared, STOCK_DUMPS.len(), "every dump is compared");
}

fn twist_of(game: &Game) -> (TorsoTwist, TwistSwitch) {
	let twist = *game.runner.world.get::<&TorsoTwist>(game.player).expect("a twist");
	let switch = *game.runner.world.get::<&TwistSwitch>(game.player).expect("a switch");
	(twist, switch)
}

fn walked_first_way() -> Option<Game> {
	let mut game = game(PlayerSpeedSource::ClipTravel)?;
	game.keys(FIRST_KEYS, false, false);
	for _ in 0..HOLD_UPDATES {
		game.tick();
	}
	Some(game)
}

/// The same turn in the game: the shoulder twist is at the clamp from the fifth update to the thirteenth as the stock's dumps are, with
/// the switch on, and falls to nothing with the switch off once the body has caught up with the keys. (Our body catches up a few updates
/// before the stock's, whose frames held two updates here, so the end of the turn is checked by its state and not by its update.)
#[test]
fn a_walking_turn_in_the_game_twists_and_then_lets_go() {
	let Some(mut game) = walked_first_way() else {
		return;
	};
	game.keys(SECOND_KEYS, false, false);
	for update in 1..=40 {
		game.tick();
		let (angles, switch) = twist_of(&game);
		let shoulder = angles.shoulder.to_degrees();
		match update {
			3 => assert!((shoulder - 9.59).abs() <= 0.5, "update 3: {shoulder}"),
			5..=13 => {
				assert!((shoulder - 15.0).abs() < 0.01 && switch.on, "update {update}: {shoulder}")
			}
			_ => {}
		}
	}
	let (angles, switch) = twist_of(&game);
	assert!(angles.shoulder.abs() < 0.01 && !switch.on, "{angles:?} {switch:?}");
}

#[test]
fn a_walk_without_a_turn_does_not_twist() {
	let Some(mut game) = walked_first_way() else {
		return;
	};
	for _ in 0..30 {
		game.tick();
		let (angles, switch) = twist_of(&game);
		assert!(angles.shoulder.to_degrees().abs() < 1.0 && !switch.on, "{angles:?} {switch:?}");
	}
}
