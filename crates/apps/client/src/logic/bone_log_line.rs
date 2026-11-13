//! The lines of the bone log (`--bone-log`) and the files of the bone dump (`--bone-dump`).
//!
//! The log is `bones.jsonl`: a header line, then one line for each noted update.
//!
//! ```text
//! {"kind":"header","format":"pzr-bone-log/1","bones":[{"i":0,"name":"Dummy01","parent":-1},...],"every":1,"updates_per_second":60,...}
//! {"kind":"bones","n":1234,"ms":20533,"frame":1500,"player":{...},"local":[[16 numbers],...],"model":[[16 numbers],...],
//!  "tracks":[{"name":"Bob_IdleAim1Hand","layer":0,"weight":1.0,"time":0.0035,"bw":[...]},...]}
//! ```
//!
//! `n` is the update's number in the position log (`--position-log`): row `n` of that log and the line `n` of this one are the same update.
//! A dump is the stock agent's file (`docs/parity/oracle.md`, "Bone dumps"): `{"player":{...},"bones":[{"i","name","parent","twist","w",
//! "model","local"}...],"tracks":[{"name","layer","weight","time","bw","loc"}...]}`, with one more key `update`, so the same checker reads it
//! (`tools/parity/player_motion/twist_check.py`). A matrix is its 16 numbers in rows, the translation in the numbers 3, 7 and 11.

use std::fmt::Write;

use pz_animation::logic::mixed_tracks::BoneMatrices;

use crate::types::bone_sample::{BoneNames, BoneSample, PlayerAngles, TrackSample};

/// The name of the log's format, the `format` of the header.
pub const FORMAT: &str = "pzr-bone-log/1";

/// Digits kept after the point in the log: a hundred-thousandth is far below what a pixel of a bone shows. A dump keeps the whole number.
const LOG_DIGITS: usize = 5;

/// How the numbers of a record are written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Digits {
	/// Rounded and trimmed (the log, which is long).
	Rounded,
	/// The number as it is (the dump, which is checked to the matrix element).
	Whole,
}

fn push_number(
	out: &mut String,
	value: f32,
	digits: Digits,
) {
	let value = if value.is_finite() {
		value
	} else {
		0.0
	};
	match digits {
		Digits::Whole => {
			let _ = write!(out, "{value}");
		}
		Digits::Rounded => {
			let start = out.len();
			let _ = write!(out, "{value:.LOG_DIGITS$}");
			let kept = out[start..].trim_end_matches('0').trim_end_matches('.').len();
			out.truncate(start + kept);
			if &out[start..] == "-0" {
				out.truncate(start);
				out.push('0');
			}
		}
	}
}

fn push_numbers(
	out: &mut String,
	values: &[f32],
	digits: Digits,
) {
	out.push('[');
	for (index, value) in values.iter().enumerate() {
		if index > 0 {
			out.push(',');
		}
		push_number(out, *value, digits);
	}
	out.push(']');
}

fn push_matrices<'a>(
	out: &mut String,
	matrices: impl Iterator<Item = &'a [f32; 16]>,
	digits: Digits,
) {
	out.push('[');
	for (index, matrix) in matrices.enumerate() {
		if index > 0 {
			out.push(',');
		}
		push_numbers(out, matrix, digits);
	}
	out.push(']');
}

fn push_text(
	out: &mut String,
	text: &str,
) {
	let _ = write!(out, "{}", serde_json::Value::from(text));
}

fn push_player(
	out: &mut String,
	player: &PlayerAngles,
	digits: Digits,
) {
	out.push_str("\"player\":{");
	for (name, value) in [
		("angle", player.angle),
		("targetAngle", player.target_angle),
		("twistAngle", player.twist_angle),
		("shoulderTwistAngle", player.shoulder_twist_angle),
		("targetTwistAngle", player.target_twist_angle),
		("shoulderTwistWeight", player.shoulder_twist_weight),
	] {
		let _ = write!(out, "\"{name}\":");
		push_number(out, value, digits);
		out.push(',');
	}
	let _ = write!(
		out,
		"\"characterAllowsTwist\":{},\"aiming\":{},\"forwardX\":",
		player.character_allows_twist, player.aiming
	);
	push_number(out, player.target_angle.cos(), digits);
	out.push_str(",\"forwardY\":");
	push_number(out, player.target_angle.sin(), digits);
	out.push('}');
}

