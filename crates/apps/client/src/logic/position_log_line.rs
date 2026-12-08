//! The lines of the position log (`--position-log`): JSON, one to a line. The first is the header, then one for each noted update, and a
//! last one when the run ends in order.
//!
//! An update line:
//! `{"kind":"update","n":1234,"ms":20533,"frame":1500,"keys":"WD","gait":"walk","sneak":false,"aim":false,"pos":[x,y,z],`
//! `"drawn":[x,y,z],"drawn_facing":1.57,"facing":1.57,"body":1.5,"speed":2.1,"want":2.1,"sq":[x,y],"hit":{"sides":"E","by":"wall"},`
//! `"edges":{"E":["wall",0.45]},"corners":{"NE":"wall"},"room":"kitchen","anim":{...},"cam":{...}}`.
//! `keys` lists the held keys as letters (`W` `A` `S` `D`, then `R` run, `P` sprint); `hit`, `edges`, `corners`, `room`, `anim` and
//! `drawn` are `null` or absent-valued when there is nothing to say. `edges` holds the blocked sides of the player's square with the
//! distance from the player's centre to that edge, `corners` the blocked diagonal moves.

use serde_json::{Value, json};

use crate::logic::position_facts::blocker_name;
use crate::types::position_sample::{FrameNote, KeysHeld, LayerFacts, PositionSample};
use pz_collision::CollidedSides;

/// The name of the format, the `format` of the header; a change of the lines bumps the number.
pub const FORMAT: &str = "pzr-position-log/1";

/// Digits kept of the speeds, the gaps and the zoom: a ten-thousandth of a square is far below what a pixel shows.
const ROUND: f64 = 10_000.0;

fn rounded(value: f64) -> f64 {
	(value * ROUND).round() / ROUND
}

/// The held keys as letters: W A S D, then R (run) and P (sprint); empty when none is held.
pub fn keys_text(keys: KeysHeld) -> String {
	[
		(keys.forward, 'W'),
		(keys.left, 'A'),
		(keys.backward, 'S'),
		(keys.right, 'D'),
		(keys.run, 'R'),
		(keys.sprint, 'P'),
	]
	.into_iter()
	.filter_map(|(held, letter)| held.then_some(letter))
	.collect()
}

/// The sides of a step that were blocked as letters in the order N S W E, empty when none.
pub fn sides_text(sides: CollidedSides) -> String {
	[(sides.north, 'N'), (sides.south, 'S'), (sides.west, 'W'), (sides.east, 'E')]
		.into_iter()
		.filter_map(|(blocked, letter)| blocked.then_some(letter))
		.collect()
}

fn hit_of(sample: &PositionSample) -> Value {
	if !sample.collided.any() {
		return Value::Null;
	}
	json!({
		"sides": sides_text(sample.collided),
		"by": sample.blocker.map(blocker_name),
	})
}

fn edges_of(sample: &PositionSample) -> (Value, Value) {
	let mut edges = serde_json::Map::new();
	let mut corners = serde_json::Map::new();
	for blocked in &sample.blocked {
		let name = blocker_name(blocked.blocker);
		if blocked.towards.is_side() {
			edges.insert(blocked.towards.name().to_owned(), json!([name, rounded(blocked.gap)]));
		} else {
			corners.insert(blocked.towards.name().to_owned(), json!(name));
		}
	}
	(Value::Object(edges), Value::Object(corners))
}

fn layer_of(layer: &LayerFacts) -> Value {
	json!({
		"state": layer.state,
		"nodes": layer.nodes.iter().map(|node| json!({
			"name": node.name,
			"weight": rounded(f64::from(node.weight)),
			"leaving": node.leaving,
			"speed": rounded(f64::from(node.speed)),
			"tracks": node.tracks.iter().map(|track| json!({
				"clip": track.clip,
				"time": rounded(f64::from(track.time)),
				"share": rounded(f64::from(track.share)),
			})).collect::<Vec<_>>(),
		})).collect::<Vec<_>>(),
	})
}

fn animation_of(sample: &PositionSample) -> Value {
	match &sample.animation {
		None => Value::Null,
		Some(animation) => json!({
			"state": animation.state,
			"children": animation.children,
			"melee_delay": rounded(f64::from(animation.melee_delay)),
			"node": animation.node,
			"node_speed": animation.node_speed.map(|speed| rounded(f64::from(speed))),
			"speed_source": animation.speed_source,
			"layers": animation.layers.iter().map(layer_of).collect::<Vec<_>>(),
			"root_motion": animation.root_motion.map(|(local, turn)| json!([rounded(f64::from(local[0])), rounded(f64::from(local[1])), rounded(f64::from(turn))])),
			"vars": animation.variables.iter().map(|(name, value)| (name.to_string(), json!(value))).collect::<serde_json::Map<_, _>>(),
		}),
	}
}

