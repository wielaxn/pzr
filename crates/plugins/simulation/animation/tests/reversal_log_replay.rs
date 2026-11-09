//! The stock's recorded reversals (`reversal_walk_da`, `reversal_sprint_da`: position logs of the player-motion harness, copied to
//! `.local/golden/anim/player_motion/`) replayed through the animator with the variables of every update: the nodes and their weights
//! against the stock's tracks (animation-state AS-T16).

mod support;

use pz_animation::AnimationVariables;
use pz_core::local_config::repo_root;
use serde_json::Value;
use support::{Rig, media};

fn load(name: &str) -> Option<Vec<Value>> {
	let path = repo_root().join(format!(".local/golden/anim/player_motion/{name}.jsonl"));
	let text = std::fs::read_to_string(path).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str(line).ok())
			.filter(|row: &Value| row["kind"] == "update")
			.collect(),
	)
}

fn set_variables(
	variables: &mut AnimationVariables,
	recorded: &Value,
) {
	for (name, value) in recorded.as_object().expect("a variable table") {
		match value {
			Value::String(text) if text == "true" || text == "false" => {
				variables.set_flag(name, text == "true");
			}
			Value::String(text) => variables.set_text(name, text),
			Value::Number(number) => {
				variables.set_number(name, number.as_f64().unwrap_or(0.0) as f32)
			}
			_ => {}
		}
	}
}

/// The worst difference between our clip weights and the stock's tracks over `rows`, the update it is at.
fn replay(
	name: &str,
	rows: std::ops::Range<usize>,
) -> Option<(f32, usize)> {
	let (media, log) = (media()?, load(name)?);
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", pz_animation::logic::player_variables::player_defaults());
	{
		let mut variables = rig.variables(actor);
		set_variables(&mut variables, &log[0]["anim"]["vars"]);
	}
	for _ in 0..90 {
		rig.tick();
	}
	let mut worst = (0.0f32, 0);
	for (index, row) in log.iter().enumerate() {
		let was = rig.variables(actor).flag("isTurningAround");
		set_variables(&mut rig.variables(actor), &row["anim"]["vars"]);
		if !was && rig.variables(actor).flag("isTurningAround") {
			rig.runner
				.world
				.get::<&mut pz_animation::ReportedEvents>(actor)
				.unwrap()
				.report("Turn180Started");
		}
		rig.tick();
		if !rows.contains(&index) {
			continue;
		}
		let ours = rig.clip_weights(actor);
		let mut recorded: Vec<(String, f32)> = Vec::new();
		for track in row["anim"]["tracks"].as_array().unwrap() {
			let (clip, weight) = (
				track["clip"].as_str().unwrap().to_owned(),
				track["weight"].as_f64().unwrap() as f32,
			);
			match recorded.iter_mut().find(|(known, _)| *known == clip) {
				Some((_, total)) => *total += weight,
				None => recorded.push((clip, weight)),
			}
		}
		for (clip, weight) in ours.iter().chain(&recorded) {
			let find = |list: &[(String, f32)]| {
				list.iter()
					.find(|(known, _)| known.eq_ignore_ascii_case(clip))
					.map_or(0.0, |(_, w)| *w)
			};
			let miss = (find(&ours) - find(&recorded)).abs();
			if miss > worst.0 {
				worst = (miss, index);
			}
			let _ = weight;
		}
	}
	Some(worst)
}

/// The walking reversals: D to A and back, 70 updates apart. Each turn-around, from the key flip to the walk that rises again.
#[test]
fn the_walking_reversals_play_the_recorded_nodes() {
	let Some((worst, at)) = replay("reversal_walk_da", 60..260) else {
		return;
	};
	eprintln!("walk reversals: worst weight difference {worst:.3} at update {at}");
	assert!(worst < 0.1, "{worst} at update {at}");
}

/// The sprint reversals: the stock plays no turn-around clip at the sprint (the weights stay the sprint field's).
#[test]
fn the_sprint_reversals_play_no_turn_clip() {
	let Some((worst, at)) = replay("reversal_sprint_da", 60..260) else {
		return;
	};
	eprintln!("sprint reversals: worst weight difference {worst:.3} at update {at}");
	assert!(worst < 0.1, "{worst} at update {at}");
}
