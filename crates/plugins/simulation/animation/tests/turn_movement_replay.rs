//! The movement of one update rebuilt from the tracks of the stock's player-motion captures (animation-clips AC16a, AC16b): every live track
//! with its clip time and weight, composed per track by `update_movement`, turned by the logged body angle, against the logged movement.
//! 22,331 of 22,335 rows with a turn clip and only run, walk and turn clips live agree within 1e-4 tile in the specification's own count,
//! and 33,792 of 33,814 rows with a run or walk clip only. Skipped when the captures or the install are missing.

mod support;

use pz_animation::RootMotion;
use pz_animation::install::load_clip_store;
use pz_animation::logic::root_motion::update_movement;
use pz_animation::types::TrackStep;
use pz_core::local_config::repo_root;
use serde_json::Value;
use support::media;

const CAPTURES: [&str; 6] = ["circle-a", "circle-b", "core-b", "core-c", "mash-a", "owner2-a"];

/// A track lighter than this is not live (AC16a).
const MIN_WEIGHT: f64 = 0.001;

/// A row agrees when the movement is within this many tiles of the logged one.
const AGREES_WITHIN_TILES: f32 = 1e-4;

/// The least share of the rows of each kind that must agree (the specification's counts are 99.98 and 99.93 percent).
const LEAST_SHARE: f64 = 0.999;

const PLAIN_CLIPS: [&str; 3] = ["Bob_Run", "Bob_Walk", "Bob_WalkSlow"];
const TURN_STATE: &str = "turningMovement180";
const PLAIN_STATE: &str = "run";
const TURN_BONE: (&str, &str) = ("Bip01", "Z");
const PLAIN_BONE: (&str, &str) = ("Translation_Data", "Y");

/// A track of a logged row: its layer, clip, clip time and weight.
struct Logged {
	layer: usize,
	clip: String,
	time: f32,
	weight: f32,
}

fn tracks_of(row: &Value) -> Vec<Logged> {
	row["anim"]["tracks"]
		.as_array()
		.map(|tracks| {
			tracks
				.iter()
				.filter(|track| track["weight"].as_f64().unwrap_or(0.0) > MIN_WEIGHT)
				.map(|track| Logged {
					layer: track["layer"].as_u64().unwrap_or(0) as usize,
					clip: track["clip"].as_str().unwrap_or_default().to_owned(),
					time: track["time"].as_f64().unwrap_or(0.0) as f32,
					weight: track["weight"].as_f64().unwrap_or(0.0) as f32,
				})
				.collect()
		})
		.unwrap_or_default()
}

fn is_turn_clip(clip: &str) -> bool {
	clip.ends_with("180L")
		|| clip.ends_with("180R")
		|| clip.contains("Turn180")
		|| clip.contains("Turn90")
}

/// The time the same track had in the update before: a little less than now, near the clip's end when a looping track wrapped, 0 for a new
/// track.
fn previous_time(
	track: &Logged,
	before: &[Logged],
	duration: f32,
) -> f32 {
	before
		.iter()
		.filter(|other| other.clip == track.clip && other.layer == track.layer)
		.filter(|other| {
			(track.time - 0.06 <= other.time && other.time <= track.time + 1e-6)
				|| (other.time > track.time && other.time >= duration - 0.06 && track.time < 0.06)
		})
		.map(|other| other.time)
		.max_by(|a, b| {
			let key = |time: f32| {
				if time <= track.time {
					time
				} else {
					time - duration
				}
			};
			key(*a).total_cmp(&key(*b))
		})
		.unwrap_or(0.0)
}

