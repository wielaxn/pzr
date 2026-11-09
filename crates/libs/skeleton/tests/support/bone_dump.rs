//! The stock's bone dumps (`.local/golden/player_motion/pose-*/bones/*.json`, spec animation-clips AC19): per bone the final local and model
//! matrices, per live track its own local matrix of every bone with its weights, and the animation player's angle variables.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use pz_skeleton::{BoneSpec, BoneTransform, Mat4, Skeleton};
use serde_json::Value;

/// A live track of a dump.
pub struct DumpTrack {
	pub weight: f32,
	pub bone_weights: Vec<f32>,
	pub pose: Vec<BoneTransform>,
}

/// The angle variables a dump holds.
pub struct DumpPlayer {
	pub shoulder_twist_angle: f32,
	pub shoulder_twist_weight: f32,
	pub allows_twist: bool,
	pub aiming: bool,
}

pub struct BoneDump {
	pub name: String,
	pub skeleton: Skeleton,
	/// The stock's final local and model matrices per bone.
	pub locals: Vec<BoneTransform>,
	pub models: Vec<Mat4>,
	pub tracks: Vec<DumpTrack>,
	pub player: DumpPlayer,
}

/// The folder of one golden session, or `None` (the test skips) when the golden outputs are not on this machine.
pub fn golden_folder(session: &str) -> Option<PathBuf> {
	let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../../../.local/golden/player_motion")
		.join(session)
		.join("bones");
	folder.is_dir().then_some(folder)
}

/// The dumps of a session, in name order, without the `_bg` background captures.
pub fn dump_paths(folder: &Path) -> Vec<PathBuf> {
	let mut paths: Vec<PathBuf> = std::fs::read_dir(folder)
		.expect("the folder reads")
		.filter_map(|entry| entry.ok().map(|entry| entry.path()))
		.filter(|path| {
			let name = path
				.file_name()
				.and_then(|name| name.to_str())
				.unwrap_or("");
			name.ends_with(".json") && !name.ends_with("_bg.json")
		})
		.collect();
	paths.sort();
	paths
}

/// A 16-number matrix of a dump: the fields `m00 m01 m02 m03 m10 ...` in order, which read by rows are the column-vector matrix
/// (translation in the last column); the stock's own layout is its transpose.
fn matrix(value: &Value) -> Mat4 {
	let numbers: Vec<f32> = value
		.as_array()
		.expect("an array")
		.iter()
		.map(|n| n.as_f64().expect("a number") as f32)
		.collect();
	Mat4::from_cols_array(&numbers.try_into().expect("sixteen numbers")).transpose()
}

fn numbers(value: &Value) -> Vec<f32> {
	value
		.as_array()
		.expect("an array")
		.iter()
		.map(|n| n.as_f64().expect("a number") as f32)
		.collect()
}

pub fn load(path: &Path) -> BoneDump {
	let json: Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the dump reads"))
		.expect("the dump is JSON");
	let bones = json["bones"].as_array().expect("bones");
	let skeleton = Skeleton::new(
		bones
			.iter()
			.map(|bone| BoneSpec {
				name: bone["name"].as_str().expect("a name").to_owned(),
				parent: bone["parent"]
					.as_i64()
					.filter(|parent| *parent >= 0)
					.map(|parent| parent as usize),
				rest: Mat4::IDENTITY,
			})
			.collect(),
	)
	.expect("parents come first");
	let tracks = json["tracks"]
		.as_array()
		.map(|tracks| {
			tracks
				.iter()
				.map(|track| DumpTrack {
					weight: track["weight"].as_f64().expect("a weight") as f32,
					bone_weights: numbers(&track["bw"]),
					pose: track["loc"]
						.as_array()
						.expect("locals")
						.iter()
						.map(|local| BoneTransform::from_matrix(matrix(local)))
						.collect(),
				})
				.collect()
		})
		.unwrap_or_default();
	let player = &json["player"];
	BoneDump {
		name: path
			.file_stem()
			.and_then(|name| name.to_str())
			.unwrap_or("")
			.to_owned(),
		skeleton,
		locals: bones
			.iter()
			.map(|bone| BoneTransform::from_matrix(matrix(&bone["local"])))
			.collect(),
		models: bones.iter().map(|bone| matrix(&bone["model"])).collect(),
		tracks,
		player: DumpPlayer {
			shoulder_twist_angle: player["shoulderTwistAngle"].as_f64().expect("an angle") as f32,
			shoulder_twist_weight: player["shoulderTwistWeight"].as_f64().expect("a weight") as f32,
			allows_twist: player["characterAllowsTwist"].as_bool().expect("a flag"),
			aiming: player["aiming"].as_bool().expect("a flag"),
		},
	}
}
