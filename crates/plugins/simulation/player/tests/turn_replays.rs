//! The body angle's turn law against the stock's per-update logs: the sprint reversal (a turn of 180 degrees every 70 updates with the
//! sprint key held, `reversal_sprint_da`, copied to `.local/golden/anim/player_motion/`), the walking reversal's steady steps and its
//! stops short of the facing (`reversal_walk_da`), and the aim turn of 100 degrees whose deferred rotation and weight the stock reported
//! (`anim_loco2`, tag `aim`). Skipped with a message when the golden runs are not on this machine.

use std::path::PathBuf;

use pz_core::local_config::repo_root;
use pz_player::logic::gait::Gait;
use pz_player::logic::keys::MoveKeys;
use pz_player::logic::turning::{BodyAngle, shortest_turn};
use serde_json::Value;

const TICK: f64 = 1.0 / 60.0;
const REVERSALS: &str = ".local/golden/anim/player_motion";
const AIM_TURN: &str = ".local/motion/anim_loco2-20261108T051933Z-dcd6e7/mod_output.jsonl";
/// The stock's body angle is within this many degrees of ours at every update of a turn with no clips (the steady step).
const STEADY_WITHIN_DEGREES: f64 = 0.5;

fn lines(path: PathBuf) -> Option<Vec<Value>> {
	let Ok(text) = std::fs::read_to_string(&path) else {
		println!("SKIP: {} is missing on this machine; nothing was compared", path.display());
		return None;
	};
	Some(text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect())
}

/// The angle the keys of a log row turn the body to, in radians (single precision, widened), or the row's own logged facing with no move key.
fn wanted_angle(row: &Value) -> f64 {
	let keys = row["keys"].as_str().unwrap_or("");
	let held = |letter: char| keys.contains(letter);
	let pressed = MoveKeys {
		forward: held('W'),
		backward: held('S'),
		left: held('A'),
		right: held('D'),
	};
	let running = held('P');
	pressed.wanted_angle(running).map_or(row["facing"].as_f64().unwrap(), f64::from)
}

/// `(facing, body)` in radians of every update of a reversal log.
fn reversal(name: &str) -> Option<Vec<(f64, f64)>> {
	let rows = lines(repo_root().join(REVERSALS).join(format!("{name}.jsonl")))?;
	Some(
		rows.iter()
			.filter(|row| row["kind"] == "update")
			.map(|row| (wanted_angle(row), row["body"].as_f64().unwrap()))
			.collect(),
	)
}

fn degrees_between(
	a: f64,
	b: f64,
) -> f64 {
	shortest_turn(a, b).to_degrees()
}

/// The sprint reversal: no turning clip plays at a sprint, the body arcs at 2.578 degrees an update (0.75 of the walking step) through the
/// whole turn of 180 degrees, always the negative way for the half turn, and ends on the facing. Run free from the start of each reversal.
#[test]
fn the_sprint_reversal_arcs_at_the_sprint_step_the_negative_way() {
	let Some(rows) = reversal("reversal_sprint_da") else {
		return;
	};
	let mut worst = 0.0_f64;
	let mut body = BodyAngle::facing(rows[0].1);
	for (index, &(facing, stock_body)) in rows.iter().enumerate().skip(1) {
		// the keys change every 70 updates: a reversal begins from the body the stock had at the update before
		if index % 70 == 0 {
			body = BodyAngle::facing(rows[index - 1].1);
		}
		body.turn_towards(facing, Some(Gait::Sprint), TICK);
		worst = worst.max(degrees_between(stock_body, body.angle).abs());
	}
	println!("sprint reversal: worst body error {worst:.3} degrees over {} updates", rows.len());
	assert!(worst < STEADY_WITHIN_DEGREES, "{worst}");
}

/// Each update of the walking reversal that the clips do not turn: the first update of a turn and the final approach step by the steady
/// 3.438 degrees, and the body stops short of the facing by what is left under a degree.
#[test]
fn the_walking_reversal_steps_steadily_at_its_start_and_stops_short_of_the_facing() {
	let Some(rows) = reversal("reversal_walk_da") else {
		return;
	};
	let mut checked = 0;
	let mut worst = 0.0_f64;
	for index in 1..rows.len() {
		let (facing, stock_body) = rows[index];
		let before = rows[index - 1].1;
		let left = degrees_between(before, facing).abs();
		let first_of_a_turn = degrees_between(rows[index - 1].0, facing).abs() > 1.0;
		let stops_or_ends = left < 5.0;
		if !(first_of_a_turn || stops_or_ends) {
			continue;
		}
		let mut body = BodyAngle::facing(before);
		body.turn_towards(facing, Some(Gait::Walk), TICK);
		worst = worst.max(degrees_between(stock_body, body.angle).abs());
		checked += 1;
	}
	println!("walking reversal: {checked} steady updates, worst body error {worst:.3} degrees");
	assert!(checked > 40);
	assert!(worst < STEADY_WITHIN_DEGREES, "{worst}");
}

/// The stock's aim turn of 100 degrees, update by update: the body steps by `(1 - w) steady + w rotation` with the weight and the deferred
/// rotation of the update before, to a hundredth of a degree from the first weight to the full weight and the ease at the end.
#[test]
fn the_aim_turn_follows_the_weight_and_the_rotation_of_the_update_before() {
	let Some(rows) = lines(repo_root().join(AIM_TURN)) else {
		return;
	};
	let aim: Vec<&Value> =
		rows.iter().filter(|row| row["who"] == "player" && row["tag"] == "aim").collect();
	assert!(aim.len() > 40);
	let (mut worst, mut compared) = (0.0_f64, 0);
	for pair in aim.windows(2) {
		let (before, now) = (pair[0], pair[1]);
		if before["aa"].as_f64() == Some(45.0) {
			continue; // standing before the aim began
		}
		let target = now["ang"].as_f64().unwrap().to_radians();
		let clip = (before["dad"].as_f64().unwrap().to_radians(), before["daw"].as_f64().unwrap());
		let mut body = BodyAngle::facing(before["aa"].as_f64().unwrap().to_radians());
		body.turn_towards_with_clips(target, None, TICK, Some(clip));
		let miss = degrees_between(now["aa"].as_f64().unwrap().to_radians(), body.angle).abs();
		if miss > 0.1 {
			println!(
				"update {}: stock {:.3} to {:.3}, ours {:.3}, target {:.3}, clip {clip:?}",
				now["n"],
				before["aa"],
				now["aa"],
				body.angle.to_degrees(),
				target.to_degrees()
			);
		}
		worst = worst.max(miss);
		compared += 1;
	}
	println!("aim turn: {compared} updates, worst body error {worst:.4} degrees");
	assert!(compared > 30);
	assert!(worst < 0.1, "{worst}");
}
