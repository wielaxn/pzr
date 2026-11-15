//! The movement of the stock's aiming player, update by update, against the root motion of the tracks it recorded (animation-clips AC12,
//! AC16; player-aiming AIM-S8). Three facts, each checked on the stock's own logs:
//!
//! 1. the strafe clips of the root layer move the body, and the aim layer's idle clip, which lists no root bone, moves nothing and leaves
//!    the whole budget to them (with the aim layer's full weight on the root bone the body would not move at all);
//! 2. the side movement of a clip runs to the character's left;
//! 3. the speed is the clips' travel: the recorded place of an update is the place before plus the clips' step, to the grid of the stock's
//!    32-bit floats. The stock keeps its places in floats, which at these coordinates (about 10,000) are 1/1024 tile apart, so a step of
//!    0.0120 tile is recorded as 12/1024 and one of 0.0085 as 9/1024: the measured speeds of the aiming grid (0.9944 and 0.746 against
//!    the clips' 1.020 and 0.721) are that rounding, not a different travel.
//!
//! The logs are the motion oracle's aim captures (`.local/golden/player_motion/aim-a` and `aim-b`, position logs of the stock with the
//! per-update tracks); the test skips when they are missing.

mod support;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_animation::logic::root_bone_weight::set_root_bone_weights;
use pz_animation::logic::root_motion::update_movement;
use pz_animation::types::TrackStep;
use pz_animation::{AnimationLibrary, ClipStore, RootMotion};
use pz_core::local_config::repo_root;
use serde_json::Value;
use support::media;

/// The spacing of 32-bit floats between 8,192 and 16,384, where the captures' places are.
const FLOAT_GRID: f32 = 1.0 / 1024.0;
/// The updates of a scenario before this one are the start-up and the blend between nodes; the steady part is compared.
const STEADY_FROM_UPDATE: usize = 40;
const COMPARED_UPDATES: usize = 80;
/// The share of the steady updates that must land on the clips' prediction (the others are the hitches of the stock's real frame time).
const LEAST_EXACT_SHARE: f32 = 0.9;
/// The aim layer's state and node in the stock's player set.
const AIM_STATE: &str = "aim-strafe";
const AIM_NODE: &str = "aim";

fn golden_sets() -> Vec<PathBuf> {
	["aim-a", "aim-b"]
		.iter()
		.map(|set| repo_root().join(".local/golden/player_motion").join(set))
		.filter(|path| path.is_dir())
		.collect()
}

fn scenarios(set: &Path) -> Vec<PathBuf> {
	let mut files: Vec<PathBuf> = std::fs::read_dir(set)
		.map(|dir| dir.filter_map(|entry| entry.ok()).map(|entry| entry.path()).collect())
		.unwrap_or_default();
	files.retain(|path| {
		let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
		name.starts_with("aim_") && name.ends_with(".jsonl") && !name.contains('@')
	});
	files.sort();
	files
}

/// A recorded track: its clip, time and weight.
type Recorded = (String, f32, f32);

/// The recorded tracks of an update by `(layer, index)`.
fn tracks_of(update: &Value) -> HashMap<(u64, u64), Recorded> {
	update["anim"]["tracks"]
		.as_array()
		.map(|tracks| {
			tracks
				.iter()
				.map(|track| {
					(
						(track["layer"].as_u64().unwrap(), track["index"].as_u64().unwrap()),
						(
							track["clip"].as_str().unwrap().to_owned(),
							track["time"].as_f64().unwrap() as f32,
							track["weight"].as_f64().unwrap() as f32,
						),
					)
				})
				.collect()
		})
		.unwrap_or_default()
}

/// How the root bone weight of the aim layer's tracks is set.
#[derive(Clone, Copy, PartialEq)]
enum RootWeights {
	/// From the node's bone weights, as the engine does.
	FromData,
	/// 1 on every layer: the aim layer's idle clip spends the budget.
	AllOnes,
}

/// The steps of the recorded tracks between two updates, as the animation plugin reports them.
fn steps_between(
	before: &HashMap<(u64, u64), Recorded>,
	now: &HashMap<(u64, u64), Recorded>,
) -> Vec<TrackStep> {
	let mut steps = Vec::new();
	for (&(layer, index), (clip, time, weight)) in now {
		let Some((_, from, _)) = before.get(&(layer, index)) else {
			continue;
		};
		steps.push(TrackStep {
			layer: layer as usize,
			state: if layer == 0 {
				"strafe".into()
			} else {
				AIM_STATE.into()
			},
			node: 0,
			primary: false,
			node_started: false,
			finished: false,
			end_reached: false,
			ended: false,
			leaving: false,
			priority: 5,
			clip: clip.clone(),
			from: *from,
			to: *time,
			wrapped: time < from,
			weight: *weight,
			root_bone_weight: 1.0,
			deferred_bone: "Translation_Data".into(),
			deferred_axis: "Y".into(),
			use_deferred_movement: true,
			use_deferred_rotation: false,
			deferred_rotation_scale: 1.0,
			reversed: false,
		});
	}
	steps
}

