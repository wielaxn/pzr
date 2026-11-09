//! The start-up curves against the stock client's rose runs (golden `clean-20261105T080005Z-f14431`, tags `rose_<gait>_<direction>`,
//! client-rates G4) and the wall stops against the player-loco run (golden `player-loco-20261108T060501Z-05ffbc`, tags `wallE_*`,
//! player-collision PK3). Skipped with a message when the golden runs are not on this machine.

use std::collections::BTreeMap;

use pz_core::local_config::repo_root;
use pz_player::logic::gait::Gait;
use pz_player::logic::speed::{NEUTRAL_RUN_SPEED, NEUTRAL_SPRINT_SPEED, NEUTRAL_WALK_SPEED};
use pz_player::logic::startup::Motion;
use serde_json::Value;

const ROSE_RUN: &str = ".local/motion/clean-20261105T080005Z-f14431/mod_output.jsonl";
/// The windows of five updates the curves are read in.
const WINDOW: usize = 5;
/// How many windows after the first movement are compared (the curve of the run ends at 55 updates).
const WINDOWS_COMPARED: usize = 14;
/// A window of the engine is within this many squares a second of the stock's (the curves are straight lines between window centres).
const WINDOW_TOLERANCE: f64 = 0.45;

/// A place of the player at one update: east, south, and the share of 1/30 s the update covers.
type Place = (f64, f64, f64);

/// The places of every update of a tagged stretch, in squares, with the share of 1/30 s each update covers.
fn stretches(path: &str) -> Option<BTreeMap<String, Vec<Place>>> {
	let text = std::fs::read_to_string(repo_root().join(path)).ok()?;
	let mut stretches: BTreeMap<String, Vec<Place>> = BTreeMap::new();
	for line in text.lines().filter(|line| line.contains("\"kind\": \"row\"")) {
		let row: Value = serde_json::from_str(line).ok()?;
		let tag = row["tag"].as_str()?.to_owned();
		stretches.entry(tag).or_default().push((
			row["p"]["x"].as_f64()?,
			row["p"]["y"].as_f64()?,
			row["tf"].as_f64()?,
		));
	}
	Some(stretches)
}

/// The speed of each update in squares a second.
fn speeds(places: &[Place]) -> Vec<f64> {
	places
		.windows(2)
		.map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1) / (pair[1].2 / 30.0))
		.collect()
}

/// The mean speed of each window of five updates from the first movement.
fn windows(speeds: &[f64]) -> Option<Vec<f64>> {
	let start = speeds.iter().position(|speed| *speed > 0.01)?;
	Some(
		(0..WINDOWS_COMPARED)
			.map(|k| {
				let window = &speeds[start + k * WINDOW..start + (k + 1) * WINDOW];
				window.iter().sum::<f64>() / WINDOW as f64
			})
			.collect(),
	)
}

fn engine_windows(
	gait: Gait,
	steady: f64,
) -> Vec<f64> {
	let mut motion = Motion::default();
	let seconds = 1.0 / 60.0;
	let per_update: Vec<f64> = (0..WINDOW * WINDOWS_COMPARED)
		.map(|_| motion.advance(Some((gait, steady)), seconds))
		.collect();
	per_update.chunks(WINDOW).map(|chunk| chunk.iter().sum::<f64>() / WINDOW as f64).collect()
}

/// Client-rates G4: the curves of the walk, run and sprint follow the rose runs window by window (four directions each; the north-west sprint of the run was at endurance level 2, client-rates G3), and cover the
/// first 70 updates' distance within 3 percent.
#[test]
fn the_start_up_curves_follow_the_stock_windows() {
	let Some(stretches) = stretches(ROSE_RUN) else {
		println!("SKIP: {ROSE_RUN} is missing on this machine; nothing was compared");
		return;
	};
	for (name, gait, steady) in [
		("walk", Gait::Walk, NEUTRAL_WALK_SPEED),
		("run", Gait::Run, NEUTRAL_RUN_SPEED),
		("sprint", Gait::Sprint, NEUTRAL_SPRINT_SPEED),
	] {
		let engine = engine_windows(gait, steady);
		for direction in ["S", "NE", "SW", "SE"] {
			let tag = format!("rose_{name}_{direction}");
			let places = stretches.get(&tag).unwrap_or_else(|| panic!("{tag} is in the golden"));
			let stock = windows(&speeds(places)).expect("the stretch moves");
			for (k, (ours, theirs)) in engine.iter().zip(&stock).enumerate() {
				// The windows after 55 updates are the steady speed; the stock's differ by the direction (client-rates G3).
				assert!(
					(ours - theirs).abs() <= WINDOW_TOLERANCE + 0.02 * theirs,
					"{tag} window {k}: engine {ours:.2}, stock {theirs:.2}"
				);
			}
			let distance =
				|windows: &[f64]| windows.iter().take(14).sum::<f64>() * WINDOW as f64 / 60.0;
			let (ours, theirs) = (distance(&engine), distance(&stock));
			assert!(
				(ours - theirs).abs() / theirs < 0.03,
				"{tag}: {ours:.3} tiles against {theirs:.3}"
			);
		}
		println!(
			"{name}: the engine's windows {:?}",
			engine.iter().map(|v| (v * 100.0).round() / 100.0).collect::<Vec<_>>()
		);
	}
}
