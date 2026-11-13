//! The twist angles of a walking player (animation-clips AC19, AC19a): a walk turned a quarter way round has the shoulder twist climb to the
//! 15 degree clamp and fall back as the body catches up, with the switch on while the turn lasts. The values are the stock's
//! (`pose_turn_e_s`, `.local/golden/player_motion/pose-a`: the key changes at update 60, the dumps are at updates 62 to 80 and the log has the
//! body angle of every update); the tests skip with a message when the golden folder is missing.
//!
//! The twist law on the key and pointer scripts of the face probe (`tests/oracle/motion/cone_face.lua`, vision.md V37 d): every case is played on our
//! engine and our body angle, twist angle and maximum twist are compared with the animation player's own numbers the stock's java agent logged
//! (`.local/oracle-hooks/out/face-a` to `face-c`), update by update.

mod support;

use std::path::PathBuf;

use pz_animation::logic::torso_twist::step_torso_twist;
use pz_animation::{TorsoTwist, TwistSwitch};
use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use pz_player::logic::turning::shortest_turn;
use pz_probe_kit::cone_face::{StockPose, read_all_runs};
use serde_json::Value;
use support::face_script::{compare, play, pose_of};
use support::player_game::{Game, game, game_with_wall};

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

/// The twist, where our body angle is within 1 degree of the stock's, is within this many degrees (root mean square) of the stock's (V37 d).
const TWIST_WITHIN_DEGREES: f64 = 1.5;
/// Fewer matching updates than this leave too little of a case to judge its twist by (the case is reported).
const LEAST_MATCHING_UPDATES: usize = 60;
/// The maximum twist the nodes give, against the stock's (root mean square, degrees): the fades of the nodes are a little different (the turn
/// clips and the aim node rise and fall one update apart from the stock's).
const MAXIMUM_WITHIN_DEGREES: f64 = 5.0;

/// V37 d: the twist follows the wanted twist at 6.19 degrees an update, held to the maximum twist the playing nodes give (15 moving, 45 only in the
/// standing aim stance, 5 in the turning clips). Our run of each case against the agent's trace: the twist within 1.5 degrees rms per case once the
/// body angle matches, the maximum twist within 5. The cases whose body angle is not ours (the turn start and the half-turn direction of the player
/// pass) are listed and not tuned.
#[test]
fn v37_d_the_twist_of_the_face_probe_cases_follows_the_stock_twist() {
	let Some(cases) = read_all_runs() else {
		return;
	};
	let mut judged = 0;
	for (tag, case) in &cases {
		let Some(mut game) =
			game_with_wall(PlayerSpeedSource::ClipTravel, std::f64::consts::FRAC_PI_4, None)
		else {
			return;
		};
		let c = compare(case, &play(&mut game, tag, case));
		let matching = c.twist_where_body_matches;
		eprintln!(
			"{tag:22} updates {:4} body {:6.2} | twist where the body matches ({:3} updates) {:5.2}, all {:6.2} | maximum {:5.2}",
			c.updates,
			c.body.value(),
			matching.count(),
			matching.value(),
			c.twist.value(),
			c.maximum.value()
		);
		assert!(
			c.maximum.value() <= MAXIMUM_WITHIN_DEGREES,
			"{tag}: the maximum twist is {:.2} degrees rms off the stock's",
			c.maximum.value()
		);
		if matching.count() >= LEAST_MATCHING_UPDATES {
			judged += 1;
			assert!(
				matching.value() <= TWIST_WITHIN_DEGREES,
				"{tag}: the twist is {:.2} degrees rms off the stock's over {} updates where the body matches",
				matching.value(),
				matching.count()
			);
		}
	}
	assert!(judged >= 25, "{judged} cases were judged");
}

/// V37 d: the weight a held node does not yet use does not open the clamp. A run that starts from standing keeps the maximum twist at 15 degrees
/// through the whole start, while the standing node fades out and the run node waits behind its transition clip.
#[test]
fn v37_d_a_run_start_from_standing_keeps_the_maximum_twist_at_15_degrees() {
	let Some(mut game) = game_with_wall(PlayerSpeedSource::ClipTravel, 0.0, None) else {
		return;
	};
	for _ in 0..60 {
		game.tick();
	}
	game.keys("E", true, false);
	for update in 0..90 {
		game.tick();
		let maximum = pose_of(&game).maximum;
		assert!(
			(maximum - 15.0).abs() < 0.5,
			"update {update}: {maximum} degrees ({})",
			game.nodes()
		);
	}
}

/// The twist and the shoulder twist stepped within this many degrees of the stock's are close.
const STEP_WITHIN_DEGREES: f32 = 0.05;
/// The share of steps that are close: the others are the double and the missing steps of the updates around a pause of the world for a
/// picture or a marker of the script (AC19: 12.4 degrees in the update after a pause).
const CLOSE_STEPS_SHARE: f64 = 0.97;

/// V37 d, the law alone: stepped from the stock's twist and shoulder twist of one update, with the target twist and the maximum twist of the next,
/// `step_torso_twist` gives the twist and the shoulder twist of the next, in nearly all of the stock's 10,000 consecutive steps.
#[test]
fn v37_d_the_twist_step_fed_the_stocks_target_and_maximum_gives_the_stocks_twist() {
	let Some(cases) = read_all_runs() else {
		return;
	};
	let (mut close, mut total) = (0usize, 0usize);
	for case in cases.values() {
		let mut before: Option<(u64, StockPose)> = None;
		for (n, update) in &case.updates {
			let Some(pose) = update.pose else {
				continue;
			};
			if let Some((_, last)) = before.filter(|(last_n, _)| last_n + 1 == *n) {
				let from = TorsoTwist {
					target: last.target_twist.to_radians() as f32,
					twist: last.twist.to_radians() as f32,
					shoulder: last.shoulder_twist.to_radians() as f32,
				};
				let next = step_torso_twist(
					from,
					pose.target_twist.to_radians() as f32,
					pose.maximum_twist.to_radians() as f32,
					UPDATE_SECONDS,
				);
				let twist_off = (next.twist.to_degrees() - pose.twist as f32).abs();
				let shoulder_off = (next.shoulder.to_degrees() - pose.shoulder_twist as f32).abs();
				total += 1;
				if twist_off < STEP_WITHIN_DEGREES && shoulder_off < STEP_WITHIN_DEGREES {
					close += 1;
				}
			}
			before = Some((*n, pose));
		}
	}
	eprintln!("{close} of {total} steps within {STEP_WITHIN_DEGREES} degrees");
	assert!(total > 8000, "{total} consecutive steps");
	assert!(close as f64 >= CLOSE_STEPS_SHARE * total as f64, "{close} of {total} steps are close");
}