fn push_track(
	out: &mut String,
	track: &TrackSample,
	digits: Digits,
) {
	out.push_str("{\"name\":");
	push_text(out, &track.clip);
	let _ = write!(out, ",\"layer\":{},\"weight\":", track.layer);
	push_number(out, track.weight, digits);
	out.push_str(",\"time\":");
	push_number(out, track.time, digits);
	out.push_str(",\"bw\":");
	push_numbers(out, &track.bone_weights, digits);
	if !track.locals.is_empty() {
		out.push_str(",\"loc\":");
		push_matrices(out, track.locals.iter(), digits);
	}
	out.push('}');
}

fn push_tracks(
	out: &mut String,
	tracks: &[TrackSample],
	digits: Digits,
) {
	out.push_str("\"tracks\":[");
	for (index, track) in tracks.iter().enumerate() {
		if index > 0 {
			out.push(',');
		}
		push_track(out, track, digits);
	}
	out.push(']');
}

fn parent_number(parent: Option<usize>) -> i64 {
	parent.map_or(-1, |parent| parent as i64)
}

/// What a log's header says of the run.
pub struct HeaderFacts {
	pub every: u32,
	pub updates_per_second: f64,
	pub started_unix_ms: u64,
}

/// The header line of a log.
pub fn header_line(
	facts: &HeaderFacts,
	names: &BoneNames,
) -> String {
	let mut out = String::new();
	let _ = write!(out, "{{\"kind\":\"header\",\"format\":\"{FORMAT}\",\"bones\":[");
	for (bone, name) in names.names.iter().enumerate() {
		if bone > 0 {
			out.push(',');
		}
		let _ = write!(out, "{{\"i\":{bone},\"name\":");
		push_text(&mut out, name);
		let _ = write!(out, ",\"parent\":{}}}", parent_number(names.parents[bone]));
	}
	let _ = write!(
		out,
		"],\"every\":{},\"updates_per_second\":{},\"started_unix_ms\":{}}}",
		facts.every, facts.updates_per_second, facts.started_unix_ms
	);
	out
}

/// Where in the run a record was noted.
pub struct WhenNoted {
	pub wall_ms: u64,
	pub frame: u64,
}

/// The line of one noted update.
pub fn record_line(
	sample: &BoneSample,
	when: &WhenNoted,
) -> String {
	let mut out = String::new();
	let _ = write!(
		out,
		"{{\"kind\":\"bones\",\"n\":{},\"ms\":{},\"frame\":{},",
		sample.update, when.wall_ms, when.frame
	);
	push_player(&mut out, &sample.player, Digits::Rounded);
	out.push_str(",\"local\":");
	push_matrices(&mut out, sample.bones.iter().map(|bone| &bone.local), Digits::Rounded);
	out.push_str(",\"model\":");
	push_matrices(&mut out, sample.bones.iter().map(|bone| &bone.model), Digits::Rounded);
	out.push(',');
	push_tracks(&mut out, &sample.tracks, Digits::Rounded);
	out.push('}');
	out
}

fn push_bone(
	out: &mut String,
	bone: usize,
	names: &BoneNames,
	matrices: &BoneMatrices,
) {
	let _ = write!(out, "{{\"i\":{bone},\"name\":");
	push_text(out, &names.names[bone]);
	let _ = write!(out, ",\"parent\":{},\"model\":", parent_number(names.parents[bone]));
	push_numbers(out, &matrices.model, Digits::Whole);
	out.push_str(",\"local\":");
	push_numbers(out, &matrices.local, Digits::Whole);
	out.push('}');
}