fn step_of(
	track: &Logged,
	before: &[Logged],
	duration: f32,
) -> TrackStep {
	let turn = is_turn_clip(&track.clip);
	let from = previous_time(track, before, duration);
	let (bone, axis) = if turn {
		TURN_BONE
	} else {
		PLAIN_BONE
	};
	TrackStep {
		layer: track.layer,
		state: if turn {
			TURN_STATE
		} else {
			PLAIN_STATE
		}
		.to_owned(),
		node: 0,
		primary: true,
		node_started: false,
		finished: false,
		end_reached: false,
		ended: turn && track.time >= duration - 1e-5,
		leaving: false,
		priority: 0,
		clip: track.clip.clone(),
		from,
		to: track.time,
		wrapped: from > track.time,
		weight: track.weight,
		root_bone_weight: 1.0,
		deferred_bone: bone.to_owned(),
		deferred_axis: axis.to_owned(),
		use_deferred_movement: true,
		use_deferred_rotation: turn,
		deferred_rotation_scale: 1.0,
		reversed: false,
	}
}

fn rows_of(path: &std::path::Path) -> std::collections::BTreeMap<u64, Value> {
	let text = std::fs::read_to_string(path).unwrap_or_default();
	text.lines()
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|line| line["kind"] == "update")
		.filter_map(|line| Some((line["su"].as_u64()?, line)))
		.collect()
}

/// `(rows, rows within the tolerance)` of the rows with a turn clip, and the same for the rows with run or walk clips only.
#[derive(Default)]
struct Counts {
	turn: (usize, usize),
	steady: (usize, usize),
}

#[test]
fn the_movement_of_every_update_is_rebuilt_from_the_logged_tracks() {
	let Some(media) = media() else {
		return;
	};
	let Ok(clips) = load_clip_store(&media, &["Bob"], 4) else {
		return;
	};
	let mut counts = Counts::default();
	let mut seen_any = false;
	for capture in CAPTURES {
		let Ok(entries) =
			std::fs::read_dir(repo_root().join(format!(".local/golden/player_motion/{capture}")))
		else {
			continue;
		};
		let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
		paths.sort();
		for path in paths.iter().filter(|path| path.extension().is_some_and(|e| e == "jsonl")) {
			seen_any = true;
			let rows = rows_of(path);
			for (update, row) in &rows {
				let Some(before) = update.checked_sub(1).and_then(|n| rows.get(&n)) else {
					continue;
				};
				let (Some(logged), Some(body)) =
					(row["anim"]["root_motion"].as_array(), row["body"].as_f64())
				else {
					continue;
				};
				let tracks = tracks_of(row);
				let live: Vec<&Logged> = tracks.iter().collect();
				if live.is_empty() || live.iter().any(|track| clips.clip(&track.clip).is_none()) {
					continue;
				}
				if !live.iter().all(|track| {
					PLAIN_CLIPS.contains(&track.clip.as_str()) || is_turn_clip(&track.clip)
				}) {
					continue;
				}
				let previous = tracks_of(before);
				let steps: Vec<TrackStep> = tracks
					.iter()
					.map(|track| {
						step_of(track, &previous, clips.duration(&track.clip).unwrap_or(0.0))
					})
					.collect();
				let local = update_movement(&steps, &clips);
				let motion = RootMotion {
					local,
					..RootMotion::default()
				};
				let world = motion.in_world(body as f32);
				let error = (world[0] - logged[0].as_f64().unwrap_or(0.0) as f32)
					.hypot(world[1] - logged[1].as_f64().unwrap_or(0.0) as f32);
				let kind = if live.iter().any(|track| is_turn_clip(&track.clip)) {
					&mut counts.turn
				} else {
					&mut counts.steady
				};
				kind.0 += 1;
				kind.1 += usize::from(error < AGREES_WITHIN_TILES);
			}
		}
	}
	if !seen_any {
		eprintln!("skipped: no player-motion captures");
		return;
	}
	eprintln!(
		"turn rows {} of {} within 1e-4 tile, steady rows {} of {}",
		counts.turn.1, counts.turn.0, counts.steady.1, counts.steady.0
	);
	assert!(counts.turn.0 > 20_000, "{} rows with a turn clip", counts.turn.0);
	assert!(counts.turn.1 as f64 >= LEAST_SHARE * counts.turn.0 as f64);
	assert!(counts.steady.1 as f64 >= LEAST_SHARE * counts.steady.0 as f64);
}