/// The line of one update.
pub fn update_line(
	sample: &PositionSample,
	frame: &FrameNote,
) -> String {
	let (edges, corners) = edges_of(sample);
	let drawn = frame.drawn.map(|(place, _)| place);
	let value = json!({
		"kind": "update",
		"n": sample.update,
		"ms": frame.wall_ms,
		"frame": frame.frame,
		"keys": keys_text(sample.keys),
		"gait": sample.gait,
		"sneak": sample.keys.sneaking,
		"attack": sample.keys.attack,
		"aim": frame.aiming,
		"pos": [sample.place.0, sample.place.1, sample.place.2],
		"drawn": drawn,
		"drawn_facing": frame.drawn.map(|(_, facing)| facing),
		"facing": sample.facing,
		"body": sample.body_angle,
		"speed": rounded(sample.speed),
		"want": sample.wanted_speed.map(rounded),
		"sq": [sample.square.0, sample.square.1],
		"hit": hit_of(sample),
		"edges": edges,
		"corners": corners,
		"room": sample.room,
		"anim": animation_of(sample),
		"cam": {
			"centre": [frame.camera_centre.0, frame.camera_centre.1],
			"pan": [frame.camera_pan.0, frame.camera_pan.1],
			"zoom": rounded(f64::from(frame.zoom)),
		},
	});
	value.to_string()
}

/// What the header says of the run.
#[derive(Debug, Clone)]
pub struct HeaderFacts {
	pub install: String,
	/// The pinned build of the game, as the repository's lock file names it.
	pub build: Value,
	pub profile_and_settings: Vec<String>,
	pub settings_file: Option<String>,
	pub renderer: String,
	pub animation: bool,
	pub lua: bool,
	pub window: (u32, u32),
	pub updates_per_second: f64,
	pub every: u32,
	pub start_place: (f64, f64, i32),
	pub zoom: f32,
	pub started_unix_ms: u64,
}

/// The first line.
pub fn header_line(facts: &HeaderFacts) -> String {
	json!({
		"kind": "header",
		"format": FORMAT,
		"client": env!("CARGO_PKG_VERSION"),
		"install": facts.install,
		"build": facts.build,
		"settings": facts.profile_and_settings,
		"settings_file": facts.settings_file,
		"renderer": facts.renderer,
		"animation": facts.animation,
		"lua": facts.lua,
		"window": [facts.window.0, facts.window.1],
		"updates_per_second": facts.updates_per_second,
		"every": facts.every,
		"start": [facts.start_place.0, facts.start_place.1, facts.start_place.2],
		"zoom": rounded(f64::from(facts.zoom)),
		"started_unix_ms": facts.started_unix_ms,
		"keys": "W forward (up), A left, S backward (down), D right, R run, P sprint; x east, y south, z level; angles in radians, east 0, south a quarter turn",
	})
	.to_string()
}