/// The file of one dumped update, in the stock agent's shape.
pub fn dump_text(
	sample: &BoneSample,
	names: &BoneNames,
) -> String {
	let mut out = String::new();
	let _ = write!(out, "{{\"update\":{},", sample.update);
	push_player(&mut out, &sample.player, Digits::Whole);
	out.push_str(",\"bones\":[");
	for (bone, matrices) in sample.bones.iter().enumerate() {
		if bone > 0 {
			out.push(',');
		}
		push_bone(&mut out, bone, names, matrices);
	}
	out.push_str("],");
	push_tracks(&mut out, &sample.tracks, Digits::Whole);
	out.push_str("}\n");
	out
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::Value;

	fn identity() -> [f32; 16] {
		let mut matrix = [0.0; 16];
		for diagonal in [0, 5, 10, 15] {
			matrix[diagonal] = 1.0;
		}
		matrix[3] = 0.123_456_79;
		matrix
	}

	fn names() -> BoneNames {
		BoneNames {
			names: vec!["Root".to_owned(), "Child".to_owned()],
			parents: vec![None, Some(0)],
		}
	}

	fn sample(with_locals: bool) -> BoneSample {
		BoneSample {
			update: 7,
			player: PlayerAngles {
				angle: 0.5,
				target_angle: 0.0,
				twist_angle: -0.25,
				shoulder_twist_angle: 0.125,
				target_twist_angle: 1.0,
				shoulder_twist_weight: 1.0,
				character_allows_twist: true,
				aiming: true,
			},
			bones: vec![
				BoneMatrices {
					local: identity(),
					model: identity()
				};
				2
			],
			tracks: vec![TrackSample {
				clip: "Bob_IdleAim1Hand".to_owned(),
				layer: 0,
				weight: 1.0,
				time: 0.0035,
				bone_weights: vec![1.0, 1.0],
				locals: if with_locals {
					vec![identity(); 2]
				} else {
					Vec::new()
				},
			}],
		}
	}

	#[test]
	fn a_log_line_rounds_and_trims_its_numbers_and_keeps_the_update_number() {
		let line = record_line(
			&sample(false),
			&WhenNoted {
				wall_ms: 12,
				frame: 3,
			},
		);
		let value: Value = serde_json::from_str(&line).expect("JSON");
		assert_eq!((value["kind"].as_str(), value["n"].as_u64()), (Some("bones"), Some(7)));
		assert_eq!(value["local"][0][3], 0.12346);
		assert_eq!(value["local"][0][0], 1);
		assert_eq!(value["local"].as_array().unwrap().len(), 2);
		assert!(
			value["tracks"][0].get("loc").is_none(),
			"the live log leaves out the own matrices"
		);
	}

	#[test]
	fn a_dump_has_the_shape_of_the_stock_agents_file() {
		let text = dump_text(&sample(true), &names());
		let value: Value = serde_json::from_str(&text).expect("JSON");
		assert_eq!(value["bones"][1]["name"], "Child");
		assert_eq!(value["bones"][1]["parent"], 0);
		assert_eq!(value["bones"][0]["parent"], -1);
		assert_eq!(value["bones"][0]["local"].as_array().unwrap().len(), 16);
		assert_eq!(value["tracks"][0]["loc"].as_array().unwrap().len(), 2);
		assert_eq!(value["tracks"][0]["bw"].as_array().unwrap().len(), 2);
		for key in [
			"angle",
			"shoulderTwistAngle",
			"shoulderTwistWeight",
			"characterAllowsTwist",
			"aiming",
			"forwardX",
		] {
			assert!(value["player"].get(key).is_some(), "{key}");
		}
		assert_eq!(value["bones"][0]["local"][3].as_f64().unwrap() as f32, 0.123_456_79);
	}

	#[test]
	fn the_header_names_every_bone_with_its_parent() {
		let header = header_line(
			&HeaderFacts {
				every: 2,
				updates_per_second: 60.0,
				started_unix_ms: 0,
			},
			&names(),
		);
		let value: Value = serde_json::from_str(&header).expect("JSON");
		assert_eq!(value["format"], FORMAT);
		assert_eq!(value["bones"][1]["parent"], 0);
		assert_eq!(value["every"], 2);
	}
}