fn point(
	update: &Value,
	field: &str,
) -> [f32; 2] {
	let value = &update[field];
	[value[0].as_f64().unwrap() as f32, value[1].as_f64().unwrap() as f32]
}

/// The share of the steady updates of a scenario whose recorded place is the previous one plus the clips' step.
fn exact_share(
	path: &Path,
	clips: &ClipStore,
	library: &AnimationLibrary,
	weights: RootWeights,
	side_to_the_right: f32,
) -> Option<f32> {
	let text = std::fs::read_to_string(path).ok()?;
	let updates: Vec<Value> = text
		.lines()
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|row| row["kind"] == "update")
		.collect();
	let kind = library.kind("player")?;
	let aim_node = kind.set.state(AIM_STATE)?.nodes.iter().position(|n| n.name == AIM_NODE)?;
	let skeleton = clips.skeleton()?;
	let (mut exact, mut count) = (0usize, 0usize);
	let last = (STEADY_FROM_UPDATE + COMPARED_UPDATES).min(updates.len());
	for index in STEADY_FROM_UPDATE..last {
		let (before, now) = (&updates[index - 1], &updates[index]);
		let (a, b) = (point(before, "pos"), point(now, "pos"));
		let mut steps = steps_between(&tracks_of(before), &tracks_of(now));
		for step in steps.iter_mut().filter(|step| step.layer > 0) {
			step.node = aim_node;
		}
		if weights == RootWeights::FromData {
			set_root_bone_weights(&mut steps, kind, skeleton);
		}
		let local = update_movement(&steps, clips);
		let motion = RootMotion {
			local: [local[0] * side_to_the_right, local[1]],
			seconds: 1.0 / 60.0,
			..RootMotion::default()
		};
		let world = motion.in_world(now["body"].as_f64().unwrap() as f32);
		let predicted = [a[0] + world[0], a[1] + world[1]];
		let hit = (predicted[0] - b[0]).abs().max((predicted[1] - b[1]).abs()) <= FLOAT_GRID;
		exact += usize::from(hit);
		count += 1;
	}
	(count > 20).then(|| exact as f32 / count as f32)
}

struct Setup {
	clips: ClipStore,
	library: AnimationLibrary,
	files: Vec<PathBuf>,
}

fn setup() -> Option<Setup> {
	let media = media()?;
	let files: Vec<PathBuf> = golden_sets().iter().flat_map(|set| scenarios(set)).collect();
	if files.is_empty() {
		eprintln!("skipped: no aim captures");
		return None;
	}
	Some(Setup {
		clips: pz_animation::install::load_clip_store(&media, &["Bob"], 4).expect("the clips read"),
		library: pz_animation::install::load_animation_library(&media, &["player"])
			.expect("the animation data reads"),
		files,
	})
}

fn least_share(
	setup: &Setup,
	weights: RootWeights,
	side_to_the_right: f32,
) -> f32 {
	setup
		.files
		.iter()
		.filter_map(|path| {
			exact_share(path, &setup.clips, &setup.library, weights, side_to_the_right)
		})
		.fold(1.0, f32::min)
}

#[test]
fn the_strafe_clips_move_the_body_by_their_travel_with_the_side_to_the_left() {
	let Some(setup) = setup() else {
		return;
	};
	let share = least_share(&setup, RootWeights::FromData, 1.0);
	eprintln!(
		"the least share of updates on the clips' prediction over {} scenarios: {share:.3}",
		setup.files.len()
	);
	assert!(share >= LEAST_EXACT_SHARE, "{share}");
}

#[test]
fn with_the_side_to_the_right_the_clips_do_not_follow_the_body() {
	let Some(setup) = setup() else {
		return;
	};
	let share = least_share(&setup, RootWeights::FromData, -1.0);
	eprintln!("side to the right: the least share is {share:.3}");
	assert!(share < 0.2, "{share}");
}

#[test]
fn the_aim_layer_with_full_root_weight_would_hold_the_body_still() {
	let Some(setup) = setup() else {
		return;
	};
	let share = least_share(&setup, RootWeights::AllOnes, 1.0);
	eprintln!("aim layer at full root weight: the least share is {share:.3}");
	assert!(share < 0.2, "{share}");
}