/// The last line, written when the run ends in order (a run that is killed has none).
pub fn end_line(
	updates: u64,
	wall_ms: u64,
	lines: u64,
) -> String {
	json!({"kind": "end", "updates": updates, "ms": wall_ms, "lines": lines}).to_string()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::position_sample::{
		AnimationFacts, BlockedMove, Neighbour, NodeFacts, TrackFacts,
	};
	use pz_collision::Blocker;

	fn sample() -> PositionSample {
		PositionSample {
			update: 7,
			keys: KeysHeld {
				forward: true,
				right: true,
				run: true,
				..KeysHeld::default()
			},
			gait: Some("run"),
			place: (10721.9, 10271.5, 0),
			facing: 0.5,
			body_angle: 0.25,
			speed: 4.123_456,
			wanted_speed: Some(4.5),
			collided: CollidedSides {
				east: true,
				..CollidedSides::default()
			},
			blocker: Some(Blocker::Wall),
			square: (10721, 10271),
			blocked: vec![
				BlockedMove {
					towards: Neighbour::East,
					blocker: Blocker::Wall,
					gap: 0.1,
				},
				BlockedMove {
					towards: Neighbour::NorthEast,
					blocker: Blocker::Square,
					gap: 0.0,
				},
			],
			room: Some("kitchen".to_owned()),
			animation: Some(AnimationFacts {
				state: "player-movement".to_owned(),
				children: vec!["melee".to_owned()],
				melee_delay: 4.5,
				node: Some("RunE".to_owned()),
				node_speed: Some(1.0),
				speed_source: "clips",
				layers: vec![LayerFacts {
					state: Some("player/movement".to_owned()),
					nodes: vec![NodeFacts {
						name: "RunE".to_owned(),
						weight: 1.0,
						leaving: false,
						speed: 1.0,
						tracks: vec![TrackFacts {
							clip: "Bob_Run".to_owned(),
							time: 0.25,
							share: 0.65,
						}],
					}],
				}],
				root_motion: Some(([0.0, 0.0109], 0.05)),
				variables: vec![("isRunning", "true".to_owned())],
			}),
		}
	}

	fn frame() -> FrameNote {
		FrameNote {
			wall_ms: 1234,
			frame: 99,
			drawn: Some(([10721.8, 10271.5, 0.0], 0.5)),
			camera_centre: (10721.8, 10271.5),
			camera_pan: (3, -2),
			zoom: 0.75,
			aiming: false,
		}
	}

	#[test]
	fn the_animation_part_lists_layers_nodes_tracks_root_motion_and_variables() {
		let value: Value = serde_json::from_str(&update_line(&sample(), &frame())).expect("JSON");
		let anim = &value["anim"];
		assert_eq!(anim["layers"][0]["nodes"][0]["name"], "RunE");
		assert_eq!(anim["layers"][0]["nodes"][0]["tracks"][0]["clip"], "Bob_Run");
		assert_eq!(anim["layers"][0]["nodes"][0]["tracks"][0]["share"], 0.65);
		assert_eq!(anim["root_motion"], json!([0.0, 0.0109, 0.05]));
		assert_eq!(anim["vars"]["isRunning"], "true");
		assert_eq!(anim["children"], json!(["melee"]));
		assert_eq!(anim["melee_delay"], 4.5);
	}

	#[test]
	fn an_update_line_is_one_json_object_with_the_places_exact() {
		let line = update_line(&sample(), &frame());
		assert!(!line.contains('\n'));
		let value: Value = serde_json::from_str(&line).expect("JSON");
		assert_eq!(value["kind"], "update");
		assert_eq!(value["n"], 7);
		assert_eq!(value["ms"], 1234);
		assert_eq!(value["keys"], "WDR");
		assert_eq!(value["gait"], "run");
		assert_eq!(value["pos"], json!([10721.9, 10271.5, 0]));
		assert_eq!(value["drawn"], json!([10721.8, 10271.5, 0.0]));
		assert_eq!(value["speed"], 4.1235);
		assert_eq!(value["sq"], json!([10721, 10271]));
		assert_eq!(value["hit"], json!({"sides": "E", "by": "wall"}));
		assert_eq!(value["edges"], json!({"E": ["wall", 0.1]}));
		assert_eq!(value["corners"], json!({"NE": "square"}));
		assert_eq!(value["room"], "kitchen");
		assert_eq!(value["anim"]["node"], "RunE");
		assert_eq!(
			value["cam"],
			json!({"centre": [10721.8, 10271.5], "pan": [3, -2], "zoom": 0.75})
		);
	}

	#[test]
	fn a_standing_free_player_has_empty_collision_facts() {
		let mut free = sample();
		free.collided = CollidedSides::default();
		free.blocker = None;
		free.blocked.clear();
		free.keys = KeysHeld::default();
		free.gait = None;
		free.wanted_speed = None;
		free.animation = None;
		free.room = None;
		let mut frame = frame();
		frame.drawn = None;
		let value: Value = serde_json::from_str(&update_line(&free, &frame)).expect("JSON");
		assert_eq!(value["keys"], "");
		assert_eq!(value["gait"], Value::Null);
		assert_eq!(value["hit"], Value::Null);
		assert_eq!(value["edges"], json!({}));
		assert_eq!(value["corners"], json!({}));
		assert_eq!(value["drawn"], Value::Null);
		assert_eq!(value["anim"], Value::Null);
	}

	#[test]
	fn the_header_names_the_format_and_the_run() {
		let line = header_line(&HeaderFacts {
			install: "/game".to_owned(),
			build: json!({"steam_build_id": "1"}),
			profile_and_settings: vec!["profile=faithful".to_owned()],
			settings_file: None,
			renderer: "vanilla".to_owned(),
			animation: true,
			lua: false,
			window: (1280, 720),
			updates_per_second: 60.0,
			every: 1,
			start_place: (1.5, 2.5, 0),
			zoom: 1.0,
			started_unix_ms: 5,
		});
		let value: Value = serde_json::from_str(&line).expect("JSON");
		assert_eq!(value["kind"], "header");
		assert_eq!(value["format"], FORMAT);
		assert_eq!(value["start"], json!([1.5, 2.5, 0]));
		assert_eq!(value["settings"], json!(["profile=faithful"]));
	}

	#[test]
	fn the_end_line_counts_what_was_written() {
		let value: Value = serde_json::from_str(&end_line(10, 500, 11)).expect("JSON");
		assert_eq!(value, json!({"kind": "end", "updates": 10, "ms": 500, "lines": 11}));
	}
}
